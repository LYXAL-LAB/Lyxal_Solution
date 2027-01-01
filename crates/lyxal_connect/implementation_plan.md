# Plan d'implémentation — catalogue complet de connecteurs (`lyxal_connect`)

Plan du programme « catalogue complet » de `lyxal_connect` (`.agents/AGENTS.md` §3). Il remplace le
plan des PR 0 à 6 : les PR 0 à 5 sont fusionnées et décrites par le [`README.md`](README.md) et le
guide [`CONNECTORS.md`](CONNECTORS.md) ; leurs décisions **L1** à **L32** restent en vigueur
(annexe A). Inventaire des services : [`CATALOGUE_INVENTAIRE.md`](CATALOGUE_INVENTAIRE.md).
Recherches de la V1 : [`RECHERCHE_SOURCES.md`](RECHERCHE_SOURCES.md).

> **État : validé par le CTO le 2026-12-01**, en entier, avec toutes les recommandations du §15 :
> décisions **L33** à **L46** acceptées, points 1 à 14 tranchés comme recommandé. Décision du CTO
> du 2026-12-01 : les essais réels (ancienne PR 6) attendent que **tout le catalogue soit
> terminé** ; deux lots validés (**lot A**, finir le socle ; **lot B**, neuf connecteurs) et deux
> exigences : **chaque connecteur couvre son service complet** (toute l'API utile) et **le
> catalogue couvre tous les connecteurs possibles**. Ce plan décrit la façon d'y arriver ; la
> PR A1 (format à grande échelle, §5.1) est la première exécutée.
>
> Consigne du CTO toujours valable : **tout ce qui est construit reste bien documenté** ; chaque PR
> met à jour, dans le même changement, le `README.md`, `CONNECTORS.md` et la `ROADMAP.md`.
>
> **Lot M — moyens d'authentification manquants (§17) : PR M1, CM1, M2, CM2, F1 et F2 (points 1, 2, 3, 4, 9 et 10 du §17.13) validées par le CTO le 2026-12-22 (délégation) ; points 5 à 8 décidés par le CTO lui-même le 2026-12-23 (« Je suis tes recommandations ») : M3 validée (points 5 et 6 : requêtes de Fintecture signées par la signature RSA déjà présente dans `lyxal_crypto`, clé rangée avec l'application) ; certificat client TLS (point 7) : pas maintenant ; OAuth 1.0a (point 8) : non. PR M3 réalisée (§17.22, décisions hors plan validées par le CTO le 2026-12-23 (délégation)).** **PR CM3 réalisée (§17.23, connecteur `fintecture` ; décisions hors plan validées par le CTO le 2026-12-23 (délégation)).** Les
> décisions proposées **L47** à **L53** ne font pas partie de la validation du 2026-12-01.

Touche : `crates/lyxal_connect` (SurrealQL, Rust, connecteurs, essais), `crates/lyxal_outbound`
(mécanismes d'authentification, lot A), `apps/lyxal-server` (routes, tâches), `scripts/connect/`
(chaîne de génération), `scripts/ci/` (contrôles). Signalé, hors de ce module : `lyxal_runtime`
(§3.4), `lyxal_crypto` (§10.4). `lyxal_booking/` n'est pas touché.

Méthode de ce plan : lecture du module (README, CONNECTORS, ROADMAP, plan précédent, connecteurs,
contrôle `src/checker/`, `scripts/connect/openapi_draft.py`) ; inventaire depuis les listes
publiques de six plateformes d'automatisation et la liste des plateformes agréées de la DGFiP
(sources dans l'inventaire) ; spécifications des neuf services du lot B téléchargées et comptées ;
**mesures sur SurrealDB 3.3.4** (binaire `surreal` 3.3.4, serveur local en mémoire et sur disque
`surrealkv`, 4 cœurs Xeon 2,1 GHz, 15 Gio ; `lyxal_connect` installé par le banc
`scripts/ci/test_lyxal_modules.py`). Rien n'a été compilé ; aucun appel n'a été fait chez un
fournisseur. **Licences** : seuls des noms, des métadonnées publiques et des documentations d'API ont
été lus ; aucun code de n8n (licence Sustainable Use), d'Activepieces, de Pipedream ou de Nango.

## 0. Recommandations en une page

1. **L'inventaire compte 7 535 services**, dont **2 314** proposés par au moins deux des six
   plateformes (n8n, Activepieces, Zapier, Make, Pipedream, Nango) et **137** services français
   ajoutés à la main (facturation électronique, banque, paie, BTP, administration). Les services
   français sont très peu couverts par ces plateformes : c'est la vraie différence que Lyxal peut
   faire.
2. **« Services complets » change d'ordre de grandeur** : GitHub 1 288 opérations, HubSpot 1 454,
   Shopify 830 (GraphQL), Stripe 612, Microsoft Graph 18 094. Les ~500 premiers connecteurs
   représentent de l'ordre de **50 000 opérations**. Le format actuel ne tient pas : 200 opérations
   au plus, 256 Kio par fichier, fonction de données de 300 lignes au plus, et surtout un **contrôle
   des données qui coûte 5,2 s pour 200 opérations et croît plus vite que leur nombre** (mesuré, §3).
3. **SurrealDB tient le volume** si l'on ne lui demande pas le mauvais travail : 40 000 fonctions se
   définissent en 8,6 s, occupent 32 Mo sur disque, un appel de fonction coûte ≈ 47 µs quel que soit
   leur nombre, le redémarrage reste à 0,7 s. Ce qui casse : le contrôle actuel des données, et
   `INFO FOR DB` (2,4 s avec 40 000 fonctions), lu par la sonde de `lyxal_connect` et par le
   démarrage de `lyxal_runtime`.
4. **Changements d'architecture proposés** (§4) :
   * **opérations déclarées** : la forme HTTP d'une opération (méthode, chemin, paramètres, corps,
     pagination, erreurs, sortie) est **une donnée**, lue par deux fonctions SurrealQL du module
     écrites et essayées une fois ; un connecteur n'écrit de fonctions que pour ses cas
     particuliers (**L33**) — 0 fonction par opération générée au lieu de 2 ;
   * **un connecteur = un compte chez un fournisseur**, découpé en **services** (Google : Agenda,
     Drive, Gmail…), en **répertoire** `connectors/<id>/` de plusieurs fichiers (**L34**) ;
     **données en fichier JSON** contrôlé par Rust, SurrealQL réservé au code (**L35**) ;
   * **catalogue publié, installation à l'activation** : la release enregistre les paquets (texte,
     empreinte, résumé, opérations) sans rien définir ; un connecteur n'est contrôlé et installé
     qu'au premier usage dans la base, une fois par empreinte (**L36**) ;
   * **contrôle des données par opération**, linéaire, une fois par empreinte (**L37**) ;
     **recherche par opération** dans une table indexée (**L38**) ; **libellés `fr` et `en` dans
     le paquet** (**L39**) ; limites relevées (**L40**) ; sonde sans `INFO FOR DB` (**L41**) ;
     **adresses paramétrées** (sous-domaine, région, locataire, adresse rendue par le jeton)
     (**L42**) ; **vérification HMAC paramétrée** et poignées de main `GET` (**L43**) ; GraphQL
     (**L44**) ; encodeurs et en-têtes sérialisés par Rust (**L45**) ; catalogue embarqué compressé
     (**L46**).
5. **Chaîne de production** (§6) : générateur depuis OpenAPI (et GraphQL, Stone, Discovery) qui
   produit un paquet **conforme au contrôle** (services, opérations déclarées, entrées au format de
   `lyxal_core`, pagination, erreurs, déclencheurs `polling`), des **cas enregistrés générés** depuis
   les exemples de la spécification, un **rapport de couverture** ; relecture humaine ou par agent
   **obligatoire et outillée** pour l'authentification, les webhooks, l'interrogation, les écritures
   sensibles et les libellés français.
6. **Découpage** (§13) : lot A en 7 PR, chaîne de génération en 3 PR, lot B en 3 PR, complétion des
   connecteurs de la V1 en 4 PR, puis **153 lots C** de ≈ 15 connecteurs (C1 à C7 : services
   français ; C7 à C29 : intérêt fort ; C30 à C122 : moyen ; C123 à C153 : faible), puis la longue
   traîne à la demande, puis **les essais réels** (§9). Ordre de grandeur : **≈ 170 PR** pour les
   2 314 services demandés ; à deux lots par semaine, environ **18 mois** après le socle et la
   chaîne (≈ 3 mois).
7. **Décisions demandées au CTO** : §15 (14 points, chacun avec une recommandation).

## 1. Ce qui existe, ce qui reste vrai

Après la PR 5 (README) : module SurrealQL et Rust complet (catalogue, applications OAuth, connexions,
autorisation, jetons `managed_token`, exécution, webhooks entrants, interrogation, journal), six
connecteurs (`http`, `webhook`, `google`, `microsoft`, `slack`, `stripe`), contrôle sur liste blanche
(`ConnectorChecker`), publication à chaud, brouillon OpenAPI (`scripts/connect/openapi_draft.py`),
hébergement par `lyxal-server`.

Reste vrai et **inchangé** par ce plan : le modèle hybride « SurrealQL décrit, Rust fait » (**L27**),
le transport par `lyxal_outbound` (**L3** à **L7**), les jetons dans `lyxal_secrets` (**L12**,
**L30**), la liste blanche et l'interdiction des boucles (**L29**, **L32**), la publication à chaud
à droit propre (**L28**), les webhooks et l'interrogation (**L14**, **L21**), les droits, le
journal, les événements (annexe A). Le plan modifie **L8** (format d'un connecteur), **L9** (liste
fermée des schémas spéciaux, élargie) et **L19** (connecteurs) ; toutes les autres décisions
s'appliquent telles quelles.

## 2. Inventaire (résumé)

Détail, sources et méthode : [`CATALOGUE_INVENTAIRE.md`](CATALOGUE_INVENTAIRE.md).

| Source | Lu | Services retenus |
| :--- | :--- | --: |
| n8n (nœuds officiels) | liste des nœuds et identifiants du paquet `nodes-base` | 279 |
| Activepieces | annuaire public des pièces (authentification, actions, déclencheurs, usage) | 736 |
| Zapier | annuaire public, 3 000 premières applications par popularité | 2 964 |
| Make | documentation publique des applications (la page des intégrations refuse les robots) | 3 170 |
| Pipedream | plans du site (applications, actions, déclencheurs) | 3 193 |
| Nango | fichier public des fournisseurs (mode d'authentification, adresse de base) | 1 346 |
| DGFiP | liste des plateformes agréées de facturation électronique (candidatures) | 159 opérateurs |
| APIs.guru | annuaire OpenAPI (indicateur) | 2 529 API |

Bloqués ou non lus : page des intégrations de Make (403), API de GitHub (403 ; fichiers lus par leur
adresse brute), Windmill et Airbyte (catalogues recoupant les autres), une partie des sites
d'éditeurs français (non joignables depuis l'environnement, notés « nj » dans l'inventaire).

Constats :

* **7 535 services** après dédoublonnage ; **2 314** dans au moins deux plateformes (78 dans les
  six) ; 5 221 dans une seule (longue traîne).
* **Authentification** des 2 314 : OAuth 2.0 (code) en tête, puis clé ou jeton, Basic, formulaires
  « personnalisés » (plusieurs champs : sous-domaine, région, identifiant de compte) ; quelques
  OAuth 1.0a, `client_credentials`, applications GitHub, JWT.
* **Spécifications** : OpenAPI officielle pour la majorité des grands services, GraphQL pour
  Shopify, Linear, monday.com, Swan ; formats propres pour Google (Discovery), Dropbox (Stone),
  AWS (Smithy) ; aucune spécification pour une part importante de la longue traîne (écriture depuis
  la documentation).
* **France** : facturation électronique obligatoire (réception par toutes les entreprises et
  émission par les grandes et moyennes au 1er septembre 2026, émission par les PME et TPE au
  1er septembre 2027) : Chorus Pro, annuaire du portail public, plateformes agréées (159 candidats,
  dont Pennylane, Qonto, Sellsy, Axonaut, Cegid, Sage, Tiime, Lucca, Agicap, Spendesk, Odoo) ; une
  **norme d'API commune aux plateformes agréées (AFNOR XP Z12-013)** permettrait un connecteur
  générique (à confirmer, §15). BTP : **aucun** des logiciels de devis et factures des artisans
  (Batappli, Obat, Tolteck, Extrabat, Graneet) n'a d'API publique trouvée ; les outils de chantier
  (Procore, PlanRadar, Fieldwire, Finalcad) en ont une. Santé : Doctolib et Maiia n'ont pas d'API
  publique. 27 services français sont classés « sans API publique », à suivre.

## 3. Limites mesurées de SurrealDB 3.3.4 et du module

### 3.1. Mesures

Connecteurs synthétiques de forme réaliste (fonctions de requête et de réponse de la taille de
celles de `stripe.surql`, 200 fonctions par connecteur, une transaction par connecteur) ; serveur
`surreal` 3.3.4 local, requêtes par le point `/sql` (≈ 27 ms d'aller-retour HTTP à vide sur cette
machine, compté dans les temps « par requête »).

| Mesure | Résultat |
| :--- | :--- |
| Définir 1 000 / 5 000 / 10 000 / 20 000 / 40 000 fonctions (mémoire) | 0,27 s / 1,15 s / 1,32 s / 2,72 s / 5,63 s : **≈ 57 ms par connecteur de 200 fonctions, linéaire** |
| Même chose sur disque (`surrealkv`), 40 000 fonctions | 8,56 s ; **31,7 Mo** sur disque ; mémoire du serveur 268 Mo, **85 Mo après redémarrage** |
| Redémarrage du serveur avec 40 000 fonctions | **0,66 s** ; premier appel 37 ms (aller-retour compris) |
| Appel d'une fonction, 1 000 ou 40 000 fonctions définies | constant (31 ms par requête, aller-retour compris) ; **47 µs par appel** dans une requête de 1 000 appels |
| Une transaction de 1 200 fonctions (1 Mio de texte) | 0,16 s ; au-delà de ≈ 1 Mio, le point `/sql` refuse la requête (`413`) |
| `INFO FOR DB` (toutes les définitions) | 153 ms (1 000 fonctions), 561 ms (10 000), 1,13 s (20 000), **2,39 s (40 000)** : linéaire |
| `RETURN object::keys((INFO FOR DB).tables)` (forme de la sonde actuelle) | 130 ms (2 000 fonctions), 281 ms (20 000) |
| Installation de `lyxal_connect` et de ses dépendances (banc) | 1,56 s |
| `fn::connect_definition_check` (contrôle des données d'une version) | **286 ms (20 opérations), 1,82 s (100), 5,22 s (200)** : plus que linéaire |
| Le même contrôle, une opération à la fois (200 appels) | 64 ms par appel (dont ≈ 50 ms de contrôle de l'en-tête répété) |
| `fn::connect_definition_search` (textes de recherche, `lyxal_i18n`) | 108 ms (20 opérations), 272 ms (200) |
| Validation d'une entrée de 5 champs (`fn::validation_object_execute`) | 47 ms par requête (≈ 20 ms hors aller-retour) |
| Recherche plein texte, 1 000 connecteurs de 600 mots (BM25, `snowball(french)`) | 30 à 46 ms par requête (aller-retour compris) |
| Recherche plein texte, **50 000 opérations** de 15 mots | indexation 10,6 s ; 53 ms (« créer facture client ») à 164 ms (« facture », mot très fréquent) par requête |

### 3.2. Estimations à l'échelle du catalogue

Base : 2 314 services demandés ; ≈ 500 connecteurs actifs dans les lots C1 à C33 (familles
regroupées), ≈ 100 opérations en moyenne (de 10 pour un petit service à 1 454 pour HubSpot).

| Grandeur | Format actuel (2 fonctions par opération) | Avec les opérations déclarées (§4) |
| :--- | :--- | :--- |
| Fonctions `fn::connect_op_*` | ≈ 100 000 | ≈ 5 000 à 10 000 (cas particuliers et aides) |
| Définition des fonctions (installation de tout le catalogue) | ≈ 20 à 30 s | < 3 s |
| Contrôle des données | ≈ 2 s par 100 opérations, plus que linéaire : **≈ 15 à 60 min** pour 500 connecteurs, GitHub seul ≈ 1 à 2 min, dans une transaction | ≈ 15 ms par opération (§4.5) : ≈ 12 min pour 50 000, **une fois par empreinte**, à l'activation |
| Taille en base | ≈ 80 à 150 Mo (texte des fonctions et des versions) | ≈ 60 à 100 Mo (données déclarées, textes gardés) |
| Recherche | une ligne par connecteur (≈ 15 ms) | une ligne par opération : 50 à 150 ms ; à préfiltrer (catégorie, connecteur) |
| Démarrage d'un nœud | inchangé (0,7 s) si rien n'est installé au démarrage | idem |

### 3.3. Ce qui casse aujourd'hui

1. **Contrôle des données** (`fn::connect_definition_check`) : moteur de `lyxal_core` appliqué au
   tableau entier des opérations (règle `each`), puis cohérences en `array::filter … NOT IN` sur la
   liste des fonctions (produit opérations × fonctions). 200 opérations : 5,2 s ; une publication
   de GitHub (1 288 opérations) dépasserait la minute dans une seule transaction.
2. **Limites du format** : 200 opérations (`array_length` du contrôle), 256 Kio par fichier et par
   texte gardé (`source`), 300 lignes par fonction : la fonction de données de `google.surql`
   (15 opérations) en fait déjà 300.
3. **Installation à la release** : `RELEASE_CONNECTORS` installe tout dans le hook `install` ; avec
   500 connecteurs au format actuel, la première installation d'une release prendrait de 15 à
   60 minutes, avant que le nœud ne démarre.
4. **`INFO FOR DB`** : linéaire en nombre de définitions ; lu par la sonde de `lyxal_connect`
   (`src/health.rs`, à chaque sonde) et par `lyxal_runtime` (`foundation_functions_installed`, au
   démarrage).
5. **Taille des requêtes** : ≈ 1 Mio par requête sur le point `/sql` ; la limite des messages
   WebSocket du SDK Rust n'a pas été mesurée (à mesurer en tête du lot A).
6. **Libellés** : une clé `lyxal_i18n` par opération et par langue, semée : 100 000 lignes de
   graines pour 50 000 opérations ; textes de recherche limités à 500 clés par version.

### 3.4. Hors du module (signalé)

`lyxal_runtime::schema::foundation_functions_installed` lit `(INFO FOR DB).functions` à chaque
démarrage : ≈ 2,4 s avec 40 000 fonctions. Remède proposé (changement de `lyxal_runtime`, plan
séparé) : appeler `fn::runtime_foundation_get` et traiter l'erreur « fonction inconnue », ou lire
`INFO FOR FUNCTION` par fonction. Avec les opérations déclarées, le nombre de fonctions reste
modéré et le problème devient secondaire ; il est signalé, pas traité ici.

## 4. Changements d'architecture (décisions proposées L33 à L46)

### 4.1. Opérations déclarées (décision **L33**)

Aujourd'hui chaque opération = deux fonctions SurrealQL. Proposé : une opération **déclare** sa
forme HTTP ; deux fonctions **du module**, pures, écrites et essayées une fois, la lisent :

* `fn::connect_declared_request($op, $p)` : construit la description de requête (même contrat que
  les fonctions de requête actuelles, `CONNECTORS.md` §4) ;
* `fn::connect_declared_response($op, $p)` : lit la réponse (même contrat, `CONNECTORS.md` §5).

Forme d'une opération déclarée (données du paquet, §4.2) :

```json
{
  "id": "customer_list",
  "service": "billing",
  "effect": "read",
  "scopes": [],
  "labels": { "fr": "Lister les clients", "en": "List customers" },
  "input": { "fields": { "limit": { "pipeline": [{ "rule": "integer", "options": { "min_value": 1, "max_value": 100 } }], "default": 20 },
                         "email": { "pipeline": [{ "rule": "email", "options": { "max_length": 254 } }] } },
             "unknown_keys": "reject" },
  "http": {
    "method": "GET",
    "path": ["customers"],
    "query": { "limit": "input.limit", "email": "input.email" },
    "headers": {},
    "body": null,
    "auth": "default"
  },
  "pagination": { "style": "cursor_param", "param": "starting_after", "next": "/data/-1/id", "has_more": "/has_more" },
  "output": { "pointer": "/data", "key": "customers" },
  "errors": { "style": "stripe" },
  "idempotency_header": null,
  "max_pages": 50
}
```

* **Liaisons** (`"input.limit"`, `"config.region"`, `"account.id"`, `"page.cursor"`) : seule forme
  d'expression permise, un chemin dans `$p` ; ni calcul ni condition. Les champs absents sont omis
  (règle actuelle des objets sans `NONE`). Corps : `json` (objet des liaisons, imbriqué), `form`,
  `graphql` (§4.10), ou encodeur nommé.
* **Pagination déclarée**, liste fermée : `none`, `cursor_param` (Stripe, Slack), `page_token`
  (Google), `next_url` (Microsoft `@odata.nextLink`, HubSpot `paging.next.link`), `link_header`
  (GitHub, Shopify REST), `offset_limit`, `page_number`, `body_cursor` (curseur dans le corps,
  Notion `start_cursor`), `continue_operation` (Dropbox : la suite est une autre opération).
* **Erreurs déclarées**, liste fermée de styles (`http_status`, `stripe`, `google`, `graph`,
  `slack_ok`, `graphql_errors`, `json_pointer` avec pointeurs du code et du message) : la fonction
  du module rend un code de la liste fermée actuelle (`CONNECT_REMOTE_*`…) avec `provider_code` et
  `retry_after`.
* **Sortie** : pointeur JSON et clé ; par défaut le corps entier.
* **Cas particuliers** : une opération peut nommer ses propres fonctions
  (`"functions": { "request": true, "response": true }`) ; elles restent écrites en SurrealQL dans
  les fichiers du connecteur, sous la liste blanche actuelle (**L29**, **L32**). Exemples : Gmail
  (`mime_base64url`), téléversements, réponses à remodeler, pagination irrégulière.
* **Sécurité** : les fonctions déclarées du module s'exécutent sous l'accès sans droits
  `lyxal_connect_runner` comme aujourd'hui ; Rust contrôle la description rendue comme aujourd'hui
  (`RequestDescription`). Une déclaration ne contient aucun code.

Gain : 0 fonction par opération générée au lieu de 2 ; le générateur produit des données, plus
simples à contrôler et à relire qu'un code ; un correctif des fonctions déclarées profite à tout le
catalogue. Coût : les deux fonctions du module deviennent un point sensible (essais exhaustifs,
§6.2) ; une opération irrégulière garde ses fonctions.

### 4.2. Connecteur = un compte, des services, un répertoire (décisions **L34**, **L35**)

* **Un connecteur = un compte chez un fournisseur** (une application OAuth, une connexion, des
  portées progressives). Ses opérations sont groupées en **services** (`google` : `calendar`,
  `drive`, `gmail`, `sheets`, `docs`… ; `microsoft` : `outlook`, `calendar`, `onedrive`, `teams`,
  `planner`… ; `zoho` : `crm`, `books`, `desk`…). Le catalogue affiche les services comme des
  entrées propres ; une organisation active un service ; une connexion couvre tous les services
  dont elle a les portées. Familles retenues dans l'inventaire : Google (35 services), Microsoft
  (29), Zoho (25), AWS (13), Meta (10), Atlassian (8).
* **Répertoire** `connectors/<id>/` : `connector.json` (en-tête : identifiant, version, hôtes,
  adresses, authentification, débit, essai, « qui suis-je », déclencheurs, services),
  `services/<service>.json` (opérations déclarées d'un service), `functions/*.surql` (cas
  particuliers et aides, fonctions pures `fn::connect_op_<id>_v<majeure>_*`, liste blanche
  inchangée), `tests/` (cas enregistrés). Une seule version et **une empreinte pour le
  répertoire** (SHA-256 de la liste triée `chemin : empreinte de fichier`).
* **Données en JSON contrôlé par Rust** (**L35**) : la fonction `…_definition()` disparaît ; le
  JSON n'est pas du code, ne peut ni boucler ni lire une table, se contrôle par un schéma en Rust
  (structures `serde` à champs fermés) puis par le moteur de `lyxal_core` (§4.5). L'en-tête reste
  enregistré tel quel dans `connect_definition.data`.
* Les six connecteurs existants sont convertis au nouveau format dans la PR A1 (§5.1), en
  pré-production sans compatibilité (`AGENTS.md` §0) : `connectors/<id>.surql` disparaît.

### 4.3. Catalogue publié, installation à l'activation (décision **L36**)

* **Release** : chaque paquet embarqué est **enregistré** dans une table `connect_package`
  (identifiant, version, empreinte, en-tête, liste des opérations, textes des fichiers compressés,
  origine) par `fn::connect_package_register` (session système), **sans** contrôle complet ni
  `DEFINE FUNCTION`. Coût : une écriture par paquet.
* **Activation** : la première fois qu'un connecteur est rendu permis dans la base
  (`fn::connect_definition_enable` pour l'installation, ou première connexion d'une organisation),
  `DefinitionInstaller` le **contrôle et l'installe** depuis son paquet (même chemin que la
  publication à chaud, **L28**) : contrôle Rust, contrôle des données (§4.5), `DEFINE FUNCTION` des
  cas particuliers, lignes `connect_definition` et `connect_operation`. Une empreinte déjà
  contrôlée n'est jamais recontrôlée (rejeu : `unchanged`). Les fonctions SurrealQL étant communes
  à la base, l'installation vaut pour toutes les organisations.
* **Nouvelle release** : un paquet installé dont l'empreinte change est réinstallé à la première
  utilisation suivante (ou par la tâche `connect.catalog_install`, §5.1, en heures creuses) ; un
  paquet jamais activé n'est que réenregistré.
* **Publication à chaud** : inchangée, mais elle publie un paquet (texte du répertoire) ; elle
  installe aussitôt.
* Rien n'est installé au démarrage d'un nœud : le démarrage ne dépend pas de la taille du
  catalogue.

### 4.4. Recherche par opération (décision **L38**)

Table `connect_operation` : une ligne par opération de la version en service (connecteur, majeure,
service, opération, effet, portées, libellés `fr` et `en`, texte de recherche), index BM25 `fr` et
`en` (analyseurs actuels). `fn::connect_operation_search` (publique, droit `connect.catalog.read`)
préfiltre par catégorie, service ou connecteur, borne à 50 résultats. Mesuré : 53 à 164 ms sur
50 000 lignes, aller-retour compris (§3.1). Les lignes `connect_definition` gardent la recherche
par connecteur (rapide). Les opérations des paquets **non installés** sont aussi cherchables :
`connect_operation` est remplie à l'enregistrement du paquet (une ligne par opération, données
d'affichage seulement), ce qui garde l'installation pour l'usage.

### 4.5. Contrôle des données par opération (décision **L37**)

* **Rust d'abord** : structure fermée (`serde`, `deny_unknown_fields`), noms des schémas spéciaux,
  liaisons déclarées, styles de pagination et d'erreur, unicité des identifiants, fonctions nommées
  présentes : coût négligeable.
* **Puis `lyxal_core`**, comme l'exige `AGENTS.md` §5.7.8 : l'en-tête par
  `fn::connect_definition_register` (une fois), **chaque opération** par
  `fn::connect_operation_register` (schéma d'entrée vérifié par le moteur du Core, ligne
  `connect_operation`), appelée dans la même transaction. Coût estimé ≈ 15 ms par opération
  (marginal mesuré entre 20 et 100 opérations : ≈ 19 ms ; en isolé, ≈ 14 ms hors contrôle de
  l'en-tête) : GitHub ≈ 20 s, une fois par empreinte, hors démarrage.
* Transaction d'installation découpée si besoin par service (l'en-tête et l'état « en service »
  écrits en dernier) ; à mesurer en PR A1 avec la limite des messages du SDK.

### 4.6. Libellés dans le paquet (décision **L39**)

Les libellés `fr` et `en` des opérations et des services sont **dans le paquet** (`labels: { fr,
en }`), pas en clés `lyxal_i18n` : 100 000 graines évitées, recherche remplie à l'enregistrement.
Le nom et la description du connecteur restent des clés `lyxal_i18n` (surcharge par organisation
possible, comme aujourd'hui). Les libellés français sont produits par le générateur (traduction
relue, §6.3).

### 4.7. Limites relevées (décision **L40**)

| Limite | Aujourd'hui | Proposé |
| :--- | --: | --: |
| Opérations par connecteur | 200 | 3 000 (≈ 2 × HubSpot) |
| Services par connecteur | — | 64 |
| Taille d'un fichier SurrealQL de cas particuliers | 256 Kio | 256 Kio (inchangée) |
| Taille d'un paquet (tous fichiers) | 256 Kio | 16 Mio |
| Lignes d'une fonction | 300 | 300 (inchangée : plus de fonction de données) |
| Déclencheurs | 50 | 200 |
| Route de publication à chaud | 256 Kio | 16 Mio, archive du répertoire |

### 4.8. Sonde sans `INFO FOR DB` (décision **L41**)

`ConnectHealthCheck` ne lit plus `(INFO FOR DB).tables` (281 ms avec 20 000 fonctions, linéaire) :
contrôle des tables déclarées par `INFO FOR TABLE <table>` ou une lecture bornée de chacune. Le
même constat pour `lyxal_runtime` est signalé (§3.4).

### 4.9. Adresses paramétrées (décision **L42**)

Beaucoup de services ont une adresse par compte : `{shop}.myshopify.com` (Shopify),
`{subdomain}.zendesk.com`, `{dc}.api.mailchimp.com`, `api.{region}.…`, adresse de l'instance rendue
par le point de jeton (Salesforce `instance_url`, Pipedrive `api_domain`, Zoho
`api_domain`/`accounts-server`), locataire Microsoft (`login.microsoftonline.com/{tenant}/…`).
Proposé : l'en-tête déclare des **gabarits** à **étiquettes nommées** dans les adresses de base,
d'autorisation, de jeton et de révocation (`https://{shop}.myshopify.com/admin/api/2026-10`), et la
**source** de chaque étiquette : `config` (saisie à la connexion, contrôlée par une règle du Core
déclarée : `dns_label`, `enum` de régions), `app` (réglage de l'application OAuth : locataire), ou
`token` (pointeur dans la réponse du point de jeton, gardé avec la connexion, non secret). Rust
remplace les étiquettes, puis **contrôle l'hôte obtenu** contre les suffixes déclarés
(`myshopify.com`) : une étiquette ne peut ni changer de domaine ni contenir `.`, `/`, `@`, `:`.

### 4.10. Vérification paramétrée et poignées de main `GET` (décision **L43**)

La liste fermée des vérifications (`slack_v0`, `stripe_v1`, `hmac_sha256_hex`, `shared_token`) ne
couvre pas l'inventaire. Proposé : un schéma **`hmac`** écrit une fois en Rust, paramétré par la
déclaration (liste fermée de valeurs) :

| Paramètre | Valeurs |
| :--- | :--- |
| Algorithme | `sha256` ; `sha1` (vérification seulement, offerte par `lyxal_crypto`) ; `sha512` (demande à `lyxal_crypto`, §10.4) |
| Encodage | `hex`, `base64` |
| Contenu signé | `body` ; `timestamp.body` ; `url+body` ; `method+url+body+timestamp` (HubSpot v3) ; `url+sorted_params` (Twilio) ; `body+url` (Trello) |
| En-têtes | signature, horodatage, préfixe (`sha256=`, `v1=`, `t=…,v1=…`) ; tolérance d'horodatage |
| Clés | une ou deux (Box : primaire et secondaire ; rotation sans coupure, §5.4) |

Asymétriques, schémas propres : `ed25519` (Discord, par `Ed25519PublicKey::verify`), `rsa_sha256`
(Wise, par `RsaPublicKey::verify_rs256`), `ecdsa_p256` (SendGrid ; vérification ES256 absente de
`lyxal_crypto`, §10.4). Poignées de main ajoutées, la réception acceptant `GET` quand une poignée
de main déclarée l'exige : `meta_hub_challenge` (WhatsApp, Facebook, Instagram : `hub.challenge`
renvoyé si `hub.verify_token` égale le secret), `dropbox_challenge` (`challenge` renvoyé),
`zoom_url_validation` (jeton signé), `asana_hook_secret` (en-tête renvoyé et gardé),
`twitter_crc` (réponse HMAC), `notion_verification_token` (jeton reçu rangé comme secret de
signature). Les valeurs actuelles deviennent des cas du schéma `hmac` (pré-production : remplacées).

### 4.11. GraphQL (décision **L44**)

Corps déclaré `graphql` : document GraphQL **littéral** (une requête ou une mutation par
opération), variables liées aux entrées ; erreurs du style `graphql_errors` (champ `errors`, et
`userErrors` des mutations Shopify) ; pagination `graphql_cursor` (`pageInfo.endCursor`,
`hasNextPage`) ; débit par coût (Shopify `extensions.cost.throttleStatus`) lu par le style
d'erreur pour rendre `retry_after`. Aucun document n'est construit à l'exécution. Générateur
depuis le schéma d'introspection (§6.1).

### 4.12. Encodeurs et en-têtes sérialisés (décision **L45**)

SurrealQL ne sérialise pas en JSON ; trois besoins du lot B : `Dropbox-API-Arg` (en-tête JSON),
envoi de fichiers `multipart/form-data` (WhatsApp, Slack, beaucoup d'autres), téléchargement
binaire (Dropbox, Drive). Proposé : liste fermée élargie — en-tête `json_header` (Rust sérialise
un objet dans l'en-tête nommé, taille bornée), encodeur `multipart_form_data` (parties texte et un
fichier en Base64, séparation par `OsRng`), sortie binaire rendue `{ size, content_type,
content_base64 }` sous la borne actuelle de 4 Mio (les gros fichiers restent reportés : flux vers
`lyxal_storage`, §15 point 11).

### 4.13. Catalogue embarqué compressé (décision **L46**)

Le texte des paquets est embarqué dans le binaire de `lyxal-server` (comme aujourd'hui par
`include_str!`), **compressé** à la compilation (≈ 10 fois pour du JSON ; ≈ 50 à 100 Mo de texte
pour 500 connecteurs → ≈ 5 à 10 Mo) ; décompressé à l'enregistrement. Option écartée : catalogue
téléchargé à part (signature, distribution et version à gérer, sans gain en pré-production).

## 5. Lot A — finir le socle (validé par le CTO, détaillé)

Ordre : A1 conditionne tout le reste (format) ; A2 à A7 sont indépendants entre eux.

### 5.1. PR A1 — format à grande échelle

Décisions **L33** à **L41**, **L45** (en-tête et encodeur), **L46**.

* Contrôle Rust des paquets (`ConnectorChecker` étendu : JSON fermé, liaisons, styles, liste
  blanche des fichiers SurrealQL inchangée) ; CI `scripts/ci/check_connectors.py` sur les
  répertoires.
* Fonctions du module : `fn::connect_declared_request`, `fn::connect_declared_response` (pures,
  accès `lyxal_connect_runner`, sans boucle) ; `fn::connect_package_register`,
  `fn::connect_package_list` ; `fn::connect_operation_register` (interne, transaction
  d'installation) ; `fn::connect_operation_search` ; `fn::connect_definition_check` réécrite (en-tête
  seul) ; `fn::connect_definition_enable` déclenche l'installation par l'hôte (réponse
  `install_required`).
* Tables : `connect_package`, `connect_operation` (§4.3, §4.4) ; `connect_definition` gagne
  `services`, `operation_count` ; migration `0001_initial.surql` réécrite en place (`AGENTS.md` §0).
* Rust : `DefinitionInstaller::install_package`, `PackageRegistry` (enregistrement à la release),
  `Catalog` (profil par service), `ConnectorRunner` (appel des fonctions déclarées ou propres),
  `json_header`, encodeur `multipart_form_data`, sortie binaire ; tâche `connect.catalog_install`
  (réinstallation des paquets actifs dont l'empreinte a changé, en heures creuses) ; sonde sans
  `INFO FOR DB`.
* Conversion des six connecteurs (`http`, `webhook`, `google`, `microsoft`, `slack`, `stripe`) et
  de `test_echo` au format répertoire ; leurs cas enregistrés rejoués à l'identique.
* Mesures refaites en tête de PR : limite des messages WebSocket du SDK, installation d'un paquet
  de 1 500 opérations, recherche sur 50 000 lignes en compilation optimisée.

### 5.1 bis. PR A1 bis — performance du catalogue à l'échelle (accord du CTO, faite)

Mesures de A1 refaites sur le même banc (essai ignoré `tests/it/scale.rs`, compilation optimisée,
moteur embarqué `mem://`, 4 cœurs), puis sur un serveur `surreal` 3.3.4 en `ws://`. L'état actuel
est décrit par le `README.md` (« Mesure à l'échelle », « Décisions prises en PR A1 bis »).

**Causes trouvées** (mesurées pièce par pièce sur 1 500 opérations) :

* une fermeture SurrealQL recopie son contexte à chaque appel, et lire une variable la recopie :
  la fermeture qui fabriquait les lignes lisait le paramètre du paquet (liasse et opérations) ;
  6,2 s pour 1 500 appels, 0,23 s avec des variables courtes. C'était l'essentiel de
  l'enregistrement (10,8 s) ;
* le contrôle par opération (`fn::connect_operation_register` : `fn::validation_fields_execute` de
  la forme, puis `fn::validation_object_execute` du schéma d'entrée) coûtait 6 ms puis 6,5 à
  9,3 ms par opération : l'essentiel de l'installation (23,9 s) ;
* la recherche appelait `fn::connect_enabled` sur chaque ligne trouvée (21 µs par appel, 1,1 s pour
  51 000 lignes) et classait toutes les lignes trouvées : le tri `ORDER BY` d'une recherche plein
  texte lit toutes les correspondances (`SortTopKByKey` sur 51 000 lignes : 1,1 s ; `LIMIT` sans tri
  s'arrête tôt : 3 ms) ;
* « ralentit avec la taille de la table » : après correction, l'enregistrement passe de 2,2 s
  (table vide) à 3,3 s (51 000 lignes) en embarqué, et reste entre 1,4 et 1,6 s sur le serveur ;
  le reste tient à l'index plein texte (mots communs à toutes les opérations synthétiques). Ni
  `listed` ni les lectures par opération n'en étaient la cause.

**Décisions** :

1. **Écriture en masse** : une instruction `INSERT` de toutes les lignes d'un paquet, à
   l'enregistrement et à l'installation ; aucune fermeture ne lit une valeur volumineuse.
2. **Contrôle une fois par paquet** : `fn::connect_operations_register` (remplace
   `fn::connect_operation_register`, appelants du dépôt mis à jour) contrôle la forme par
   `fn::validation_fields_execute`, colonne par colonne (identifiants, services, effets, portées,
   libellés, déclarations), les schémas d'entrée par `fn::validation_array_objects` hors du rapport
   (13 s dans le rapport pour un paquet de 16 Mio, 2,5 s hors), puis chaque **définition
   distincte** d'un champ d'entrée par `fn::validation_object_execute`, 25 par appel (1,3 ms par
   définition distincte ; le moteur rapproche les définitions identiques). Équivalent au contrôle
   par opération : mêmes refus (`CONNECT_OPERATION_DECLARATION_INVALID`, `CORE_INVALID_ARGUMENT`,
   `CORE_UNSUPPORTED_OPTION`) ; le détail d'une colonne désigne la place dans la colonne.
3. **Recherche sur un seul champ** : texte `search` (français et anglais réunis) et un index BM25
   par table (`connect_operation`, `connect_package`, `connect_definition`) ; analyseur
   `connect_search` (`snowball(french)` puis `snowball(english)` : vérifié par `search::analyze`,
   « factures »/« facture », « invoices »/« invoice », « listing »/« lists » ont chacun une seule
   racine) ; les analyseurs `connect_search_fr` et `connect_search_en` sont retirés.
4. **Pertinence** : `search::score` rétabli. L'échec constaté en A1 ne venait pas du `OR` mais de
   la requête lue dans un champ (`$p.query`) : 3.3.4 exige une variable simple dans la condition
   `@1@` (« no MATCHES clause found »). Tri par pertinence des **500 premières** opérations
   trouvées (lecture de l'index arrêtée là) ; `partial` (nouveau champ du résultat,
   `OperationSearchResult::partial`) dit qu'il y en avait plus.
5. **Connecteurs non permis** écartés dans la condition, avant la fenêtre et la limite (correctif
   de revue A1 gardé) ; la règle de `fn::connect_enabled` y est écrite en ligne (70 ms pour 1 000
   lignes lues par appel de fonction) ; son commentaire le signale.
   Décision du CTO (2026-12-01) : la règle de fn::connect_enabled écrite dans la condition de
   fn::connect_operation_search est acceptée comme exception documentée (performance).
6. **Taille d'un message WebSocket** : un paquet de 3 000 opérations et 13 Mio d'opérations (près
   de la limite de 16 Mio) s'enregistre et s'installe en une requête `ws://` sur `surreal` 3.3.4
   (limite par défaut du SDK : 64 Mio par message) : aucun découpage en tranches.
7. **Démarrage de `lyxal_runtime` sans `INFO FOR DB` (§3.4) : non appliqué.** 3.3.4 n'a pas
   `INFO FOR FUNCTION` (refusé par l'analyseur, vérifié sur le binaire) ; l'autre remède, appeler
   `fn::runtime_foundation_get` et traiter « fonction inconnue », dépend du texte anglais d'une
   erreur que le SDK classe `Internal` (aucun genre `NotFound` pour une fonction) et ne
   vérifierait qu'une des cinq fonctions contrôlées (les quatre autres écrivent). Mesuré sur le
   binaire : la lecture actuelle coûte 1,2 s avec 40 000 fonctions d'environ 1 Kio, et 0,15 à
   0,3 s avec les 5 000 à 10 000 fonctions attendues avec les opérations déclarées, une fois au
   démarrage d'un nœud. Gardée ; question au CTO (ROADMAP).

**Mesures** (même banc, moteur embarqué ; serveur `ws://` entre parenthèses) :

| Étape | Avant (A1) | Après (A1 bis) |
| :--- | ---: | ---: |
| Enregistrement d'un paquet de 1 500 opérations | 10,8 s | 2,1 s (1,4 s) |
| Installation de ce paquet (un champ d'entrée commun) | 23,9 s | 4,0 s (2,0 s) |
| Installation, cinq champs d'entrée dont deux propres à chaque opération | — | 7,2 s (4,1 s) |
| Enregistrement d'un paquet, table pleine (≈ 51 000 lignes) | 10,4 à 11,0 s | 3,0 s (1,5 s) |
| Recherche sur ≈ 51 000 opérations, mots rares | 1,7 s | 16 à 40 ms (11 à 13 ms) |
| Recherche, mot présent dans toutes les opérations | 1,9 s | 45 à 54 ms (18 à 28 ms) |
| Recherche sans résultat | 0,96 s | 8 ms (5 ms) |
| Paquet de 3 000 opérations, 13 Mio : enregistrement ; installation | — | 7 s ; 33 s (4,6 s ; 25 s) |

« Avant » : banc de A1 avec 54 000 lignes, dont 49 500 insérées directement (l'enregistrement de
33 paquets dépassait le temps d'une commande) ; enregistrement « table pleine » mesuré sur ces
lignes.

**Possibilités SurrealDB évaluées** (A1 bis ; `.agents/rules/lyxal_standards_and_checklist.md`
§13 ; vérifiées sur `surreal` 3.3.4 et le moteur embarqué du SDK) :

| Possibilité | Décision |
| :--- | :--- |
| Index plein texte (`FULLTEXT`, analyseurs, BM25) | **Utilisé** : un index par table sur un texte réuni ; un `OR` de deux index lisait les deux et classait tout |
| `search::score` | **Utilisé**, requête dans une variable simple ; classement borné aux 500 premières correspondances (le tri lit toutes les correspondances : 1,1 s pour 51 000) |
| `search::analyze` | Utilisé pour choisir l'analyseur (racines des deux langues) |
| Insertion en masse (`INSERT` d'un tableau, `ON DUPLICATE KEY UPDATE`) | **Utilisé** : une instruction par paquet ; `RETURN id` compté contre les lignes (écriture filtrée par les permissions) |
| Champ calculé (`VALUE`) pour le texte de recherche, vide hors de la version listée | **Non retenu** : écriture plus lente (1 500 lignes : 1,5 s contre 1,1 s ; mise à jour d'un autre champ : 198 ms contre 40 ms) ; les lignes non listées sont peu nombreuses |
| Index `COUNT` | **Non retenu** : aucun comptage sur un chemin fréquent (nombre d'opérations gardé par paquet et par version) |
| Vue calculée (`DEFINE TABLE … AS SELECT`) | **Non retenu** : maintenue à chaque écriture des 1 500 lignes d'un paquet, sans requête qui en profiterait |
| Recherche par similarité (`HNSW`) | **Non retenu** : pas de vecteurs (il faudrait un modèle d'intégration) ; la recherche lexicale suffit au catalogue |
| Index composés et uniques | Gardés (`[connector, major, listed]`, `[connector, version]`) ; aucun nouveau |
| Transactions | Gardée : une transaction d'installation (fonctions propres, opérations, en-tête) ; aucune tranche nécessaire (message `ws://` de 13 Mio accepté) |
| Objets souples (`FLEXIBLE`) | Gardés pour `input` et `declaration` (jamais cherchés ni indexés) |
| Tables de relation, `LIVE SELECT`, `CHANGEFEED`, séquences, `DEFINE EVENT`, `DEFINE ACCESS` | Sans objet pour A1 bis (aucun changement de ces mécanismes) |
| `INFO FOR FUNCTION` | Absent de 3.3.4 (point 7 ci-dessus) |

### 5.2. PR A2 — adresses paramétrées, Microsoft `client_credentials`, HTTP générique OAuth

* **Gabarits d'adresses** (**L42**) : étiquettes `config`, `app`, `token` ; contrôle de l'hôte
  obtenu ; code `CONNECT_ADDRESS_LABEL_INVALID`.
* **Microsoft `client_credentials`** : application OAuth à locataire (`app.settings.tenant`,
  identifiant de locataire GUID ou nom de domaine vérifié par le Core), point de jeton
  `https://login.microsoftonline.com/{tenant}/oauth2/v2.0/token`, portée `.default` ; connexion
  « d'application » sans compte humain (compte extérieur = locataire) ; droits d'application de
  Graph ; jeton gardé en mémoire (déjà fait par `ConnectClient`).
* **HTTP générique avec OAuth 2.0** : moyens `oauth2_code` et `oauth2_client_credentials` du
  connecteur `http` à adresses **saisies** (autorisation, jeton, révocation : HTTPS, hôtes permis
  par `http_allowed_hosts`, contrôle SSRF de `lyxal_outbound` en destination choisie) ; nom de
  l'en-tête de la clé choisi par la connexion (contrôlé : nom d'en-tête en minuscules, hors liste
  interdite) ; application OAuth par connexion (créée avec elle).

#### 5.2 bis. Exécution de la PR A2 (faite)

L'état est décrit par le `README.md` (« Adresses paramétrées et GraphQL (PR A2) ») et le guide
`CONNECTORS.md` (§3, §5, §13). En résumé :

* **Gabarits d'adresses** (L42) : l'en-tête déclare `address_labels` (`{ <nom>: { source,
  pointer, pipeline } }`, sources `config`, `app`, `token`, règles au format du Core) ; une
  étiquette `{nom}` occupe un label entier de l'hôte (suivi d'un nom fixe) ou un segment entier du
  chemin, jamais les paramètres (contrôle du paquet, Rust) ; une étiquette `token` n'est jamais
  dans les adresses d'autorisation ni de jeton. Valeurs vérifiées par le moteur du Core
  (`fn::connect_address_check`) à la création d'une connexion, au début d'une autorisation
  (`config`, nouvelle entrée de `fn::connect_oauth_begin`) et à son retour (`token`, lue par Rust
  au pointeur déclaré dans la réponse du point de jeton) ; gardées dans
  `connect_connection.address` (retirées de `config`), fixées à la création (modification
  refusée par la fonction et par la garde de la table) ; valeurs `app` lues dans les réglages de
  l'application à chaque appel. Rust remplace les étiquettes en un seul endroit
  (`src/address.rs`) dans les quatre adresses (exécution, cycle de vie des abonnements, « qui
  suis-je », jeton `client_credentials`, autorisation, échange du code, renouvellement,
  révocation), contrôle chaque valeur (label DNS dans l'hôte ; caractères non réservés, ni `.` ni
  `..`, dans le chemin) puis l'hôte obtenu contre les hôtes déclarés. Codes
  `CONNECT_ADDRESS_LABEL_INVALID` (connexions) et `CONNECT_TENANT_REQUIRED` (applications).
* **Microsoft `client_credentials`** : moyen `oauth2_client_credentials` du connecteur
  `microsoft`, point de jeton `https://login.microsoftonline.com/{tenant}/oauth2/v2.0/token`
  (étiquette `tenant` de source `app` : GUID ou nom de domaine, règle `regex` du Core), portée
  `https://graph.microsoft.com/.default`, `client_secret_post` ; essai et « qui suis-je » propres
  au moyen (`test`, `whoami` d'une entrée `auth`) : opération `organization_get`
  (`GET /organization`, compte extérieur = locataire). La route `POST
  /api/v1/connect/connections` crée une connexion d'application sans identifiant propre (elle
  exigeait des identifiants : défaut corrigé).
* **HTTP générique** : nom de l'en-tête de la clé choisi par la connexion
  (`header_config: "key_header"` du moyen `api_key_header` ; nom contrôlé par la règle `regex` du
  Core ; en-têtes réservés refusés par Rust au moment de l'appel).
* **OAuth 2.0 du connecteur HTTP générique** (accord du CTO du 2026-12-02 : demandes de jeton en
  destination choisie dans `lyxal_outbound`) : `client_credentials`, `jwt_bearer`,
  `exchange_code`, `refresh_token` et `revoke` de `lyxal_outbound` prennent une `Destination`
  (fixe, déclarée ou choisie) au lieu d'une `FixedUrl`, un seul chemin (`token_request`) ;
  `authorization_url` complète une `Url` quelconque. Appelants mis à jour (`lyxal_connect`,
  `lyxal_notification` : jeton FCM en `Destination::Fixed`). Moyens `oauth2_code` et
  `oauth2_client_credentials` du connecteur `http`, sans adresse déclarée ; **application propre
  à une connexion** (`connect_app.dedicated`) créée avec elle (routes `oauth/start` et
  `connections`, objet `oauth` ; `Connections::create_dedicated_app`, secret client rangé),
  réglages vérifiés par le moteur du Core (`fn::connect_app_chosen_check`) et hôtes par
  `http_allowed_hosts` / `http_denied_hosts` (`fn::connect_app_chosen_allowed`, relus à chaque
  usage par `fn::connect_oauth_entry`), réglages fixés à la création (fonction et garde de la
  table), une seule connexion (`CONNECT_APP_IN_USE`, contrôlée au début et à la conclusion d'une autorisation, index unique `connect_connection_dedicated_app`), adresse de base saisie au début d'une autorisation (`connect_oauth_session.config`, recopiée par la connexion créée), supprimée avec elle (secret client détruit
  par `fn::connect_app_cleanup`), retirée si la connexion n'a pas pu naître
  (`fn::connect_app_discard`) ou, jamais servie, par `connect.purge` après un jour. Rust :
  `Endpoints::oauth_point` et `authorize_endpoint` (un seul endroit pour les points déclarés et
  saisis), `OAuthPoint::destination` (destination choisie limitée à l'hôte saisi). Aucune
  primitive nouvelle de `lyxal_core` ni de `lyxal_crypto`.
* **GraphQL** (L44), ajouté à A2 : la ligne de `lyxal_connect` du §6 de `.agents/AGENTS.md`
  nomme A2 « adresses paramétrées et GraphQL », ce plan rangeait l'exécution GraphQL hors de tout
  lot (seul le générateur est en G2). Corps déclaré `graphql` (document littéral d'une seule
  opération, `query` ou forme abrégée pour une lecture, `mutation` pour une écriture, contrôlé
  par Rust ; variables en gabarit ; `operation_name`), pagination `graphql_cursor` (`pageInfo` :
  `field` = variable du curseur, `next`, `has_more`), style `graphql_errors` complété :
  `user_errors` (pointeur des `userErrors` d'une mutation, refus `CONNECT_REMOTE_REJECTED` avec
  le code du premier), attente calculée par le coût (`extensions.cost` : coût demandé moins coût
  disponible, divisé par le débit de reconstitution) quand `Retry-After` manque.
* **Connecteur d'essai `test_shop`** (boutique fictive `https://{shop}.shop.lyxal.test`, jamais
  publié par la release) : étiquettes `config` et `token`, trois opérations GraphQL, cas
  enregistrés rejoués avec ceux de la V1.

**Décisions hors plan** (choix les plus proches de A1, soumis au CTO) :

1. GraphQL exécuté dans A2 (ci-dessus) ; la chaîne de génération GraphQL reste en G2.
2. Valeurs des étiquettes `config` et `token` gardées dans un champ propre
   `connect_connection.address`, retirées de `config` et fixées à la création : un changement
   enverrait les identifiants d'une connexion vers un autre compte du même domaine ; une
   nouvelle valeur demande une nouvelle connexion. Une réautorisation reprend les valeurs
   `config` de la connexion et relit les valeurs `token`.
3. Étiquette `token` : valeur nue (un label ou un segment) ; une adresse complète rendue par le
   point de jeton (Salesforce `instance_url`) sera traitée par le lot qui en a besoin.
4. Une étiquette dans le chemin accepte les caractères non réservés, points compris (le domaine
   d'un locataire Microsoft) ; la règle « ni `.`, `/`, `@`, `:` » du §4.9 vaut pour l'hôte.
5. Essai et « qui suis-je » déclarables par moyen d'authentification (`test`, `whoami` d'une
   entrée `auth`), à la place de ceux de l'en-tête : une connexion d'application n'a pas d'`/me`.
6. Nom de l'en-tête de la clé choisi par une connexion : clé `header_config` du moyen (nom du
   champ de configuration), réservée à un connecteur à adresse choisie.
7. Lecture de `connect_app` permise au compte de service `connect.worker` (réglages lus pour les
   étiquettes `app` au renouvellement et à la révocation ; aucune valeur secrète dans la table).
8. Versions des paquets inchangées (`0.1.0`) : régime pré-production, bases recréées.
9. OAuth du connecteur HTTP générique, compte extérieur : pointeurs saisis dans l'application
   propre ; sans pointeur, `app:<clé de l'application>` (une seule connexion par application ;
   aucune opération « qui suis-je » générique).
10. Portées d'une connexion HTTP générique : permises et demandées par défaut = `settings.scopes`
    de son application propre.
11. Point de jeton ou de révocation refusé par le contrôle de `lyxal_outbound` :
    `CONNECT_DESTINATION_FORBIDDEN` (au lieu de `CONNECT_REMOTE_AUTH_FAILED`,
    `CONNECT_OAUTH_EXCHANGE_FAILED`…), pour tous les connecteurs.
12. `oauth2_jwt_bearer` refusé pour un connecteur à adresse choisie ; séparateur des portées saisi
    `space` ou `comma` (la règle `enum` du Core refuse une valeur faite d'espaces).
13. Application propre jamais servie retirée par `connect.purge` après un jour ; suppression par
    `fn::connect_app_delete` refusée (elle part avec sa connexion, secret compris).

**Possibilités SurrealDB évaluées** (A2 ; `.agents/rules/lyxal_standards_and_checklist.md` §13 ;
vérifiées sur `surreal` 3.3.4) :

| Possibilité | Décision |
| :--- | :--- |
| Objets souples (`FLEXIBLE`) | **Utilisé** : `connect_connection.address`, `connect_oauth_session.address` et `connect_oauth_session.config` (étiquettes et configuration propres à chaque connecteur, jamais cherchées ni indexées) ; `connect_app.settings` porte les adresses saisies d'une application propre (validées par le moteur du Core à la création, jamais cherchées) |
| Événements (`DEFINE EVENT`) pour l'application propre | **Utilisé** : la garde de `connect_app` refuse toute modification de `settings` d'une application `dedicated` (adresses fixées, comme `address` d'une connexion) et une création directe dont `dedicated` ou les réglages ne sont pas conformes |
| `READONLY` pour `connect_app.dedicated` | **Utilisé** (posé à la création) ; `READONLY` sur `settings` **non retenu** : les applications partagées gardent des réglages modifiables (locataire Microsoft) |
| Référence (`REFERENCE ON DELETE`) | Gardée : supprimer l'application propre retire `app` de la connexion supprimée ; une connexion non supprimée l'empêche (`CONNECT_APP_IN_USE`) |
| Table de relation connexion → application | **Non retenu** : un lien `record<connect_app>` (une seule application par connexion) suffit ; l'unicité « une connexion par application propre » est contrôlée par les fonctions (début et conclusion d'une autorisation, création) et garantie par l'index unique `connect_connection_dedicated_app` sur le champ calculé `dedicated_app` (`VALUE` : l'application tant que la connexion n'est pas supprimée, NONE ensuite ; un index unique sur `app` refuserait aussi les connexions supprimées qui la gardent jusqu'au nettoyage) |
| Événements (`DEFINE EVENT`) et permissions | **Utilisés** : la garde existante de `connect_connection` refuse toute écriture directe de `address` (absent des champs permis) et borne ses valeurs à la création ; lecture de `connect_app` ouverte à `connect.worker` |
| Champ calculé (`VALUE`, `COMPUTED`) ou `READONLY` pour `address` | **Non retenu** : les valeurs se vérifient par les règles du connecteur (autre table, moteur du Core) ; `READONLY` empêcherait la session système de relire les étiquettes `token` à une réautorisation |
| Expressions régulières (`string::replace` avec `<regex>`) | **Utilisé** pour remplir un gabarit d'une valeur d'exemple avant le contrôle du Core (`fn::connect_address_sample`) ; vérifié sur le binaire |
| Calcul de l'attente GraphQL | Constat 3.3.4 : la division de deux entiers tronque (`201 / 50 = 4`) ; conversion `<float>` avant `math::ceil` |
| Variables protégées | Constat 3.3.4 : `LET $token`, `$session`, `$auth` sont refusés (« protected variable ») ; noms changés |
| Tables de relation, recherche plein texte, `HNSW`, `LIVE SELECT`, `CHANGEFEED`, séquences, vues calculées, index, `DEFINE ACCESS`, transactions | Sans objet pour A2 : aucune donnée nouvelle à relier, chercher, suivre ou compter ; transactions d'installation inchangées |

### 5.3. PR A3 — compte de service Google

* Moyen `oauth2_jwt_bearer` (déjà dans la liste fermée ; assertion RS256 par `lyxal_outbound` et
  `lyxal_crypto::RsaSigningKey`) branché : connexion créée avec la **clé JSON du compte de
  service** (rangée dans `lyxal_secrets`, sorte `private_key` (décision du CTO du 2026-12-02), jamais relue par SurrealQL ; seuls
  `client_email` et l'identifiant de clé sont gardés en clair), **délégation à l'échelle du
  domaine** (`sub` = adresse de l'utilisateur au nom duquel agir, saisie par connexion ; une
  connexion par utilisateur délégué ou un champ `act_as` par appel, §15 point 6), portées
  déclarées par service.
* Jeton (1 h) gardé en mémoire par nœud, jamais écrit ; essai par l'opération « qui suis-je ».
* Codes : `CONNECT_SERVICE_ACCOUNT_INVALID` (clé mal formée), refus de Google traduits
  (`CONNECT_REMOTE_AUTH_FAILED`, `CONNECT_SCOPE_MISSING`).

#### 5.3 bis. Exécution de la PR A3 (faite)

L'état est décrit par le `README.md` (« Compte de service Google (PR A3) ») et le guide
`CONNECTORS.md` (§3, §9, §13). En résumé :

* **Moyen** `oauth2_jwt_bearer` du connecteur `google` (point de jeton déclaré, portées par
  défaut `openid email`) ; contrôle de publication : `token_url` exigé, `authorize_url` et
  `revoke_url` refusés.
* **Création** : `Connections::create_service_account` (`ServiceAccountConnectionParams`, §12 ;
  route `POST /api/v1/connect/connections`) lit la clé JSON en Rust, importe la clé RSA par
  `lyxal_crypto` (`CONNECT_SERVICE_ACCOUNT_INVALID`), remet `service_account`
  (`client_email`, `key_id`), `subject` et `scopes` à `fn::connect_connection_create`
  (aide interne `fn::connect_service_account_check` : droit `connect.connection.manage`,
  moteur du Core, portées connues) puis range `{ client_email, private_key_id, private_key }`
  dans `lyxal_secrets` (sorte `private_key`). Champ `connect_connection.service_account`
  (`READONLY`, type objet littéral), gardé par la garde de création de la table.
* **Jeton** : assertion RS256 de `lyxal_outbound` (`jwt_bearer_assertion`, `jwt_bearer`), clé
  signée par `lyxal_crypto::RsaSigningKey::sign_rs256`, audience = point de jeton déclaré ; jeton
  gardé en mémoire par nœud (`TokenCache` des connexions d'application), redemandé après un
  `401` ; contexte d'appel complété par `service_account` et `granted_scopes`
  (`fn::connect_call_context`) ; portées contrôlées comme `oauth2_code` (préparation,
  déclencheurs, points d'arrivée).
* **Code** `CONNECT_SERVICE_ACCOUNT_INVALID` (thème autorisation, `fr` et `en`).
* Fonctions de `lyxal_core` réutilisées : `fn::validation_object_execute` (règles `email`,
  `regex`, `array_of_strings`, `array_length`, `array_unique`, `each`, `is_object`,
  `max_serialized_length`), `fn::validation_email` (garde de la table). Aucune primitive nouvelle
  de `lyxal_core`, `lyxal_crypto`, `lyxal_outbound` ni `lyxal_secrets`.

**Décisions hors plan** : README, « Décisions prises en PR A3 » (droit de création, champ fixé,
compte par « qui suis-je », portées, valeur rangée, refus traduits, pas de révocation,
publication, route, portées par défaut).

**Possibilités SurrealDB évaluées** (A3 ; `.agents/rules/lyxal_standards_and_checklist.md` §13 ;
vérifiées sur `surreal` 3.3.4) :

| Possibilité | Décision |
| :--- | :--- |
| Type objet littéral (`option<{ client_email: string, … }>`) et `READONLY` | **Utilisé** : `connect_connection.service_account` ; vérifié sur le binaire : modification d'un sous-champ refusée, objet ajouté après la création refusé, clé inconnue ou adresse absente refusée (la clé privée ne peut pas y être glissée). Sous-champs définis à part (`service_account.client_email TYPE string`) **non retenus** : 3.3.4 les contrôle aussi sur une ligne sans compte de service, et toute mise à jour d'une autre connexion échoue (« Expected `string` but found `NONE` ») |
| Objet souple (`FLEXIBLE`) | **Non retenu** : champs connus, schéma fermé voulu |
| Événements (`DEFINE EVENT`) | **Utilisé** : la garde de création de `connect_connection` refuse un compte de service sur un autre moyen, une adresse refusée par le Core et des portées sur une connexion autre qu'un compte de service |
| Index unique | Gardé : `account_key` (une connexion par compte extérieur, donc par utilisateur délégué) ; aucun nouvel index (aucune recherche par compte de service) |
| Table de relation connexion → compte de service | **Non retenu** : un compte de service n'est pas partagé ni cherché ; une connexion par utilisateur délégué |
| Champ calculé (`VALUE`) pour les portées | **Non retenu** : portées vérifiées contre les données du connecteur (autre table) |
| Transactions | Inchangées : connexion créée puis clé rangée, connexion retirée si le rangement échoue (comme les connexions par clé) |
| Recherche plein texte, `HNSW`, `LIVE SELECT`, `CHANGEFEED`, séquences, vues calculées, `DEFINE ACCESS` | Sans objet pour A3 : aucune donnée à chercher, suivre, compter ni d'accès nouveau |

### 5.4. PR A4 — points d'arrivée : adresse réaffichée, rotation du secret, vérifications

Décisions du CTO déjà prises (ROADMAP) et **L43**.

* **Réafficher l'adresse** : `fn::connect_webhook_url_reveal` (droit `connect.webhook.manage`,
  au nom de l'appelant, lecture tracée au journal `webhook.url_reveal`) ; la clé de l'adresse est
  lue dans `lyxal_secrets` (`{ secret, key }`, déjà gardée) par l'hôte ; route
  `GET /api/v1/connect/endpoints/{id}/url`.
* **Rotation sans coupure** : `fn::connect_webhook_rotate_begin` (nouvelle version du secret ;
  point manuel : secret tiré par `OsRng`, rendu **une fois** ; abonnement : canal ou abonnement
  recréé avec le nouveau secret par le cycle de vie Rust), **deux secrets acceptés** pendant le
  délai de chevauchement (24 h par défaut, 1 h à 7 jours), puis `fn::connect_webhook_rotate_finish`
  (tâche `connect.purge`) **détruit** l'ancien (`fn::secrets_consumer_secret_destroy`) ; route
  `POST /api/v1/connect/endpoints/{id}/rotate`. Code `CONNECT_WEBHOOK_ROTATION_IN_PROGRESS`.
* **Schéma `hmac` paramétré, schémas asymétriques disponibles, poignées de main `GET`** (§4.10),
  nécessaires au lot B (Shopify, HubSpot, Notion, WhatsApp, Dropbox).
* **Abonnements chez le fournisseur** ajoutés à la liste fermée pour le lot B :
  `github_hook`, `shopify_webhook_subscription`, `brevo_webhook`, `qonto_webhook_subscription`,
  `pennylane_webhook_subscription` (forme confirmée sur leur documentation à la PR B).

#### 5.4 bis. Exécution de la PR A4 (faite)

L'état est décrit par le `README.md` (« Points d'arrivée : adresse, rotation, vérifications,
poignées de main (PR A4) ») et le guide `CONNECTORS.md` (§8, §14). En résumé :

* **Adresse réaffichée** : `fn::connect_webhook_url_reveal` (droit, point actif, compte et journal
  `webhook.url_reveal`), `Webhooks::reveal_url`, route `GET /api/v1/connect/endpoints/{id}/url`.
* **Rotation** : `fn::connect_webhook_rotate_begin` (au nom de l'appelant ; chevauchement 1 h à
  7 jours, 24 h par défaut ; `CONNECT_WEBHOOK_ROTATION_IN_PROGRESS`), `_rotate_commit`,
  `_rotate_abort`, `_rotate_finish` (session système ; fin par `connect.purge`,
  `fn::connect_webhook_rotation_cleanup`), `Webhooks::rotate`, route
  `POST /api/v1/connect/endpoints/{id}/rotate` ; champs `previous_secret_path`,
  `previous_valid_until`, `rotation`, `rotations` de `connect_webhook` ; nouveau secret dans une
  nouvelle fiche `…/signing_secret_r<rang>` ; abonnement recréé ou modifié (`subscriptions::rotate`).
* **Ancien abonnement recréé** (décision du CTO du 2026-12-02) : gardé chez le fournisseur
  pendant le chevauchement (champ `previous_subscription` : identifiant, ressource, échéance,
  essais, objet littéral écrit par la seule session système ; `previous_subscriptions_abandoned`),
  reçu avec l'ancien secret, jamais renouvelé, ses notifications de cycle de vie Microsoft
  acquittées sans effet ; supprimé au mieux à la fin du chevauchement par la tâche
  `connect.purge`, devenue handler (`PurgeHandler` : `Webhooks::remove_previous_subscriptions`,
  `fn::connect_webhook_previous_due`, `fn::connect_webhook_previous_removed`, puis
  `fn::connect_purge_due`), **avant** la destruction de l'ancien secret
  (`fn::connect_webhook_rotation_cleanup` attend que l'ancien abonnement soit supprimé ou
  abandonné) ; échec journalisé (`webhook.remote_delete`, `previous: true`, sans adresse ni
  secret) et compté, repris à la purge suivante, abandonné au troisième ; supprimé aussi au
  retrait du point et à la suppression de la connexion (`fn::connect_webhook_teardown_list` rend
  l'ancien abonnement, abandon sans nouvel essai) ; rien pendant une bascule à issue inconnue.
* **Issue inconnue d'une écriture en place** (relecture de la PR A4, crochet GitHub, webhook
  Brevo) : envoi marqué avant l'écriture (`fn::connect_webhook_rotate_remote_mark`,
  `rotation.remote_at`), écriture idempotente réémise une fois, ancien secret rendu ; abandon
  (`_rotate_abort` avec `provider_unchanged`) seulement sur un rendu confirmé, sinon bascule à
  issue inconnue (`_rotate_commit` avec `settled: false`, champs `rotation_unsettled_at`,
  `rotations_unsettled`, journal `webhook.rotate_unsettled`) : ancien secret jamais détruit
  jusqu'à la confirmation par `connect.webhook_renew` (`Webhooks::settle`,
  `fn::connect_webhook_rotate_settled`, journal `webhook.rotate_settled`) ; rotation marquée
  restée en attente : basculée à issue inconnue par la purge, jamais abandonnée.
* **Vérifications** (L43) : schéma `hmac` paramétré (remplace `slack_v0`, `stripe_v1`,
  `hmac_sha256_hex`), `ed25519`, `rsa_sha256`, `shared_token` à préfixe ; `sha512` et
  `ecdsa_p256` attendent `lyxal_crypto` (§10.4).
* **Poignées de main** : `meta_hub_challenge`, `dropbox_challenge`, `twitter_crc` (`GET`),
  `zoom_url_validation`, `asana_hook_secret`, `notion_verification_token` (`POST`) ; origine de
  secret `handshake` (`fn::connect_webhook_secret_learn` en trois temps `reserve` / `confirm` /
  `release` : réservation à jeton et échéance de 5 minutes `secret_learning`, reprise après un
  arrêt du nœud, `secret_learned_at` posé après le rangement ; code `CONNECT_HANDSHAKE_INVALID`).
* **Abonnements du lot B** : `github_hook`, `shopify_webhook_subscription`, `brevo_webhook`,
  `qonto_webhook_subscription`, `pennylane_webhook_subscription` (forme à confirmer à la PR B).
* **Codes** : `CONNECT_WEBHOOK_ROTATION_IN_PROGRESS`, `CONNECT_WEBHOOK_URL_UNAVAILABLE`,
  `CONNECT_HANDSHAKE_INVALID` (thème webhooks, `fr` et `en`).
* Fonctions de `lyxal_core` réutilisées : `fn::validation_object_execute` (règles `record`,
  `integer`, `language_code`, `enum`, `object`, `optional_string`, `required_string`),
  `fn::validation_fields_execute` (`fn::validation_record`, `fn::validation_datetime`,
  `fn::validation_optional_string`, `fn::validation_boolean`, `fn::validation_enum`,
  `fn::validation_language_code`),
  `fn::security_audit_entry` (journal). Aucune primitive nouvelle de `lyxal_core`, `lyxal_crypto`,
  `lyxal_outbound` ni `lyxal_secrets`.

**Décisions hors plan** : README, « Décisions prises en PR A4 ».

**Possibilités SurrealDB évaluées** (A4 ; `.agents/rules/lyxal_standards_and_checklist.md` §13 ;
vérifiées sur `surreal` 3.3.4) :

| Possibilité | Décision |
| :--- | :--- |
| Type objet littéral (`option<{ secret_path: string, overlap: duration, … }>`) | **Utilisé** : `connect_webhook.rotation` ; vérifié sur le binaire : clé inconnue refusée (« Couldn't coerce value for field »), sous-champ modifiable (`SET rotation.requested_at = …`) |
| Type objet littéral pour l'ancien abonnement (`previous_subscription`) | **Utilisé** : identifiant, ressource, échéance, essais et dernier échec ensemble ; sous-champs lus par la purge, objet entier remplacé ou effacé par `fn::connect_webhook_previous_removed` |
| Index sur `previous_subscription` | **Non retenu** : la purge le lit avec la fin du chevauchement (`previous_valid_until`, indexé) ou l'état retiré, au plus un ancien abonnement par point et par rotation ; lecture bornée par `LIMIT` |
| Index (`previous_valid_until`) | **Utilisé** : `connect_webhook_previous` ; vérifié par `EXPLAIN` : `IndexScan` pour `previous_valid_until <= time::now()` (la purge réunit cette condition et la rotation en attente par `OR` : lecture bornée par `LIMIT`) |
| Événements (`DEFINE EVENT`) | **Utilisé** : `connect_webhook_secret_event` journalise réaffichage, étapes d'une rotation et secret reçu dans la transaction de l'écriture ; la garde de la table n'admet de l'appelant que la création, le retrait, le réaffichage compté et la demande de rotation au chemin suivant |
| Permissions par table | Inchangées : lecture et écriture par `connect.webhook.manage` de l'organisation, bascule, abandon et fin à la session système |
| Versions et étiquettes de `lyxal_secrets` pour les deux secrets | **Non retenu** : une version étiquetée `previous` ne se détruit pas, et la destruction immédiate par le consommateur porte sur une fiche entière ; une fiche par secret |
| `CHANGEFEED` pour l'historique des rotations | **Non retenu** : le journal chaîné du module trace chaque étape, sans valeur |
| `LIVE SELECT` pour le cache des secrets | **Non retenu** : cache de 60 s par nœud, oublié à la rotation par le nœud qui la fait ; l'ancien secret reste accepté pendant le chevauchement, un nœud en retard n'en refuse aucun message |
| Table de relation, recherche plein texte, `HNSW`, séquences, vues calculées, `DEFINE ACCESS` | Sans objet pour A4 : aucune donnée à relier, chercher, compter ni d'accès nouveau |
| Champ calculé (`VALUE`) pour le chemin du nouveau secret | **Non retenu** : chemin vérifié par la garde de la table (rang suivant), calculé par la fonction publique |

### 5.5. PR A5 — interrogation de Microsoft Graph, Stripe et Drive ; reprise des suppressions

* **Déclencheurs `polling`** : Microsoft Graph par **requête delta** (`/me/messages/delta`,
  `/me/events/delta`, `/drives/{id}/root/delta` ; curseur = `@odata.deltaLink`, `410` → curseur
  repris neuf, `CONNECT_POLL_CURSOR_INVALID`) ; Stripe par la liste des événements (`/v1/events`,
  déduplication par clé, en complément des webhooks) ; Drive par `changes.getStartPageToken` puis
  `changes.list` (curseur `newStartPageToken`). Pagination `next_url` et `page_token` des
  opérations déclarées.
* **Intervalle modifiable** d'un abonnement existant : `fn::connect_trigger_update`.
* **Reprise des suppressions chez le fournisseur restées en échec** : table `connect_remote_cleanup`
  (abonnement chez le fournisseur à supprimer : schéma, identifiant chez le fournisseur, contexte
  sans secret, essais, prochain essai, dernier code), écrite par la suppression d'une connexion ou
  d'un point d'arrivée **avant** la destruction des secrets quand la suppression échoue ; la tâche
  `connect.purge` reprend (recul exponentiel, 7 jours au plus) **tant que le jeton existe**. Le
  jeton d'une connexion supprimée est gardé jusqu'à la fin des reprises (7 jours au plus) puis
  détruit : **changement de l'ordre décidé en PR 5** (jeton aujourd'hui révoqué aussitôt), soumis au
  CTO (§15 point 4). Fonctions : `fn::connect_remote_cleanup_due`, `_record` (session système).
  Événement `connect.webhook.remote_cleanup_failed` après abandon.

#### 5.5 bis. Exécution de la PR A5 (faite)

L'état est décrit par le `README.md` (« Déclencheurs par interrogation (PR 5) », « Suppression
d'une connexion et abonnements chez le fournisseur », « Reprise des suppressions chez le
fournisseur (PR A5) ») et le guide `CONNECTORS.md` (§13, §15). En résumé :

* **Déclencheurs `polling`** : `microsoft` → `mail_changes` (`/me/mailFolders/{dossier}/messages/delta`),
  `calendar_changes` (`/me/calendarView/delta` dans une fenêtre `past_days` / `future_days` qui
  glisse ; `/me/events/delta` n'existe qu'en beta), `drive_changes` (`/me/drive/root/delta` ou
  `/drives/{id}/root/delta`, premier passage `token=latest`) : curseur = `@odata.deltaLink` appelé
  tel quel, pages `@odata.nextLink` en `{ url }`, `410` → `CONNECT_POLL_CURSOR_INVALID` ;
  `stripe` → `events_polled` (`/v1/events`, `created[gte]`, `starting_after`, clé = identifiant) ;
  `google` → `drive_changes` (`changes.getStartPageToken`, `changes.list`, `newStartPageToken`) ;
  fonctions propres des connecteurs, cas enregistrés, essais au faux fournisseur.
* **Intervalle modifiable** : `fn::connect_trigger_update` (`{ poll, interval_seconds }`, droit
  `connect.webhook.manage`, garde de la table, journal `trigger.update`), `Triggers::update`,
  route `PATCH /api/v1/connect/triggers/{id}`.
* **Reprise des suppressions** : table `connect_remote_cleanup`, ouverte par
  `fn::connect_webhook_remote_delete_record` (`retry`) et `fn::connect_webhook_previous_removed`
  (point retiré : `deferred`) avant la destruction des secrets ; `fn::connect_remote_cleanup_due`
  (abandons, connexions à finir), `_claim` (une reprise réservée juste avant son appel) et `_record` (session système, réservation à génération, `CONNECT_CLEANUP_FENCED`), recul
  exponentiel, abandon à 7 jours (`connect.webhook.remote_cleanup_failed`,
  `CONNECT_CLEANUP_EXHAUSTED`) ; jeton d'une connexion supprimée gardé
  (`fn::connect_connection_cleanup_hold`, `connect_connection.cleanup_until`, point 4 du §15),
  renouvelable, puis révoqué et détruit par `connect.purge` (`Webhooks::retry_remote_cleanups`,
  `Connections::finish_held`, `PurgeHandler`) ; sonde (reprises à faire, en retard).
* **Codes** : `CONNECT_CLEANUP_EXHAUSTED`, `CONNECT_CLEANUP_FENCED` (thème webhooks, `fr` et `en`).
* Fonctions de `lyxal_core` réutilisées : `fn::validation_object_execute` (règles `record`,
  `integer`, `language_code`), `fn::validation_fields_execute` (`fn::validation_record`,
  `fn::validation_integer`, `fn::validation_enum`, `fn::validation_optional_string`,
  `fn::validation_required_string`, `fn::validation_duration`, `fn::validation_boolean`,
  `fn::validation_language_code`), `fn::utils_cache_key` (clés des éléments), règles
  `optional_string`, `regex`, `enum`, `integer`, `array_of_strings`, `array_length`, `each` des
  entrées des opérations. Aucune primitive nouvelle de `lyxal_core`, `lyxal_crypto`,
  `lyxal_outbound` ni `lyxal_secrets`.

**Décisions hors plan** : README, « Décisions prises en PR A5 ».

**Possibilités SurrealDB évaluées** (A5 ; `.agents/rules/lyxal_standards_and_checklist.md` §13 ;
vérifiées sur `surreal` 3.3.4) :

| Possibilité | Décision |
| :--- | :--- |
| Index (`next_attempt_at`, `deadline`, `connection`) | **Utilisés** : `connect_remote_cleanup_due`, `_deadline`, `_connection` ; vérifié par `EXPLAIN` : `IndexScan` sur `next_attempt_at <= now` (conditions sur l'état, l'échéance et `connection.state` en filtre), sur `deadline <= now` et sur `connection = …` ; index unique `[webhook, subscription_id]` (une reprise par abonnement) |
| `READONLY` | **Utilisé** : échéance, abonnement et données gardées du déclencheur d'une reprise ; vérifié sur le binaire : modification refusée même par la session système (« field is readonly ») |
| Écriture conditionnelle (`DELETE ONLY … WHERE … RETURN BEFORE`, `UPDATE ONLY … WHERE`) | **Utilisée** : garde de génération des reprises ; vérifié : `NONE` quand la condition échoue, rien n'est écrit |
| Événements (`DEFINE EVENT`) | **Utilisés** : abandon d'une reprise (journal et `connect.webhook.remote_cleanup_failed` dans la transaction) ; intervalle modifié journalisé ; garde des champs de `connect_poll_state` étendue à la modification de l'intervalle |
| Permissions par table | **Utilisées** : `connect_remote_cleanup` lisible par `connect.webhook.manage` de l'organisation, écrite par la session système ; `connect_poll_state` modifiable par `connect.webhook.manage` (garde des champs) |
| `LIVE SELECT` pour réveiller la purge | **Non retenu** : reprises au plus toutes les 5 minutes, tâche horaire suffisante ; aucune attente d'un humain |
| `CHANGEFEED` pour l'historique des reprises | **Non retenu** : le journal chaîné trace chaque essai ; une ligne n'existe que tant que la reprise reste à faire |
| Séquence ou compteur pour la génération | **Non retenu** : génération par ligne incrémentée dans l'écriture conditionnelle (motif des passes et du renouvellement) |
| Table de relation connexion → reprise | **Non retenu** : lien `record<connect_connection>` indexé, lu dans un seul sens |
| Objet souple (`FLEXIBLE`) | **Utilisé** : données gardées du déclencheur et configuration du point (formes propres à chaque schéma d'abonnement, jamais cherchées) |
| Recherche plein texte, `HNSW`, vues calculées, `DEFINE ACCESS`, champs calculés | Sans objet pour A5 : aucune donnée à chercher, agréger ni d'accès nouveau ; recul calculé par une fonction (dépend du nombre d'essais au moment de l'échec) |

### 5.6. PR A6 — compteurs d'utilisation

* **Mesures de l'hôte** (`ConnectMetrics`) : appels par connecteur, service, opération, version,
  classe d'issue ; durées (préparation, identifiants, requête, réponse, HTTP) ; renouvellements,
  webhooks reçus et refusés, passes d'interrogation ; exportées par les mesures de `lyxal-server`.
* **Compteurs par organisation en base** : table `connect_usage` (jour, organisation, connexion,
  connecteur, service, appels réussis, refusés, en échec, octets envoyés et reçus), **cumulés en
  mémoire par nœud et écrits une fois par minute** (`fn::connect_usage_flush`, session système,
  par lots ; jamais une écriture par appel) ; lecture `fn::connect_usage_list` (droit
  `connect.audit.read`) ; conservation 400 jours (réglable). Sert aux quotas et à la facturation
  éventuels des connecteurs payants (WhatsApp), décision séparée.

### 5.6 bis. Exécution de la PR A6 (faite)

* **Mesures** : `ConnectMetrics` (`src/usage.rs`), partagées par `ConnectClient` (appels : séries
  par connecteur, service, opération, version et classe d'issue, somme et maximum des durées de
  chaque étape, octets ; refus avant la préparation par code), `TokenSource` (renouvellements),
  `PollHandler` (passes) et `WebhookReceiver` (compteurs de la sonde) ; exportées par
  `lyxal-server` dans `GET /metrics` (section `connect`). Aucune organisation, connexion, adresse
  ni secret dans les mesures.
* **Compteurs** : table `connect_usage` (`schema/12_connect_usage.surql`, clé
  `[organisation, jour, connexion, service]`, cascade à la suppression de l'organisation) ;
  `fn::connect_usage_flush` (session système, 500 totaux au plus par appel, `UPSERT … +=`, totaux
  d'une connexion inconnue ou d'une autre organisation écartés) et `fn::connect_usage_list`
  (`connect.audit.read`, période de 400 jours au plus, totaux) dans
  `functions/connect_usage.surql` ; `UsageLedger` (totaux en mémoire, bornés) et `UsageWorker`
  (`lyxal_connect:connect.usage_flush`, une écriture par minute, dernière à l'arrêt propre),
  inscrit par `lyxal-server`, qui écrit encore le reste après le drainage des requêtes HTTP
  (`UsageFinalFlush`) ; écriture rejouable : identifiant de lot (UUID v7) tiré par le nœud et
  gardé avec le contenu jusqu'à la confirmation, inscrit dans `connect_usage_batch`
  (`schema/13_connect_usage_batch.surql`) dans la même transaction que les ajouts (lot renvoyé
  après une réponse perdue : `replayed`, rien d'ajouté ; lignes purgées après 7 jours) ; réglage `usage_retention_days` (installation, 400 jours par défaut) ;
  purge par `fn::connect_purge_due`.
* **Code** : `CONNECT_USAGE_RANGE_INVALID` (thème paramètres, `fr` et `en`).
* Fonctions de `lyxal_core` réutilisées : `fn::validation_object_execute` (règles `record`,
  `datetime`, `snake_case_name`, `integer`, `language_code`), `fn::validation_fields_execute`
  (`fn::validation_record`, `fn::validation_datetime`, `fn::validation_integer`,
  `fn::validation_optional_string`), `fn::validation_array_objects`,
  `fn::validation_array_length`. Primitive ajoutée hors de `lyxal_core` : `Body::len` et
  `Body::is_empty` de `lyxal_outbound` (taille du corps d'une requête, sans changement de
  comportement). Aucune primitive nouvelle de `lyxal_core`, `lyxal_crypto` ni `lyxal_secrets`.

**Décisions hors plan** : README, « Décisions prises en PR A6 ».

**Possibilités SurrealDB évaluées** (A6 ; `.agents/rules/lyxal_standards_and_checklist.md` §13 ;
vérifiées sur `surreal` 3.3.4) :

| Possibilité | Décision |
| :--- | :--- |
| Transaction d'une fonction | **Utilisée** : inscription du lot (`CREATE` de `connect_usage_batch:<uuid>`) et ajouts aux compteurs dans la même transaction de `fn::connect_usage_flush` ; deux envois simultanés du même lot : le second échoue sur la clé, rejoué il trouve le lot inscrit (`replayed`) |
| Identifiant composé et `UPSERT … +=` | **Utilisé** : `connect_usage:[organisation, jour, connexion, service]`, un total ajouté sans lecture préalable ; deux nœuds qui ajoutent au même jour se rejouent sur conflit (`call_fn_replayed`) |
| Plage de clés (`connect_usage:[o, a]..[o, b]`) | **Utilisée** : lecture d'une organisation sur une période ; vérifié par `EXPLAIN` : `RecordIdScan`, sans index |
| Index | **Utilisé** : `connect_usage_day` pour la purge (`EXPLAIN` : `IndexScan` sur `day < …`) ; aucun index composé (la clé le remplace) |
| Vue calculée (`DEFINE TABLE … AS SELECT … GROUP BY`) | **Non retenue** : totaux par période variable (une vue fixe un regroupement) ; `math::sum` d'une vue rendait un nombre décimal (`11f`) pour des entiers ; coût d'écriture à chaque ajout. Totaux calculés à la lecture sur 400 lignes par connexion au plus |
| Index `COUNT` | **Non retenu** : les compteurs sont des sommes, pas des nombres de lignes |
| `READONLY`, `ASSERT` | **Utilisés** : organisation, jour (minuit UTC exigé), connexion, connecteur et service fixés ; compteurs positifs |
| Permissions par table, `REFERENCE ON DELETE CASCADE` | **Utilisées** : lecture par `connect.audit.read` de l'organisation, aucune écriture d'un utilisateur ; lignes retirées avec l'organisation |
| `LIVE SELECT`, `CHANGEFEED` | **Non retenus** : aucun lecteur en direct ; les compteurs sont eux-mêmes un cumul, sans historique à suivre |
| Séquences, tables de relation, recherche plein texte, `HNSW`, `DEFINE ACCESS`, `FLEXIBLE` | Sans objet pour A6 : aucun numéro à tirer, lien lu dans un seul sens, rien à chercher, aucun accès nouveau, forme fixe |
| Événements (`DEFINE EVENT`) | **Non retenu** : aucun événement par écriture des compteurs (une écriture par minute, sans consommateur) |

### 5.7. PR A7 — schémas d'authentification du catalogue

Nécessaires aux lots B et C, à ajouter à `lyxal_outbound` et à la liste fermée :

* **application GitHub** (`github_app_installation` : JWT RS256 de l'application, puis jeton
  d'installation de 1 h) ;
* **clé composée** (Qonto `login:clé`, en-têtes à deux secrets) : gabarit d'en-tête à deux parties
  saisies ;
* **AWS SigV4** (famille AWS, lot C) : signature HMAC-SHA256 chaînée par
  `lyxal_crypto::sign_external_hmac_sha256` et `sha256` (aucune primitive nouvelle) ;
* **OAuth 1.0a** : HMAC-SHA1 **signature** absente de `lyxal_crypto` (§10.4) — reporté jusqu'à
  décision ;
* **certificat client TLS** (DSP2, EBICS, certaines API publiques) : absent de `lyxal_crypto`
  (`tls_client_config` sans certificat client, §10.4) — reporté jusqu'à décision.

### 5.7 bis. Exécution de la PR A7 (faite)

* **`lyxal_outbound`** : `Auth::Headers` (plusieurs en-têtes sensibles : clé composée) et
  `Auth::AwsSigV4` (`SigV4Credentials`) ; module `auth::sigv4` (requête canonique, portée
  `date/région/service/aws4_request`, chaîne de clés par `lyxal_crypto::ExternalHmacKey` et
  `sign_external_hmac_sha256`, empreintes par `sha256_hex` ; en-têtes `x-amz-date`,
  `x-amz-security-token`, `x-amz-content-sha256` pour `s3`, `authorization`), appliqué par
  `OutboundClient` à **chaque essai** (date et signature neuves), adresse réécrite sous sa forme
  canonique (envoyée = signée) ; vecteurs de la suite d'essais d'AWS (`get-vanilla`, ordre des
  paramètres) ; module `auth::github_app` (`app_jwt` : JWS compact RS256 par
  `RsaSigningKey::sign_rs256`, `iat` − 60 s, `exp` + 540 s ; `installation_token` : `POST` au
  point de jeton, en-têtes `Accept: application/vnd.github+json` et `X-GitHub-Api-Version`,
  réponse `{ token, expires_at }` lue en `TokenResponse`) ; horloge commune `auth::clock`
  (horodatage compact, lecture RFC 3339).
* **`lyxal_connect`** : moyens `github_app_installation`, `composite_key`, `aws_sigv4` dans
  `Schemes::auth`, liste `Schemes::apply` à part (remise à la base) ; déclarations contrôlées par
  `src/composite.rs` (`parts`, `headers`, `service`, `region`) dans `ConnectorPackage` et par
  `fn::connect_definition_check` (point de jeton de l'application exigé, aucun point OAuth pour
  la clé composée et AWS, application GitHub jamais à adresse choisie) ;
  `StaticCredentials::Composite` et `::Aws`, `GithubAppKey` (PKCS#8 seulement) ;
  `Connections::create_app_installation` ; `ConnectClient` (jeton d'installation gardé en mémoire
  par nœud et redemandé après un `401`, en-têtes composés, signature AWS, en-têtes du moyen
  refusés aux descriptions de requête : `RequestRules::secret_headers`) ; champ
  `connect_connection.app_installation` (`option<{ app_id: string }>`, `READONLY`) ; paramètres
  `app_installation` et `credential_parts` de `fn::connect_connection_create`, aide interne
  `fn::connect_catalog_auth_check`, garde de la table, contexte d'un appel
  (`app_installation`) ; région AWS comptée dans les étiquettes nécessaires
  (`fn::connect_address_needed`) ; connecteur d'essai `test_auth`.
* **Code** : `CONNECT_APP_KEY_INVALID` (thème autorisation, `fr` et `en`).
* **`lyxal-server`** : route `POST /api/v1/connect/connections` (`credentials.app_id` et
  `credentials.private_key` ; `credentials.parts` ; `credentials.access_key_id`,
  `secret_access_key`, `session_token`).
* Fonctions de `lyxal_core` réutilisées : `fn::validation_object_execute` (règles `regex`,
  `is_object`, `max_serialized_length`, `array_of_strings`, `array_length`, `array_unique`,
  `each`, `enum`), `fn::validation_regex` (garde de la table). Primitives de `lyxal_crypto`
  réutilisées : `RsaSigningKey::import_pkcs8`, `import_pkcs1` (§10.4) et `sign_rs256`, `ExternalHmacKey`,
  `sign_external_hmac_sha256`, `sha256_hex`, `SecretString`. Aucune primitive nouvelle de
  `lyxal_core`, `lyxal_crypto` ni `lyxal_secrets`.
* **Reportés, non faits** : OAuth 1.0a et certificat client TLS (§10.4), comme prévu.

**Décisions hors plan** : README, « Décisions prises en PR A7 ».

**Possibilités SurrealDB évaluées** (A7 ; `.agents/rules/lyxal_standards_and_checklist.md` §13 ;
vérifiées sur `surreal` 3.3.4 par le banc `tests/authentifications.test.surql`) :

| Possibilité | Décision |
| :--- | :--- |
| Objet littéral typé et `READONLY` | **Utilisé** : `app_installation` de type `option<{ app_id: string }>` (toute autre clé refusée, la clé privée ne peut pas y être glissée), fixé à la création comme `service_account` |
| Permissions par table (garde `fn::connect_connection_write_allowed`) | **Utilisées** : application GitHub présente pour ce seul moyen, identifiant vérifié par `fn::validation_regex` ; écriture directe refusée (`CONNECT_WRITE_FORBIDDEN`, essayée) |
| Champ souple (`FLEXIBLE`) | **Non retenu** pour l'application GitHub (forme fermée) ; l'installation et la région restent dans `address` (objet souple existant, étiquettes d'adresse) |
| Table de l'application GitHub de l'installation (`connect_app`) | **Non retenue** pour A7 : clé par connexion ; une application partagée est un choix du lot B (README) |
| Transactions | **Utilisée** comme avant : création de la connexion dans la transaction de `fn::connect_connection_create`, puis rangement du secret par Rust (retrait de la connexion en cas d'échec, mécanisme existant) |
| Index, séquences, champs calculés, `DEFINE EVENT` | **Non retenus** : rien à chercher ni à numéroter par l'application ou les parties ; aucun événement nouveau (les événements `connect.connection.*` existants suffisent) |
| Tables de relation, recherche plein texte, `HNSW`, `LIVE SELECT`, `CHANGEFEED`, `DEFINE ACCESS` | Sans objet pour A7 : aucun lien nouveau, rien à chercher, aucun lecteur en direct, aucun historique, aucun accès nouveau |

## 6. Chaîne de génération

### 6.1. Générateurs (PR G1, G2)

`scripts/connect/openapi_draft.py` devient **`scripts/connect/generate.py`** (Python, hors
exécution, jamais appelé par Lyxal en marche) :

* **Entrées** : OpenAPI 3.0, 3.1 et 3.2 (JSON, YAML), Swagger 2.0 converti ; GraphQL (schéma
  d'introspection) ; Google Discovery ; Dropbox Stone ; fichier de réglages du connecteur
  `connectors/<id>/generate.toml` (source et adresse de la spécification, version lue, services
  par étiquette ou préfixe de chemin, opérations exclues avec la raison, noms stables imposés,
  authentification, pagination et erreurs propres, débit, essai, « qui suis-je »).
* **Sorties** : le répertoire du connecteur (§4.2) **conforme au contrôle**, sans retouche
  nécessaire pour passer la CI : `connector.json`, `services/*.json` (toutes les opérations non
  exclues : **service complet**), libellés `en` (résumé de la spécification) et `fr` (traduction,
  §6.3), cas enregistrés (§6.2), rapport `coverage.md` (opérations couvertes, exclues et pourquoi,
  points à relire).
* **Conversion des entrées** dans le format de règles de `lyxal_core` : `string` (longueurs,
  `pattern` → `regex`, formats `email`, `uri`, `uuid`, `date`, `date-time`, `ipv4`/`ipv6`, `byte` →
  `base64`), `integer`/`number` (bornes), `boolean`, `enum`, tableaux (`array_of_strings`,
  `array_objects` avec schéma d'objet), objets imbriqués (`object` avec schéma, profondeur bornée
  à 4, au-delà `max_serialized_length`), `oneOf`/`anyOf` (forme la plus large, signalée),
  identifiants propres (`iban`, `bic`, `siret`, `siren`, `vat_number_fr`, `phone`,
  `currency_code`, `country_code_iso2` quand le nom ou le format l'indique, à relire).
* **Noms stables** : `<ressource>_<action>` en `snake_case` dérivé du chemin et de la méthode
  (`GET /customers/{id}` → `customer_get`), `operationId` seulement s'il est stable ; table des
  renommages gardée dans `generate.toml` pour qu'une régénération ne change jamais un nom publié.
* **Effet** : `read` pour `GET`/`HEAD`, `write` sinon ; `idempotency_header` si la spécification le
  déclare (Stripe `Idempotency-Key`) ; opérations de suppression et de paiement marquées
  « sensibles » dans le rapport.
* **Pagination et erreurs** : style reconnu par motifs (paramètres `starting_after`, `cursor`,
  `page_token`, `page`/`per_page`, `offset`/`limit`, en-tête `Link`, champs `next`, `has_more`,
  `nextPageToken`, `@odata.nextLink`) ; sinon `none` et signalé.
* **Déclencheurs `polling` générés** : pour chaque liste qui accepte un filtre ou un tri sur une
  date de création ou de modification (`created[gte]`, `updated_since`, `modified_after`,
  `sort=updated_at`), un déclencheur « nouveau » ou « modifié » avec déduplication par clé ou par
  horodatage (**L21**) ; à relire.
* **Webhooks** : lus dans `webhooks` (OpenAPI 3.1) ou `callbacks` quand ils existent (types
  d'événements, schémas) ; la vérification et le cycle de vie restent **écrits à la main** (§6.3).
* **Régénération** : la version de la spécification lue est notée ; un écart (opération ajoutée,
  retirée, entrée changée) produit un **diff** lisible et une nouvelle version mineure ou majeure
  du connecteur (une entrée obligatoire ajoutée ou une opération retirée = majeure).
* **G2** : adaptateurs GraphQL (une opération par requête et mutation racine, document minimal
  avec les champs scalaires et les identifiants des objets liés, profondeur 2, à relire), Discovery
  (Google) et Stone (Dropbox).

### 6.1 bis. Exécution de la PR G1 (faite)

* **Générateur** : `scripts/connect/generate.py` remplace `openapi_draft.py` (supprimé, ainsi que
  sa description d'essai `tests/fixtures/openapi/exemple.json`). Entrées OpenAPI 3.0 / 3.1 (JSON ;
  YAML par PyYAML en import facultatif) et Swagger 2.0 converti ; réglages
  `connectors/<id>/generate.toml` ; sorties `connector.json`, `services/*.json`, cas enregistrés,
  `coverage.md`. Entrées en règles réelles de `lyxal_core` (règle manquante signalée dans le
  rapport, jamais ajoutée), noms stables gardés dans `[names]`, effet, `idempotency_header`,
  écritures sensibles, pagination et erreurs parmi les styles existants, exclusions motivées,
  déclencheurs `polling` **proposés** dans le rapport, webhooks lus et listés, régénération avec
  écarts et nouvelle version, opérations écrites à la main et cases cochées gardées. G2 reste à
  venir.
* **Cas générés (§6.2)** : un cas par opération, requête attendue calculée par le générateur sans
  les fonctions déclarées, plus un `404` et un `429` par service (`<opération>.<statut>.json`,
  champ `requests`) ; rejoués par `tests/it/execute.rs` (opération = nom du fichier avant le
  premier point).
* **Relecture (§6.3)** : `coverage.md` liste les points à relire (`- [ ]`) ; glossaire
  `scripts/connect/glossaire.toml` ; le générateur ne traduit pas (ni réseau ni IA) et pose
  « (à traduire) » ; la CI (`scripts/ci/check_connectors.py`) refuse un point non coché, un
  libellé « (à traduire) », une génération non reproduite et une opération sans cas ; le contrôle
  Rust refusait déjà un libellé vide (`labels`).
* **Rust** : `GENERATION_FILES` (`src/package/generation.rs`) : `generate.toml` et `coverage.md`
  hors de la liasse (`build.rs`), de l'empreinte et de `lyxal-connect-check`, refusés à la
  publication (`layout`) ; paquet d'essai `TEST_OPENAPI` (non publié par la release).
* **Preuve** : `connectors/test_openapi/` généré depuis `tests/fixtures/openapi/test_openapi.json`
  (écrite pour les essais, hôte `api.atelier.lyxal.test`) : contrôle, essais du paquet et rejeu de
  ses 19 cas.
* **Essais du générateur** : `scripts/connect/tests/test_generate.py` (CI `ci.yml`, job `test`, et
  `scripts/ci/ci_local.sh`).
* **SurrealQL** : aucun fichier changé ; la table « Possibilités SurrealDB évaluées » est sans
  objet pour G1.
* **Écarts au plan, soumis au CTO** : README, « Décisions prises en PR G1 » (versions en
  `0.y.z`, fichiers de génération hors du paquet, UUID en texte, déclencheurs proposés et non
  générés, nommage des cas d'erreur, YAML facultatif, couverture exigée pour les seuls
  connecteurs générés).

### 6.1 ter. Exécution de la PR G2 (faite)

* **Entrées** : `scripts/connect/generate.py` lit en plus un schéma GraphQL (SDL `.graphql`,
  `.graphqls`, `.gql`, ou résultat d'introspection JSON), un document Google Discovery et des
  fichiers Dropbox Stone (un fichier `.stone` ou un répertoire). Chacun est ramené à une
  description OpenAPI 3 portant des extensions `x-lyxal-*` (clé, chemin, effet, corps GraphQL,
  pagination, erreurs, exclusion, origine des noms, points à relire), lue par le même générateur
  qu'en G1 : réglages `generate.toml` (nouvelles tables `[graphql]` et `[stone]`), rapport
  `coverage.md`, noms stables, cas enregistrés, régénération avec écarts et versions.
* **GraphQL** : une opération par requête et mutation racine (abonnements et champs dépréciés
  exclus), document minimal (champs scalaires et identifiants des objets liés, profondeur 2) à
  relire, une entrée par argument, corps `graphql`, pagination `graphql_cursor` des connexions
  (`pageInfo`, argument `after`), erreurs `graphql_errors` avec `user_errors` des mutations.
* **Discovery** : ressources et méthodes imbriquées, paramètres de chemin et de requête (répétés
  en listes), schémas et formats de Google, portées, `flatPath` pour l'expansion réservée,
  erreurs `google`.
* **Stone** : espaces de noms, alias, structures (héritage, valeurs par défaut, exemples), unions,
  routes RPC (versions `_v<n>`, attributs `scope`, `auth`, `host`, `style`, `is_preview`), suite
  `…/continue` en pagination `continue_operation`, erreurs sur `/error/.tag`.
* **Preuve** : connecteurs d'essai `test_graphql`, `test_discovery` et `test_stone`, générés depuis
  `tests/fixtures/graphql/test_graphql.graphql`, `tests/fixtures/discovery/test_discovery.json` et
  `tests/fixtures/stone/test_stone/` (écrits pour les essais, hôtes `*.lyxal.test`) : contrôle des
  paquets, essais du paquet et rejeu de leurs cas par `tests/it/execute.rs`.
* **Essais du générateur** : `scripts/connect/tests/test_graphql.py`, `test_discovery.py`,
  `test_stone.py` (avec `test_generate.py` : CI `ci.yml`, job `test`, et `scripts/ci/ci_local.sh`).
* **Rust** : paquets d'essai `TEST_GRAPHQL`, `TEST_DISCOVERY`, `TEST_STONE` (non publiés par la
  release) ; aucun autre changement.
* **SurrealQL** : aucun fichier changé ; la table « Possibilités SurrealDB évaluées » est sans
  objet pour G2. Aucune primitive nouvelle de `lyxal_core` ni de `lyxal_crypto`.
* **Écarts au plan, soumis au CTO** : README, « Décisions prises en PR G2 » (forme commune
  OpenAPI à extensions, clés et noms des opérations GraphQL, lecture de « profondeur 2 », entrées
  et sorties GraphQL, noms et chemins Discovery, routes et types Stone exclus ou convertis,
  adresses OAuth écrites dans les réglages, essai par défaut sur l'effet).

### 6.2. Cas enregistrés et essais générés

* **Cas enregistrés** (`tests/fixtures/recorded/<id>/<opération>.json`, format actuel) générés pour
  **chaque opération** : entrées tirées des exemples de la spécification (ou d'un exemple minimal
  conforme au schéma), requête attendue calculée par le générateur **indépendamment** des fonctions
  déclarées (deux chemins de calcul : un écart révèle un défaut), réponse tirée des exemples
  (`200`, et un cas d'erreur `4xx` et `429` par service). Aucun secret, motif de vrai jeton refusé
  (règle actuelle).
* **Rejeu** : `tests/it/execute.rs` rejoue tous les cas contre le faux fournisseur local ; pour
  50 000 opérations, rejeu par lots dans un seul serveur (estimation : ≈ 10 ms par cas, ≈ 8 min
  pour tout le catalogue ; découpé par connecteur dans la CI : seuls les connecteurs modifiés et un
  échantillon tournant).
* **Fonctions déclarées du module** : banc SurrealQL exhaustif (chaque style de pagination,
  d'erreur, de corps, chaque forme de liaison, valeurs absentes, Unicode, bornes) sous l'identité
  sans droits.
* **Fonctions propres d'un connecteur** : règle actuelle (chaque fonction appelée au moins une fois
  par `tests/connectors/<id>.test.surql`).
* **Couverture exigée par la CI** : chaque opération a au moins un cas enregistré ; chaque
  déclencheur `polling` un cas de première passe et un cas de nouveauté ; chaque webhook un message
  signé valide et un refusé.

### 6.3. Relecture (humaine ou par agent)

Ce qui **ne se génère pas** et se relit sur une liste de contrôle par connecteur (dans la PR, case
par case) :

1. **Authentification** : moyen, adresses, portées par opération (les spécifications les donnent
   mal), PKCE, authentification du client, compte extérieur (« qui suis-je »), durées et rotation
   des jetons, adresses paramétrées (§4.9) ; essai déclaré.
2. **Webhooks** : schéma de vérification (paramètres du schéma `hmac`), poignée de main, cycle de
   vie de l'abonnement, identifiant et type de l'événement, routage d'un webhook d'application.
3. **Interrogation** : déclencheurs générés gardés ou retirés, curseur, déduplication, intervalle.
4. **Écritures sensibles** : paiements, virements, suppressions, envois de messages en masse —
   marquées, portées distinctes, `idempotency_header` quand le service le permet.
5. **Libellés français** : traduction produite par un agent depuis le résumé anglais, relue (style
   de Lyxal : verbe à l'infinitif, « Lister les clients ») ; glossaire par domaine
   (`scripts/connect/glossaire.toml`).
6. **Débit** déclaré (documentation du service) et **limites** (taille des réponses, 4 Mio).
7. **Licence de la spécification** : lue et notée dans `generate.toml` (une spécification sous
   licence qui interdit la réutilisation n'est pas recopiée ; le connecteur s'écrit alors depuis la
   documentation).

Un agent peut faire la première relecture (rapport écrit dans la PR) ; la validation finale reste
humaine pour les points 1, 2 et 4. La CI refuse un connecteur dont le rapport de couverture
contient un point « à relire » non coché.

### 6.4. PR G3 — outillage de suivi

* `scripts/connect/coverage.py` : tableau de bord du catalogue (opérations couvertes par
  spécification, versions des spécifications, écarts depuis la dernière génération).
* `scripts/connect/spec_watch.py` : relit les spécifications des connecteurs publiés et signale
  les changements (exécuté à la main ou par une tâche planifiée hors production).
* Mise à jour de `CONNECTORS.md` : format répertoire, opérations déclarées, générateur, relecture.

### 6.4 bis. Exécution de la PR G3 (faite)

* **Tableau de bord** : `scripts/connect/coverage.py` lit les paquets `connectors/<id>/`, leurs
  rapports `coverage.md` et réglages `generate.toml`, et les cas enregistrés ; rend en Markdown
  (ou JSON) les opérations par connecteur et par entrée de spécification (déclarées, générées,
  gardées, exclues, rejouées par un cas), la version et l'empreinte de chaque spécification, les
  points à relire non cochés, les écarts depuis la génération précédente et les anomalies
  (sortie 1).
* **Suivi des spécifications** : `scripts/connect/spec_watch.py` relit la spécification de chaque
  connecteur généré (`[source] path`, ou `[source] download` par `--fetch` : bibliothèque standard,
  HTTPS, délai, taille bornée, redirections vers le même hôte seulement, jamais lancé par la CI),
  compare empreinte et version à celles notées par la dernière génération et rejoue la génération
  en mémoire pour signaler les opérations ajoutées, retirées, modifiées et la version qui en
  résulterait (sortie 1 sur un changement, 2 sur une erreur).
* **Générateur** : `generate.py` note l'empreinte de la spécification lue dans `coverage.md`
  (`spec_fingerprint`) ; rapports des connecteurs d'essai `test_openapi`, `test_graphql`,
  `test_discovery`, `test_stone` régénérés (paquets et versions inchangés).
* **Documentation** : `CONNECTORS.md` (sommaire, §11 réglages et sorties, §11.1 tableau de bord
  et suivi).
* **Essais** : `scripts/connect/tests/test_coverage.py` et `test_spec_watch.py` (aucun appel
  réseau : spécifications locales des connecteurs d'essai copiées et modifiées, faux
  téléchargement) ; CI `ci.yml`, job `test`, et `scripts/ci/ci_local.sh`.
* **Rust, SurrealQL** : aucun fichier changé ; la table « Possibilités SurrealDB évaluées » est
  sans objet pour G3. Aucune primitive nouvelle de `lyxal_core` ni de `lyxal_crypto`.
* **Écarts au plan, soumis au CTO** : README, « Décisions prises en PR G3 » (référence du suivi
  dans `coverage.md`, empreinte, clé `[source] download`, bornes du téléchargement, connecteurs
  générés plutôt que publiés, codes de sortie, anomalies du tableau de bord).

## 7. Lot B — nouveaux connecteurs (validé par le CTO, détaillé)

Neuf connecteurs, **services complets** générés puis relus (§6) ; trois PR de trois connecteurs.
« Opérations » : nombre compté dans la spécification ou la référence le 2026-12-01 ; la liste
complète est celle de la spécification (lien), sauf exclusions motivées dans `generate.toml`.

### 7.1. Qonto (banque, France)

* **Sources** : référence publique `https://docs.qonto.com/` (index `llms.txt`) ; OpenAPI à
  obtenir (non trouvée à une adresse stable : demande au service ou extraction de la référence) ;
  bac à sable fourni par Qonto.
* **Authentification** : OAuth 2.0 (application du portail développeur, portées par domaine) et
  clé d'API (`login:clé secrète`, schéma « clé composée », §5.7).
* **Services et ressources** (Business API, ≈ 190 opérations) :
  * **organisation et comptes** (19) : organisation authentifiée, organisations de l'utilisateur,
    comptes (lister, lire, ouvrir, modifier, clôturer), certificat d'IBAN, membres et équipes,
    libellés, abonnement ;
  * **transactions et relevés** (11) : transactions, transactions liées, relevés, pièces jointes
    (lister, lire, téléverser, retirer) ;
  * **virements** (34) : SEPA (créer, lire, lister, annuler, preuve), bénéficiaires SEPA (créer,
    modifier, supprimer, rendre de confiance), vérification du bénéficiaire, virements groupés,
    virements récurrents, virements internes, international (éligibilité, devises, devis,
    bénéficiaires, exigences, virements) ;
  * **cartes** (14) : lister, créer (dont en masse), plafonds, surnom, options, restrictions,
    verrouiller, déverrouiller, perte, vol, résilier, apparences, adresse iframe ;
  * **dépenses** (22) : fournisseurs, factures fournisseurs (lister, lire, créer, payée, rejet),
    demandes (virement, carte virtuelle et éphémère, approuver, refuser), contrats d'assurance ;
  * **encaissements** (20) : liens de paiement, terminaux, mandats SEPA, abonnements et
    prélèvements SEPA ;
  * **facturation** (50) : clients, produits, factures clientes (créer, finaliser, envoyer par
    courriel ou **par facture électronique**, payée, annuler, import), devis, avoirs, factures
    récurrentes, relances, réglages ;
  * **trésorerie** (14) : catégories, scénarios, objectifs ;
  * **webhooks** (5) : abonnements (créer, lister, lire, modifier, supprimer), 17 familles
    d'événements.
  * **Exclu** : Onboarding API (réservée aux partenaires d'ouverture de compte) ; écritures
    soumises à l'authentification forte (virements vers un bénéficiaire non de confiance) :
    marquées « sensibles » et soumises au CTO (§15 point 10).
* **Webhooks** : abonnements créés par l'API (`qonto_webhook_subscription`), signature à confirmer
  sur la documentation (schéma `hmac` attendu). **Interrogation** : transactions par date de mise
  à jour.

### 7.2. Pennylane (comptabilité, France)

* **Sources** : référence `https://pennylane.readme.io/` (index `llms.txt`), API v2 « Company »
  (OpenAPI téléchargeable depuis la référence, à confirmer).
* **Authentification** : jeton d'entreprise (Bearer), jeton de cabinet (« Firm API »), OAuth 2.0
  pour les applications partenaires (portées v2).
* **Services et ressources** (≈ 190 opérations) : comptabilité (journaux, comptes, écritures et
  lignes, lettrage, balance, exercices), exports (grand livre, grand livre analytique, FEC),
  analytique (groupes et catégories), abonnements de facturation, journaux de changements
  (11 flux : factures clientes et fournisseurs, clients, fournisseurs, produits, écritures,
  transactions, devis), documents commerciaux, factures clientes (créer, importer, finaliser,
  envoyer, **facture électronique** vers la plateforme agréée, lettrer, catégoriser, échéances,
  commentaires), clients et contacts, mandats SEPA et GoCardless, devis, factures fournisseurs
  (importer, **facture électronique reçue**, statut), demandes d'achat, fournisseurs, banque
  (établissements, comptes, transactions, rapprochement), utilisateur, inscriptions aux
  plateformes agréées, webhooks (abonnements).
* **Webhooks** : abonnements par l'API (`pennylane_webhook_subscription`), signature
  (« Receiving & verifying ») à confirmer. **Interrogation** : les journaux de changements
  donnent un curseur natif : déclencheurs `polling` par flux (déduplication par clé).

### 7.3. HubSpot (CRM)

* **Spécification** : catalogue des spécifications `https://api.hubspot.com/public/api/spec/v1/specs`
  (131 API, **1 454 opérations** en version stable ou dernière) ; versions « developer preview » et
  API « Test » exclues.
* **Authentification** : OAuth 2.0 (application publique, jeton de renouvellement) ; jeton
  d'application privée (Bearer).
* **Services** : CRM (729 opérations : objets standard contacts, entreprises, transactions,
  tickets, produits, lignes, devis, appels, courriels, réunions, notes, tâches, communications,
  courrier, prospects, factures, commandes, paniers, remises, frais, taxes, paiements et
  abonnements, objectifs, objets personnalisés ; associations, propriétés, pipelines,
  propriétaires, listes, imports, exports, schémas, chronologie), CMS (242), marketing (114 :
  courriels, campagnes, formulaires, événements, notation des prospects), webhooks (61), commerce
  (55), analytique (48), automatisation (36), réglages (33), conversations (32), fichiers (21),
  événements (12), préférences de communication (10), réunions (5), compte (5).
  Les objets du CRM partagent une même forme (lister, lire, créer, modifier, archiver, lots,
  recherche, fusion, suppression RGPD) : générés une fois par objet.
* **Webhooks** : webhooks d'application (signature `X-HubSpot-Signature-v3` : HMAC-SHA256 Base64
  de méthode, adresse, corps et horodatage ; routage par `portalId`). **Interrogation** : recherche
  filtrée sur `hs_lastmodifieddate`.

### 7.4. Brevo (marketing, courriels et SMS transactionnels)

* **Spécification** : `https://api.brevo.com/v3/swagger_definition_v3.yml` (**292 opérations**,
  35 étiquettes).
* **Authentification** : clé d'API (en-tête `api-key`).
* **Services** : contacts (30), compte maître et sous-comptes (26), courriels transactionnels (22),
  e-commerce (18), solde et fidélité (18 + programmes 12, récompenses 10, paliers 10), campagnes
  courriel (13) et SMS (10) et WhatsApp (9), transactions CRM (11), entreprises (9 + 2),
  conversations (10), expéditeurs (7), utilisateurs (6), webhooks (6), tâches (6), domaines (5),
  flux externes (5), groupes de consentement (5), coupons (5), fichiers (5), notes (5), SMS
  transactionnels (5), objets personnalisés (4), paiements (3), événements (3), analyse des
  réponses entrantes (3), compte (2), processus (2), portefeuille (2), WhatsApp transactionnel (2),
  modèles SMS (1).
* **Webhooks** : créés par l'API (`brevo_webhook`), sans signature : jeton porteur ou Basic déclaré
  à la création, vérifié par `shared_token`. **Interrogation** : rapports d'événements
  transactionnels.

### 7.5. Notion

* **Spécification** : `https://developers.notion.com/openapi.json` (**68 opérations**).
* **Authentification** : OAuth 2.0 (intégration publique, authentification du client en Basic) ;
  jeton d'intégration interne ou personnel (Bearer) ; en-tête `Notion-Version` fixé par l'en-tête du
  connecteur.
* **Services** : pages (7), blocs (5), bases et sources de données (3 + 5), vues (8), commentaires
  (5), téléversements de fichiers (5), utilisateurs (3), recherche (1), émojis personnalisés (1),
  tâches asynchrones (1) ; agents, compétences, sessions et notes de réunion (21, plus récents :
  inclus si stables à la génération, sinon exclus et notés).
* **Webhooks** : webhooks d'intégration (jeton de vérification reçu au premier message, poignée de
  main `notion_verification_token` ; signature `X-Notion-Signature` HMAC-SHA256 `sha256=`).
  **Interrogation** : recherche triée par `last_edited_time`, requêtes de sources de données
  filtrées.

### 7.6. GitHub

* **Spécification** : `https://github.com/github/rest-api-description` (`api.github.com`,
  **1 288 opérations**, 46 étiquettes : dépôts 204, actions 200, organisations 116, tickets 66,
  utilisateurs 55, codespaces 48, copilot 44, applications 37, demandes de fusion 36, activité 34,
  équipes 32, agents 30, dependabot 27, paquets 27, projets 26, analyse de code 25, migrations 22,
  sécurité du code 20, gists 20, analyse des secrets 17, réactions 15, avis de sécurité 14,
  facturation 13, git 13, vérifications 12, recherche 7…).
* **Authentification** : OAuth 2.0 (application OAuth), application GitHub (JWT RS256 puis jeton
  d'installation, §5.7), jeton personnel à grain fin (Bearer) ; en-têtes `X-GitHub-Api-Version`,
  `Accept: application/vnd.github+json`.
* **Pagination** : en-tête `Link` (`link_header`). **Débit** : en-têtes `x-ratelimit-*` lus par le
  style d'erreur (`403`/`429` + `retry-after` ou `x-ratelimit-reset`).
* **Webhooks** : de dépôt et d'organisation créés par l'API (`github_hook`, secret tiré par Lyxal),
  d'application (routage par `installation.id`) ; signature `X-Hub-Signature-256` (`hmac`,
  `sha256=`, sans horodatage) ; identifiant `X-GitHub-Delivery`, type `X-GitHub-Event`.
  **Interrogation** : événements et notifications.

### 7.7. Shopify

* **Spécification** : API **GraphQL Admin** (l'API REST est dite « legacy » par Shopify ; les
  nouvelles applications publiques doivent utiliser GraphQL) : **298 requêtes et 532 mutations**
  (plan du site de `shopify.dev`) ; schéma par introspection d'une boutique de développement.
  Domaines : abonnements (37 mutations), produits (32), traitement des commandes (31),
  entreprises B2B (30), remises (30), clients (28), commandes (28), stocks (27), collections (13),
  brouillons (12), marchés (12), livraison (11), paiements (10), retours (10), marketing (9),
  redirections (9), cartes cadeaux (8), métaobjets (8), thèmes (8), emplacements (7), prix (7),
  plans de vente (7), fichiers, métachamps, publications, opérations en masse, webhooks…
* **Authentification** : OAuth 2.0 par boutique (adresses `https://{shop}.myshopify.com/admin/oauth/…`,
  adresses paramétrées §4.9, étiquette `shop` contrôlée, suffixe `myshopify.com`) ; jeton d'une
  application personnalisée (en-tête `X-Shopify-Access-Token`). Version d'API trimestrielle dans
  le chemin, fixée par version du connecteur.
* **Débit** : par coût (`extensions.cost.throttleStatus`), style d'erreur `graphql_errors`.
* **Opérations en masse** : résultat en fichier JSONL (adresse rendue) ; téléchargement borné à
  4 Mio tant que le flux vers `lyxal_storage` est reporté (§15 point 11).
* **Webhooks** : `webhookSubscriptionCreate` (`shopify_webhook_subscription`), signature
  `X-Shopify-Hmac-Sha256` (HMAC-SHA256 Base64 du corps), identifiant `X-Shopify-Webhook-Id`,
  sujet `X-Shopify-Topic` ; webhooks RGPD obligatoires d'une application publique
  (`customers/data_request`, `customers/redact`, `shop/redact`) routés vers l'application.

### 7.8. WhatsApp Business (plateforme Cloud de Meta)

* **Spécification** : `https://github.com/facebook/openapi` (`business-messaging-api_v23.0.yaml`,
  licence MIT, **113 opérations**).
* **Authentification** : jeton d'utilisateur système (Bearer, longue durée) ; inscription intégrée
  (« Embedded Signup », OAuth 2.0 de Meta) pour les fournisseurs de solutions, à décider (§15
  point 9).
* **Services** : messages (envoi texte, modèles, médias, interactifs ; lu ; réactions), médias
  (téléverser en `multipart/form-data` §4.12, lire, supprimer), modèles (lister, créer, modifier,
  supprimer), numéros (lister, enregistrer, vérifier, profils d'entreprise, réglages), flux (12),
  utilisateurs bloqués, codes QR, appels et autorisations d'appel, comptes WhatsApp Business et
  solutions multi-partenaires (réservées aux fournisseurs de solutions, exclues sinon).
* **Webhooks** : réglés sur l'application Meta (webhook d'application), vérification
  `GET hub.challenge` (`meta_hub_challenge`), signature `X-Hub-Signature-256` (secret de
  l'application), lot d'éléments `entry[].changes[]`, routage par identifiant du compte WhatsApp
  Business. Aucune interrogation. Règles du service (fenêtre de 24 h, modèles approuvés,
  tarification par conversation) : rendues par les erreurs du service, comptées (§5.6).

### 7.9. Dropbox

* **Spécification** : `https://github.com/dropbox/dropbox-api-spec` (Stone, licence MIT,
  **≈ 230 routes** : fichiers 62, dossiers et fichiers partagés 35, équipe 70 (membres, groupes,
  appareils, dossiers d'équipe, applications liées, conservation légale, rapports, espaces de
  noms, journal), Paper 17, propriétés de fichiers 16, demandes de fichiers 9, utilisateurs 5,
  compte, authentification, contacts) ; adaptateur Stone (§6.1).
* **Authentification** : OAuth 2.0 avec PKCE, accès hors ligne (`token_access_type=offline`) ;
  applications d'équipe (en-tête `Dropbox-API-Select-User`, `Dropbox-API-Path-Root`).
* **Particularités** : appels RPC en `POST` JSON (`api.dropboxapi.com/2`), contenu par
  `content.dropboxapi.com/2` avec arguments dans l'en-tête `Dropbox-API-Arg` (`json_header`,
  §4.12) ; pagination par une autre route (`…/continue`, style `continue_operation`).
* **Webhooks** : réglés sur l'application, vérification `GET challenge` (`dropbox_challenge`),
  signature `X-Dropbox-Signature` (HMAC-SHA256 hex du corps, secret de l'application) ; un message
  ne porte que la liste des comptes concernés (routage vers **plusieurs** connexions) ; la
  nouveauté se lit par interrogation (`files/list_folder/continue` avec le curseur gardé) :
  déclencheur `polling` `files_changes` réveillé par le webhook.

### 7.10. Comptes d'essai du lot B

Faux fournisseurs pendant les PR (cas enregistrés) ; comptes réels à l'étape finale (§9).

### 7.11. Exécution de la PR B1 (faite)

* **Connecteurs** (`connectors/github`, `notion`, `dropbox`, enregistrés par la release) :
  * `github` : OpenAPI `api.github.com` 1.1.4 (licence MIT, recopiée dans `specs/github/`) ;
    1 288 opérations lues : 1 212 générées, 5 écrites à la main (`user_whoami`,
    `installation_whoami`, `repo_content_get`, `notification_changes`, `repo_event_changes`),
    76 exclues avec leur raison (routes de l'application en JWT ou du client OAuth en Basic,
    routes `302` seules, fichiers joints sur `uploads.github.com`, `markdown/raw` doublon de
    `markdown`, 38 routes dépréciées) ;
    moyens OAuth 2.0 (PKCE S256), `github_app_installation`, Bearer ; déclencheurs `github_hook`
    de dépôt et d'organisation, interrogation des notifications et des événements d'un dépôt ;
    style d'erreur `github` ajouté aux opérations déclarées.
  * `notion` : OpenAPI `developers.notion.com/openapi.json` (aucune licence : non recopiée,
    `[source] download`, empreinte notée) ; 62 générées, 5 à la main (`workspace_whoami`,
    `file_upload_send`, `skill_upload`, `page_changes`, `data_source_changes`), 6 exclues ;
    Bearer et OAuth 2.0 (Basic) ; webhook saisi (`notion_verification_token`), interrogation des
    pages et des entrées d'une source de données.
  * `dropbox` : Stone `dropbox/dropbox-api-spec` (licence MIT, recopiée dans `specs/dropbox/`) ;
    193 générées, 5 à la main (`account_whoami`, `files_upload`, `files_download`,
    `files_get_thumbnail`, `files_changes`), 91 exclues (dépréciées, en aperçu, binaires
    reportées) ; OAuth 2.0 avec PKCE S256 hors ligne, Bearer ; webhook saisi
    (`dropbox_challenge`), interrogation par le curseur de `files/list_folder`.
* **Générateur** : `[headers]`, `[effects]`, `[cases.input]`, `host_suffixes` ; unions de formes
  mêlées en `allowed_types` ; jetons d'exemple remplacés ; membres obligatoires en profondeur ;
  adresse de courriel à motif ; Stone (exemples en liste, types sur place) ; essais dans
  `scripts/connect/tests/`. Rapports des connecteurs d'essai régénérés (cas de `test_stone` :
  adresse de courriel conforme ; paquets et versions inchangés).
* **SurrealQL** : style `github` de `fn::connect_declared_response` ; libellés `lyxal_i18n` des
  trois connecteurs et catégorie `productivity` (`seeds/connect_i18n.surql`) ; aucune table ni
  fonction publique nouvelle ; la table « Possibilités SurrealDB évaluées » est sans objet (aucun
  schéma changé).
* **Rust** : `GITHUB`, `NOTION`, `DROPBOX` (`src/module.rs`, `RELEASE_CONNECTORS`), `"github"`
  dans `ERROR_STYLES` ; essais : cas rejoués par `tests/it/execute.rs` (hôtes de GitHub, Notion
  et Dropbox résolus vers le faux fournisseur, motifs de jetons de GitHub et de Notion refusés
  dans les cas).
* **Essais** : `tests/connectors/github.test.surql`, `notion.test.surql`, `dropbox.test.surql` ;
  `tests/declarees.test.surql` (style `github`) ; un cas enregistré par opération.
* **Primitives** : aucune ajoutée au Core ni à `lyxal_crypto` ; manque signalé : règle du Core
  pour un UUID en texte sans tirets (identifiants de Notion, contrôlés par `regex`).
* **Écarts au plan, validés par le CTO le 2026-12-06** : README, « Décisions prises en PR B1 » (licences, routes
  exclues, webhook d'application GitHub non routé, téléversements de Notion et de Dropbox bornés
  à 4 Mio, webhooks de Notion et de Dropbox saisis par connexion sans routage vers plusieurs
  connexions ni réveil de l'interrogation, en-têtes d'équipe de Dropbox non offerts, première
  requête par adresse complète vers l'hôte de contenu, débits, données des cas).

### 7.12. Exécution de la PR B2 (faite)

* **Connecteurs** (`connectors/hubspot`, `brevo`, `whatsapp`, enregistrés par la release) :
  * `hubspot` : 107 descriptions OpenAPI du catalogue de HubSpot (version `LATEST` non bêta de
    chaque API ; aucune licence : non recopiées, `[source] download`, empreinte du répertoire
    notée) ; 1 184 opérations lues : 1 036 générées, 2 écrites à la main (`account_whoami`,
    `crm_object_changes`), 148 exclues avec leur raison (136 sans moyen OAuth, 2 jetons SMTP
    dont la réponse rend un secret, corps `multipart/form-data` reportés) ; 56 services (64 au
    plus par paquet : commerce, activités, partenaires, site web et blog regroupés) ; OAuth 2.0
    (client en `client_secret_post`, sans PKCE) et Bearer ; interrogation des objets du CRM
    (arrêtée avant le plafond de 10 000 résultats de la recherche, curseur au plus grand
    `updatedAt` vu) ; recherches et lectures par lot en `POST` déclarées en lecture
    (`[effects]`, réponse entière) ; portées des exigences alternatives offertes à
    l'autorisation (`offered_scopes`) ; style d'erreur `hubspot`.
  * `brevo` : OpenAPI `swagger_definition_v3` 3.0.0 (licence MIT, recopiée dans `specs/brevo/`,
    exemples de clés remplacés) ; 315 opérations lues : 307 générées, 4 écrites à la main
    (`account_whoami`, `crm_file_upload`, `email_event_changes`,
    `conversation_visitor_group_update`), 6 exclues (SSO, clé de sous-compte, imports CSV,
    route dépréciée) ; clé d'API ; webhooks `brevo_webhook` (forme confirmée sur la
    spécification) transactionnels et marketing, interrogation des événements des courriels ;
    aperçu d'un gabarit et contrôle d'un parcours en `POST` déclarés en lecture.
  * `whatsapp` : OpenAPI `business-messaging-api_v23.0` de `facebook/openapi` (licence MIT du
    dépôt, recopiée dans `specs/whatsapp/`, exemples de jetons remplacés, motif E.164 échappé
    deux fois corrigé) ; 113 opérations lues : 77 générées, 9 écrites à la main (`me_whoami`,
    sept corps `multipart/form-data` ou `GET` mal décrits, une liste dans un formulaire envoyée en
    JSON), 28 exclues (fournisseurs de
    solutions, jeton de l'application, adresse de média sur un autre hôte, réception des
    webhooks) ; jeton d'utilisateur système ; webhook saisi `meta_hub_challenge` ; style
    d'erreur `meta`.
* **Générateur** : descriptions en plusieurs fichiers (`merge_openapi`), `[services.files]`,
  segments de version datés, `[paths.fixed]`, portées communes des exigences alternatives,
  `phone_number_id`, motif déclaré qui prévaut sur la règle `phone`, devise et pays contredits
  par l'exemple, motifs de jetons de Brevo, HubSpot
  et Meta, portées des exigences alternatives écrites dans `offered_scopes` du moyen OAuth ;
  essais dans `scripts/connect/tests/test_generate.py`.
* **SurrealQL** : styles `meta` et `hubspot` de `fn::connect_declared_response` ; libellés
  `lyxal_i18n` des trois connecteurs et catégories `marketing` et `crm`
  (`seeds/connect_i18n.surql`) ; `offered_scopes` d'un moyen OAuth contrôlé à la publication
  (`fn::connect_definition_check`) et accepté par `fn::connect_oauth_begin` et la création
  d'une connexion de compte de service ; aucune table ni fonction publique nouvelle ; la table
  « Possibilités SurrealDB évaluées » est sans objet (aucun schéma changé).
* **Rust** : `HUBSPOT`, `BREVO`, `WHATSAPP` (`src/module.rs`, `RELEASE_CONNECTORS`), `"meta"` et
  `"hubspot"` dans `ERROR_STYLES` ; essais : cas rejoués par `tests/it/execute.rs` (hôtes de
  HubSpot, Brevo et Meta résolus vers le faux fournisseur, motifs de jetons de Brevo, HubSpot
  et Meta refusés dans les cas) ; catalogue attendu de `lyxal-server` (`tests/connect_http.rs`).
* **Essais** : `tests/connectors/hubspot.test.surql`, `brevo.test.surql`, `whatsapp.test.surql` ;
  `tests/declarees.test.surql` (styles `meta` et `hubspot`) ; un cas enregistré par opération.
* **Primitives** : aucune ajoutée au Core ni à `lyxal_crypto`.
* **Écarts au plan, validés par le CTO le 2026-12-06 (délégation)** : README, « Décisions prises en PR B2 » (licences et
  modifications des spécifications, périmètre de HubSpot et de Brevo, services regroupés,
  OAuth de HubSpot, webhooks d'application HubSpot et WhatsApp non faits, interrogation des
  objets du CRM, entrée sans type de Brevo, exemples des cas corrigés, données des cas).
  Ajoutés après relecture, **validés par le CTO le 2026-12-06 (délégation)** : lectures par `POST` (`[effects]`),
  portées offertes à l'autorisation (`offered_scopes`), plafond de la recherche de HubSpot.

### 7.13. Exécution de la PR B3 (faite)

* **Connecteurs** (`connectors/qonto`, `pennylane`, `shopify`, enregistrés par la release) :
  * `qonto` : 215 blocs OpenAPI 3.1.1 des pages de la référence Business API, réunis par
    `merge_openapi` (aucune description complète publiée ; aucune licence : non recopiés, aucune
    adresse unique, empreinte du répertoire notée) ; 186 opérations générées, 2 écrites à la main
    (`organization_whoami`, `transaction_changes`), 12 exclues avec leur raison (sessions
    d'authentification forte et du bac à sable, `multipart/form-data`, lecture par `slug`) ;
    36 services ; OAuth 2.0 (`client_secret_post`, sans PKCE) et clé composée
    `identifiant:clé secrète` ; virements, cartes et suppressions marqués sensibles, sous les
    portées distinctes de Qonto ; lectures par `POST` en `[effects]` ; abonnement
    `qonto_webhook_subscription` et interrogation des transactions d'un compte.
  * `pennylane` : OpenAPI 3.0.1 « Company V2 » (aucune licence : non recopiée,
    `[source] download` et empreinte notée) ; 180 opérations générées, 2 écrites à la main
    (`me_whoami`, `changelog_changes`), 7 exclues (`multipart/form-data`) ; 30 services ; OAuth 2.0
    (adresse de jeton corrigée d'après le guide, révocation) et jeton d'entreprise ; portées
    `x:readonly` ou `x:all` en alternatives (`scopes_any`) ; abonnement
    `pennylane_webhook_subscription` et interrogation du journal des changements (11 ressources).
  * `shopify` : schéma d'introspection de l'API GraphQL d'administration `2026-10` lu par la
    chaîne G2 (aucune licence : non recopié, empreinte notée) ; 756 opérations générées (sous les
    3 000 d'un paquet), 1 écrite à la main (`shop_whoami`), 79 exclues (74 dépréciées, 5 qui
    rendent un secret) ; 42 services choisis par motif du nom (64 au plus) ; jeton d'application
    personnalisée et OAuth 2.0 par boutique (étiquette d'adresse `shop`), jeton posé dans
    `X-Shopify-Access-Token` ; style d'erreur `graphql_errors` (`ACCESS_DENIED` en
    `CONNECT_SCOPE_MISSING`) ; abonnement `shopify_webhook_subscription` par sujet (234 sujets).
* **Générateur** : `[graphql] skip_connections` et `page_size`, `[[services.pattern]]`,
  `[inputs] headers_omitted` et `integers`, `scopes_any`, `[cases] config`, exemple contraire à
  son schéma écarté du cas, format `uuid`, `date` ou `date-time` contredit par l'exemple écarté, `oneOf` de `const` lu comme une énumération, motifs de jetons de Qonto (`ory_at_`, `ory_rt_`), de Shopify
  (`shpat_`, `shpca_`, `shppa_`, `shpss_`), des secrets de signature (`whsec_`) et des clés d'accès AWS
  d'une adresse présignée (`AKIA`) ; essais dans
  `scripts/connect/tests/test_generate.py` et `test_graphql.py`.
* **Abonnements chez le fournisseur** (`src/subscriptions.rs`), forme vérifiée sur les
  spécifications : `qonto_webhook_subscription` corrigé (chemin `v2/webhook_subscriptions`),
  `pennylane_webhook_subscription` confirmé, `shopify_webhook_subscription` corrigé (adresse dans
  `uri`, `callbackUrl` étant déprécié).
* **SurrealQL** : fonctions propres des trois connecteurs (`functions/<id>.surql`) ;
  `ACCESS_DENIED` du style `graphql_errors` lu comme portée manquante
  (`fn::connect_declared_failure`, essayé par `tests/declarees.test.surql`) ; libellés
  `lyxal_i18n` des trois connecteurs et catégories `banking`, `accounting` et `ecommerce`
  (`seeds/connect_i18n.surql`) ; aucune table ni fonction publique nouvelle ; la table
  « Possibilités SurrealDB évaluées » est sans objet (aucun schéma changé).
* **Rust** : `QONTO`, `PENNYLANE`, `SHOPIFY` (`src/module.rs`, `RELEASE_CONNECTORS`) ; essais :
  cas rejoués par `tests/it/execute.rs` (hôtes de Qonto, Pennylane et de la boutique d'essai
  résolus vers le faux fournisseur, motifs de jetons refusés dans les cas),
  `tests/it/webhook_secret.rs` (chemin de Qonto) ; catalogue attendu de `lyxal-server`
  (`tests/connect_http.rs`).
* **Essais** : `tests/connectors/qonto.test.surql`, `pennylane.test.surql`,
  `shopify.test.surql` ; un cas enregistré par opération.
* **Primitives** : aucune ajoutée au Core ni à `lyxal_crypto`. Règle manquante du Core signalée :
  UUID en texte (la règle `uuid` n'accepte qu'un UUID natif).
* **Non fait** (README, « Décisions prises en PR B3 ») : portées distinctes des écritures
  sensibles de Shopify (le schéma n'en déclare aucune) ; désactivation par organisation des
  écritures sensibles ; webhooks RGPD obligatoires d'une application Shopify publique ;
  téléchargement du résultat JSONL des opérations en masse ; téléversements `multipart/form-data`
  de Qonto et de Pennylane.
* **Écarts au plan, validés par le CTO le 2026-12-06 (délégation)** : README, « Décisions prises en PR B3, absentes du plan »
  (licences, modifications des exemples, spécification et adresses de Qonto, authentification
  forte, écritures sensibles, lectures par `POST`, OAuth et interrogation de Pennylane, périmètre,
  documents GraphQL, portées, jeton OAuth et webhooks de Shopify, opérations en masse, services,
  versions).

## 8. Vagues suivantes

### 8.1. Complétion des connecteurs de la V1 (4 PR, avant les lots C)

| Connecteur | Services complets visés | Source |
| :--- | :--- | :--- |
| `stripe` | toute l'API (612 opérations ; aides de test exclues) | `stripe/openapi` |
| `slack` | Web API complète (méthodes `chat`, `conversations`, `users`, `files`, `reactions`, `pins`, `bookmarks`, `reminders`, `usergroups`, `views`, `team`, `admin` selon les portées) | `slack-api-specs` (ancienne) + documentation |
| `google` | 35 services de l'inventaire : Agenda, Drive, Gmail, Sheets, Docs, Slides, Forms, Contacts (People), Tasks, Chat, Meet, Keep, Groupes, Administration de l'espace, Business Profile, Search Console, Analytics, Ads, BigQuery, Cloud Storage, YouTube, Traduction, Maps… | Google Discovery |
| `microsoft` | 29 services : Outlook (courrier, agenda, contacts), OneDrive et SharePoint, Teams, Planner, To Do, Excel, OneNote, utilisateurs et groupes (Entra), Intune, Business Central, Dynamics 365, Power BI… (Graph : 18 094 opérations, découpage par service et exclusions motivées) | `msgraph-metadata` |

### 8.1 bis. Exécution de la PR V1-1 (faite)

* **Connecteur** `stripe` (`connectors/stripe`, enregistré par la release) : paquet écrit à la
  main (services `core` et `billing`, six opérations) remplacé par toute l'API, générée depuis
  `stripe/openapi` (`openapi/spec3.json`, OpenAPI 3.0.0, version `2026-09-30.endive` ; licence
  MIT, spécification recopiée avec sa licence dans `specs/stripe/`) ; 560 opérations générées,
  2 écrites à la main (`account_whoami`, ex-`account_get`, et `event_changes`), 52 exclues avec
  leur raison (44 aides de test, 6 dépréciées, envoi de fichier et PDF de devis sur
  `files.stripe.com`) ; 38 services par préfixe du chemin ; clé secrète ou restreinte (Bearer) ;
  `Stripe-Version` fixé ; `Idempotency-Key` sur toutes les écritures ; listes par
  `starting_after`, recherches par `next_page` ; style d'erreur `stripe` ; 94 écritures sensibles
  notées ; déclencheurs `events` (webhook) et `events_polled` inchangés ; version `0.2.0`.
* **Générateur** : `[body] form_encoder = "form_brackets"`, `[inputs] deep_object`, corps
  facultatif vide et fermé ignoré (règle générale, connecteurs générés reproduits à
  l'identique) ; essai dans `scripts/connect/tests/test_generate.py` ; glossaire `[paiement]`.
* **Rust** : encodeur `form_brackets` (`src/encoder.rs`, `schemes::ENCODER`), dépendance
  `form_urlencoded` ; cas de Stripe rejoués dans leur propre groupe
  (`recorded_cases_stripe`, `tests/it/execute.rs`).
* **SurrealQL** : fonctions propres de Stripe réduites à `account_whoami`, `event_changes` et
  l'aide d'erreur ; aucune table ni fonction publique du module changée ; listes des encodeurs
  des essais complétées ; la table « Possibilités SurrealDB évaluées » est sans objet (aucun
  schéma changé).
* **Essais** : `tests/connectors/stripe.test.surql` réécrit ; 638 cas enregistrés (un par
  opération, un `404` et un `429` par service).
* **Primitives** : aucune ajoutée au Core ni à `lyxal_crypto`.
* **Non fait** : envoi d'un fichier et PDF d'un devis (`files.stripe.com`) ; OAuth de Stripe
  Connect ; casse des codes de devise à vérifier aux essais réels.
* **Écarts au plan, validés par le CTO le 2026-12-20 (délégation)** : README, « Décisions prises en PR V1-1, absentes du
  plan » (encodeur `form_brackets`, `deepObject`, corps vides, spécification recopiée, version
  d'API, noms, `invoice_create`, idempotence, devises, moyens, reportés).
### 8.1 ter. Exécution de la PR V1-2 (faite)

Slack, Web API complète : 306 opérations dans 35 services (305 générées, `auth_test` gardée),
79 méthodes exclues avec leur raison, 376 cas enregistrés rejoués, version `0.1.1`. Détail et
décisions hors plan : `README.md`, sections « Complétion des connecteurs de la V1, PR V1-2 :
Slack » et « Décisions prises en PR V1-2 ». Écarts au tableau du §8.1 :

* source : la documentation actuelle (`docs.slack.dev`, fiches Markdown des 384 méthodes) fait
  foi ; `slack-api-specs` ne fournit que des exemples de réponse ; description construite non
  recopiée (documentation sans licence), régénération par `--spec` ;
* `reminders.*` **exclus** (dépréciés en mars 2023, sans effet), comme `stars.*` ;
* `search.*` et `admin.*` (portées d'Enterprise) : jeton d'utilisateur saisi seulement, le
  parcours OAuth ne rendant que le jeton de robot ;
* générateur commun inchangé.

### 8.1 quater. Exécution de la PR V1-3 (faite)

* **Connecteur** `google` régénéré par la chaîne G2 depuis 55 documents Google Discovery réunis
  (aucune licence : non recopiés, `[source] download` sur l'annuaire, empreinte notée) : 36
  services (les 35 lignes « V1 (google) » de l'inventaire, Business Profile et My Business
  réunis, Google+ sans API) plus `account` ; 1 769 opérations : 1 755 générées, 14 écrites à la
  main gardées (`keep`), 1 175 exclues avec leur raison (Vertex AI hors inférence, Cloud Identity
  hors groupes, dépréciées, `teamdrives`, téléversements `{+…}`, passerelles, méthode retirée,
  méthode d'essai, doublon de l'Agenda) ; version `0.1.2`. OAuth 2.0 PKCE et compte de service
  inchangés, clé d'API `x-goog-api-key` ajoutée ; une portée exigée par opération
  (`scope_order`), les autres offertes ; pagination `page_token`, erreurs `google` ;
  téléversements `multipart_related` et téléchargements `alt=media` en variantes, 4 Mio au plus.
  Déclencheurs et webhooks `watch` inchangés ; `drive_file_get` remplacée par l'opération
  générée du même nom (même entrée `file_id`).
* **Socle** : adresse de base par opération (`http.base_url` : format du paquet et contrôle
  d'hôte déclaré par `ConnectorPackage`, `fn::connect_declared_request`,
  `RequestDescription::parse`, `ConnectClient`) ; aucune table, fonction publique, code d'erreur
  ni droit nouveaux ; la table « Possibilités SurrealDB évaluées » est sans objet (aucun schéma
  changé).
* **Générateur** : réunion de documents Discovery (`[discovery.apis.<fichier>]` : `name`,
  `only`, `only_reason`, `name_skip`), `[discovery] scopes`, `scope_order`,
  `common_parameters`, `media`, `[inputs] max_depth` ; objet aux propriétés toutes en lecture
  seule borné par sa taille (schéma sans champ refusé par `lyxal_core`) ; essais dans
  `scripts/connect/tests/test_discovery.py` et `test_generate.py`.
* **Essais** : un cas enregistré par opération, plus un `404` et un `429` par service (1 839
  cas), rejoués par `tests/it/execute.rs` (`recorded_cases_google`, 43 hôtes résolus vers le faux
  fournisseur, hôte reçu contrôlé) ; `tests/connectors/google.test.surql` et
  `tests/declarees.test.surql` (adresse de base par opération).
* **Primitives** : aucune ajoutée au Core ni à `lyxal_crypto`.
* **Non fait** (ROADMAP) : en-têtes `developer-token` et `login-customer-id` de Google Ads ;
  hiérarchie des portées ; contenus au-delà de 4 Mio ; ressources exclues ; désactivation par
  organisation des écritures sensibles.
* **Écarts au plan, soumis au CTO** : README, « Décisions prises en PR V1-3, absentes du plan ».

### 8.1 quinquies. Exécution de la PR V1-4 (faite)

* **Connecteur** `microsoft` régénéré depuis la description OpenAPI de Microsoft Graph v1.0
  (`msgraph-metadata`, licence MIT : recopiée compressée avec sa licence dans
  `specs/microsoft/`, empreinte du contenu notée) : 29 services ; 2 669 opérations : 2 658
  générées, 11 écrites à la main gardées (fonctions propres), 15 585 des 18 243 opérations de la
  description exclues avec leur raison (15 549 hors du périmètre `[scope]`, comptées par raison ;
  23 dépréciées ; 13 à corps binaire) ; version `0.1.1`. OAuth 2.0 PKCE et connexion
  d'application `client_credentials` inchangés ; aucune portée déclarée par la description
  (aucune exigée par les opérations générées) ; pagination `next_url` sur `@odata.nextLink`,
  erreurs `graph` ; 62 actions en lecture (`[effects]`). Déclencheurs et abonnements inchangés.
* **Socle** : aucun changement (Rust, SurrealQL) ; aucune table, fonction publique, code
  d'erreur ni droit nouveaux ; la table « Possibilités SurrealDB évaluées » est sans objet
  (aucun schéma changé). Description `lyxal_i18n` du connecteur mise à jour
  (`seeds/connect_i18n.surql`).
* **Générateur** : `[scope]` (règles `[[scope.rules]]`, exclusions comptées par raison dans
  `coverage.md`), `[inputs] skip_marked`, `never_required`, `comma_lists`, `[labels_en]`,
  descriptions compressées (`.gz`) et lecteur YAML en C ; essais dans
  `scripts/connect/tests/test_generate.py` (classe `LargeApi`) ; sortie des autres connecteurs
  inchangée.
* **Essais** : un cas enregistré par opération, plus un `404` et un `429` par service (2 727
  cas), rejoués par `tests/it/execute.rs` (`recorded_cases_microsoft`).
* **Primitives** : aucune ajoutée au Core ni à `lyxal_crypto`.
* **Écarts au tableau du §8.1** : Business Central, Dynamics 365, Power BI (et les autres lignes
  « V1 (microsoft) » hors de Graph : Azure DevOps, Clarity, Dataverse, Azure Storage, Azure
  OpenAI, SQL Server, Cosmos DB) ne sont pas des API de Graph : non faits, reportés (ROADMAP) ;
  Graph décrit 18 243 opérations (et non 18 094).
* **Non fait** (ROADMAP) : portées par opération (table des permissions de Graph) ; contenus
  bruts et fichiers au-delà de 4 Mio ; navigations hors du périmètre ; désactivation par
  organisation des écritures sensibles.
* **Écarts au plan, soumis au CTO** : README, « Décisions prises en PR V1-4, absentes du plan ».

### 8.1 sexies. Exécution du lot C1 (fait en partie)

* **Connecteurs** générés puis relus, version `0.1.0` : `payfit` (30 opérations, clé d'API
  Bearer, description non recopiée), `lucca` (76, connexion d'application `client_credentials`,
  adresse à étiquette `{account}.ilucca.net`, licence Apache 2.0 : description recopiée dans `specs/lucca/`),
  `yousign` (162, clé d'API Bearer, environnement par étiquette d'adresse, description non
  recopiée), `dropcontact` (6, clé d'API en en-tête), `insee_sirene` (8, clé d'API en en-tête,
  description YAML non recopiée). Un cas enregistré par opération, plus un `404` et un `429` par
  service, rejoués (`recorded_cases_lot_c1`) ; `tests/connectors/<id>.test.surql`.
* **Socle** : aucune table, fonction publique, code d'erreur ni droit nouveaux ; fonctions
  propres `fn::connect_op_payfit_v0_*` et `fn::connect_op_lucca_v0_*` (« qui suis-je ») ;
  catégories `hr`, `public_data`, `signature` et libellés dans `seeds/connect_i18n.surql`. La
  table « Possibilités SurrealDB évaluées » est sans objet (aucun schéma changé).
* **Générateur** : `[inputs] plain`, `[cases.replace]`, `[output] binary`, `[source] suffix`
  (`spec_watch.py`), dates YAML en texte, hôte à étiquettes hors de `hosts.exact`, configuration
  des cas OAuth ; essais dans `scripts/connect/tests/test_generate.py` (classe `LotC1`) et
  `test_spec_watch.py` ; sortie des autres connecteurs inchangée.
* **Primitives** : aucune ajoutée au Core ni à `lyxal_crypto` ; besoin signalé : vérification des
  webhooks Svix (PayFit).
* **Reportés** (inventaire et ROADMAP, avec leur raison) : plateformes agréées, Chorus Pro,
  annuaire du portail public de facturation, Cegid, EBP, Odoo, Sage, noCRM.io, Sellsy, Procore.
* **Écarts au plan, soumis au CTO** : README, « Décisions prises au lot C1, absentes du plan ».

### 8.1 septies. Lot C2 : administrations ouvertes, sans compte (fait)

Premier lot du programme France (`ROADMAP.md`, « Programme France » ; inventaire, « Services
français »). Validation du CTO déléguée : plan tenu pour validé tant qu'il reste dans la chaîne
existante (aucun moyen d'authentification, aucune règle du Core, aucune primitive
cryptographique ni dépendance nouvelle) ; tout le reste est reporté avec sa raison.

* **Connecteurs** générés puis relus, version `0.1.0`, catégorie `public_data`, moyen `none`
  seul :

  | Connecteur | Opérations | Description |
  | :--- | ---: | :--- |
  | `recherche_entreprises` | 3 (2 générées, 1 propre : `service_check`) | OpenAPI de la DINUM, MIT : recopiée avec sa licence (`specs/recherche_entreprises/`) |
  | `api_geo` | 13 | Swagger 2.0, sans licence : téléchargée |
  | `geoplateforme` | 11 (12 exclues) | trois descriptions OpenAPI de l'IGN réunies (géocodage, autocomplétion : Licence Ouverte 2.0 ; recherche : sans licence) : téléchargées |
  | `api_carto` | 38 (37 générées, 1 propre : `service_check`) | six descriptions OpenAPI 3.1 des modules, sans licence : téléchargées |
  | `jours_feries` | 2 | OpenAPI YAML, sans licence : téléchargée |
  | `bodacc`, `boamp`, `journal_officiel`, `annuaire_administration`, `open_urssaf`, `data_economie`, `info_financiere` | 7 chacun (9 exclues chacun) | Explore API v2.1 d'Opendatasoft de chaque portail, « Copyright Opendatasoft » : téléchargée |
  | `data_ademe`, `data_laposte` | 17 chacun (62 exclues chacun) | API Data Fair de chaque instance, sans licence : téléchargée |
  | `mon_entreprise` | 6 | OpenAPI de l'Urssaf, sans licence : téléchargée |
  | `rnb` | 18 (11 exclues) | OpenAPI du Référentiel national des bâtiments, sans licence : téléchargée |

  Seize connecteurs, 174 opérations (`api_carto` et `geoplateforme` en `0.1.1`, motifs relus). Un cas enregistré par opération, plus un `404` et un `429`
  par service, rejoués (`recorded_cases_lot_c2`) ; `tests/connectors/<id>.test.surql`.
* **Un connecteur par portail** (Opendatasoft, Data Fair) : une étiquette d'adresse ne remplace
  qu'un label DNS ou un segment de chemin ; les portails ont des domaines propres et un suffixe
  commun (`gouv.fr`) serait trop large.
* **Exclusions** : exports et fichiers entiers (au-delà de 4 Mio), écritures, administration et
  données d'un compte (Data Fair), géocodage par lot `multipart/form-data` et projets asynchrones
  à jeton de la Géoplateforme, opérations modèles mal décrites (recherches des données de
  référence de Data Fair) ; raisons dans chaque `coverage.md`.
* **Socle** : aucune table, fonction publique, code d'erreur, droit ni catégorie nouveaux ; noms
  et descriptions dans `seeds/connect_i18n.surql`. La table « Possibilités SurrealDB évaluées »
  est sans objet (aucun schéma changé). Rejeu : connexion `none` créée par
  `fn::connect_connection_create` puis activée.
* **Générateur** (réglages généraux, sortie des connecteurs existants inchangée, essais de la
  classe `LotC2` de `scripts/connect/tests/test_generate.py`) : descriptions réunies d'un même
  hôte à chemins différents (adresse au plus long chemin commun, chemins préfixés) ; extension
  collée à un paramètre de chemin (`{annee}.json`) ; `[inputs.defaults.<opération>]` (valeur par
  défaut d'un paramètre : opération d'essai appelable sans entrée) ; codes de réponse YAML entiers
  ramenés au texte ; `collectionFormat` des listes de requête de Swagger 2.0 ;
  `[inputs.patterns]` (motif d'un paramètre remplacé, par nom : motif ancré `^…$`, compilé, sans
  anticipation ni référence arrière, paramètre inconnu ou qui n'est pas un texte refusé ; codes
  de la Corse de l'API Carto, longitudes négatives de la Géoplateforme) ; `[paths]
  trailing_slash` (barre oblique finale des chemins de la description gardée ; classe
  `LotC2Complements`).
* **Format déclaré** (validé par le CTO le 2026-12-21, délégation) : `http.trailing_slash`
  (booléen, chemin non vide) rendu par `fn::connect_declared_request`, contrôlé par
  `ConnectorPackage` et `RequestDescription` (jamais avec une adresse complète ni un chemin
  vide), barre finale posée par `ConnectClient` (segment vide ajouté au transport seulement ; un
  segment vide, `.` ou `..` reste refusé partout).
* **Primitives** : aucune ajoutée au Core, à `lyxal_crypto` ni à `lyxal_outbound`.
* **Reportés** (README, ROADMAP, inventaire) : Gels des avoirs (hôte injoignable le 2026-12-21),
  Sitadel (aucune description lisible par machine), Cadastre d'Etalab (fichiers entiers) ;
  écritures du RNB (jeton de compte).
* **Questions ouvertes au CTO** : pagination par décalage sans indicateur de fin ni taille par défaut
  documentée (API Carto : laissée à l'appelant) ; règle `uuid` du Core pour un texte (signalée
  par le générateur, remplacée par `regex` dans la Géoplateforme, comme avant).
* **Écarts au plan** : README, « Décisions prises au lot C2, absentes du plan ».

### 8.1 octies. Lot C3 : comptes gratuits (validé par le CTO le 2026-12-21, délégation)

Deuxième lot du programme France (`ROADMAP.md`, « Programme France », point 1). Le lot reste dans
la chaîne existante : descriptions publiques lues sans compte, générateur `generate.py`, moyens
d'authentification déjà offerts (`none`, clé en en-tête ou en paramètre, `bearer`,
`oauth2_client_credentials`), aucune table, fonction publique, code d'erreur, droit, règle du
Core, primitive cryptographique ni dépendance nouveaux. Aucun compte n'est créé et aucune API
n'est appelée avec une clé : les essais réels viennent à l'étape finale (§9).

* **Périmètre visé** : Légifrance et Judilibre (PISTE), INSEE Melodi, séries chronologiques
  (BDM) et métadonnées, Météo-France, France Travail, La bonne alternance, BDNB, Webstat, La
  Poste (Okapi). **INPI RNE exclu** : nouveau moyen « session », plan propre (lot C3 bis).
* **Méthode** (celle des lots C1 et C2) : une description recopiée seulement sous licence qui le
  permet (Licence Ouverte, MIT, Apache), avec sa licence, dans `specs/<id>/` ; sinon `[source]
  download` et empreinte dans `coverage.md`. Réglages `connectors/<id>/generate.toml`, libellés
  français et anglais écrits à la relecture (glossaire `scripts/connect/glossaire.toml`), cases
  de `coverage.md` cochées après relecture, un cas enregistré par opération plus un `404` et un
  `429` par service, rejoués par `recorded_cases_lot_c3` ; `tests/connectors/<id>.test.surql`.
* **Report plutôt que doute** : un portail injoignable ou une description servie seulement à un
  compte reportent le connecteur à la ROADMAP avec la raison exacte ; aucune description n'est
  écrite de mémoire. Une adresse que la description officielle ne donne pas (production de
  Légifrance) est notée comme point à confirmer aux essais réels.
* **Socle** : `src/module.rs` (`EmbeddedPackage`, `RELEASE_CONNECTORS`), `src/lib.rs`, liste des
  connecteurs de `apps/lyxal-server`, noms et descriptions dans `seeds/connect_i18n.surql`. La
  table « Possibilités SurrealDB évaluées » est sans objet (aucun schéma changé).
* **Décisions hors plan** : la plus petite possible, notée ici (« Exécution ») et dans le README
  (« Décisions prises au lot C3, absentes du plan »).

**Exécution.** Huit connecteurs livrés : `la_bonne_alternance` (18 opérations, `bearer`),
`judilibre` (7, clé `KeyId`, étiquette d'adresse `environment`), `legifrance` (61,
`oauth2_client_credentials`), `insee_melodi` (13, `none`), `insee_series` (4, `none`),
`insee_metadonnees` (99, `none`), `webstat` (7, `api_key_query`), `bdnb` (53, `none`).
Reportés : Météo-France (descriptions sans hôte ni réponses décrites, en-tête de la clé non
documenté sans compte), France Travail et La Poste (descriptions servies à un compte seulement),
INPI RNE (lot C3 bis). Générateur, trois ajouts sans effet sur les connecteurs existants (un schéma `type: date`, inconnu
d'OpenAPI, lu comme un texte au format date : dates de projection de l'Insee) : `[inputs]
form_objects` (objet de requête de style `form` éclaté en ses membres déclarés : filtres de
Melodi) et format de date écarté pour les noms de `[inputs] plain` (filtres « opérateur.valeur »
de la BDNB). Aucun format déclaré, moyen d'authentification, table, fonction publique, code
d'erreur ni primitive nouveaux. Détail et décisions : README, « Connecteurs du lot C3 ».

### 8.1 nonies. Lot C4 : facturation électronique (validé par le CTO le 2026-12-22, délégation)

Troisième lot du programme France (`ROADMAP.md`, « Programme France », point 2). Le lot reste dans
la chaîne existante : descriptions publiques lues sans compte, générateur `generate.py`, moyens
d'authentification déjà offerts (clé en en-tête, `bearer`, `oauth2_code` avec PKCE,
`oauth2_client_credentials`), aucune table, fonction publique, code d'erreur, droit, règle du
Core, primitive cryptographique ni dépendance nouveaux. Aucun compte n'est créé et aucune API
n'est appelée avec une clé : les essais réels viennent à l'étape finale (§9).

* **Périmètre visé** : connecteur générique des plateformes agréées selon XP Z12-013, Chorus Pro,
  Sellsy, Axonaut, VosFactures, Evoliz, Abby, Tiime, Docoon, Esker, Generix, Iopole, iPaidThat,
  Libeo.
* **Hors du lot, par règle** : un nouveau moyen d'authentification ou une primitive de
  `lyxal_outbound` ou de `lyxal_crypto` ne se décide pas ici. Un service qui en demande un est
  reporté à la ROADMAP avec le besoin exact (Chorus Pro : jeton OAuth 2.0 et en-tête secret
  `cpro-account` à la fois ; Evoliz : jeton obtenu par un appel de connexion, moyen « session »).
  Un document normatif de l'AFNOR n'est jamais recopié, et ses fichiers associés ne sont lus que
  s'ils sont servis sans compte.
* **Méthode** (celle des lots C1 à C3) : une description recopiée seulement sous licence qui le
  permet, avec sa licence, dans `specs/<id>/` ; sinon `[source] download` et empreinte dans
  `coverage.md`. Réglages `connectors/<id>/generate.toml`, libellés français et anglais écrits à
  la relecture (glossaire `scripts/connect/glossaire.toml`), cases de `coverage.md` cochées après
  relecture, un cas enregistré par opération plus un `404` et un `429` par service, rejoués par
  `recorded_cases_lot_c4` ; `tests/connectors/<id>.test.surql`. Les écritures qui engagent
  l'entreprise (facture créée, validée ou finalisée, paiement, envoi au client, signature) sont
  marquées sensibles.
* **Report plutôt que doute** : un portail injoignable ou sans description lisible par machine
  sans compte reporte le connecteur à la ROADMAP avec la raison exacte ; aucune description n'est
  écrite de mémoire. Une règle que la description officielle ne donne pas est notée comme point à
  confirmer aux essais réels.
* **Socle** : `src/module.rs` (`EmbeddedPackage`, `RELEASE_CONNECTORS`), `src/lib.rs`, liste des
  connecteurs de `apps/lyxal-server`, noms et descriptions dans `seeds/connect_i18n.surql`. La
  table « Possibilités SurrealDB évaluées » est sans objet (aucun schéma changé).
* **Décisions hors plan** : la plus petite possible, notée ici (« Exécution ») et dans le README
  (« Décisions prises au lot C4, absentes du plan »).

**Exécution.** Trois connecteurs livrés : `axonaut` (136 opérations, clé d'API dans l'en-tête
`userApiKey`), `sellsy` (429, `oauth2_code` avec PKCE et `oauth2_client_credentials`, « qui
suis-je » propre `staff_whoami`), `abby` (147, clé d'API en `bearer`). Reportés : connecteur
générique XP Z12-013 (fichiers associés servis à un compte AFNOR seulement, norme jamais
recopiée), Chorus Pro (moyen combiné OAuth 2.0 et en-tête secret : **CTO** ; portail PISTE
injoignable, seule une copie publique partielle existe), Evoliz (description publique lue, mais
jeton obtenu par `POST /api/login` : moyen « session », **CTO**), Tiime, Iopole, VosFactures,
Libeo, Esker, Generix, Docoon et iPaidThat (aucune description lisible par machine servie sans
compte, ou portail injoignable : raisons une à une dans la ROADMAP, « Compléments du lot C4 »).
Générateur, trois réglages nouveaux, sans effet sur les connecteurs existants : `[writes]
sensitive` (écritures que ni la méthode ni le chemin ne désignent, ajoutées au point à relire
`sensitive`), `[inputs] bracket_lists` (liste de requête écrite `nom[]` : filtres de Sellsy) et
`[inputs] free_objects` (objet à clés libres borné par sa taille : champs personnalisés
d'Axonaut) ; une liste de libellés déclarée pour un entier ou un nombre (« 1: Debit ») n'est plus
lue comme une énumération de textes, le type déclaré seul étant contrôlé. Les exemples de la
description contraires au type qu'elle déclare sont corrigés dans les cas (`[cases.input]`).
Aucun format déclaré, moyen d'authentification, table, fonction publique, code d'erreur ni
primitive nouveaux. Détail et décisions : README, « Connecteurs du lot C4 ».

### 8.1 decies. Lot C5 : social et paie (validé par le CTO le 2026-12-22, délégation)

Quatrième lot du programme France (`ROADMAP.md`, « Programme France », point 3). Le lot reste dans
la chaîne existante : descriptions publiques lues sans compte, générateur `generate.py`, moyens
d'authentification déjà offerts (clé en en-tête, `oauth2_code` avec PKCE,
`oauth2_client_credentials`), aucune table, fonction publique, code d'erreur, droit, règle du
Core, primitive cryptographique ni dépendance nouveaux. Aucun compte n'est créé et aucune API
n'est appelée avec une clé : les essais réels viennent à l'étape finale (§9).

* **Périmètre visé** : Urssaf Tierce déclaration (auto-entrepreneur, Cesu, Pajemploi) et Tiers de
  prestation, Silae, Factorial, Welcome to the Jungle, Combo, Edenred, Expensya, N2F, Skello,
  Swile, Taleez.
* **Hors du lot, par règle** : API DSN et API DPAE (plan propre : moyen « session », corps
  compressé, décision de produit). Un nouveau moyen d'authentification, un format déclaré ou une
  primitive de `lyxal_outbound` ou de `lyxal_crypto` ne se décide pas ici : un service qui en
  demande un est reporté à la ROADMAP avec le besoin exact.
* **Méthode** (celle des lots C1 à C4) : une description recopiée seulement sous licence qui le
  permet, avec sa licence ; sinon `[source] download` et empreinte dans `coverage.md`. Réglages
  `connectors/<id>/generate.toml`, libellés français et anglais écrits à la relecture (glossaire
  `scripts/connect/glossaire.toml`), cases de `coverage.md` cochées après relecture, un cas
  enregistré par opération plus un `404` et un `429` par service, rejoués par
  `recorded_cases_lot_c5` ; `tests/connectors/<id>.test.surql`. Les écritures qui engagent
  l'entreprise ou une personne (fin de contrat, approbation, paie, paiement, inscription d'un
  particulier, demande de paiement) sont marquées sensibles ; les données personnelles et les
  jetons d'exemple des descriptions sont remplacés dans les cas.
* **Report plutôt que doute** : un portail injoignable ou sans description lisible par machine
  sans compte reporte le connecteur à la ROADMAP avec la raison exacte ; aucune description n'est
  écrite de mémoire et aucune adresse de production n'est devinée. Une règle que la description
  officielle ne donne pas est notée comme point à confirmer aux essais réels.
* **Socle** : `src/module.rs` (`EmbeddedPackage`, `RELEASE_CONNECTORS`), `src/lib.rs`, liste des
  connecteurs de `apps/lyxal-server`, noms et descriptions dans `seeds/connect_i18n.surql`. La
  table « Possibilités SurrealDB évaluées » est sans objet (aucun schéma changé).
* **Décisions hors plan** : la plus petite possible, notée ici (« Exécution ») et dans le README
  (« Décisions prises au lot C5, absentes du plan »).

**Exécution.** Trois connecteurs livrés : `factorial` (602 opérations dans 38 services,
`oauth2_code` avec PKCE et clé d'API dans l'en-tête `x-api-key`), `taleez` (38, clé secrète dans
l'en-tête `X-taleez-api-secret`), `urssaf_tiers_prestation` (3, `oauth2_client_credentials`).
Reportés (raisons une à une dans la ROADMAP, « Compléments du lot C5 ») : Urssaf Tierce
déclaration Pajemploi (la description publique ne déclare que des adresses d'autorisation
internes à l'Urssaf), Cesu et auto-entrepreneur (descriptions servies par le portail de
l'Urssaf, injoignable, à un compte habilité), Silae, Welcome to the Jungle, Combo, Edenred,
Expensya, N2F, Skello et Swile (aucune description lisible par machine servie sans compte).
Décisions hors plan, validées par le CTO le 2026-12-22 (délégation) :

* Urssaf : description lue dans la copie publiée par api.gouv.fr (`betagouv/api_gouv_swaggers`,
  sans licence, non recopiée), le portail de l'Urssaf étant injoignable ; un connecteur par API
  (habilitation, portée et chemin propres) ; la description de Tiers de prestation ne déclarant
  pas d'hôte, l'adresse réunit l'hôte de son point de jeton et son chemin public
  (`x-basePathProxy`), à confirmer aux essais réels ; la recherche, seule lecture, sert d'essai.
* Générateur, un réglage nouveau, sans effet sur les connecteurs existants :
  `[inputs.body_patterns]` (motif d'un champ de corps qui remplace celui de la description ;
  mêmes contrôles que `[inputs.patterns]`), pour le numéro de voie de l'Urssaf, dont le motif à
  anticipation est refusé par SurrealDB. Des valeurs admises déclarées sur un tableau au lieu de
  ses éléments (filtres de liste de Factorial) sont lues comme celles des éléments ; les
  connecteurs dont la description est dans le dépôt sont générés à l'identique.
* Exemples des descriptions contraires au type qu'elles déclarent : corrigés dans les cas
  (`[cases.input]`), jamais dans le contrôle des entrées.
* Factorial : version datée de l'API dans l'adresse de base ; pagination par curseur écrite pour
  chaque liste (`[pagination.operations]`), la description ne déclarant pas `after_id` ; jeton
  d'entreprise par défaut ; opérations des abonnements de webhook exclues (leurs réponses
  portent le secret de vérification) et envois `multipart/form-data` exclus.
* Taleez : clé secrète seule (la clé publique, faite pour un navigateur, n'est pas offerte).
* Glossaire : section `[rh]`.

Aucun format déclaré, moyen d'authentification, table, fonction publique, code d'erreur ni
primitive nouveaux. Détail et décisions : README, « Connecteurs du lot C5 ».

### 8.1 undecies. Lot C6 : banque et paiement (validé par le CTO le 2026-12-22, délégation)

Cinquième lot du programme France (`ROADMAP.md`, « Programme France », point 4). Le lot reste dans
la chaîne existante : descriptions publiques lues sans compte, générateur `generate.py`, moyens
d'authentification déjà offerts (`bearer`, `oauth2_code` avec ou sans PKCE,
`oauth2_client_credentials`), aucune table, fonction publique, code d'erreur, droit, règle du
Core, primitive cryptographique ni dépendance nouveaux. Aucun compte n'est créé et aucune API
n'est appelée avec une clé : les essais réels viennent à l'étape finale (§9).

* **Périmètre visé** : HelloAsso, SumUp, Bridge, Powens, Mangopay, Spendesk, Alma, Fintecture,
  HiPay, Lemonway, Lyra (PayZen, Systempay), PayPlug, Shine, Stancer, Swan, Treezor, Agicap,
  Monext.
* **Hors du lot, par règle** : un moyen d'authentification nouveau (moyen « session », OAuth joint
  à un en-tête secret, certificat client, signature propre de requête), un format déclaré ou une
  primitive de `lyxal_outbound` ou de `lyxal_crypto` ne se décide pas ici : un service qui en
  demande un est reporté à la ROADMAP avec le besoin exact (« Points soumis au CTO »).
* **Méthode** (celle des lots C1 à C5) : une description recopiée seulement sous licence qui le
  permet, avec sa licence ; sinon `[source] download` et empreinte dans `coverage.md`. Réglages
  `connectors/<id>/generate.toml`, libellés français et anglais écrits à la relecture (glossaire
  `scripts/connect/glossaire.toml`), cases de `coverage.md` cochées après relecture, un cas
  enregistré par opération plus un `404` et un `429` par service, rejoués par
  `recorded_cases_lot_c6` ; `tests/connectors/<id>.test.surql`.
* **Argent et secrets** : les opérations qui déplacent de l'argent (remboursement, paiement,
  annulation d'échéances) et les suppressions sont marquées sensibles ; une opération dont la
  réponse porte un secret (jeton, clé de signature, secret de webhook) est exclue avec sa raison ;
  une opération qui porterait les données d'une carte est exclue (PCI DSS). Exemples des cas sans
  donnée personnelle réelle, sans IBAN ni numéro de carte réel, jetons d'exemple remplacés.
* **Report plutôt que doute** : un portail sans description lisible par machine sans compte
  reporte le connecteur à la ROADMAP avec la raison exacte ; aucune description n'est écrite de
  mémoire. Une règle que la description officielle ne donne pas est notée comme point à
  confirmer aux essais réels.
* **Socle** : `src/module.rs` (`EmbeddedPackage`, `RELEASE_CONNECTORS`), `src/lib.rs`, liste des
  connecteurs de `apps/lyxal-server`, noms et descriptions dans `seeds/connect_i18n.surql`. La
  table « Possibilités SurrealDB évaluées » est sans objet (aucun schéma changé).
* **Décisions hors plan** : la plus petite possible, notée ici (« Exécution ») et dans le README
  (« Décisions prises au lot C6, absentes du plan »).

**Exécution.** Trois connecteurs livrés : `sumup` (45 opérations dans 10 services, `bearer` et
`oauth2_code`), `helloasso` (32 dans 8 services, `oauth2_client_credentials` et `oauth2_code` avec
PKCE), `spendesk` (107 dans 14 services, `oauth2_client_credentials` et `oauth2_code` avec PKCE).
Reportés (raisons une à une dans la ROADMAP, « Compléments du lot C6 ») : Bridge (moyen combiné),
Fintecture (signature HTTP des requêtes), Alma (préfixe propre de l'en-tête d'autorisation,
description de trois opérations), Treezor (certificat client), Swan (schéma GraphQL public, non
relu à ce lot : livré au lot C6 bis, §8.1 duodecies), Powens, Mangopay, Stancer, PayPlug, Lemonway, HiPay, Lyra, Monext, Shine et
Agicap (aucune description lisible par machine servie sans compte). Décisions hors plan,
validées par le CTO le 2026-12-22 (délégation) :

* SumUp : description sous licence Apache 2.0 recopiée avec sa licence ; traitement d'un paiement
  par les données de la carte exclu (PCI DSS), création d'un jeton du marchand et session Apple
  Pay exclues ; portées déclarées en alternatives : aucune exigée, toutes offertes ; connexion
  d'application non offerte (absente de la description) ; historique des transactions sans
  pagination déclarée ; export CSV et `If-Modified-Since` non repris.
* HelloAsso : remboursement exclu (authentification forte de la personne) ; opérations dont la
  réponse porte la clé de signature des notifications exclues ; pagination par numéro de page
  (le jeton `continuationToken`, rendu encore sur la dernière page, reste une entrée) ; listes de
  l'annuaire rendues entières ; sortie des listes d'articles vendus écrite d'après la
  documentation ; bac à sable (autre domaine) reporté.
* Spendesk : clé d'API d'un client en connexion d'application (identifiants en Basic) ; listes de
  la version 1 sans pagination déclarée, rendues entières (la fin ne se lit que dans le total,
  une page de trop rend `404`) ; serveur MCP, points de jeton, créations de webhook (secret
  rendu) et téléversements par adresse signée exclus ; lectures rendant une adresse de
  téléchargement à durée courte gardées ; environnement de démonstration reporté.
* Exemples des descriptions : adresses sur un domaine réel, téléphone, numéro fiscal et jeton de
  pagination d'exemple remplacés dans les cas (`[cases.replace]`) ; exemples contraires au type
  déclaré (Spendesk : corps entier donné en exemple d'un tableau) corrigés dans les cas
  (`[cases.input]`), jamais dans le contrôle des entrées.
* Glossaire : section `[encaissement]`.

Aucun réglage du générateur, format déclaré, moyen d'authentification, table, fonction publique,
code d'erreur ni primitive nouveaux. Détail et décisions : README, « Connecteurs du lot C6 ».

### 8.1 duodecies. Lot C6 bis : banque, Swan (validé par le CTO le 2026-12-22, délégation)

Suite du lot C6 pour le seul service reporté dont la description est publique et sous licence
permissive. Le lot reste dans la chaîne existante : schéma GraphQL lu sans compte, chaîne G2 du
générateur, moyens d'authentification déjà offerts (`oauth2_client_credentials`, `oauth2_code`),
aucune table, fonction publique, code d'erreur, droit, format déclaré, règle du Core, primitive
cryptographique ni dépendance nouveaux. Aucun compte n'est créé et aucune API n'est appelée avec
une clé : les essais réels viennent à l'étape finale (§9).

* **Périmètre** : un connecteur, `swan`, depuis le schéma SDL de l'API Partner (dépôt public
  `swan-io/swan-partner-frontend`, licence MIT vérifiée, schéma recopié avec sa licence dans
  `specs/swan/`). Limites d'un paquet respectées (3 000 opérations, 64 services).
* **Authentification** : jeton de projet (`client_credentials`) et jeton d'utilisateur (code
  d'autorisation), avec les moyens existants ; environnements « live » et « sandbox » par une
  étiquette d'adresse (segment de chemin).
* **Unions de rejet** : un rejet typé rendu dans un `200` ne doit pas passer pour un succès. Le
  format déclaré ne lit pas le membre rendu d'une union : aucun format n'est inventé ; la sortie
  d'une mutation pointe un champ que seul le succès porte, et le besoin d'un style qui lise le
  rejet est soumis au CTO (ROADMAP).
* **Consentement par redirection** : une mutation est gardée seulement si sa réponse rend
  l'adresse `consentUrl` à l'appelant ; elle est marquée sensible.
* **Argent et secrets** : virements, prélèvements, cartes, mandats, clôtures et suppressions
  marqués sensibles ; ce qui rend ou porte un secret (numéros et code de carte, secret de
  webhook, jetons) exclu avec sa raison. Exemples des cas sans donnée personnelle, IBAN
  documentaire seulement.
* **Générateur** : réglages nouveaux permis s'ils sont nécessaires, avec essais pytest, la
  génération des connecteurs dont la description est au dépôt restant identique.
* **Méthode et socle** : ceux du lot C6 (§8.1 undecies) ; cas rejoués par
  `recorded_cases_lot_c6_bis` ; `tests/connectors/swan.test.surql`. La table « Possibilités
  SurrealDB évaluées » est sans objet (aucun schéma changé).

**Exécution.** `swan` livré : 165 opérations dans 16 services (58 lectures, 107 écritures dont 96
sensibles), 50 exclues avec leur raison, `oauth2_client_credentials` et `oauth2_code` sans PKCE.
Décisions hors plan, validées par le CTO le 2026-12-22 (délégation) :

* Environnement : étiquette d'adresse `environment` (`live-partner`, `sandbox-partner`) dans
  l'adresse de base `https://api.swan.io/{environment}` ; le bac à sable n'est pas reporté.
* Moyens : identifiants du client dans le corps, PKCE non demandé (non documenté), portées
  `openid offline` par défaut et `idverified` offerte, aucune portée par opération ; en-tête
  d'incarnation `x-swan-user-id` non repris (reporté).
* Unions de mutation (104) : seul le membre de succès est sélectionné, la sortie pointe son
  champ ; un rejet donne `CONNECT_RESPONSE_INVALID`, sans son motif. Succès à plusieurs champs
  (14) : champ choisi par `[graphql.results]`, les autres non rendus. Champ de succès nul (9) :
  rendu, c'est un succès. `updateAccountSettings` (deux succès sans champ commun) exclue.
* Consentement : 48 mutations rendent `consentUrl`, directement ou par l'état de l'objet rendu
  (fragments des implémentations en attente de consentement) ; toutes sensibles ;
  `grantConsentWithServerSignature` exclue.
* Exclusions : parcours sans jeton (15), « Internal Beta » (4), « Coming soon » (9),
  `verifyBeneficiary`, téléversements par adresse signée (4), numéros et code des cartes (4),
  webhooks à secret en entrée (3), dépréciées (8).
* Champs jamais sélectionnés : secrets d'un abonnement de webhook et d'une intention de
  paiement, données de provisionnement d'une carte, identifiant déprécié ; champs de même nom et
  d'autre forme entre fragments écartés par le générateur (règle de fusion de GraphQL).
* Listes : arêtes `{ cursor, node }` (Swan n'a pas `nodes`), connexions imbriquées non
  sélectionnées ; listes sans requête racine reportées.
* Entrées : scalaires du schéma en texte, pays en texte ordinaire (codes alpha-3).
* Débit : 5 appels par seconde par connexion, par prudence (non publié). Webhooks : réception
  reportée (secret partagé `x-swan-secret`).
* Générateur : `[graphql] union_results`, `rejections`, `edge_nodes`, `implementations`,
  `expand`, `omit_fields`, `[graphql.results]`, `[graphql.scalars]`, fusion des champs entre
  fragments, étiquette d'adresse du chemin résolue dans les cas (`[cases] config`) ; essais dans `scripts/connect/tests/test_graphql.py` ; génération des seize
  connecteurs dont la description est au dépôt identique.
* Trois cas écrits à la main (deux rejets, un champ de succès nul) ; glossaire : section
  `[banque]`.

Aucun format déclaré, moyen d'authentification, table, fonction publique, code d'erreur ni
primitive nouveaux. Détail et décisions : README, « Connecteurs du lot C6 bis ».

### 8.1 terdecies. Lot C7 : BTP, ERP et comptabilité (exécuté en partie ; décisions hors plan validées par le CTO le 2026-12-23 (délégation))

Lot du programme France (§8.2). Il reste dans la chaîne existante : descriptions OpenAPI lues
sans compte, générateur, moyens d'authentification déjà offerts (`oauth2_code`,
`oauth2_client_credentials`), aucune table, fonction publique, code d'erreur, droit, format
déclaré, règle du Core, primitive cryptographique ni dépendance nouveaux. Aucun compte n'est
créé et aucune API n'est appelée avec une clé : les essais réels viennent à l'étape finale (§9).

* Connecteurs livrés : `procore` (575 opérations du cœur d'un chantier dans 14 services, sur
  3 463 décrites : périmètre `[scope]` par étiquettes) et `inqom` (69 opérations des chemins
  `/v1` et `/provisioning` dans 7 services). Descriptions sans licence, non recopiées.
* Fonctions de `lyxal_core` réutilisées : celles des pipelines d'entrée générés (`integer`,
  `number`, `required_string`, `enum`, `date_string`, `iso8601`, `email`, `siren`,
  `country_code_iso2`, tableaux et objets) ; aucune règle manquante signalée. La règle `phone`
  (E.164) n'est pas posée sur les téléphones en saisie libre des deux fournisseurs
  (`[inputs] plain`).
* Générateur : `tag` d'une règle `[[scope.rules]]` (API rangée par étiquettes) et
  `[inputs] open_values` (liste de valeurs déclarée non reprise pour les propriétés nommées :
  la « liste » d'une unité de mesure de Procore est une phrase) ; essais dans
  `scripts/connect/tests/test_generate.py` ; génération des autres connecteurs identique.
* Catégorie nouvelle `construction` ; glossaire : section `[chantier]`.
* Reportés avec leur raison (`ROADMAP.md`, « Compléments du lot C7 ») : reste de Procore,
  Fieldwire (suite des listes dans des en-têtes de réponse : style à ajouter), Dolibarr
  (opérations déclarées en destination choisie), noCRM.io, PlanRadar, MyUnisoft, Finalcad,
  Archireport, Divalto, Cegid, EBP, EBP Bâtiment, Sage, Odoo.

Possibilités SurrealDB évaluées : sans objet (aucun schéma, fonction, événement ni index
touché ; paquets déclarés lus par les fonctions existantes). Détail et décisions à valider :
README, « Connecteurs du lot C7 » et « Décisions prises au lot C7 ».

### 8.1 quaterdecies. Lot C7 bis : commerce et logistique (exécuté en partie ; décisions hors plan validées par le CTO le 2026-12-23 (délégation))

Lot du programme France (§8.2). Il reste dans la chaîne existante : descriptions OpenAPI lues
sans compte, générateur, moyens d'authentification déjà offerts (`oauth2_client_credentials`,
`basic`), aucune table, fonction publique, code d'erreur, droit, format déclaré, règle du Core,
primitive cryptographique ni dépendance nouveaux. Aucun compte n'est créé et aucune API n'est
appelée avec une clé : les essais réels viennent à l'étape finale (§9).

* Connecteurs livrés : `sendcloud` (119 opérations de l'API v3 dans 16 services, déclencheur
  `events` vérifié en `hmac`), `boxtal` (8 opérations de l'API v3 dans 2 services) et
  `weezevent` (122 opérations de WeezTicket, WeezAccess et WeezPay dans 6 services, dont l'essai
  `service_check` écrit à la main). Descriptions de Sendcloud et de Weezevent sous licence
  Apache 2.0, recopiées ; celle de Boxtal sans licence, non recopiée.
* Fonctions de `lyxal_core` réutilisées : celles des pipelines d'entrée générés (`integer`,
  `number`, `required_string`, `enum`, `enum_any`, `boolean`, `iso8601`, `email`,
  `country_code_iso2`, `currency_code`, tableaux et objets). Règle manquante déjà signalée,
  non ajoutée : UUID en texte (remplacé par `regex`). La règle `phone` (E.164) n'est pas posée
  sur les téléphones en saisie libre (`[inputs] plain`).
* Générateur : en-tête `Authorization: Basic` attendu dans les cas d'un moyen `basic`
  (identifiant et mot de passe fictifs), connexion du banc de rejeu ouverte avec eux
  (`tests/it/execute.rs`) ; types déclarés ensemble dont un scalaire (`type: [string, object]`)
  contrôlés par `allowed_types`, `null` sans guillemets lu comme `"null"` ; réglage
  `[inputs] merge_alternatives` (partie d'un `allOf` en `oneOf` d'objets : propriétés de toutes
  les formes admises) ; essais dans `scripts/connect/tests/test_generate.py` ; génération des
  autres connecteurs identique.
* Catégories nouvelles `logistics` et `events` ; glossaire : section `[expedition]`.
* Besoin cryptographique signalé, aucune implémentation : vérification des webhooks de
  Weezevent par PBKDF2-HMAC-SHA256 (absente de `lyxal_crypto`).
* Reportés avec leur raison (`ROADMAP.md`, « Compléments du lot C7 bis ») : Ankorstore (livré
  au lot C7 septies, §17.30), Mirakl, Mondial Relay, Chronopost, PrestaShop,
  Cdiscount, WiziShop, leboncoin (pro), Hiboutik, Lightspeed, Zelty, Zenchef.

Possibilités SurrealDB évaluées : sans objet (aucun schéma, fonction, événement ni index
touché ; paquets déclarés lus par les fonctions existantes). Détail et décisions à valider :
README, « Connecteurs du lot C7 bis » et « Décisions prises au lot C7 bis ».

### 8.2. Lots C (≈ 15 connecteurs par lot)

Ordre : **intérêt pour la France, puis demande** (inventaire, colonne « Lot »). Un connecteur de
famille compte pour plusieurs places selon son nombre de services. Le classement est un indicateur
calculé, relu avant chaque lot (services disparus, API fermées, doublons).

| Lots | Contenu |
| :--- | :--- |
| **C1** | PayFit, plateformes agréées (norme AFNOR XP Z12-013), Lucca, Chorus Pro, Yousign, annuaire du portail public de facturation, Dropcontact, Cegid, EBP, Odoo, Sage (France), noCRM.io, Sellsy, Procore, INSEE Sirene |
| **C2** | La Poste (Colissimo, suivi), Silae, Ringover, API Recherche d'entreprises, API Adresse, Axonaut, Factorial, Sendcloud, HelloAsso, Pappers, Dolibarr, VosFactures, Evoliz, Weezevent, Sarbacane |
| **C3** | Plezi, SumUp, Abby, Bridge, Diabolocom, Fieldwire, IONOS, Mangopay, Mirakl, PrestaShop, Societe.com, Spendesk, Tiime, WiziShop, ADEME (DPE, RGE) |
| **C4** | Alma, Ankorstore, API Carto IGN, Boxtal, Didomi, Divalto, Docage, Docoon, EBP Bâtiment, Esker, Finalcad, Fintecture, France Travail, Gandi, Generix |
| **C5** | Hiboutik, HiPay, iAdvize, Infomaniak, Iopole, iPaidThat, Lemonway, Lex Persona, Lightspeed, Lyra (PayZen, Systempay), Mondial Relay, Météo-France, Oodrive Sign, OVHcloud, PayPlug |
| **C6** | PlanRadar, Powens, Shine, Stancer, Swan, Treezor, Universign, Welcome to the Jungle, Agicap, Axeptio, Cdiscount, Chronopost, Combo, Contralia, Edenred |
| **C7** | Expensya, Inqom, Kaspr, leboncoin, Libeo, Monext, MyUnisoft, N2F, Scaleway, Skello, Swile, URSSAF (tierce déclaration), Zelty, Zenchef, Telegram |
| **C8** | Airtable, Mailchimp, Trello, ClickUp, Discord, QuickBooks, Calendly, Typeform, Asana, monday.com, Zoom, Todoist, Webflow, ActiveCampaign, Jotform |
| **C9** | LinkedIn, Twilio, Zendesk, Acuity Scheduling, MailerLite, WooCommerce, famille Zoho (25 services : CRM, Books, Desk, Invoice, Mail, Campaigns, Recruit, People…) |
| **C10** | Linear, Intercom, BambooHR, SendGrid, SurveyMonkey, Harvest, Box, Mailgun, Chargebee, Bitly, Customer.io, Lemlist, Copper, Mailjet, Databricks |
| **C11** | Freshservice, PostHog, Hunter, Mattermost, Okta, Baserow, Discourse, Grist, Figma, Pipedrive, NocoDB, Tally, Salesforce, Klaviyo, Fathom |
| **C12** | Smartsheet, PandaDoc, Xero, DocuSign, Constant Contact, WordPress, Netlify, Eventbrite, RingCentral, PDF.co, beehiiv, Cal.com, TickTick, Attio, Wufoo |
| **C13** | Clockify, Apify, PayPal, GetResponse, Gumroad, Formstack, EmailOctopus, Help Scout, Vimeo, Streak, SignNow, CloudConvert, Omnisend, Pinterest, VideoAsk |
| **C14** | Teamwork, NetSuite, BigCommerce, YouCanBookMe, Resend, PDFMonkey, Demio, Aircall, Wrike, Canva, Ashby, ZeroBounce, Productboard, Cloudinary, Gorgias |
| **C15** | Telnyx, Parseur, Zendesk Sell, Gong, Affinity, Sendy, Missive, Crisp, Agile CRM, NeverBounce, FreeAgent, Invoice Ninja, Beamer, Wistia, Mollie |
| **C16** | Mautic, Workable, Canny, Tapfiliate, Readwise, Kustomer, Mixpanel, PhantomBuster, ServiceNow, Onfleet, Datadog, Tableau, Salesloft, Elastic Email, Everhour |
| **C17** | Clearout, Vero, Sage Intacct, Gravity Forms, Square, Manychat, Circle, Supabase, Close, Postmark, CallRail, familles Atlassian (Jira, Confluence, Bitbucket…) et Meta (Pages, Lead Ads, Instagram, Messenger, Conversions), Metabase |
| **C18** | Segment, Paddle, TidyCal, ShipStation, Connecteam, Campaign Monitor, OnceHub, Instantly, Kommo, Paperform, eBay, Trustpilot, Dialpad, famille AWS (S3, SES, SNS, SQS, Lambda, Selling Partner…) |
| **C19 à C29** | Fin de l'intérêt « fort » (≈ 165 connecteurs : Front, Holded, Personio, Dropbox Sign, Greenhouse, Fortnox, Deel, Braintree, Brex, GoCardless…) |
| **C30 à C122** | Intérêt « moyen » (≈ 1 440 services) |
| **C123 à C153** | Intérêt « faible » (≈ 450 services : IA, outils de développement, objets connectés…) |
| **Longue traîne** | 5 221 services d'une seule plateforme : à la demande d'un client ou d'un module, générés depuis la spécification du service |

Services sans connecteur possible aujourd'hui (27, « sans API publique ») : suivis dans
l'inventaire ; « hors modèle HTTP » : EBICS (banques), dépôt DSN (net-entreprises) — décision du
CTO (§15 point 12).

## 9. Étape finale : essais réels

Après le dernier lot (décision du CTO). Par connecteur : parcours d'autorisation complet,
renouvellement, révocation, essai et « qui suis-je », une lecture et une écriture par service,
pagination, débit, webhook réel (signature, poignée de main, cycle de vie), interrogation réelle,
suppression d'une connexion avec ses abonnements. Comptes d'essai à créer (gratuits sauf mention) :

| Connecteur | Compte d'essai |
| :--- | :--- |
| `google` | Projet Google Cloud en mode « test » ; domaine Google Workspace d'essai (compte de service et délégation à l'échelle du domaine) |
| `microsoft` | Locataire Microsoft Entra de développement (programme Microsoft 365 Developer ou locataire d'essai) ; application à permissions déléguées et d'application |
| `slack` | Espace Slack d'essai ; application Slack |
| `stripe` | Compte Stripe en mode test ; Stripe CLI pour les événements |
| `http` | Serveur d'essai Lyxal (OAuth 2.0 local) |
| `qonto` | Portail développeur Qonto, bac à sable (OneLogin du bac à sable) |
| `pennylane` | Entreprise de démonstration Pennylane ; application partenaire (OAuth) |
| `hubspot` | Compte développeur HubSpot, portail de test, application publique |
| `brevo` | Compte Brevo gratuit |
| `notion` | Espace Notion gratuit ; intégration publique et interne |
| `github` | Organisation GitHub d'essai ; application OAuth ; application GitHub |
| `shopify` | Compte partenaire Shopify ; boutique de développement |
| `whatsapp` | Application Meta (Business) ; numéro de test de la plateforme Cloud |
| `dropbox` | Compte Dropbox Basic ; application (accès complet et dossier d'application) ; équipe d'essai (Dropbox Business, payante ou essai) |
| Lots C | Un compte par connecteur, listé dans `connectors/<id>/generate.toml` (`test_account`) au moment du lot ; compte de bac à sable du service quand il existe (Mollie, PayPal, GoCardless, Sumup, Lyra, Mangopay, Lemonway, Swan, Treezor, Bridge, Powens, Chorus Pro « qualification », La Poste, Sendcloud, DocuSign, Yousign…) ; sinon compte gratuit ou d'essai, ou compte payant soumis au CTO |

Le CTO fournit ou approuve chaque compte ; aucun secret n'entre dans le dépôt (règle actuelle des
cas enregistrés).

## 10. Bilan de réutilisation (`AGENTS.md` §3, §5.7)

### 10.1. Fonctions de `lyxal_core` réutilisées

| Besoin | Fonctions |
| :--- | :--- |
| Entrées des fonctions publiques nouvelles | `fn::validation_object_execute`, `fn::sanitize_object_execute` ; `fn::validation_fields_execute` pour `fn::connect_operation_search` et `fn::connect_usage_flush` |
| Entrées des opérations (schémas générés) | moteur du Core et ses règles : `required_string`, `optional_string`, `regex`, `email`, `http_url`, `uuid`, `iso8601`, `datetime_string`, `date_string`, `integer`, `number`, `boolean`, `enum`, `array_of_strings`, `array_objects`, `array_length`, `object`, `max_serialized_length`, `base64`, `ip`, `iban`, `bic`, `siren`, `siret`, `vat_number_fr`, `phone`, `currency_code`, `country_code_iso2`, `locale`, `timezone` |
| Étiquettes d'adresse (§4.9) | `fn::validation_dns_name`, `fn::validation_hostname`, `fn::validation_enum`, `fn::validation_uuid` |
| Points d'arrivée, rotation | `fn::validation_record`, `fn::validation_integer_range`, `fn::validation_duration` |
| Journal | `fn::security_audit_entry`, `fn::security_redact_object` |
| Empreintes | `fn::security_hash_object`, `fn::security_hash_sha256` |
| Pagination des listes | `fn::utils_collection_paginate` |

### 10.2. Fonctions nouvelles de `lyxal_connect`

Publiques (`$params: object`, `fn::result_ok` / `fn::error_result`, `COMMENT`, écriture vérifiée) :
`fn::connect_package_list`, `fn::connect_operation_search`, `fn::connect_webhook_url_reveal`,
`fn::connect_webhook_rotate_begin`, `fn::connect_trigger_update`, `fn::connect_usage_list`.

Session système ou `connect.worker` : `fn::connect_package_register`,
`fn::connect_operation_register`, `fn::connect_webhook_rotate_finish`,
`fn::connect_remote_cleanup_due`, `fn::connect_remote_cleanup_claim`, `fn::connect_remote_cleanup_record`, `fn::connect_usage_flush`.

Pures, sous l'accès `lyxal_connect_runner` : `fn::connect_declared_request`,
`fn::connect_declared_response` (et leurs aides internes par style).

Réécrites : `fn::connect_definition_check` (en-tête seul), `fn::connect_definition_register`
(services, paquet), `fn::connect_definition_enable` (installation à l'activation),
`fn::connect_definition_search` (libellés du paquet), `fn::connect_webhook_create` (rotation,
schéma `hmac`), `fn::connect_connection_create` (étiquettes d'adresse, compte de service, connexion
d'application).

### 10.3. Besoins du Core signalés (non ajoutés)

* `fn::validation_vat_number_eu` (numéro de TVA intracommunautaire, tout pays de l'UE) : factures
  et clients des connecteurs de facturation ; seul `vat_number_fr` existe.
* Identifiant de routage de la facturation électronique (SIREN, SIRET ou code de routage, format
  de l'annuaire du portail public) : si la norme AFNOR est retenue (§15 point 7).

Aucun autre manque trouvé pour la conversion des schémas OpenAPI.

### 10.4. Besoins de `lyxal_crypto` signalés (aucune implémentation avant validation)

| Besoin | Services concernés | Recommandation |
| :--- | :--- | :--- |
| Vérification **ES256** (ECDSA P-256), aujourd'hui signature seulement | SendGrid (webhooks signés), Plaid, poussée Google par jeton OIDC (avec L26) | **à ajouter** au lot C10 (SendGrid) |
| **HMAC-SHA512** (signature et vérification) | Paystack (webhooks), quelques banques et places de marché | à ajouter quand un lot l'exige (C38) |
| Import **JWK** (`RsaPublicKey::from_jwk`, L26) et clés EC | webhooks signés en JWT (Plaid, poussée Google) | avec ES256 |
| Signature **HMAC-SHA1** (aujourd'hui vérification seulement) | OAuth 1.0a (anciennes API : X v1.1, WooCommerce sans HTTPS) | **non** : OAuth 2.0 ou clé disponible partout dans l'inventaire prioritaire |
| **Certificat client TLS** (mTLS) | DSP2 (QSealC), EBICS, certaines API publiques | décision du CTO avec le point EBICS (§15 point 12) |
| Déchiffrement **RSA-OAEP** | notifications « riches » de Microsoft | reporté (inchangé) |
| Clé PKCS#8 **chiffrée** | fichier de configuration JWT de Box | **non** : demander la clé déchiffrée à la connexion |
| Import d'une clé RSA **PKCS#1** (`RsaSigningKey::import_pkcs1`, `aws-lc-rs` `RsaKeyPair::from_der`) | applications GitHub (la clé téléchargée est en PKCS#1) | **réalisé** (validé par le CTO le 2026-12-05) : clé PKCS#8 ou PKCS#1 acceptée par `Connections::create_app_installation`, rangée en PKCS#8 |
| **SHA-1** (empreinte) | signature v1 d'OVHcloud | **non** : OAuth 2.0 de l'API v2 d'OVHcloud |

AWS SigV4 et JWT RS256 (comptes de service, applications GitHub) n'ont besoin d'aucune primitive
nouvelle (`sign_external_hmac_sha256`, `sha256`, `RsaSigningKey::sign_rs256`).

Lot M (§17, soumis) : la signature HTTP de Fintecture n'a besoin d'aucune primitive nouvelle
(§17.4.4) ; le certificat client TLS et la signature HMAC-SHA1 d'OAuth 1.0a sont détaillés au
§17.8 (surface exacte, risques, recommandation), toujours sans implémentation avant validation.

## 11. Codes d'erreur nouveaux (`error/<thème>/`, `fr` et `en`, rejouables)

| Code | Thème | Sens |
| :--- | :--- | :--- |
| `CONNECT_PACKAGE_NOT_FOUND` | catalogue | Paquet inconnu |
| `CONNECT_PACKAGE_INVALID` | publication | Paquet refusé par le contrôle (fichier, champ, règle) |
| `CONNECT_DEFINITION_INSTALL_REQUIRED` | catalogue | Connecteur permis mais pas encore installé : l'hôte l'installe |
| `CONNECT_OPERATION_DECLARATION_INVALID` | publication | Déclaration HTTP d'une opération refusée (liaison, style, corps) |
| `CONNECT_ADDRESS_LABEL_INVALID` | connexions | Étiquette d'adresse absente ou refusée (§4.9) |
| `CONNECT_TENANT_REQUIRED` | applications | Locataire manquant pour un point de jeton propre au locataire |
| `CONNECT_SERVICE_ACCOUNT_INVALID` | autorisation | Clé de compte de service mal formée |
| `CONNECT_WEBHOOK_ROTATION_IN_PROGRESS` | webhooks | Rotation déjà en cours sur ce point d'arrivée |
| `CONNECT_WEBHOOK_URL_UNAVAILABLE` | webhooks | Clé de l'adresse illisible dans le coffre-fort |
| `CONNECT_HANDSHAKE_INVALID` | webhooks | Poignée de main `GET` refusée (jeton de vérification faux) |
| `CONNECT_CLEANUP_EXHAUSTED` | webhooks | Suppression chez le fournisseur abandonnée après les reprises |

Les codes de la liste fermée des réponses (`CONNECT_REMOTE_*`, `CONNECT_RESPONSE_INVALID`,
`CONNECT_INPUT_INVALID`, `CONNECT_SCOPE_MISSING`, `CONNECT_POLL_CURSOR_INVALID`) sont inchangés.

## 12. Types Rust (`XxxParams` / `XxxResult`, `#[derive(SurrealValue)]`)

| Opération | Params | Result |
| :--- | :--- | :--- |
| Enregistrer un paquet (release) | `PackageRegisterParams { connector, version, fingerprint, header, operations, files_compressed, origin }` | `PackageRegisterResult { action }` (`registered`, `unchanged`, `keep_newer`) |
| Lister les paquets | `PackageListParams { tenant, category, query, installed, cursor, limit }` | `PackageListResult { items: Vec<PackageSummary>, next }` |
| Installer à l'activation | `PackageInstallParams { connector, major }` | `PackageInstallResult { version, action, operations }` |
| Enregistrer une opération | `OperationRegisterParams { token, connector, version, operation: DeclaredOperation }` | `OperationRegisterResult { id }` |
| Chercher une opération | `OperationSearchParams { tenant, query, category, connector, service, language, limit }` | `OperationSearchResult { items: Vec<OperationHit> }` |
| Réafficher une adresse | `WebhookUrlRevealParams { tenant, endpoint }` | `WebhookUrlRevealResult { url }` (rendue par l'hôte, jamais par SurrealQL) |
| Faire tourner un secret | `WebhookRotateParams { tenant, endpoint, overlap_seconds }` | `WebhookRotateResult { previous_valid_until, secret: Option<SecretString> }` |
| Modifier un abonnement d'interrogation | `TriggerUpdateParams { tenant, subscription, interval_seconds }` | `TriggerUpdateResult { next_poll_at }` |
| Reprendre une suppression | `RemoteCleanupDueParams { limit }` / `RemoteCleanupRecordParams { cleanup, outcome, code }` | `RemoteCleanupDueResult { items }` / `RemoteCleanupRecordResult { state }` |
| Compteurs | `UsageFlushParams { node, rows: Vec<UsageRow> }` / `UsageListParams { tenant, from, to, connector, group_by }` | `UsageFlushResult { written }` / `UsageListResult { rows }` |
| Compte de service | `ServiceAccountConnectionParams { tenant, connector, key_json: SecretString, subject, scopes, visibility }` | `ConnectionCreateResult` (existant) |

Structures internes (`pub(crate)`, jamais `Serialize`) : `DeclaredOperation`, `HttpDeclaration`,
`PaginationStyle`, `ErrorStyle`, `AddressTemplate`, `HmacScheme`. Wrappers 1-ligne
`store.call_fn(...)` (`ConnectStore`).

## 13. Découpage en PR et estimation

| Étape | PR | Contenu | Estimation |
| :--- | :-: | :--- | :--- |
| Lot A | A1 | Format à grande échelle (§5.1) | grande (≈ 3 semaines) |
| | A1 bis | Performance du catalogue à l'échelle (§5.1 bis) | petite |
| | A2 | Adresses paramétrées, Microsoft `client_credentials`, HTTP générique OAuth | moyenne |
| | A3 | Compte de service Google | petite |
| | A4 | Points d'arrivée : adresse, rotation, schéma `hmac`, poignées de main, abonnements du lot B | moyenne |
| | A5 | Interrogation Graph, Stripe, Drive ; reprise des suppressions | moyenne |
| | A6 | Compteurs d'utilisation | petite |
| | A7 | Schémas d'authentification du catalogue (GitHub App, clé composée, SigV4) — **faite** (§5.7 bis) ; OAuth 1.0a et certificat client TLS reportés | moyenne |
| Chaîne | G1 | Générateur OpenAPI, cas générés, rapport, relecture outillée — **faite** (§6.1 bis) | grande |
| | G2 | GraphQL, Discovery, Stone — **faite** (§6.1 ter) | moyenne |
| | G3 | Suivi des spécifications, documentation — **faite** (§6.4 bis) | petite |
| Lot B | B1 | GitHub, Notion, Dropbox | grande (≈ 1 600 opérations) |
| | B2 | HubSpot, Brevo, WhatsApp Business | grande (≈ 1 860) |
| | B3 | Qonto, Pennylane, Shopify — **faite** (§7.13) | grande (≈ 1 210) |
| V1 | V1a à V1d | Stripe, Slack, Google, Microsoft complets ; Slack (V1-2) — **faite** (§8.1 ter) | grandes |
| Lots C | C1 à C153 | ≈ 15 connecteurs chacun | 2 à 5 jours par lot avec la chaîne (relecture comprise) |
| Lot M | M1 à M3, F1, F2 | Moyens d'authentification manquants et formats (§17.12) — **validé en partie le 2026-12-22 (délégation) : M3 validée par le CTO le 2026-12-23 ; certificat client TLS : pas maintenant ; OAuth 1.0a : non** | petites à moyennes |
| Essais réels | R | Comptes du §9, par vagues | après le dernier lot |

Ordre de grandeur : socle et chaîne ≈ 3 mois ; lot B et V1 ≈ 1 mois ; lots C à deux par semaine
≈ 18 mois (C1 à C29, l'intérêt fort, en ≈ 4 mois). Les lots se parallélisent entre agents une fois
la chaîne stable ; la relecture humaine des points 1, 2 et 4 du §6.3 fixe le débit réel.

## 14. Risques

| Risque | Parade |
| :--- | :--- |
| Qualité inégale des spécifications (portées absentes, schémas faux, exemples manquants) | Relecture §6.3 ; cas enregistrés à deux chemins de calcul ; essais réels à la fin |
| Fonctions déclarées du module : un défaut touche tout le catalogue | Banc exhaustif ; version de la déclaration notée dans chaque appel ; correctif par release |
| Coût de relecture humaine qui freine le débit | Agent en première relecture ; liste de contrôle fermée ; points automatisés refusés par la CI |
| Services français sans spécification ni bac à sable | Écrits depuis la documentation ; accès demandés aux éditeurs ; « sans API publique » suivis |
| Écritures sensibles (virements, paiements) | Portées distinctes, marquées, désactivables par organisation (§15 point 10) |
| Changements d'API fréquents | Suivi des spécifications (G3), versions, publication à chaud |
| Taille de la base et des réponses de recherche | Mesures du §3 refaites à chaque palier (100, 500, 1 000 connecteurs) |
| Licences des spécifications | Lue et notée par connecteur (§6.3 point 7) |
| Essais réels tardifs (tout à la fin) | Faux fournisseurs et cas générés ; essais réels anticipés possibles pour un connecteur qui le demande (§15 point 13) |

## 15. Points soumis au CTO (avec recommandation)

> **Tout est validé par le CTO (2026-12-01) selon les recommandations ci-dessous** : points 1 à 14
> et décisions L33 à L46.

1. **Opérations déclarées** (L33) — **Recommandé : oui.** Sans elles, ≈ 100 000 fonctions et un
   contrôle qui ne tient pas l'échelle.
2. **Données en JSON contrôlé par Rust au lieu de la fonction `…_definition()`** (L35) —
   **Recommandé : oui** ; c'est une modification de L8.
3. **Catalogue publié, installation à l'activation** (L36) — **Recommandé : oui** ; rien
   d'installé au démarrage.
4. **Jeton gardé jusqu'à la fin des reprises de suppression chez le fournisseur** (§5.5), au lieu
   de la révocation immédiate décidée en PR 5 — **Recommandé : oui, 7 jours au plus**, sinon la
   reprise est impossible (aucune identité pour appeler le fournisseur).
5. **Libellés dans le paquet** (L39) plutôt qu'en clés `lyxal_i18n` — **Recommandé : oui**, nom et
   description du connecteur gardés en clés.
6. **Compte de service Google : une connexion par utilisateur délégué**, ou un champ `act_as` à
   chaque appel — **Recommandé : une connexion par utilisateur délégué** (droits et journal
   lisibles) ; `act_as` plus tard si l'automatisation le demande.
7. **Connecteur générique des plateformes agréées sur la norme AFNOR XP Z12-013** — **Recommandé :
   oui en C1**, après lecture de la norme (non publique gratuitement : achat à prévoir) ; sinon
   connecteurs propres des plateformes les plus utilisées (Pennylane, Qonto, Sage, Cegid).
8. **Familles** (un connecteur Google, Microsoft, Zoho, AWS, Meta, Atlassian avec des services) —
   **Recommandé : oui** (une application OAuth, une connexion, portées progressives).
9. **WhatsApp : inscription intégrée de Meta (Lyxal fournisseur de solutions)** ou jeton
   d'utilisateur système saisi par l'organisation — **Recommandé : jeton saisi en lot B**,
   inscription intégrée plus tard (statut de fournisseur de solutions à obtenir chez Meta).
10. **Écritures sensibles** (virements Qonto, paiements, suppressions massives) : incluses dans les
    connecteurs, derrière des portées distinctes et un réglage par organisation qui les désactive
    par défaut — **Recommandé : oui** ; les virements soumis à l'authentification forte restent
    hors connecteur.
11. **Fichiers de plus de 4 Mio** (téléchargements Dropbox, Drive, opérations en masse de Shopify) :
    flux vers `lyxal_storage` — **Recommandé : PR dédiée après le lot B**, avant les lots C de
    stockage.
12. **Protocoles hors HTTP** (EBICS des banques, dépôt DSN, SFTP, bases de données, IMAP) —
    **Recommandé : hors de `lyxal_connect`** ; EBICS et DSN à étudier dans un plan propre (certificat
    client TLS à ajouter à `lyxal_crypto` si retenu).
13. **Essais réels anticipés** pour un connecteur dont un client a besoin avant la fin du
    catalogue — **Recommandé : permis au cas par cas**, sans changer l'étape finale.
14. **Crypto** (§10.4) : vérification ES256 et import JWK — **Recommandé : à ajouter avant le lot
    C10** ; HMAC-SHA512 quand un lot l'exige ; le reste non.

## 16. Ce qui n'a pas pu être vérifié

* Rien n'a été compilé ; mesures faites par le point HTTP `/sql` du binaire `surreal` (pas par le
  SDK Rust ni le moteur embarqué), en compilation officielle du serveur, sur 4 cœurs.
* Limite des messages WebSocket du SDK Rust : non mesurée.
* Recherche sur 50 000 opérations : textes synthétiques de 15 mots, vocabulaire réduit.
* Documentations des services français : une partie non joignable depuis l'environnement (« nj » de
  l'inventaire) ; OpenAPI de Qonto et Pennylane non obtenues ; signatures des webhooks de Qonto et
  Pennylane non lues.
* Norme AFNOR XP Z12-013 : existence et contenu à confirmer (document payant).
* Spécification Shopify : comptée par le plan du site, pas par introspection ; HubSpot : versions
  stables ou dernières, sans dédoublonnage entre versions.
* Classement des lots : indicateur calculé (présence, popularité Zapier, catégories), relu pour les
  services nommés seulement.
* Windmill et Airbyte non inventoriés.

## 17. Lot M — moyens d'authentification manquants (validé en partie, voir §17.13)

> **État : validé en partie (§17.13), PR M1, CM1, M2, CM2, F1, F2, M3 et CM3 réalisées (CM3 : §17.23, décisions hors plan validées par le CTO le 2026-12-23 (délégation) ; M3 : §17.22, décisions hors plan validées par le CTO le 2026-12-23 (délégation) ; F2 : §17.21, décisions hors plan validées par le CTO le 2026-12-23 (délégation) ; CM1 : §17.17, décisions hors plan validées par le CTO le 2026-12-22 (délégation) ; M2 : §17.18, décisions hors plan validées par le CTO le 2026-12-23 (délégation) ; CM2 : §17.19, décisions hors plan validées par le CTO le 2026-12-23 (délégation) ; F1 : §17.20, décisions hors plan validées par le CTO le 2026-12-23 (délégation)).** Le gabarit de l'en-tête du jeton
> (**L47**) et le moyen « session » (**L48**) sont écrits et décrits par le `README.md`
> (« Jeton de session et gabarit de l'en-tête du jeton (lot M1) ») ; les écarts sont au §17.16,
> validés par le CTO le 2026-12-22 (délégation) ; les en-têtes secrets joints à un jeton (**L49**) sont écrits et décrits
> par le `README.md` (« En-têtes secrets joints à un jeton (lot M2) ») ; les connecteurs `chorus_pro` et `bridge` sont écrits et décrits
> par le `README.md` (« Connecteurs Chorus Pro et Bridge (lot CM2) ») ; les formats hors authentification (**L51**) sont écrits et décrits
> par le `README.md` (« Formats hors authentification (lot F1) ») ; le membre rendu d'une union GraphQL est écrit et décrit
> par le `README.md` (« Membre rendu d'une union GraphQL (lot F2) »). La signature HTTP de chaque requête
> (**L50**, validée par le CTO le 2026-12-23, points 5 et 6 du §17.13) est écrite et décrite par le
> `README.md` (« Signature HTTP des requêtes (lot M3) »), sans primitive nouvelle dans
> `lyxal_crypto`. Le connecteur `fintecture` (CM3) est écrit et décrit par le `README.md`
> (« Connecteur Fintecture (lot CM3) ») ; ses décisions hors plan sont au §17.23, validées par
> le CTO le 2026-12-23 (délégation). Les PR du groupe A sont toutes réalisées. Les deux besoins du groupe B
> (§17.8), **besoins cryptographiques signalés** (`lyxal_standards_and_checklist.md` §11.3),
> sont décidés par le CTO le 2026-12-23 : certificat client TLS « pas maintenant », OAuth 1.0a
> « non » ; aucune implémentation.

Touche, une fois validé : `crates/lyxal_outbound` (mécanismes sans état), `crates/lyxal_connect`
(format du paquet, contrôle, exécution, SurrealQL, essais), `apps/lyxal-server` (routes des
connexions et des applications), `scripts/connect/generate.py` (réglages `[auth]`). Signalé, hors
de ces modules : `lyxal_crypto` et la règle §11.3 n° 10 (groupe B seulement). `lyxal_booking/`
n'est pas touché.

Méthode : lecture du code (`lyxal_outbound/src/auth/`, `lyxal_outbound/src/client.rs`,
`lyxal_connect/src/{schemes,composite,credentials,client,tokens,connections}.rs`,
`src/package/format.rs`, `src/webhook/verify.rs`, `functions/connect_connection.surql`,
`functions/connect_declared.surql`, `schema/03_connect_app.surql`,
`schema/04_connect_connection.surql`), du contrat `crates/lyxal_crypto/API_CONTRACT.md`, des
reports des lots C1 à C6 bis (`ROADMAP.md`, `README.md`, `CATALOGUE_INVENTAIRE.md`) ; lecture des
pages publiques des services (§17.2), sans compte créé, sans description recopiée. Rien n'a été
compilé ni exécuté ; aucun appel n'a été fait chez un fournisseur.

### 17.1. Résumé

1. **Quatre briques sans primitive cryptographique nouvelle (groupe A)** débloquent sept
   services : gabarit de l'en-tête du jeton (Alma), moyen « session » (Evoliz, INPI RNE, et la
   base des plans DSN et DPAE), en-têtes secrets joints à un jeton (Chorus Pro, Bridge),
   signature HTTP de chaque requête (Fintecture, faisable avec `RsaSigningKey::sign_rs256` et
   `sha256` tels qu'ils sont).
2. **Deux besoins exigent une décision sur `lyxal_crypto` (groupe B)** : certificat client TLS
   (Treezor) et signature HMAC-SHA1 (OAuth 1.0a). Recommandation : **ne faire ni l'un ni
   l'autre maintenant** (§17.8).
3. **Un seul des besoins est déjà presque couvert** : l'en-tête d'Alma passe le contrôle des
   gabarits de `composite_key`, mais ce moyen exige deux parties au moins (§17.3).
4. **Hors authentification** (§17.9) : la signature `x-ha-signature` de HelloAsso est **déjà
   couverte** par la vérification `hmac` ; Svix, la pagination par total et la fin par page vide
   sont de petits ajouts de format ; la lecture d'une union GraphQL (Swan) demande de régénérer
   le connecteur et peut attendre.
5. **Découpage** (§17.12) : cinq PR de socle dans l'ordre M1 (session et gabarit du jeton), M2
   (en-têtes secrets joints), F1 (formats), M3 (signature HTTP), F2 (union GraphQL), chacune
   suivie de la PR des connecteurs qu'elle débloque.

### 17.2. Besoins vérifiés sur la documentation publique

Pages lues le 2026-12-22 (aucun compte, aucune description recopiée ; les exemples de ce plan
utilisent le connecteur d'essai et un hôte fictif) :

| Service | Besoin exact | Source lue |
| :--- | :--- | :--- |
| **Evoliz** | `POST /api/login`, corps JSON `{ public_key, secret_key }` → `{ access_token, expires_at }` ; jeton `Bearer` valable **20 minutes**, à garder jusqu'à l'échéance ; connexion limitée à 20 demandes par minute par clé publique et par adresse IP ; révocation `DELETE /api/v1/token` | description OpenAPI publique `www.evoliz.io/api-docs/api-docs.yaml` (texte d'introduction et chemin `/api/login` ; sans licence, non recopiée) |
| **INPI RNE** | `POST …/api/sso/login`, corps `{ username, password }` (adresse du compte e-procédures) → champ `token`, envoyé en `Authorization: Bearer` ; hôte de préproduction distinct | extraits des documentations PDF de l'INPI (« API Actes », « API formalités ») rendus par la recherche ; **PDF non lus en entier** : durée du jeton inconnue |
| **API DSN, API DPAE** | jeton obtenu par un corps XML (`POST /authentifier/1.0/`), envoyé en `Authorization: DSNLogin jeton=…`, port 8443, dépôt compressé | notes du dépôt (guide v6.9, `ROADMAP.md` « Programme France ») ; **guide non relu** pour ce plan |
| **Chorus Pro** | jeton OAuth 2.0 `client_credentials` de PISTE en `Authorization: Bearer` **et** en-tête `cpro-account` = identifiant et mot de passe du compte technique joints par `:` puis encodés en Base64 | extrait de la documentation de la communauté Chorus Pro (« Help for API developers in OAuth2 mode ») rendu par la recherche ; **page injoignable (503)** à la lecture directe |
| **Bridge** | en-têtes `Client-Id`, `Client-Secret` (et `Bridge-Version`) à **chaque** appel ; pour les données d'un utilisateur, `POST …/v3/aggregation/authorization/token` avec `user_uuid` ou `external_user_id` → `{ access_token, expires_at }`, jeton `Bearer` de **2 heures**, `401` ensuite | `docs.bridgeapi.io/docs/user-creation-authentication` |
| **Alma** | `Authorization: Alma-Auth <clé>` ; aucun autre en-tête ; clés d'essai et de production distinctes | `docs.almapay.com/reference/authentification.md` |
| **Fintecture** | en-têtes `Signature` (`keyId="<app_id>",algorithm="rsa-sha256",headers="…",signature="<Base64>"`), `Digest` (`SHA-256=` + Base64 de l'empreinte du corps, pour `POST`, `PUT`, `PATCH`), `Date` (date HTTP) et `X-Request-ID` (UUID v4) ; chaîne signée : `(request-target)`, `date`, `digest` s'il y a un corps, `x-request-id`, une ligne par composant ; signature RSA PKCS#1 v1.5 SHA-256 par la clé privée de l'application ; facultatif au bac à sable, exigé en production. Jeton : `POST /oauth/accesstoken`, `client_credentials`, identifiants en Basic, `app_id` et `scope` dans le formulaire, jeton d'une heure | `doc.fintecture.com/docs/api-http-signature.md`, `doc.fintecture.com/reference/createaccesstoken.md` |
| **Treezor** | OAuth 2.0 `client_credentials` (`POST {baseUrl}/oauth/token`, jeton d'une heure) **et** TLS mutuel « comme couche de sécurité supplémentaire » : clé RSA de 2048 bits, deux demandes de signature de certificat envoyées à Treezor, un jeu de certificats par environnement | `docs.treezor.com/guide/api-basics/authentication.html`, `…/mutual-tls.html` |
| **Svix** (PayFit) | en-têtes `svix-id`, `svix-timestamp`, `svix-signature` ; contenu signé `id.horodatage.corps` ; clé = secret sans son préfixe `whsec_`, **décodé de Base64** ; HMAC-SHA256 rendu en Base64 ; en-tête = liste séparée par des espaces d'entrées `v1,<signature>` | `docs.svix.com/receiving/verifying-payloads/how-manual` |
| **HelloAsso** | en-tête `x-ha-signature` = HMAC-SHA256 du corps brut, en hexadécimal, par la `signatureKey` rendue à l'enregistrement de l'adresse de notification (partenaires seulement) | `dev.helloasso.com/docs/secure-webhook.md` |

Spendesk (pagination de la version 1) et Swan (unions) : besoins repris du `README.md` des lots
C6 et C6 bis, non relus chez le fournisseur pour ce plan.

### 17.3. Ce que le code couvre déjà (avec la preuve)

| Besoin | Couvert ? | Preuve |
| :--- | :--- | :--- |
| Préfixe propre d'Alma | **Presque.** Le gabarit `Alma-Auth {cle}` sur l'en-tête `authorization` passe le contrôle des gabarits, mais une clé composée exige deux parties | `src/composite.rs` : `template_parts` admet les caractères ASCII visibles et l'espace, `authorization` est le seul en-tête réservé permis à `composite_key` (`reserved … && header.name != "authorization"`), mais `PARTS = (2, 4)` (« parts : 2 à 4 noms snake_case distincts »). `api_key_header` ne convient pas : `apply` de `src/client.rs` refuse un en-tête de `RESERVED_HEADERS` (dont `authorization`) et pose la clé nue ; `Auth::Bearer` de `lyxal_outbound` écrit toujours `Bearer` |
| Jeton OAuth dans un autre en-tête | **Oui** | `apply: api_key_header` avec `header` sur un moyen OAuth (Shopify, `CONNECTORS.md` §8) |
| Deux en-têtes secrets sans jeton | **Oui** | `composite_key`, `Auth::Headers` (PR A7) |
| Jeton OAuth **et** en-tête secret | **Non** | `auth_problems` : « parts et headers : moyen composite_key seulement » ; `credentials()` de `src/client.rs` rend soit un jeton (`CallCredentials::Token`), soit des identifiants saisis (`Static`), jamais les deux |
| Jeton obtenu par un appel de connexion | **Non**, mais le cache existe | `AUTH` de `src/schemes.rs` n'a pas de moyen ; `oauth2_client_credentials` impose la forme RFC 6749 du point de jeton (`lyxal_outbound::auth::oauth2::client_credentials`). Réutilisables : le cache en mémoire par nœud (`TokenCache`, `kept_token`, marge `APP_TOKEN_MARGIN`), l'oubli et la nouvelle demande après un `401` (`renewable`, `renew`), le contrôle du point de jeton (`Endpoints::oauth_point`) |
| Signature de chaque essai | **Mécanique oui, schéma non** | `OutboundClient::once` signe déjà chaque essai pour AWS (`Auth::AwsSigV4`, `sigv4::sign` : adresse canonique, corps, heure) ; aucune signature « HTTP Signatures » |
| Primitives de la signature de Fintecture | **Oui** | `API_CONTRACT.md` : `RsaSigningKey::sign_rs256` est RSASSA-PKCS1-v1_5 SHA-256 (exactement `rsa-sha256`), `import_pkcs8` et `import_pkcs1` lisent la clé, `sha256` donne l'empreinte ; Base64 par la crate `base64` déjà utilisée par `lyxal_outbound` (un encodage, pas une primitive) |
| Certificat client TLS | **Non, interdit** | `tls_client_config` appelle `with_no_client_auth()` (`lyxal_crypto/src/tls.rs`) ; contrat : « pas de certificat client » ; règle §11.3 n° 10 |
| Signature HMAC-SHA1 | **Non, interdit** | `API_CONTRACT.md` : `verify_external_hmac_sha1` « vérification seulement : aucune fonction de signature HMAC-SHA1 n'est offerte » |
| `x-ha-signature` (HelloAsso) | **Oui** | vérification `hmac` : `algorithm` `sha256`, `encoding` `hex` et `content` `body` sont les valeurs par défaut (`CONNECTORS.md` §14) ; il manque seulement l'origine du secret (§17.9) |
| Svix | **Non** | `Content::of` (`src/webhook/verify.rs`) n'a pas de contenu `id.timestamp.body` ; le secret est pris tel quel, jamais décodé de Base64 ; la liste d'un en-tête est de la forme `k=v,…` |
| Secret partagé `x-swan-secret` (Swan) | **Semble couvert, à confirmer** | vérification `shared_token` avec `{ header }` (`src/webhook/verify.rs`) ; le lot C6 bis l'a pourtant noté comme besoin : relu à la PR F1 (§17.20 point 16) : la vérification suffit ; déclencheur `events` du connecteur écrit à la PR F2 (§17.21 point 8) |

### 17.4. Groupe A — conception

Principe commun : rien de neuf dans le modèle « SurrealQL décrit, Rust fait » (**L27**). Les
valeurs saisies vont dans `lyxal_secrets` et nulle part ailleurs (**L12**) ; un jeton de courte
durée reste en mémoire par nœud, jamais en base ; les en-têtes posés par un moyen sont refusés
aux descriptions de requête (`RequestRules::secret_headers`) ; aucun moyen nouveau n'est offert
au connecteur HTTP générique (adresse choisie) dans ce lot.

#### 17.4.1. Gabarit de l'en-tête du jeton (décision proposée **L47**)

* **Déclaration** : clé `token_template` d'un moyen appliqué en `bearer` (`bearer`, `oauth2_*`,
  `github_app_installation`, `session`) : texte de 256 octets au plus, contrôlé par
  `composite::template_parts`, qui contient **exactement une** étiquette `{token}`. Absent :
  `Bearer {token}` (comportement actuel). Alma : `{ "kind": "bearer", "token_template":
  "Alma-Auth {token}" }`.
* **Exécution** : `apply` de `src/client.rs` compose la valeur et la remet par
  `Auth::Headers([(authorization, valeur)])`, déjà marquée sensible ; `lyxal_outbound` ne change
  pas.
* **Pourquoi pas « une clé composée d'une seule partie »** : abaisser `PARTS` à 1 suffirait pour
  Alma, mais ne sert pas un jeton **obtenu** (OAuth, session). Le gabarit sert les deux : Alma
  aujourd'hui, `Zoho-oauthtoken {token}` (famille Zoho, lot C9) et `DSNLogin jeton={token}`
  (plan DSN) demain.
* **Essais** : unitaires (gabarit sans étiquette, à deux étiquettes, caractère de contrôle),
  connecteur d'essai `test_auth` (opération lue avec un préfixe propre), cas enregistré.

#### 17.4.2. Moyen « session » (décision proposée **L48**)

Un appel de connexion, fait par Rust avec des valeurs saisies, rend un jeton de courte durée.

* **Déclaration** (`auth` de `connector.json`, `ConnectorPackage`, JSON fermé) :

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
  | `parts` | 1 à 4 noms `snake_case` distincts : valeurs saisies à la connexion, toutes rangées dans `lyxal_secrets` (aucune n'est gardée en base, même un identifiant) |
  | `login.url` | adresse HTTPS, hôte déclaré dans `hosts`, étiquettes d'adresse permises (préproduction de l'INPI), contrôlée comme un point de jeton (`Endpoints::oauth_point`, destination déclarée de `lyxal_outbound`) ; méthode `POST` seulement |
  | `login.body` | un genre : `{ "json": gabarit }` ou `{ "form": { nom: valeur } }` ; feuilles : littéral, `secret.<partie>` ou `config.<champ>` (configuration non secrète de la connexion : `user_uuid` de Bridge) ; chaque partie sert au moins une fois (corps ou en-têtes) |
  | `login.headers` | facultatif : en-têtes composés `{ name, template, encoding }` (mêmes règles que `composite_key`, §17.4.3) |
  | `login.token` | pointeur JSON du jeton dans la réponse, obligatoire |
  | `login.expires_in`, `login.expires_at` | pointeur de la durée en secondes, ou de l'échéance (date RFC 3339 ou secondes Unix) ; l'un des deux au plus |
  | `login.ttl_seconds` | durée supposée du jeton (60 à 86 400) quand la réponse ne la donne pas, et plafond dans tous les cas ; obligatoire |
  | `logout` | facultatif : appel fait au mieux, avec le jeton en cours, à la suppression de la connexion (même place que la révocation, **L24**) |
  | `apply`, `token_template` | `bearer` (avec gabarit, §17.4.1) ou `api_key_header` avec `header`, comme un moyen OAuth |

* **Corps XML** (DSN, DPAE) : **hors de ce lot**. Le plan propre de la DSN ajoutera un genre de
  corps `text` à échappement XML ; la forme ci-dessus le permet sans rupture.
* **`lyxal_outbound`** : module `auth::session`, sans état comme `oauth2` :
  `login(http, destination, &SessionLogin) -> Result<TokenResponse, TokenError>` (corps et
  en-têtes déjà composés, en-têtes sensibles, réponse bornée, jeton lu au pointeur, durée lue
  ou absente ; écriture jamais rejouée sur une issue inconnue).
* **`lyxal_connect`** : `ConnectClient::session_token` sur le modèle d'`app_token` : jeton gardé
  (`kept_token`) sinon lecture des parties dans `lyxal_secrets` (`secret_path`), composition,
  connexion, garde en mémoire jusqu'à l'échéance moins la marge. `renewable` et `renew`
  reçoivent `session` : après un `401`, le jeton est oublié et redemandé **une fois**, dans le
  budget d'essais. Deux gardes nouvelles, utiles aussi aux moyens existants :
  * **une seule connexion à la fois par connexion Lyxal** (verrou asynchrone par connexion) :
    dix appels simultanés ne font pas dix connexions (Evoliz en permet 20 par minute) ;
  * **recul après un refus** : identifiants refusés → aucune nouvelle tentative de ce nœud
    pendant 5 minutes (doublées jusqu'à 1 heure), pour ne pas faire verrouiller le compte chez
    le fournisseur ; l'appel rend `CONNECT_REMOTE_AUTH_FAILED` sans rien envoyer.
* **Identifiants** : `StaticCredentials::Composite` (parties par nom) est réutilisé tel quel ;
  `accepts` admet `session`. Création par la route existante `POST /api/v1/connect/connections`
  (`credentials.parts`), activation après l'opération d'essai, comme une clé.
* **SurrealQL** : `session` ajouté à la liste `auth_mode` de `fn::connect_connection_create`
  et aux moyens connus de `fn::connect_definition_check` ; `credential_parts` (noms seuls,
  comparés aux parties déclarées par le moteur du Core) étendu à `session` dans
  `fn::connect_catalog_auth_check` ; garde `fn::connect_connection_write_allowed` mise à jour.
  **Aucun champ nouveau, aucune fonction publique nouvelle.**
* **Jeton partagé entre nœuds** : non dans ce lot (chaque nœud se connecte pour lui, comme pour
  `client_credentials`). Si un service n'accepte **qu'une session à la fois** par compte, deux
  nœuds s'évinceraient : le remède serait de ranger le jeton en `managed_token` avec la
  réservation à génération de `TokenSource` (mécanisme existant). À décider sur preuve, aux
  essais réels (§17.13 point 3).
* **Erreurs** : aucun code nouveau. Refus du fournisseur : `CONNECT_REMOTE_AUTH_FAILED` ;
  réponse sans jeton au pointeur : `CONNECT_RESPONSE_INVALID` ; débit : `CONNECT_REMOTE_RATE_LIMITED` ;
  hôte refusé : `CONNECT_DESTINATION_FORBIDDEN` ; parties illisibles :
  `CONNECT_SECRET_UNAVAILABLE`. Jamais de valeur saisie, de jeton ni d'adresse dans une erreur
  ou un journal.
* **Essais** : unitaires de `auth::session` (pointeurs, durées, réponse trop grande, jeton
  absent) ; essais d'intégration contre le faux fournisseur (`tests/it/`) : connexion, jeton
  gardé, échéance, `401` puis nouvelle connexion, appels simultanés (une seule connexion),
  refus puis recul, déconnexion à la suppression ; banc SurrealQL
  (`tests/authentifications.test.surql` : création sous identité permise et refusée, parties
  inconnues, écriture directe refusée en `CONNECT_WRITE_FORBIDDEN`) ; opérations `session` du
  connecteur d'essai `test_auth` et leurs cas enregistrés.

#### 17.4.3. En-têtes secrets joints à un jeton (décision proposée **L49**)

* **Déclaration** : `parts` et `headers` (gabarits de `composite_key`) deviennent permis sur
  les moyens `oauth2_client_credentials` et `session`, en plus du jeton. Le nom `authorization`
  y est refusé (il porte le jeton). Option nouvelle d'un en-tête composé, valable aussi pour
  `composite_key` : `"encoding": "base64"` (la valeur composée est encodée en Base64 standard).
  Chorus Pro : moyen `oauth2_client_credentials` avec `parts: ["login", "password"]` et l'en-tête
  `cpro-account` de gabarit `{login}:{password}` encodé en Base64. Bridge : moyen `session` dont
  les parties `client_id` et `client_secret` composent les en-têtes de la connexion **et** de
  chaque appel, `user_uuid` venant de la configuration.
* **`oauth2_code` n'est pas couvert** : les parties devraient être tenues pendant l'aller-retour
  du navigateur ; aucun service relevé ne le demande. À rouvrir sur besoin.
* **Rangement** : pour `session`, les parties sont déjà dans la valeur de `secret_path`. Pour
  `oauth2_client_credentials`, la valeur de la connexion est rangée à `secret_path` comme pour
  une clé composée (le secret client reste celui de l'application `connect_app`) ; **à
  confirmer à l'implémentation** que ce chemin est libre pour ce moyen, sinon champ `READONLY`
  `parts_path` sur `connect_connection`, détruit par `fn::connect_connection_secret_cleanup`.
* **Exécution** : `credentials()` rend le jeton **et** les parties (variante nouvelle de
  `CallCredentials`) ; `apply` remet un seul `Auth::Headers` : l'en-tête du jeton (gabarit du
  §17.4.1) puis les en-têtes composés. `secret_headers` les ajoute aux en-têtes refusés aux
  requêtes. Coût : une lecture de `lyxal_secrets` de plus par appel pour une connexion
  d'application (≈ 33 à 50 ms mesurées, README « Mesure des allers-retours ») ; le cache court
  des valeurs saisies déjà noté comme remède possible n'est pas dans ce lot.
* **SurrealQL** : `fn::connect_catalog_auth_check` exige `credential_parts` égal aux parties
  déclarées pour tout moyen qui en déclare ; contrôle de l'en-tête dans
  `fn::connect_definition_check`. Aucun code d'erreur nouveau (parties fausses :
  `CONNECT_INVALID_PARAMETERS`, comme aujourd'hui).
* **Essais** : contrôle du paquet (`authorization` refusé, partie inutilisée, encodage
  inconnu), intégration (jeton et en-tête présents, en-tête absent d'une description de
  requête, renouvellement du jeton sans relire deux fois les parties), banc SurrealQL,
  `test_auth`.

#### 17.4.4. Signature HTTP de chaque requête (décision proposée **L50**)

* **Sans primitive nouvelle** : la signature demandée par Fintecture est le calcul de
  `RsaSigningKey::sign_rs256` ; l'empreinte du corps est `sha256`. Le contrat de `lyxal_crypto`
  décrit `sign_rs256` par son usage JWS : l'employer pour une signature de requête est un
  **usage nouveau d'une fonction existante**, sans changement d'API. Il est signalé au CTO
  (§17.13 point 5), avec une ligne à ajouter au contrat si l'usage est accepté.
* **Déclaration** : famille nouvelle de schémas spéciaux `signature` (liste fermée de
  `src/schemes.rs`, une valeur : `http_signature_rsa_sha256`), nommée par la clé
  `request_signature` d'un moyen, **en plus** de son jeton :
  `{ "scheme": "http_signature_rsa_sha256", "key_id": "app.client_id", "digest": "sha-256",
  "request_id_header": "x-request-id" }`. Les composants signés sont ceux du schéma
  (`(request-target)`, `date`, `digest` s'il y a un corps, identifiant de requête) : ils ne se
  déclarent pas.
* **Clé privée** : celle de l'application chez le fournisseur, donc rangée avec l'application
  OAuth (`connect_app`), lue en PKCS#8 ou PKCS#1 par `RsaSigningKey::import_pkcs8` /
  `import_pkcs1` et rangée en PKCS#8 dans `lyxal_secrets` (même traitement que
  `GithubAppKey`) ; champ `READONLY` `signing_key_path` de `connect_app` et projection
  `signing_key_configured` de `fn::connect_app_view` (§12.4 des standards). Droit
  `connect.app.manage` existant. Détruite avec l'application (`fn::connect_app_cleanup`).
* **`lyxal_outbound`** : module `auth::http_signature` et emplacement `signature` de
  `OutboundRequest`, à côté de `auth` (un jeton `Bearer` et une signature vont ensemble).
  Calculé par `OutboundClient::once` **à chaque essai**, comme SigV4 : `Digest` sur les octets
  envoyés (jamais re-sérialisés), `Date` de l'essai, identifiant de requête tiré par `OsRng`
  (UUID v4, le même pour tous les essais d'un appel), `(request-target)` lu sur l'adresse
  réellement envoyée. En-têtes posés refusés aux requêtes.
* **Erreurs** : un code nouveau, `CONNECT_SIGNING_KEY_INVALID` (thème applications : clé
  illisible, trop courte ou d'un autre algorithme à l'enregistrement). Signature refusée par le
  fournisseur : `CONNECT_REMOTE_AUTH_FAILED` (aucun renouvellement n'y change rien : pas de
  nouvelle tentative).
* **Essais** : vecteurs publics du brouillon « HTTP Signatures » (clé d'essai publiée,
  cas `rsa-sha256`), corps vide et non vide, paramètres de requête, intégration contre le faux
  fournisseur qui vérifie la signature par `RsaPublicKey::verify_rs256`, `test_auth`.
* **Inconnues** : la demande de jeton doit-elle être signée ; taille de clé exigée ; liste des
  points qui exigent la signature (§17.14).

### 17.5. Types Rust touchés (`XxxParams` / `XxxResult`, `#[derive(SurrealValue)]`)

| Opération | Params | Result |
| :--- | :--- | :--- |
| Créer une connexion (existant) | `ConnectionCreateParams` : `auth_mode` admet `session` ; `credential_parts` pour tout moyen à parties | `ConnectionCreateResult` (inchangé) |
| Préparer un appel (existant) | `OperationPrepareParams` (inchangé) | `OperationPrepared` : le moyen déclaré (`auth`) porte `login`, `token_template`, `headers`, `request_signature` ; chemin de la clé de signature de l'application |
| Créer, lire une application (M3) | `AppCreateParams` (inchangé : la clé est remise à l'hôte, jamais à la base) | vue de l'application : `signing_key_configured: bool` |

Internes (`pub(crate)`, jamais `Serialize`, `Debug` masqué) : `SessionLogin`,
`SessionDeclaration`, variante jeton-et-parties de `CallCredentials`, `HttpSignatureKey`.
Publics de `lyxal_outbound` : `auth::session::{SessionLogin, login}`,
`auth::http_signature::HttpSignature`. Wrappers 1-ligne `store.call_fn(...)` inchangés.

### 17.6. Fonctions SurrealQL touchées

Aucune fonction publique nouvelle. Modifiées (signature `($params: object)`, retour
`fn::result_ok` / `fn::error_result`, `COMMENT` mis à jour, écriture vérifiée) :
`fn::connect_connection_create`, `fn::connect_app_create` et `fn::connect_app_view` (M3) ;
internes : `fn::connect_definition_check`, `fn::connect_catalog_auth_check`,
`fn::connect_connection_write_allowed`, `fn::connect_call_context`,
`fn::connect_connection_secret_cleanup`, `fn::connect_app_cleanup` (M3) ; formats (§17.9) :
`fn::connect_trigger_problems`, aides de pagination et d'erreur de
`functions/connect_declared.surql`.

### 17.7. Fonctions de `lyxal_core` (`AGENTS.md` §3, §5.7)

| | Fonctions |
| :--- | :--- |
| **Réutilisées** | `fn::validation_object_execute` (règles `enum`, `array_of_strings`, `array_length`, `array_unique`, `each`, `regex`, `is_object`, `max_serialized_length`) pour les paramètres de création et les noms des parties ; `fn::validation_regex` dans la garde de la table ; `fn::security_audit_entry` et `fn::security_redact_object` pour le journal (inchangé) |
| **Nouvelles (métier, dans `lyxal_connect`)** | aucune fonction publique ; aides internes de contrôle des déclarations |
| **Manquantes au Core** | aucune relevée. Les gabarits, les pointeurs et la forme de `login` sont contrôlés par Rust (`ConnectorPackage`, JSON fermé), comme le reste du paquet |

### 17.8. Groupe B — besoins cryptographiques signalés au CTO (décisions à prendre)

Rien ci-dessous n'est acquis. Chaque point demande une extension de `lyxal_crypto` (API figée)
ou un changement de règle.

#### 17.8.1. Certificat client TLS (décision proposée **L52**)

* **Besoin produit** : Treezor (banque en marque blanche, France). Autres demandeurs connus :
  les API DSP2 des banques (réservées aux prestataires agréés par l'ACPR : Lyxal n'en est pas
  un) et EBICS (hors modèle HTTP, §15 point 12). **Aujourd'hui, un seul service**, et sa
  description n'est pas servie sans compte : même avec le certificat client, le connecteur
  Treezor ne peut pas être généré avant d'avoir un compte.
* **Surface exacte de l'extension** :
  * `lyxal_crypto` : champ `client_identity` de `TlsClientOptions` (chaîne et clé, par le type
    existant `TlsCertifiedKey` ou un type propre), `tls_client_config` qui appelle alors
    `with_client_auth_cert` au lieu de `with_no_client_auth` ; `API_CONTRACT.md` et
    `SECURITY.md` ;
  * **règle §11.3 n° 10** : « pas de certificat client » devient « certificat client permis à
    `lyxal_outbound` seulement, pour une destination déclarée » ; le courrier sortant reste
    sans certificat ;
  * `lyxal_outbound` : identité remise par requête, un client HTTP par identité (cache borné),
    jamais présentée à une destination choisie ;
  * `lyxal_connect` : option `client_certificate` d'un moyen, chaîne et clé dans
    `lyxal_secrets`, échéance du certificat gardée avec la connexion, sonde et événement avant
    l'échéance, remplacement du certificat sans recréer la connexion, code
    `CONNECT_CLIENT_CERTIFICATE_INVALID`.
* **Risques** : une identité présentée au mauvais hôte (parade : hôtes déclarés seulement) ;
  clé privée tenue en mémoire par `rustls` sans effacement garanti (déjà vrai côté serveur) ;
  certificats qui expirent en production ; la clé et la demande de signature sont produites
  **hors de Lyxal** (pas de génération de demande PKCS#10 dans `lyxal_crypto` : ce serait une
  seconde extension) ; un client HTTP par connexion (mémoire, connexions ouvertes).
* **Recommandation : non maintenant.** À décider avec le point EBICS et DSP2 (§15 point 12),
  quand un compte Treezor existera.

#### 17.8.2. OAuth 1.0a (décision proposée **L53**)

* **Besoin produit** : quatre services de l'inventaire (Trello, X, SmugMug, Discogs), aucun
  français ; Trello et Discogs offrent une clé, X offre OAuth 2.0. Hors inventaire prioritaire :
  quelques API anciennes.
* **Surface exacte de l'extension** : `sign_external_hmac_sha1(&ExternalHmacKey, data) ->
  Result<[u8; 20]>` dans `lyxal_crypto` (le calcul existe déjà pour la vérification et pour
  TOTP) ; module `auth::oauth1` de `lyxal_outbound` (chaîne de base, encodage RFC 5849, nonce
  par `OsRng`) ; dans `lyxal_connect`, un **parcours d'autorisation en trois temps distinct**
  de celui d'OAuth 2.0 (jeton de requête, accord, jeton d'accès). Les variantes
  `HMAC-SHA256` et `RSA-SHA256` d'OAuth 1.0a ne demanderaient aucune primitive, mais aucun
  service relevé ne les exige.
* **Risques** : une signature SHA-1 offerte par la plateforme est un précédent (le contrat dit
  aujourd'hui qu'aucune n'est offerte) ; un parcours de plus à maintenir ; valeur faible.
* **Recommandation : non** (inchangée depuis le §10.4).

### 17.9. Formats hors authentification (décision proposée **L51**)

| Besoin | État | Proposition | Quand |
| :--- | :--- | :--- | :--- |
| **Svix** (PayFit ; même schéma que la convention « Standard Webhooks ») | non couvert | vérification `hmac` : contenu `id.timestamp.body` avec `id_header` ; `secret_encoding: "base64"` et `secret_prefix` (`whsec_`) ; forme de liste `versioned` (entrées `v1,<signature>` séparées par des espaces, une suffit). HMAC-SHA256 par `ExternalHmacKey` : aucune primitive nouvelle | **maintenant** (PR F1) : petit, et le schéma revient chez beaucoup d'éditeurs |
| **`x-ha-signature`** (HelloAsso) | **déjà couvert** par `hmac` | rien au socle. Déclencheur `webhook_manual` à secret `supplied` dans le connecteur ; l'enregistrement de l'adresse par l'API (qui rend la clé) serait un schéma d'abonnement `helloasso_notification`, réservé aux partenaires | **maintenant**, dans la PR des connecteurs ; abonnement par l'API plus tard |
| **Pagination par total** (Spendesk v1) | non couvert | option `total` (pointeur) du style `page_number` : page suivante tant que `numéro × taille < total` | **maintenant** (PR F1) : 15 listes de Spendesk rendues entières aujourd'hui |
| **Fin par page vide avec jeton** (HelloAsso) | non couvert | option `stop_on_empty` des styles `cursor_param` et `page_token` (avec `items`) : pas de page suivante après une page vide | **maintenant** (PR F1) |
| **Membre rendu d'une union GraphQL** (Swan) | non couvert : rejet rendu en `CONNECT_RESPONSE_INVALID` sans motif | style `graphql_errors` : option `rejection` (pointeur du résultat, `__typename` et `message` lus, traduits en `CONNECT_REMOTE_REJECTED` avec `provider_code`) ; le générateur doit sélectionner ces deux champs sur les membres de rejet : 165 opérations régénérées, cas réenregistrés | **réalisé** (PR F2, §17.21 : `rejection` est un objet `{ pointer, success }`, `message` n'est ni sélectionné ni lu) |

### 17.10. Possibilités SurrealDB évaluées (`lyxal_standards_and_checklist.md` §13)

Évaluation par lecture du schéma actuel ; les formes reprises sont celles du banc
`tests/authentifications.test.surql` (PR A7). **À revérifier sur le binaire `surreal` 3.3.4 par
le banc de chaque PR** : rien n'a été exécuté pour ce plan.

| Possibilité | Décision |
| :--- | :--- |
| Objet littéral typé et `READONLY` | **Utilisé** si un champ est ajouté (`signing_key_path` de `connect_app`, `parts_path` de `connect_connection` s'il s'avère nécessaire) : fixé à la création, aucune clé libre |
| Permissions par table (gardes `fn::connect_connection_write_allowed`, `fn::connect_app_write_allowed`) | **Utilisées** : moyen `session` et parties admis par la garde ; écriture directe refusée (`CONNECT_WRITE_FORBIDDEN`, à essayer sous identité non autorisée) |
| Champ calculé (`VALUE`, `COMPUTED`) | **Non retenu** : `signing_key_configured` est projeté par la fonction `fn::connect_app_view` (standards §12.4), jamais le chemin ni la clé ; rien à stocker |
| Transactions | **Utilisées** comme avant : connexion créée dans la transaction de `fn::connect_connection_create`, secret rangé ensuite par Rust, connexion retirée si le rangement échoue |
| Table du jeton de session, séquences, index | **Non retenus** : le jeton vit en mémoire par nœud (20 minutes à 2 heures), rien à chercher ni à numéroter ; une table n'apporterait qu'un secret de plus en base |
| `LIVE SELECT` (prévenir les autres nœuds d'un jeton neuf) | **Non retenu** : chaque nœud se connecte pour lui ; à réévaluer seulement si un service n'admet qu'une session (§17.13 point 3) |
| `DEFINE EVENT` | **Non retenu** : aucun événement nouveau (`connect.connection.*` suffisent) ; une connexion refusée n'est pas un événement de domaine |
| Champ souple (`FLEXIBLE`) | **Non retenu** : les déclarations restent dans le paquet (JSON fermé contrôlé par Rust), pas dans une table |
| Tables de relation, plein texte, `HNSW`, `CHANGEFEED`, vues calculées, `DEFINE ACCESS` | Sans objet : aucun lien nouveau, rien à chercher, aucun historique, aucun accès nouveau |

### 17.11. Codes d'erreur et contrats changés

**Codes nouveaux** (`error/<thème>/`, `fr` et `en`, forme rejouable `IF !record::exists`) :

| Code | Thème | PR | Sens |
| :--- | :--- | :--- | :--- |
| `CONNECT_SIGNING_KEY_INVALID` | applications | M3 | Clé de signature de l'application illisible, trop courte ou d'un autre algorithme |
| `CONNECT_CLIENT_CERTIFICATE_INVALID` | connexions | groupe B, si retenu | Certificat client ou clé refusés (forme, clé qui ne correspond pas, échéance passée) |

M1, M2, F1 et F2 n'ajoutent aucun code : ils réutilisent `CONNECT_REMOTE_AUTH_FAILED`,
`CONNECT_RESPONSE_INVALID`, `CONNECT_REMOTE_RATE_LIMITED`, `CONNECT_DESTINATION_FORBIDDEN`,
`CONNECT_SECRET_UNAVAILABLE`, `CONNECT_INVALID_PARAMETERS`, `CONNECT_PACKAGE_INVALID`,
`CONNECT_SIGNATURE_INVALID`, `CONNECT_WRITE_FORBIDDEN`.

**Contrats changés** (régime zéro dette, `AGENTS.md` §0 : rupture libre, tous les appelants mis
à jour dans la même PR, `migrations/0001_initial.surql` réécrite en place, aucun alias) :

* format de `connector.json` : moyen `session`, clés `login`, `logout`, `token_template`,
  `request_signature`, `encoding` d'un en-tête composé ; `parts` et `headers` permis hors de
  `composite_key` ; options nouvelles de `signature` (webhooks) et de `pagination` ;
* schémas du binaire (`Schemes`) : `session` dans `auth`, famille nouvelle `signature` remise à
  `fn::connect_definition_register` ;
* `fn::connect_connection_create` : liste des moyens ; `connect_app` : clé de signature ;
* `lyxal_outbound` : `auth::session`, `auth::http_signature`, emplacement `signature` de
  `OutboundRequest` (ajouts ; aucun appelant existant ne change) ;
* `generate.py` : moyens nouveaux acceptés dans `[auth] entries` ; `CONNECTORS.md` §3, §5, §8,
  §9 et §14, `README.md`, `ROADMAP.md` tenus dans chaque PR.

### 17.12. Découpage en PR, de la plus rentable à la moins rentable

| Ordre | PR | Contenu | Débloque | Taille |
| :-: | :--- | :--- | :--- | :--- |
| 1 | **M1 — réalisée** (écarts : §17.16) | Gabarit du jeton (L47) et moyen « session » (L48) ; `test_auth` | **Evoliz** (236 opérations, facturation électronique), **INPI RNE** (lot C3 bis), **Alma** ; prérequis de Bridge et des plans DSN et DPAE | moyenne |
| 2 | **CM1 — réalisée** (décisions hors plan : §17.17, validées par le CTO le 2026-12-22 (délégation)) | Connecteurs : `evoliz` (généré, 226 opérations), `inpi_rne` (écrit depuis les PDF, 14 lectures), `alma` (généré depuis 17 blocs de la référence, 16 opérations) | — | moyenne |
| 3 | **M2 — réalisée** (décisions hors plan : §17.18, validées par le CTO le 2026-12-23 (délégation)) | En-têtes secrets joints à un jeton (L49), encodage Base64 d'un en-tête composé | **Chorus Pro** (factures au secteur public), **Bridge** | petite |
| 4 | **CM2 — réalisée** (décisions hors plan : §17.19, validées par le CTO le 2026-12-23 (délégation)) | Connecteurs : `chorus_pro` (généré depuis la copie publique de betagouv de l'API « Factures », 22 opérations ; autres API reportées, portail PISTE injoignable le 2026-12-23), `bridge` (généré depuis 43 blocs de la référence, 41 opérations) | — | moyenne |
| 5 | **F1 — réalisée** (décisions hors plan : §17.20, validées par le CTO le 2026-12-23 (délégation)) | Formats (L51) : Svix, pagination par total, fin par page vide ; reprise de `payfit` (webhooks), `spendesk` (14 listes), `helloasso` (listes à jeton, déclencheur `x-ha-signature`) ; en plus : refus rendu dans un succès et page suivante en adresse relative, `chorus_pro` et `bridge` sans fonction propre | trois connecteurs livrés complétés, deux allégés | petite |
| 6 | **M3 — réalisée** (décisions hors plan : §17.22, validées par le CTO le 2026-12-23 (délégation)) | Signature HTTP (L50) : `lyxal_outbound`, clé de l'application, `test_auth` | **Fintecture** | moyenne |
| 7 | **CM3 — réalisée** (décisions hors plan : §17.23, validées par le CTO le 2026-12-23 (délégation)) | Connecteur `fintecture` (généré depuis 73 blocs de la référence, 11 opérations PIS en production) ; en plus : champs supplémentaires de la demande de jeton (`token_params`), cas signés du générateur, secret client d'une application détruit à sa suppression | — | petite |
| 8 | **F2 — réalisée** (décisions hors plan : §17.21, validées par le CTO le 2026-12-23 (délégation)) | Union GraphQL : `errors.rejection` du style `graphql_errors`, générateur, `swan` régénéré (`0.1.1`, 166 opérations, déclencheur `events`) | type des rejets de Swan rendu à l'appelant | moyenne |
| — | **B1** | Certificat client TLS — **seulement si L52 est acceptée** | Treezor (compte nécessaire) | grande |
| — | **B2** | OAuth 1.0a — **seulement si L53 est acceptée** | Trello, X, SmugMug, Discogs (autres moyens offerts pour trois d'entre eux) | grande |

F1 ne dépend d'aucune autre PR et peut passer avant M2. Chaque PR met à jour le `README.md`,
`CONNECTORS.md` et la `ROADMAP.md` (consigne du CTO), et garde un cas enregistré par opération.
Les plans propres de la DSN et de la DPAE (corps XML, corps compressé, port 8443, décision de
produit) restent à écrire après M1.

### 17.13. Décisions à prendre par le CTO

> **État.** PR M1, CM1, M2, CM2, F1 et F2 (points 1, 2, 3, 4, 9 et 10 du §17.13) validées par le CTO le 2026-12-22 (délégation) ; points 5 à 8 décidés par le CTO lui-même le 2026-12-23 (« Je suis tes recommandations ») : M3 validée (points 5 et 6 : requêtes de Fintecture signées par la signature RSA déjà présente dans `lyxal_crypto`, clé rangée avec l'application) ; certificat client TLS (point 7) : pas maintenant ; OAuth 1.0a (point 8) : non.

1. **Faire le lot M dans l'ordre M1, M2, F1, M3, F2** — *Recommandé : oui.* Les deux premières
   PR ouvrent les services français les plus demandés (Evoliz, INPI, Chorus Pro) sans toucher à
   la cryptographie.
2. **Garder en lieu sûr l'identifiant et le mot de passe d'une personne** (INPI : le compte
   e-procédures) pour le moyen « session » — *Recommandé : oui, dans le coffre-fort seulement.*
   C'est la seule façon d'appeler ces services ; le mot de passe n'est jamais en base ni dans un
   journal, et un compte protégé par un second facteur ne pourra pas être connecté.
3. **Jeton de session gardé par chaque serveur, pas partagé** — *Recommandé : oui pour
   commencer.* C'est plus simple et c'est déjà ce qui est fait pour les connexions
   d'application ; on ne partagera le jeton que si un service refuse deux sessions à la fois.
4. **Alma par un « gabarit de l'en-tête du jeton »** plutôt que par une clé composée d'une seule
   partie — *Recommandé : le gabarit.* Le même réglage servira à Zoho et à la DSN.
5. **Signature des requêtes de Fintecture avec la signature RSA déjà présente** dans
   `lyxal_crypto` (usage nouveau d'une fonction existante, aucune fonction ajoutée) —
   *Recommandé : oui.* Le calcul est exactement celui qui signe déjà les jetons Google et
   GitHub ; seule une ligne du contrat documente ce nouvel usage.
6. **Clé de signature de Fintecture rangée avec l'application** (une clé pour toutes les
   connexions de l'application) plutôt qu'avec chaque connexion — *Recommandé : avec
   l'application.* Chez Fintecture la clé appartient à l'application, pas à un utilisateur.
7. **Certificat client TLS** (extension de `lyxal_crypto` et changement de la règle §11.3
   n° 10) — *Recommandé : non maintenant.* Un seul service le demande (Treezor) et il faut de
   toute façon un compte chez lui pour écrire son connecteur.
8. **OAuth 1.0a** (signature HMAC-SHA1 à ajouter à `lyxal_crypto`) — *Recommandé : non.* Quatre
   services anciens, dont trois offrent un autre moyen déjà pris en charge.
9. **Formats hors authentification** : Svix, pagination par total et fin par page vide
   maintenant ; union GraphQL de Swan plus tard — *Recommandé : oui.* Les trois premiers sont
   de petits réglages qui complètent des connecteurs déjà livrés ; le dernier oblige à refaire
   le connecteur Swan.
10. **Les valeurs « non secrètes » d'une session** (clé publique d'Evoliz, identifiant client de
    Bridge) rangées elles aussi dans le coffre-fort — *Recommandé : oui.* Une seule règle,
    aucun risque d'oublier un secret en base ; le coût est une lecture du coffre-fort, déjà
    payée pour le secret.

### 17.14. Ce qui n'a pas pu être vérifié

* Rien n'a été compilé ; aucune requête SurrealQL exécutée ; aucun appel chez un fournisseur.
* **Chorus Pro** : page de la communauté en erreur 503 ; besoin lu dans un extrait de recherche
  et dans les notes du dépôt. Adresses de production de PISTE, forme exacte du jeton et
  description de l'API non relues. À la PR CM2 (§17.19) : description « Factures » lue dans la
  copie publique de betagouv, adresses et en-tête recoupés avec un client public (Tryton) ;
  portail toujours injoignable, rien n'a été confirmé chez le fournisseur.
* **INPI RNE** : PDF non lus directement. Inconnus : durée du jeton, présence d'un jeton de
  renouvellement, nombre de sessions permises, verrouillage du compte après des refus.
* **API DSN et DPAE** : guide non relu ; reprises des notes du dépôt.
* **Fintecture** : signature exigée ou non sur la demande de jeton ; taille de clé ; liste des
  points signés ; rôle de `X-Request-ID` dans une reprise ; la référence sert-elle une
  description complète.
* **Treezor** : caractère obligatoire du TLS mutuel, hôtes concernés, rôle de la seconde
  demande de signature de certificat.
* **Alma** : hôte de l'API et étendue de la description publique (trois opérations notées au
  lot C6).
* **Bridge** : jeton d'utilisateur lu ; opérations sans utilisateur (application seule) et
  façon de les déclarer dans le même connecteur tranchées à la PR CM2 (§17.19 point 6).
* **Evoliz** : chemin de connexion lu dans la description ; effet d'une seconde connexion sur
  le premier jeton inconnu.
* **Svix** : tolérance de l'horodatage non donnée par la page ; en-têtes `webhook-*` de
  certaines offres non essayés. **HelloAsso** : signature réservée aux partenaires d'après la
  page lue. **Spendesk**, **Swan** : besoins repris du `README.md`, non relus chez l'éditeur.
* Chemin `secret_path` d'une connexion `oauth2_client_credentials` : **confirmé libre à la PR
  M2** (rien n'y est écrit pour ce moyen ; `fn::connect_connection_secret_cleanup` ignore une
  fiche absente) ; les parties y sont rangées (§17.18 point 1).
* Nombre de services de l'inventaire servis par chaque brique au-delà de ceux nommés (Zoho,
  éditeurs utilisant Svix) : estimation, non comptée.

### 17.15. Checklist du lot M (`lyxal_standards_and_checklist.md` §13)

Cases cochées pour les **PR M1 et M2** seulement (« M1 : fait », « M2 : fait ») ; chaque case
reste ouverte pour les PR suivantes. PR F1 : §17.20, « Checklist de F1 » ; PR F2 : §17.21 ;
PR M3 : §17.22, « Checklist de M3 ».

* [ ] **Architecture** : `lyxal_outbound` (mécanismes sans état) et `lyxal_connect` seulement ;
  aucune dépendance nouvelle entre modules ; déclarations en données, protocole en Rust.
  *M1 : fait* (`auth::session` de `lyxal_outbound`, `src/session.rs` de `lyxal_connect`, routes
  de `lyxal-server`). *M2 : fait* (`src/composite.rs` et `src/client.rs` de `lyxal_connect`,
  route de création de `lyxal-server` ; `lyxal_outbound` non touché).
* [ ] **Core** : moteur et primitives réutilisés (§17.7) ; aucune règle réécrite ; aucun manque.
  *M1 : fait.* *M2 : fait* (forme de `parts` et `headers` par le moteur du Core dans
  `fn::connect_definition_check` ; noms des parties comparés par le moteur dans
  `fn::connect_catalog_auth_check`).
* [ ] **SurrealQL** : aucune fonction publique nouvelle ; fonctions modifiées conformes
  (§17.6) ; écriture vérifiée ; banc sous identités ; migration unique réécrite en place.
  *M1 : fait* (`tests/authentifications.test.surql` ; aucun schéma changé, donc aucune
  migration touchée). *M2 : fait* (mêmes fichiers ; aucun schéma changé).
* [ ] **Possibilités SurrealDB** : évaluées (§17.10), à vérifier sur `surreal` 3.3.4 par le banc
  de chaque PR. *M1 : fait* (banc joué sur `surreal` 3.3.4 ; aucune table, aucun champ, aucun
  index nouveau). *M2 : fait* (de même).
* [ ] **Rust** : types du §17.5 ; `store.call_fn` ; aucun `panic!` ; secrets en `SecretString`
  ou `SecretBytes`, `Debug` masqué ; aucun `raw_query()` métier ; tout appel par
  `lyxal_outbound`. *M1 : fait.* *M2 : fait* (`CallCredentials::Joined`, parties en
  `SecretString`, en-têtes sensibles par `Auth::Headers`).
* [ ] **Erreurs** : codes du §17.11 en master data ; aucune erreur silencieuse. *M1 : fait*
  (aucun code nouveau). *M2 : fait* (aucun code nouveau).
* [ ] **Événements** : aucun événement nouveau. *M1 : fait.* *M2 : fait.*
* [ ] **Cryptographie** : groupe A sans primitive nouvelle ni dépendance directe
  (`scripts/ci/check_crypto_dependencies.py`) ; `OsRng` pour l'identifiant de requête ; groupe B
  **signalé, non implémenté**. *M1 : fait* (`lyxal_crypto` non touché, aucune dépendance
  ajoutée). *M2 : fait* (Base64 par la crate `base64` déjà employée par les encodeurs de
  corps ; `lyxal_crypto` non touché, aucune dépendance ajoutée).
* [ ] **Zéro dette** : contrats remplacés sans alias (§17.11) ; `ROADMAP.md` tenue ; ce
  paragraphe retiré une fois exécuté. *M1 : fait* (`check_header_values` remplacée par
  `check_values`, tous les appelants mis à jour ; §17 gardé pour les PR restantes). *M2 : fait*
  (`SessionGuards.identities`, `issued_for` et `issue` supprimés, remplacés par l'entrée unique
  du §17.16 point 17 ; aucun alias).
* [ ] **Validation CTO** : obtenue le 2026-12-22 (délégation) pour M1, CM1, M2, CM2, F1 et F2 ;
  obtenue le 2026-12-23 (CTO lui-même, points 5 et 6 du §17.13) pour M3 (L50), réalisée
  (§17.22) ; certificat client TLS (L52) : « pas maintenant » ; OAuth 1.0a (L53) : « non » —
  ni l'un ni l'autre n'est implémenté.

### 17.16. Exécution de la PR M1 — décisions hors plan de M1 (validées par le CTO le 2026-12-22, délégation)

Réalisé : `lyxal_outbound::auth::session` (`login`, `logout`), `lyxal_connect::session`
(contrôle des déclarations, gabarit du jeton, composition de l'appel de connexion),
`ConnectClient::session_token` et `session_logout`, `Connections::with_client`,
`StaticCredentials::check_values`, `session` dans `Schemes::auth`,
`fn::connect_connection_create`, `fn::connect_catalog_auth_check`, `fn::connect_call_context`,
`fn::connect_definition_check`, `fn::connect_definition_auth`, `fn::connect_address_needed` ;
moyens `bearer` à gabarit et `session` du connecteur d'essai `test_auth`, leurs cas
enregistrés ; essais `tests/it/session.rs`, `tests/authentifications.test.surql`.

Écarts au plan, choisis au plus simple dans les règles, validés par le CTO le 2026-12-22 (délégation) :

1. **Déconnexion** : le jeton ne vit que dans la mémoire de l'exécuteur, donc `Connections`
   reçoit le `ConnectClient` du nœud (`with_client`) ; seul un nœud qui garde un jeton appelle
   `logout`. Faite à la révocation comme à la suppression (le plan ne nomme que la suppression).
2. **`fn::connect_definition_auth`** : sorte `session` acceptée, pour rendre à l'hôte le moyen et
   ses hôtes (extension d'un contrat existant ; §17.6 ne la citait pas).
3. **`fn::connect_connection_write_allowed`** : non modifiée (la garde ne nomme aucun moyen à
   parties ; la mise à jour annoncée au §17.4.2 n'a pas d'objet).
4. **Codes réutilisés non cités** : `CONNECT_REMOTE_UNAVAILABLE` (appel de connexion en `5xx`
   ou en panne de réseau), `CONNECT_REMOTE_REJECTED` (déconnexion refusée),
   `CONNECT_OAUTH_URLS_REQUIRED` et `CONNECT_OAUTH_URLS_FORBIDDEN` (moyen `session` sans
   `login`, ou avec un point OAuth ou des portées), `CONNECT_AUTH_MODE_UNSUPPORTED`,
   `CONNECT_HOST_NOT_DECLARED`, `CONNECT_REQUEST_INVALID` (gabarit du jeton refusé à l'appel).
5. **Gardes** (un appel de connexion à la fois, recul) : appliquées au moyen `session`
   seulement ; les moyens existants ne sont pas modifiés.
6. **Recul** : sur tout refus qui n'est ni un `429` ni un `5xx` ; par nœud, en mémoire.
7. **Marge** : une minute, ou la moitié de la durée pour un jeton de moins de deux minutes.
8. **`login.headers`** : `{ name, template }` sans `encoding` (objet de M2).
9. **Étiquettes d'adresse** de `login.url` et `logout.url` : source `config` seulement ;
   `config.<champ>` lit aussi les valeurs de ces étiquettes (gardées dans `address`).
10. **Corps de connexion** : littéral `{ "$value": x }` ; 32 feuilles, 6 niveaux ; ni liste ni
    valeur nulle dans un formulaire.
11. **`expires_at`** : décalage `±HH:MM` accepté en plus de l'UTC ; secondes Unix en nombre ou
    en texte.
12. **Valeurs saisies** : `check_values(moyen)` remplace `check_header_values` ; parties d'un
    moyen `session` non vides, 4 Kio au plus, sans caractère de contrôle, non ASCII permis.
13. **Cas enregistrés** : champs `credentials.parts` et `login` ajoutés au format des cas.
14. **`generate.py`** : non modifié. Les moyens écrits dans `[auth] entries` sont recopiés
    tels quels dans `connector.json` et contrôlés par `ConnectorPackage` ; le cas enregistré
    d'un connecteur généré au moyen `session` (champs `credentials.parts` et `login`) reste à
    produire par le générateur à la PR CM1.

Non vérifié chez un fournisseur (aucun appel réel) : durée et forme réelles des réponses de
connexion d'Evoliz et de l'INPI, effet d'une seconde connexion sur le premier jeton,
verrouillage d'un compte après des refus, statut rendu par une déconnexion.

**À la suite de la relecture de la PR M1** (deux corrections du moyen « session », faites avec
la PR CM1, validées par le CTO le 2026-12-22 (délégation)) :

15. **Réserve du corps de connexion** (`session::compose_login`, corps JSON) : la réserve est
    calculée à la taille exacte du corps (`json_size` : mêmes règles que l'écriture, valeurs
    échappées comprises), au lieu d'une estimation ; aucune valeur saisie n'est recopiée par un
    agrandissement, et un corps qui tient dans `lyxal_crypto::MAX_SECRET_BYTES` n'est plus
    refusé à cause de la réserve. Essai : quatre parties de 4 096 octets sur onze feuilles
    (`login_bodies_reserve_their_exact_size`).
16. **Identité du jeton gardé** (`ConnectClient::session_token`, `SessionGuards`) : le jeton
    gardé par un nœud porte l'empreinte BLAKE3 (`lyxal_crypto::Blake3Hasher`,
    `session::login_identity`) des champs `config.<champ>` que le corps de `login` lit ; un champ
    modifié fait oublier le jeton et refait l'appel de connexion, sous le même verrou. L'ancien
    jeton n'est pas déconnecté (il expire seul chez le fournisseur). Oubli après un `401`, verrou,
    recul et déconnexion inchangés. Essais : `login_identities_follow_the_configuration_read`,
    `a_changed_login_configuration_logs_in_again`. **Limite, signalée** : les parties saisies
    n'entrent pas dans l'identité — `fn::connect_operation_prepare` ne rend que le chemin du
    secret, fixe, sans version ; aucune fonction ne remplace aujourd'hui les parties d'une
    connexion existante. Proposition, non faite : que la préparation rende une marque de version
    du secret tenue par `lyxal_secrets` (changement SurrealQL), le jour où un secret de connexion
    pourra être remplacé.

17. **Jeton et identité gardés ensemble** (correction demandée par la relecture de la PR CM1,
    faite à la PR M2, validée par le CTO le 2026-12-23 (délégation)) : le point 16 rangeait l'identité (`SessionGuards.identities`)
    à part du jeton (`TokenCache` des jetons d'application) et lisait l'une puis l'autre ; entre
    les deux lectures, un appel préparé avec une configuration plus récente pouvait remplacer le
    jeton gardé, et l'appel préparé avec l'ancienne configuration recevait alors le jeton de la
    nouvelle. Le jeton de session, son identité et son échéance sont maintenant **une seule
    entrée** par connexion (`SessionGuards.tokens` : `KeptSession { token, identity, until }`),
    lue d'une seule prise de verrou (`kept`) dans le chemin rapide comme sous le verrou de
    connexion ; un jeton gardé sous une autre identité n'est jamais rendu. `identities`,
    `issued_for` et `issue` sont supprimés ; les jetons de session ne passent plus par le cache
    des jetons d'application. Inchangés : oubli du jeton refusé après un `401` (seulement s'il
    est encore le jeton gardé, `drop_refused`), verrou par connexion, recul, déconnexion (le
    jeton encore valable est rendu une fois par `forget`). Essai :
    `a_kept_session_token_is_only_served_to_its_own_identity` ; essais du lot M1 rejoués.

Point 14, fait à la PR CM1 : `generate.py` produit les cas d'un moyen `session` (§17.17).

### 17.17. Exécution de la PR CM1 (faite) — décisions hors plan de CM1 (validées par le CTO le 2026-12-22 (délégation))

Réalisé, sans compte créé ni appel réel : connecteurs `evoliz` (généré : 226 opérations dans 28
services, 10 exclues), `alma` (généré : 16 opérations dans 3 services, 1 exclue) et `inpi_rne`
(écrit à la main : 14 lectures dans 3 services), enregistrés par la release ; un cas enregistré
par opération, rejoué (`recorded_cases_lot_cm1`) ; `tests/connectors/{evoliz,alma,inpi_rne}.test.surql` ;
libellés `connect.<id>.name` et `.description` ; description : `README.md`, « Connecteurs
Evoliz, Alma et INPI RNE (lot CM1) ». Aucune modification du format des paquets, des tables, des
fonctions SurrealQL du module, des codes d'erreur ni de `lyxal_crypto` ; `src/` n'est touché que
par les deux corrections du §17.16 (points 15 et 16) et l'inscription des trois paquets.

Décisions prises pendant l'exécution, absentes du plan, validées par le CTO le 2026-12-22 (délégation) :

1. **Générateur étendu** (`scripts/connect/generate.py`, sans réglage nouveau) : l'en-tête
   attendu d'un cas suit `token_template` ; `[cases] auth = "session"` est accepté, et chaque cas
   reçoit alors `credentials.parts` (valeurs fictives `<partie>-essai`) et l'appel de connexion
   `login` (requête composée depuis le gabarit déclaré et `[cases] config`, réponse servie :
   jeton `jeton-session-essai` au pointeur déclaré, `expires_in` = `ttl_seconds` ou
   `expires_at` = `{window_end}`). Essais : classe `LotCM1` de `scripts/connect/tests/test_generate.py`.
2. **Evoliz, pagination** : la description ne déclare pas le paramètre `page` ; les 52 listes à
   enveloppe `{ data, links, meta }` suivent l'adresse complète `links.next` (`next_url`, écrit
   par opération) plutôt qu'un numéro de page non déclaré. Six lectures (rapports, balance,
   grand livre, conditions générales de vente) restent sans pagination, comme la description.
3. **Evoliz, exclusions** (10 sur 236) : appel de connexion et révocation du jeton (tenus par le
   moyen `session`), création d'une clé d'API (réponse à secret), liaison MyUnisoft (clé d'API
   d'un tiers en entrée d'opération), cinq envois `multipart/form-data`, une opération dépréciée.
4. **Evoliz, entrées** : téléphones en texte libre (`[inputs] plain`, l'exemple de la description
   n'est pas au format international) ; motif du gabarit des comptes clients réduit à son
   alphabet (les anticipations sont refusées par SurrealDB : la contrainte croisée est laissée à
   Evoliz) ; motif du chemin d'accès réécrit sans ses délimiteurs PHP.
5. **Evoliz, débit** : une requête par seconde, rafale de 20, pour la limite documentée de 100
   requêtes par minute ; `ttl_seconds` de 1 200 (jeton de 20 minutes).
6. **Alma, source** : la référence publique ne sert pas de description entière ; 17 blocs OpenAPI
   lus dans les pages, extraits par un script gardé hors du dépôt, avec six corrections notées
   en tête de `generate.toml` ; pagination et format des listes tirés de la page « Format des
   données ». Périmètre réduit à ces 16 opérations ; sorties non décrites ; débit, bac à sable et
   notifications non déclarés. `POST /v2/orders/{order_id}/status` exclue (dépréciée).
7. **Alma, éligibilité** : les deux `POST …/eligibility` sont des lectures (`[effects]`).
8. **INPI RNE, écrit à la main** depuis les trois documentations PDF publiques (lisibles sans
   compte, non recopiées) : lectures seulement ; quatre listes à **fonctions propres**
   (`functions/inpi_rne.surql`), parce que le curseur de la page suivante est rendu dans
   l'en-tête de réponse `pagination-search-after`, qu'aucun style de pagination déclaré ne lit
   (besoin de format relevé, non réalisé : style lisant un en-tête nommé).
9. **INPI RNE, durée du jeton** : non documentée ; `ttl_seconds` choisi à 3 600, à confirmer.
   Aucune déconnexion déclarée (non documentée). Hôte de préproduction non déclaré.
10. **INPI RNE, noms des filtres** : `dateFrom` / `dateTo` des listes d'actes et de comptes pris
    dans les tableaux des paramètres (les exemples des PDF emploient aussi `from` / `to`) ;
    `companies/diff/count` déclaré avec `from` et `to` seulement.
11. **Catégories** : `evoliz` en `accounting`, `alma` en `payment`, `inpi_rne` en `public_data`
    bien qu'il exige un compte (registre public).

Non vérifié chez un fournisseur : tout ce que le `README.md` liste sous « À confirmer aux essais
réels » du lot CM1.

### 17.18. Exécution de la PR M2 (faite) — décisions hors plan de M2 (validées par le CTO le 2026-12-23 (délégation))

Réalisé, sans appel réel : en-têtes secrets joints à un jeton (L49) et encodage `base64` d'un
en-tête composé ; description : `README.md`, « En-têtes secrets joints à un jeton (lot M2) »,
et `CONNECTORS.md` §8.2. Aucun moyen, schéma, code d'erreur, table, champ ni fonction publique
SurrealQL nouveau ; `lyxal_crypto` et `lyxal_outbound` ne sont pas touchés ; le générateur
(`scripts/connect/`) non plus. Essais : `src/composite.rs`, `src/session.rs`, `src/client.rs`,
`src/package/tests.rs`, `tests/it/joined.rs`, `tests/authentifications.test.surql`, cas
enregistrés `*.session.json` de `test_auth`.

Décisions prises pendant l'exécution, absentes du plan ou qui le précisent, validées par le CTO le 2026-12-23 (délégation) :

1. **Rangement des parties** (point « non vérifié » du §17.14, tranché) : les parties d'une
   connexion `oauth2_client_credentials` sont rangées au `secret_path` de la connexion (sorte
   `api_key`, `{ parts }`, comme une clé composée), chemin que ce moyen laissait vide. Aucun
   champ `parts_path`, aucun schéma changé ; destruction par le chemin existant.
2. **Moyens couverts** : `oauth2_client_credentials` et `session`, comme l'écrit le §17.4.3 ;
   `oauth2_code` **n'est pas couvert** (ses jetons occupent déjà `secret_path` en
   `managed_token` ; il faudrait un second chemin). `parts` et `headers` y sont refusés.
3. **Façon d'appliquer le jeton** : en-têtes joints permis quand le jeton est appliqué en
   `bearer` (gabarit `token_template` compris) ou en `api_key_header` ; refusés sinon. Le nom
   de l'en-tête du jeton (`authorization`, ou `header`) est refusé aux en-têtes joints, au
   contrôle du paquet et de nouveau à l'appel.
4. **`parts` et `headers` déclarés ensemble** pour `oauth2_client_credentials` (1 à 4 parties,
   chacune utilisée) ; pour `session`, une partie est utilisée si l'appel de connexion **ou**
   un en-tête joint l'emploie.
5. **Contrôle des valeurs saisies** d'une connexion d'application : règle des parties d'un
   moyen `session` (non vides, 4 Kio, aucun caractère de contrôle), parce qu'un en-tête encodé
   porte tout texte ; une valeur hors ASCII posée dans un en-tête **sans** encodage est refusée
   à l'appel par `lyxal_outbound` (`CONNECT_SECRET_UNAVAILABLE`), pas à la création.
6. **Parties exigées** : `fn::connect_catalog_auth_check` exige `credential_parts` de toute
   connexion dont le moyen déclare des parties, et les refuse aux moyens qui n'en déclarent pas
   (règle généralisée, au lieu d'une liste de moyens).
7. **Contrôle à la publication** (`fn::connect_definition_check`, non prévu par le §17.6) :
   forme de `parts` et de `headers` vérifiée par le moteur du Core ; refusés hors
   `composite_key`, `session` et `oauth2_client_credentials`, et pour ce dernier à adresse
   choisie (`CONNECT_AUTH_MODE_UNSUPPORTED`). Gabarits, encodage et usage des parties restent
   contrôlés par `ConnectorPackage` en Rust.
8. **Parties jamais gardées en mémoire** : lues dans `lyxal_secrets` à chaque appel (un
   aller-retour de plus par appel), reprises telles quelles par le renouvellement du jeton
   après un `401`. Rien de nouveau n'est donc lié à une identité ; aucune fonction ne remplace
   les parties d'une connexion existante (`session::login_identity` inchangée).
9. **Appel de connexion et déconnexion d'un moyen `session`** : ils ne portent que ce que
   `login` et `logout` déclarent, jamais les en-têtes joints (Bridge : à confirmer à la PR CM2,
   `login.headers` existe pour l'appel de connexion).
10. **`encoding`** accepté aussi sur les en-têtes d'une clé composée et sur `login.headers`
    (§17.4.2 et §17.4.3) ; Base64 standard avec remplissage, seule valeur de la liste fermée.
11. **Réserves exactes** : la valeur d'un en-tête composé, sa forme encodée et la valeur
    `authorization` d'un jeton sont écrites dans un tampon réservé à leur taille exacte et
    refusées au-delà de `lyxal_crypto::MAX_SECRET_BYTES` (`compose_headers` réservait la taille
    du gabarit, `session::authorization` celle du gabarit plus le jeton).
12. **Route de création** (`POST /api/v1/connect/connections`) : une connexion
    `oauth2_client_credentials` accompagnée de `credentials` passe par
    `Connections::create_with_credentials` ; l'application propre d'une connexion HTTP générique
    est retirée en cas d'échec, comme avant.
13. **`test_auth`** : un moyen `oauth2_client_credentials` (façon Chorus Pro) et un en-tête
    joint au moyen `session` (façon Bridge) ; pas de cas enregistré pour le premier (le banc des
    cas ne sert pas de point de jeton) : essai d'intégration dédié.
14. **Lectures des parties, une à la fois par connexion et par nœud** (`PartsReads` de
    `src/client.rs`) : des appels simultanés d'une même connexion relisaient ensemble le même
    secret et se gênaient dans le coffre-fort (conflit de transaction rendu en
    `CONNECT_SECRET_UNAVAILABLE` ; vu sur `simultaneous_calls_share_a_single_login` dès que le
    moyen `session` de `test_auth` a reçu un en-tête joint). Seule la lecture est sous ce
    verrou, jamais l'appel HTTP ; aucune valeur n'y est gardée ; le verrou est retiré quand
    plus aucun appel ne l'attend. **Signalé, non traité** : les connexions par clé
    (`Static`) et les demandes de jeton `client_credentials` simultanées lisent le coffre-fort
    sans cette garde, comme avant M2 ; deux nœuds, ou deux connexions d'une même organisation,
    peuvent encore se gêner (à mesurer aux essais réels ; une reprise sur conflit dans
    `lyxal_secrets` serait la réponse générale).

Non vérifié chez un fournisseur : forme exacte de l'en-tête `cpro-account` de Chorus Pro
(encodage, séparateur) et en-têtes de Bridge, à confirmer à la PR CM2 et aux essais réels.

### 17.19. Exécution de la PR CM2 (faite) — décisions hors plan de CM2 (validées par le CTO le 2026-12-23 (délégation))

Réalisé, sans compte créé ni appel réel : connecteurs `chorus_pro` (22 opérations, 2 services)
et `bridge` (41 opérations, 13 services), générés par `scripts/connect/generate.py` puis relus ;
description : `README.md`, « Connecteurs Chorus Pro et Bridge (lot CM2) », et `CONNECTORS.md`
§10, §11 et §13. **Aucun changement du format du paquet ni du code Rust d'exécution de
`lyxal_connect`** (seuls ajouts dans `src/` : les deux paquets embarqués et leur inscription à
`RELEASE_CONNECTORS`) ; aucun moyen, schéma, table, champ, code d'erreur ni fonction publique
SurrealQL nouveau ; `lyxal_crypto` et `lyxal_outbound` ne sont pas touchés. Changés hors des
paquets : le générateur et ses essais, le banc de rejeu des cas (`tests/it/execute.rs`), les
libellés (`seeds/connect_i18n.surql`), la liste attendue du catalogue de la release
(`apps/lyxal-server/tests/connect_http.rs`). Essais : `recorded_cases_lot_cm2`,
`tests/connectors/{chorus_pro,bridge}.test.surql`, `LotCM2` de
`scripts/connect/tests/test_generate.py`.

Décisions prises pendant l'exécution, absentes du plan ou qui le précisent, validées par le CTO le
2026-12-23 (délégation) :

1. **Périmètre de Chorus Pro** : seule l'API « Factures » est livrée. C'est la seule dont une
   description lisible par machine est publique (copie de `betagouv/api_gouv_swaggers`,
   Swagger 2.0, sans licence : non recopiée, `[source] download` et empreinte). Portail PISTE
   (503), communauté Chorus Pro et portail des développeurs de l'AIFE injoignables le
   2026-12-23. Les autres API (Structures, Utilisateurs, Transverses, Engagements…) sont
   reportées plutôt que décrites de mémoire.
2. **Adresses de PISTE** : la description déclare l'ancien hôte de l'AIFE. Adresse de base
   `https://{environment}.piste.gouv.fr/cpro/factures` et point de jeton
   `https://{oauth_environment}.piste.gouv.fr/api/oauth/token`, hôtes et chemin repris d'un
   client public de l'API (module `account_fr_chorus` de Tryton). Deux étiquettes d'adresse de
   source `config`, de liste fermée (`api`, `sandbox-api` ; `oauth`, `sandbox-oauth`), écrites à
   la main dans `connector.json` : une seule étiquette ne suffit pas, les deux noms d'hôte ne se
   déduisent pas l'un de l'autre par un gabarit. Rien n'empêche une connexion de mêler
   production et qualification ; le jeton serait alors refusé par PISTE.
3. **Moyen de Chorus Pro** : `oauth2_client_credentials` (`client_secret_post`, portée `openid`)
   avec `parts` `login` et `password` et l'en-tête joint `cpro-account` de gabarit
   `{login}:{password}` encodé en Base64 (forme confirmée par le même client public).
   Authentification du client dans le corps choisie faute de documentation lisible ; à
   confirmer aux essais réels. L'en-tête n'est jamais une entrée (`[inputs] headers_omitted`).
4. **Réponses de Chorus Pro lues par des fonctions propres** : le service rend ses refus dans
   une réponse `200` par un `codeRetour` différent de 0, qu'aucun style d'erreur déclaré ne lit.
   Plutôt qu'un style d'erreur nouveau (changement de format), une aide
   `fn::connect_op_chorus_pro_v0_read` et une fonction de réponse par opération (22) : refus en
   `CONNECT_REMOTE_REJECTED` avec `provider_code` = le code, jamais le libellé (il peut porter
   des données de la facture) ; corps d'un succès rendu entier ; statuts d'erreur traduits
   comme le style `http_status`. **Besoin de format signalé, non réalisé** : un style d'erreur
   déclaré « code dans un succès » (pointeur et valeur de réussite) éviterait ces 22 fonctions
   et servirait d'autres API d'administrations.
5. **Effets et écritures sensibles de Chorus Pro** : douze recherches et consultations en
   `POST` déclarées en lecture (`[effects]`) ; le téléchargement reste une écriture (il marque
   les factures comme téléchargées par le destinataire). Sensibles (`[writes] sensitive`) :
   soumission, dépôt d'un flux, complément, recyclage, correction par le valideur, traitement
   d'une facture reçue ou à valider, traitement d'un rejet. Le dépôt d'un PDF ne l'est pas (il
   prépare une soumission, sans engager). Recherches paginées par leurs entrées, sans suite
   automatique.
6. **Deux moyens pour Bridge** (point « à trancher » du §17.14) : `session` (parties
   `client_id` et `client_secret`, jeton d'un utilisateur par
   `POST /v3/aggregation/authorization/token`, en-têtes `client-id` et `client-secret` joints)
   et `composite_key` (les deux en-têtes seuls). L'utilisateur est le champ `user_uuid` de la
   configuration : une connexion `session` par utilisateur Bridge. Les treize opérations que la
   référence déclare sous le jeton d'un utilisateur sont **réservées au moyen `session`** par
   `http.auth: "bearer"` (champ existant du format ; refus local pour une connexion
   `composite_key`). Les opérations de l'application restent ouvertes aux deux moyens : une
   connexion `session` les appelle avec le jeton en plus des identifiants (à confirmer aux
   essais réels). Variante `external_user_id` de l'appel de connexion reportée.
7. **Appel de connexion de Bridge** (confirme le point 9 du §17.18) : il porte les identifiants
   de l'application et la version par `login.headers` (`bridge-version` en gabarit littéral),
   jamais les en-têtes joints ; durée `ttl_seconds` de 7 200 s et échéance lue sur
   `/expires_at` ; aucune déconnexion déclarée (la référence n'en décrit pas).
8. **Listes de Bridge lues par des fonctions propres** : `pagination.next_uri` est une adresse
   relative, que le style `next_url` ne lit pas. Douze fonctions de réponse la rendent complète
   sur l'adresse du service (chemin `/v3/…`, 2 000 caractères au plus, ignorée si elle
   n'avance pas) ; la requête reste déclarée et l'adresse est contrôlée par Rust contre les
   hôtes déclarés. **Besoin de format signalé, non réalisé** : un style `next_url` acceptant
   une adresse relative à l'adresse de base éviterait ces fonctions.
9. **Exclusions et réglages de Bridge** : appel de connexion (tenu par le moyen) et pièce
   jointe d'une transaction (adresse de téléchargement sans authentification, autre hôte)
   exclus ; version `2025-01-15` fixée en en-tête ; débit d'une requête par seconde et rafale
   de 60 (le plus étroit des deux plafonds documentés) ; écritures sensibles nommées en plus
   des paiements et suppressions (utilisateur, application, sessions, consentements) ; webhooks
   non déclarés ; blocs de la référence extraits hors dépôt (licence « Proprietary »), trois
   préparations notées en tête de `generate.toml`.
10. **Générateur, réglages nouveaux** : `[functions] response` (réponse lue par une fonction
    propre : `functions.response`, ni `output` ni `errors`, pagination gardée, opération jamais
    prise pour une opération écrite à la main ; dans le cas, suite relative rendue complète,
    aucune adresse inventée quand l'exemple n'en porte pas) et `[auth.operations]` (opération
    réservée aux connexions d'un moyen). Avant ce lot, une opération à fonction propre devait
    être écrite à la main et gardée par `keep`.
11. **Générateur, cas** : en-têtes joints d'un moyen attendus dans la requête des cas
    (`session`, `oauth2_client_credentials` à parties ; Base64 compris) ; forme de cas nouvelle
    `connection: "application"` (`credentials.parts`, demande de jeton `token` attendue et
    servie) pour un moyen `oauth2_client_credentials` à parties ; `auth_mode` écrit pour toute
    connexion qui n'est pas `oauth`. Les cas existants ne changent pas.
12. **Banc de rejeu** (`tests/it/execute.rs`, lève la limite du point 13 du §17.18) : une
    connexion `application` crée l'application, crée la connexion avec ses parties, l'active et
    sert la demande de jeton, reçue une seule fois et sans aucun en-tête joint ; parties d'un
    cas `composite_key` lues dans `credentials.parts`.
13. **Cas écrits à la main** en plus des cas générés : refus de Chorus Pro rendu dans un `200`
    (`invoice_submit.refus.json`) et liste de Bridge appelée en `composite_key` avec sa page
    suivante (`provider_list.application.json`).
14. **Point à relire `sensitive` de Chorus Pro** : le rapport y range `invoice_download`
    (le générateur reconnaît « charge » dans le chemin de « telecharger ») ; note de relecture
    sans effet sur la déclaration.

Non vérifié chez un fournisseur (tout reste à confirmer aux essais réels) : chemin de
production de Chorus Pro, authentification du client et portée au point de jeton de PISTE,
recherche sans critère comme essai de connexion, codes `codeRetour`, taille des fichiers déposés
et téléchargés (réponses bornées à 4 Mio), quotas de PISTE ; opérations de l'application de
Bridge appelées avec un jeton d'utilisateur, partage du débit entre connexions d'une même
application, `next_uri` de la dernière page, durée réelle du jeton.

### 17.20. Exécution de la PR F1 (faite) — décisions hors plan de F1 (validées par le CTO le 2026-12-23 (délégation))

Réalisé, sans compte créé ni appel réel : les trois formats du §17.9 (vérification Svix,
pagination par total, fin par page vide), les deux formats facultatifs demandés avec le lot
(refus rendu dans un succès, page suivante en adresse relative) et la reprise de cinq
connecteurs (`payfit`, `helloasso`, `spendesk`, `chorus_pro`, `bridge`) ; description :
`README.md`, « Formats hors authentification (lot F1) », et `CONNECTORS.md` §5, §11, §13 et §14.
`lyxal_crypto`, `lyxal_outbound` et `lyxal_core` ne sont pas touchés ; aucune table, aucun
champ, aucun code d'erreur, aucune fonction publique SurrealQL nouvelle, aucune dépendance
nouvelle. Svix n'a demandé aucune primitive : la clé décodée de Base64 est importée par
`ExternalHmacKey` et vérifiée par le HMAC-SHA256 existant.

Changé : `src/package/{format,mod}.rs` (format et contrôle du paquet), `src/webhook/verify.rs`
et `src/webhooks.rs` (Svix, secret encodé), `src/models/webhook.rs`, `src/request.rs` et
`src/client.rs` (adresse relative), `functions/connect_declared.surql`,
`functions/connect_publish.surql`, `functions/connect_webhook.surql`,
`functions/connect_webhook_secret.surql`, `seeds/connect_i18n.surql` (deux libellés de
déclencheurs), le générateur et ses essais, les cinq paquets et leurs cas, les connecteurs
d'essai `test_openapi` et `test_echo`. Supprimés : `connectors/chorus_pro/functions/` (22
fonctions de réponse et une aide), `connectors/bridge/functions/` (12 fonctions de réponse et
leurs aides), le réglage `[functions] response` du générateur.

Décisions prises pendant l'exécution, absentes du plan ou qui le précisent, validées par le CTO le 2026-12-23
(délégation) :

1. **`pagination.total` aussi sur `offset_limit`** (le §17.9 ne nomme que `page_number`) : le
   plan comptable de Spendesk (`account_list`) se lit par décalage (`offset`, `fetch`) et rend
   `totalResults`. Suite tant que le décalage plus les éléments lus reste sous le total.
2. **Taille connue exigée avec `page_number` et `total`** : `size` est un nombre, ou une entrée
   obligatoire ou à valeur par défaut ; sinon le paquet est refusé (`declaration`), car le
   nombre d'éléments lus ne se calcule pas. Calcul : `(numéro − première page + 1) × taille <
   total`. Total absent ou non numérique : fin de liste. Spendesk : `page_size` reçoit la
   valeur par défaut 30 du service (`[inputs.defaults]`).
3. **Spendesk : quatorze listes, non quinze** : treize par pages et le plan comptable par
   décalage ; `wallet_load_list` ne rend pas de total et reste sans pagination déclarée.
4. **Sortie des listes converties sous une clé** (`{ suppliers: […] }`,
   `{ organizations: […] }`) au lieu du corps entier : rupture du contrat de sortie de 14
   opérations de Spendesk et de 3 de HelloAsso, sans appelant dans le dépôt.
5. **Svix, précisions du format** : la forme de liste `versioned` admet `timestamp_header` et
   refuse `list.timestamp` et `prefix` ; `id_header` est exigé avec le contenu
   `id.timestamp.body` et refusé sans lui ; `secret_encoding` n'est admis qu'avec un secret
   `supplied` ou `provider` ; `secret_prefix` (16 caractères au plus, lettres, chiffres, `_`,
   `-`) seulement avec `secret_encoding`. Valeur inconnue de `list.form` ou de
   `secret_encoding` : jamais acceptée à la vérification, même si elle avait passé le contrôle.
6. **Secret encodé contrôlé à la saisie** : un secret `supplied` qui ne se décode pas (préfixe
   retiré, Base64) est refusé à la création du point d'arrivée et à la rotation
   (`CONNECT_INVALID_PARAMETERS`), plutôt qu'accepté puis jamais vérifiable. Pour cela, les
   résultats de `fn::connect_webhook_create` et de `fn::connect_webhook_rotate_begin` portent
   `secret_encoding` et `secret_prefix` du déclencheur (contrat changé : champs ajoutés,
   `WebhookCreated` et `WebhookRotateBegun`).
7. **Déclencheur de PayFit sans type d'événement** : la forme des charges remises par Svix
   n'est pas documentée publiquement ; événements dédoublonnés par `svix-id`, `event_type`
   non déclaré. La version du paquet (`0.1.1`) est écrite à la main dans `connector.json` : le
   générateur ne compte pas un déclencheur écrit à la main comme un écart.
8. **Déclencheur de HelloAsso** : `webhook_manual`, clé de signature du partenaire saisie, type
   lu dans `/eventType` ; l'enregistrement de l'adresse par l'API (qui rend la clé) reste à
   faire (ROADMAP).
9. **Refus rendu dans un succès : style `success_code`** (point facultatif 5 du lot) :
   `{ style, code, success }`, `success` scalaire (texte de 128 caractères au plus, nombre ou
   booléen), exigé pour ce style et refusé pour les autres. Valeur absente ou nulle au
   pointeur : succès (les réponses de dépôt de Chorus Pro ne portent pas toutes `codeRetour`).
   Hors 2xx : statuts HTTP, avec la valeur du pointeur en `provider_code` quand elle est là.
   Écarts avec les fonctions supprimées de Chorus Pro : un corps 2xx qui n'est pas un objet est
   rendu tel quel (il était refusé en `CONNECT_RESPONSE_INVALID`) ; un refus hors 2xx porte
   `provider_code` quand le corps a un `codeRetour`.
10. **Page suivante en adresse relative** (point facultatif 6) : un chemin absolu (`/…`, jamais
    `//`, sans barre oblique inverse, espace ni caractère de contrôle, 8 Kio au plus) est admis
    dans `url` d'une description de requête et rendu complet par Rust (`src/request.rs`,
    `src/client.rs`) sur l'adresse de base de l'opération ; l'origine obtenue doit être celle
    de l'adresse de base (sinon `CONNECT_REQUEST_INVALID`), puis les contrôles ordinaires de la
    destination s'appliquent. `lyxal_outbound` n'est pas touché.
11. **Mot nu et adresse inchangée d'un `next_url` : fin de liste** : une valeur qui ne commence
    pas par `/` et ne contient pas `://` (le `"null"` de la dernière page de Bridge) n'annonce
    aucune suite, de même qu'une adresse égale à celle de la page lue. Changement pour tous les
    connecteurs à `next_url` (Microsoft, Evoliz, WhatsApp, Lucca, RNB, Data Fair, Melodi) : une
    telle valeur échouait auparavant à la requête suivante. `link_header` n'est pas concerné.
    Conséquence dans les cas enregistrés : le générateur écrit une adresse (`<base>/page-2`) à
    la place du mot d'une réponse synthétisée — 542 cas de `microsoft`, 4 de `rnb`, 1 de
    `whatsapp` et 1 de `insee_melodi` régénérés ; `data_ademe` et `data_laposte` (1 cas
    chacun) corrigés à la main de la même façon, leurs descriptions ayant changé chez l'éditeur
    depuis leur génération (régénération hors du lot).
12. **Fonctions propres supprimées et réglage `[functions] response` retiré** (zéro dette) :
    plus aucun connecteur ne l'utilise ; ses essais (`LotCM2`) sont remplacés par ceux du lot
    (`LotF1`). Le format `functions: { request, response }` d'une opération reste (`inpi_rne`,
    opérations écrites à la main).
13. **Contenus de fichier de Chorus Pro** (constat de relecture de la PR 323) : réglage nouveau
    `[inputs] base64_content` (noms de propriétés) ; `fichier_facture` et `fichier_flux`
    reçoivent `max_length` 4 000 000 et la règle `base64` du Core, au lieu de la limite par
    défaut des textes (4 096, qui refusait tout fichier de plus de 3 Kio). La limite est
    choisie sous celle du corps d'une requête (`MAX_BODY_BYTES`, 4 Mio = 4 194 304 octets,
    `src/request.rs`) : 4 000 000 de caractères, soit un fichier de 3 000 000 d'octets, et
    194 304 octets pour le reste du corps JSON. Aucun autre champ du connecteur ne porte un
    contenu (les pièces jointes sont désignées par identifiant) ; `payfit`, `spendesk`,
    `helloasso` et `bridge` n'ont aucune entrée de contenu de fichier.
14. **Description de Spendesk relue** le 2026-12-23 (empreinte nouvelle dans `coverage.md`) :
    aucune opération ajoutée ni retirée, 14 modifiées par les réglages du lot ; trois
    propositions d'interrogation de plus au rapport (non retenues dans ce lot).
15. **Connecteurs d'essai** : `test_openapi` passe de 13 à 18 opérations (version `0.1.1`) —
    total par pages, total par décalage, page vide, adresse relative, refus dans un succès —
    avec cinq cas écrits à la main (`.fin`, `.suite`, `.refus`) ; `test_echo` reçoit le
    déclencheur `svix` ; paquet refusé `packages_refused/total_sans_taille`. Dans les cas
    générés, une liste à total porte le total 1 000 (`CASE_TOTAL`) pour annoncer une suite.
16. **`x-swan-secret` relu** (§17.3) : la vérification `shared_token` avec `{ header }` le
    couvre ; rien n'est changé dans ce lot. Le déclencheur `webhook_manual` de `swan` est à
    écrire avec sa régénération (PR F2).

**Checklist de F1** (`lyxal_standards_and_checklist.md` §13) : *Architecture* — `lyxal_connect`
seulement, protocole en Rust (clé décodée, adresse rendue complète), déclarations en données.
*Core* — entrées et formes par le moteur du Core (`fn::connect_definition_check`, règle
`base64` des contenus de fichier) ; aucune règle réécrite, aucun manque. *SurrealQL* — aucune
fonction publique nouvelle ; `fn::connect_declared_*`, `fn::connect_trigger_problems`,
`fn::connect_definition_check`, `fn::connect_webhook_create` et `_rotate_begin` modifiées ;
aucun schéma changé. *Possibilités SurrealDB* — sans objet (aucune table, aucun champ, aucun
index). *Rust* — aucun `panic!`, secret décodé tenu en `SecretBytes` jusqu'à l'import de la clé,
tout appel par `lyxal_outbound`. *Erreurs* — aucun code nouveau. *Événements* — aucun.
*Cryptographie* — aucune primitive ni dépendance nouvelle (Base64 par la crate `base64` déjà
employée). *Zéro dette* — fonctions propres et réglage du générateur supprimés, sans alias.
*Validation CTO* — lot validé le 2026-12-22 (délégation) ; décisions ci-dessus **non
validées**.

**À confirmer aux essais réels** : en-têtes `svix-*` posés par PayFit et forme des charges ;
page vide en fin des listes de l'annuaire de HelloAsso ; total rendu sur chaque page par
Spendesk ; `codeRetour` et taille réellement admise d'un fichier chez Chorus Pro ; `next_uri`
de la dernière page de Bridge.

### 17.21. Exécution de la PR F2 (faite) — décisions hors plan de F2 (validées par le CTO le 2026-12-23 (délégation))

Réalisé, sans compte créé ni appel réel : la lecture du membre rendu d'une union GraphQL
(§17.9, dernière ligne), le générateur, le connecteur `swan` régénéré et son déclencheur de
webhook ; description : `README.md`, « Membre rendu d'une union GraphQL (lot F2) », et
`CONNECTORS.md` §5, §5.1, §11, §13 et §14. `lyxal_crypto`, `lyxal_outbound` et `lyxal_core` ne
sont pas touchés ; aucune table, aucun champ, aucun code d'erreur, aucune fonction publique
SurrealQL nouvelle, aucune dépendance nouvelle.

Changé : `src/package/{format,mod}.rs` (format et contrôle du paquet),
`functions/connect_declared.surql` (`fn::connect_declared_failure`), `seeds/connect_i18n.surql`
(libellé du déclencheur de Swan), le générateur (`GraphqlSchema.mutation_result`, notes du
rapport) et ses essais, le paquet `swan` (`0.1.1`), le connecteur d'essai `test_shop`
(opération `product_archive`), le paquet refusé `packages_refused/rejet_sans_type`, le rejeu
des cas (`tests/it/execute.rs`). `fn::connect_declared_request` et
`fn::connect_definition_check` ne changent pas : une déclaration d'erreurs ne touche pas la
requête, et le contrôle de la forme d'une opération déclarée est fait par `ConnectorPackage`
avant toute installation ou publication (`fn::connect_definition_check` ne contrôle que les
déclencheurs et les moyens). Rien n'est devenu inutile dans le code : aucun réglage, aucune
fonction propre, aucune branche à supprimer ; l'exclusion de `updateAccountSettings` est levée.

Décisions prises pendant l'exécution, absentes du plan ou qui le précisent, validées par le CTO le 2026-12-23 (délégation) :

1. **`errors.rejection` est un objet `{ pointer, success }`** (le §17.9 dit « pointeur du
   résultat ») : `success` nomme les types de succès de l'union (1 à 16 noms GraphQL
   distincts). Un type rendu hors de cette liste est un rejet. Raison : le style ne peut pas
   reconnaître un rejet par son nom (convention propre à chaque service), et lister les succès
   (un ou deux) est plus court et plus sûr que lister les rejets (jusqu'à quinze par mutation
   chez Swan) : un rejet ajouté par le service est lu sans régénération. Un succès ajouté par le
   service serait lu comme un rejet (son type en `provider_code`) jusqu'à la régénération,
   jamais comme un succès mal rendu.
2. **Le libellé d'un rejet (`message`) n'est ni sélectionné ni lu** (le §17.9 prévoyait
   `__typename` et `message` lus) : consigne de la mission du lot — `provider_code` est le nom
   du type, jamais un libellé libre qui peut porter des données personnelles ; même règle que
   `success_code` au lot F1. Conséquence : **les documents des 104 mutations ne changent pas**
   (`__typename` était déjà sélectionné), seuls leurs `errors` changent ; aucun cas enregistré
   généré n'est modifié.
3. **`provider_code` limité à un nom GraphQL** (`^[A-Za-z_][A-Za-z0-9_]{0,127}$`) : un
   `__typename` d'une autre forme reste un refus, sans code du fournisseur.
4. **Ordre de lecture** : statut HTTP et `errors` GraphQL d'abord (règles inchangées du style :
   débit, identifiants, portée), puis `user_errors`, puis le membre rendu. Le rejet n'est lu
   que dans une réponse `2xx` sans `errors`. Résultat nul, absent, liste ou `__typename` non
   textuel : aucun rejet lu, la sortie décide (`CONNECT_RESPONSE_INVALID` pour un pointeur sans
   valeur, comme avant).
5. **Contrôle du paquet** : `rejection` admis pour le style `graphql_errors` et l'effet `write`
   seulement (une requête en union rend son union entière, sans rejet), pointeur sous `/data/`,
   document qui contient `__typename` (contrôle par le texte du document : le paquet n'analyse
   pas la sélection). Paquet refusé d'essai : `packages_refused/rejet_sans_type`.
6. **Mutation sans champ de succès unique : membre de succès rendu entier** (sortie
   `/data/<champ>`, avec `__typename`) au lieu d'« à régler ou à exclure » ; ses membres de
   rejet ne sont plus sélectionnés par le générateur. `update_account_settings` de Swan (deux
   succès sans champ commun) est **ajoutée**, écriture sensible (elle lève la vérification du
   bénéficiaire des virements groupés) : 166 opérations, 49 exclues. Les 14 succès à plusieurs
   champs gardent leur entrée `[graphql.results]` (sortie inchangée : « un succès sort comme
   avant ») ; rendre le succès entier serait une rupture de leur sortie (ROADMAP).
7. **`verifyBeneficiary` reste exclue** : annoncée en développement par le schéma, et son
   succès rend un jeton de vérification à remettre au virement (une opération ne rend pas de
   jeton aujourd'hui : précédent `requestTerminalConnectionToken`). À décider quand Swan la
   sert.
8. **Déclencheur `events` de Swan** (§17.20 point 16) : `webhook_manual`, vérification
   `shared_token` sur l'en-tête `x-swan-secret`, secret **saisi** (`supplied`), identifiant
   `/eventId`, type `/eventType`. Le secret est choisi par la personne dans Swan (36 caractères
   au plus selon le schéma, UUID conseillé) : un secret tiré par Lyxal (43 caractères) ne
   tiendrait pas. Aucune opération ne le rend ni ne le reçoit : `addWebhookSubscription`,
   `updateWebhookSubscription` et `probeWebhookEndpoint` restent exclues,
   `WebhookSubscription.secret` jamais sélectionné. La création de l'abonnement par l'API
   (schéma d'abonnement en Rust) reste à faire (ROADMAP). **Point relevé, non traité** : aucun
   déclencheur à secret saisi n'impose de longueur minimale ; pour un jeton partagé, un secret
   faible est le seul rempart du point d'arrivée (avec la limite de débit) — règle commune à
   décider.
9. **Version de `swan` : `0.1.1`** (calculée par le générateur : ajout et modifications
   compatibles). Le changement de code d'un rejet (`CONNECT_RESPONSE_INVALID` →
   `CONNECT_REMOTE_REJECTED`) est une rupture de contrat pour un appelant qui lisait l'ancien
   code ; aucun appelant dans le dépôt (régime zéro dette, §0).
10. **`provider_code` facultatif d'un cas enregistré** : un cas d'erreur écrit à la main peut
    porter `provider_code`, comparé au détail de l'erreur par le rejeu
    (`tests/it/execute.rs`) ; les cas existants ne changent pas.
11. **Connecteur d'essai : `test_shop`** (écrit à la main) plutôt que `test_graphql`
    (généré) : opération `product_archive`, cas de succès et cas de rejet. Le générateur est
    éprouvé par ses essais (`UnionResults`) et par `swan` ; activer `union_results` dans
    `test_graphql` aurait changé son document de recherche, qui éprouve les unions non
    développées.
12. **Cas de `swan`** : `close_account.rejection` et `initiate_credit_transfers.rejection`
    (écrits au lot C6 bis) attendent maintenant `CONNECT_REMOTE_REJECTED` et le type du rejet ;
    `update_account_settings.pending` (second membre de succès) et `.rejection` ajoutés.

**Checklist de F2** (`lyxal_standards_and_checklist.md` §13) : *Architecture* — `lyxal_connect`
seulement ; lecture de la réponse en SurrealQL (déclaration en données), contrôle du paquet en
Rust. *Core* — aucune entrée d'appelant nouvelle ; la réponse d'un service n'est pas une
entrée validée par le Core (forme du nom contrôlée comme les autres codes de fournisseur) ;
aucun manque. *SurrealQL* — aucune fonction publique nouvelle ; `fn::connect_declared_failure`
(interne) modifiée ; aucun schéma changé. *Possibilités SurrealDB* — sans objet (aucune table,
aucun champ, aucun index). *Rust* — aucun `panic!`, aucun appel sortant nouveau. *Erreurs* —
aucun code nouveau (`CONNECT_REMOTE_REJECTED` réutilisé). *Événements* — aucun.
*Cryptographie* — rien (vérification `shared_token` existante). *Zéro dette* — rien gardé pour
compatibilité ; exclusion levée ; documents à l'état actuel. *Validation CTO* — lot validé le
2026-12-22 (délégation) ; décisions ci-dessus **non validées**.

**À confirmer aux essais réels** : noms des types de rejet réellement rendus par Swan et
présence de `__typename` dans chaque résultat ; absence d'`errors` à côté d'un rejet ; en-tête
`x-swan-secret`, champs `eventId` et `eventType` des charges des webhooks de Swan.

### 17.22. Exécution de la PR M3 (faite) — décisions hors plan de M3 (validées par le CTO le 2026-12-23 (délégation))

PR M3 (§17.4.4, décision **L50**, points 5 et 6 du §17.13 décidés par le CTO le 2026-12-23) :
signature HTTP de chaque requête par la clé privée RSA de l'application. Ce qui existe est
décrit par le `README.md` (« Signature HTTP des requêtes (lot M3) ») et `CONNECTORS.md` §8.3.
**Aucune primitive, fonction ni dépendance nouvelle dans `lyxal_crypto`** : la signature est
`RsaSigningKey::sign_rs256` (RSASSA-PKCS1-v1_5 SHA-256, exactement l'algorithme `rsa-sha256` du
brouillon « HTTP Signatures »), l'empreinte du corps `sha256`, l'import de la clé
`import_pkcs8` / `import_pkcs1`, la vérification des essais `RsaPublicKey::verify_rs256` ; seule
une ligne d'usage est ajoutée à `API_CONTRACT.md`. Aucun besoin cryptographique nouveau n'a été
rencontré. Le connecteur `fintecture` (CM3) n'est pas écrit.

Décisions prises pendant l'exécution, absentes du plan ou qui s'en écartent, validées par
le CTO le 2026-12-23 (délégation) :

1. **Moyens qui peuvent signer** : `request_signature` est admis pour `oauth2_code` et
   `oauth2_client_credentials` seulement (les moyens qui ont une application, puisque la clé
   est rangée avec elle — point 6), et pour un connecteur à hôtes déclarés seulement
   (`CONNECT_AUTH_MODE_UNSUPPORTED` sinon). Le plan disait « un moyen », sans liste.
2. **Listes fermées de la déclaration** : `key_id` vaut `app.client_id` (seule valeur) et
   `digest` vaut `sha-256` (seule valeur) ; `request_id_header` est facultatif (nom en
   minuscules, ni réservé, ni `signature`, `digest`, `date`, ni l'en-tête du jeton ou d'un
   en-tête joint). Une autre source d'identifiant de clé (Fintecture pourrait en exiger une)
   sera une valeur de plus de la liste, à décider au lot CM3.
3. **La demande de jeton n'est pas signée** (inconnue du §17.4.4) : seules les requêtes des
   opérations authentifiées, l'essai et le « qui suis-je » le sont. À confirmer avec la
   référence de Fintecture au lot CM3 ; si elle l'exige, c'est un complément de
   `lyxal_outbound` (demandes de jeton) à planifier.
4. **Deux champs sur `connect_app` au lieu d'un** : `signing_key_path` (`READONLY`, posé à la
   création quand un moyen du connecteur déclare `request_signature`, sinon absent) et
   `signing_key_configured` (booléen rangé, changé en session système seulement, gardé par
   l'événement de la table) ; `fn::connect_app_view` projette les deux. Le plan prévoyait le
   chemin et une projection calculée : SurrealQL ne lit pas le coffre-fort d'une autre fiche
   sans coût à chaque lecture de la liste, et la garde interdit qu'une personne déclare une clé
   rangée.
5. **Deux fonctions SurrealQL nouvelles** (le §17.6 disait « aucune fonction publique
   nouvelle ») : `fn::connect_app_signing_key_stored($params)` et
   `fn::connect_app_signing_key_destroy($params)`, réservées à la session système
   (`CONNECT_PERMISSION_DENIED` sinon), appelées par l'hôte après l'écriture de la clé dans
   `lyxal_secrets` et avant la suppression de l'application ; internes nouvelles :
   `fn::connect_app_methods`, `fn::connect_app_signing_path`.
6. **La clé se remet à part de la création de l'application** :
   `Connections::store_app_signing_key(caller, app, clé)` (droits de l'appelant vérifiés par
   `fn::connect_app_get`, clé importée, fiche de sorte `signing_key` du coffre-fort créée
   `restricted` pour le seul consommateur `lyxal_connect`, valeur écrite, état noté en session
   système) et route `PUT /api/v1/connect/apps/{id}/signing-key`. Remettre une nouvelle clé
   remplace l'ancienne (rotation simple, sans chevauchement). `AppCreateParams` est inchangé,
   comme le plan le voulait.
7. **Destruction de la clé avant la suppression de l'application, pas par
   `fn::connect_app_cleanup`** (le plan nommait cette fonction) : `fn::connect_app_cleanup` ne
   traite que les applications propres à une connexion du connecteur HTTP générique, à adresse
   choisie, où la signature est refusée. `fn::connect_app_delete` refuse
   (`CONNECT_INVALID_PARAMETERS`) tant que la clé est rangée ;
   `Connections::delete_app(caller, app)` (route `DELETE /api/v1/connect/apps/{id}`, nouvelle)
   vérifie les droits de l'appelant, détruit la clé par `fn::connect_app_signing_key_destroy`
   (`CONNECT_APP_IN_USE` tant qu'une connexion non supprimée s'en sert ; destruction immédiate
   par `fn::secrets_consumer_secret_destroy`) puis supprime l'application au nom de l'appelant.
   Suppression d'une **organisation** : ses applications partent avec elle comme aujourd'hui ; la
   fiche de la clé reste dans le coffre-fort de l'organisation supprimée, comme le secret
   client aujourd'hui (même traitement, à décider ensemble — ROADMAP).
8. **`fn::connect_call_context` et `OperationPrepared` non modifiés** (le §17.5 annonçait le
   chemin de la clé dans la préparation) : le moyen préparé porte déjà `request_signature` et
   l'application ; `ConnectClient` lit l'application en session système puis la clé dans
   `lyxal_secrets` **à chaque appel** (jamais gardée en mémoire, une lecture à la fois par
   application et par nœud). Coût : un aller-retour de base et une lecture du coffre-fort de
   plus par appel signé (mesure à faire aux essais réels ; un cache par nœud serait une
   décision à part).
9. **Refus fermé** : application absente, sans chemin de clé ou sans clé rangée — l'appel est
   refusé en `CONNECT_SIGNING_KEY_INVALID` **avant tout envoi** ; il n'y a pas de mode « bac à
   sable sans signature ». Le code sert donc à l'enregistrement (clé illisible) et à l'appel
   (clé absente) ; la master data le dit.
10. **Identifiant de requête** : UUID v4 tiré par `OsRng`, le même pour tous les essais de
    transport d'un envoi (plan) ; une reprise décidée par `lyxal_connect` (renouvellement du
    jeton après un `401`, page suivante) est un nouvel envoi et tire un nouvel identifiant.
11. **Signature refusée par le fournisseur** : le plan annonçait `CONNECT_REMOTE_AUTH_FAILED`
    sans nouvelle tentative. Le classement existant est gardé tel quel : un `401` déclenche un
    renouvellement du jeton puis rend `CONNECT_REMOTE_AUTH_FAILED` ; un `403` rend
    `CONNECT_REMOTE_REJECTED` sans reprise. Distinguer un refus de signature d'un refus de
    jeton demanderait une règle par fournisseur (style d'erreur), à écrire au lot CM3 si la
    référence de Fintecture le permet.
12. **`whoami_with_token` reçoit l'application** (`app: &str`) : le « qui suis-je » du retour
    d'un parcours OAuth est signé comme les autres requêtes ; appelant (`src/oauth.rs`) mis à
    jour.
13. **Vecteurs du brouillon** : la clé d'essai publiée par le brouillon « HTTP Signatures » est
    une RSA de 1024 bits, que `lyxal_crypto` refuse (2048 bits au moins) : ses signatures ne
    sont pas rejouées. Les essais reprennent du brouillon le vecteur `Digest` et la chaîne
    signée, et vérifient les signatures par `RsaPublicKey::verify_rs256` avec la clé d'essai de
    2048 bits de `lyxal_crypto` (`tests/fixtures/rsa2048_test_only.pkcs8.b64`).
14. **En-têtes de la signature** : `Signature` porte `keyId`, `algorithm="rsa-sha256"`,
    `headers` et `signature` (Base64 standard) ; `Date` au format IMF-fixdate de l'essai ;
    `Digest: SHA-256=<Base64>` seulement quand la requête a un corps ; `host` n'est pas signé
    (le plan ne le listait pas). Les en-têtes `signature`, `digest`, `date` et celui de
    l'identifiant de requête sont refusés aux fonctions de requête d'un connecteur qui signe.
15. **Clé acceptée** : RSA de 2048 à 4096 bits, PEM PKCS#8 ou PKCS#1, 16 Kio au plus (bornes
    de `lyxal_crypto` et de la clé d'application GitHub) ; rangée en PEM PKCS#8
    (`{ "private_key": … }`).
16. **Connecteur d'essai** : `test_auth` gagne un moyen `oauth2_code` signé ; toute application
    de `test_auth` reçoit donc un chemin de clé, et seules ses connexions `oauth2_code`
    signent. Cas enregistrés `me_get.signed` et `note_create.signed` (clé facultative
    `signature` d'un cas : identifiant de clé et composants attendus, signature vérifiée au
    rejeu par la clé publique). Le générateur (`scripts/connect/generate.py`) n'est pas
    touché : `request_signature` s'écrit dans `[auth] entries`, et les cas d'un connecteur
    généré ne portent pas encore `signature` (à faire avec CM3).

**Checklist de M3** (`lyxal_standards_and_checklist.md` §13) : *Architecture* —
`lyxal_outbound` (mécanisme sans état `auth::http_signature`), `lyxal_connect` (déclaration,
clé de l'application, exécution), `lyxal-server` (deux routes) ; aucune dépendance nouvelle
entre modules ni vers un paquet AGPL. *Core* — entrées des deux fonctions nouvelles par
`fn::validation_fields_execute`, forme de `request_signature` par le moteur du Core dans
`fn::connect_definition_check` ; aucun manque. *SurrealQL* — deux fonctions de session système
nouvelles (point 5), `COMMENT`, écriture vérifiée (`CONNECT_WRITE_FORBIDDEN`), banc sous
identités (`tests/authentifications.test.surql`) ; `lyxal_connect` n'a pas de migration (schéma
`schema/03_connect_app.surql` réécrit en place). *Possibilités SurrealDB* — deux champs de plus
sur une table existante, garde par l'événement existant de la table ; rien d'autre (ni index,
ni relation, ni requête en direct : la clé n'est pas en base). *Rust* — `AppView` étendue,
wrappers `store.call_fn`, aucun `panic!`, clé en `SecretString` / `RsaSigningKey`, `Debug`
masqué, tout appel par `lyxal_outbound`. *Erreurs* — `CONNECT_SIGNING_KEY_INVALID` (thème
applications), 74 codes. *Événements* — aucun événement nouveau ; journal : aucune écriture
nouvelle (l'état de la clé n'est pas journalisé — ROADMAP). *Cryptographie* — `lyxal_crypto`
inchangé hors une ligne de son contrat ; `OsRng` pour l'identifiant de requête ; aucune crate
cryptographique ajoutée. *Zéro dette* — aucun alias ; appelants mis à jour ; documents à
l'état actuel. *Validation CTO* — M3 validée le 2026-12-23 ; décisions ci-dessus **non
validées**.

**À confirmer aux essais réels** (Fintecture, lot CM3) : liste exacte des composants signés et
leur ordre, casse et forme de `keyId`, `Digest` exigé ou non sur une requête sans corps,
tolérance d'horloge sur `Date`, signature de la demande de jeton, taille de clé exigée, code
rendu pour une signature refusée, points qui n'exigent pas de signature.

### 17.23. Exécution de la PR CM3 (faite) — décisions hors plan de CM3 (validées par le CTO le 2026-12-23 (délégation))

PR CM3 (§17.12, ligne 7) : connecteur `fintecture`, généré par `scripts/connect/generate.py`
depuis la référence publique de Fintecture puis relu. Ce qui existe est décrit par le
`README.md` (« Connecteur Fintecture (lot CM3) ») et `CONNECTORS.md` (§8.4, §10, §11.2).
**Rien n'est changé dans `lyxal_crypto` ni dans `lyxal_core`** ; aucune dépendance nouvelle ;
aucun compte créé, aucune API appelée avec des identifiants.

**Source.** Fintecture ne publie pas de description d'un seul tenant : chacune des 73 pages de
`https://doc.fintecture.com/reference/<page>.md` (index `llms.txt`) porte le bloc OpenAPI 3.0.3
de son opération. Aucune licence : les blocs ne sont pas recopiés (empreinte notée dans
`connectors/fintecture/coverage.md`). Guides lus : signature HTTP, demandes de jeton (PIS,
paiement sortant, AIS, clients, mandats, OAC), webhooks.

**Ce que la référence exige et ce que M3 signe.** La signature de M3 est exactement celle de
Fintecture : `keyId` = `app_id` (identifiant du client), `rsa-sha256`, composants
`(request-target) date x-request-id` sans corps et `(request-target) date digest x-request-id`
avec corps, `(request-target)` avec la chaîne de requête, `Digest: SHA-256=<Base64>` des
octets envoyés, `x-request-id` en UUID v4, demande de jeton non signée. Les questions ouvertes
des points 2 et 3 du §17.22 sont closes sans changement. Trois écarts hors de la signature :

* la **demande de jeton** exige, en plus du `Basic`, le champ de formulaire `app_id` (égal à
  l'identifiant du client ; `400` sinon) — décision 1 ;
* le **bac à sable** est un autre hôte (`api.sandbox.fintecture.com`) aux identifiants
  distincts — décision 3 ;
* les **webhooks** sont « signés » par un chiffrement RSA sous la clé publique de l'application,
  à déchiffrer par sa clé privée — décision 5.

Décisions prises pendant l'exécution, absentes du plan ou qui s'en écartent, validées par
le CTO le 2026-12-23 (délégation) :

1. **Champs supplémentaires de la demande de jeton** (`token_params`, ajout de format décidé
   par le coordinateur pendant l'exécution, validé par le CTO le 2026-12-23, délégation) : un moyen
   `oauth2_client_credentials` d'un connecteur à hôtes déclarés peut déclarer 1 à 4 champs de
   formulaire ajoutés à sa demande de jeton, `{ name, source }`. Liste fermée des sources :
   `client_id` (identifiant du client de l'application) — jamais le secret, jamais une valeur
   libre ni une entrée. Nom en minuscules, chiffres et `_`, distinct des champs de la demande
   (`grant_type`, `scope`, `client_id`, `client_secret`, `assertion`…). Absent : comportement
   inchangé. `lyxal_outbound::auth::oauth2::client_credentials` reçoit ces champs (paramètre
   `extra`, contrôlé avant tout envoi ; `token_param_name`, `TOKEN_PARAMS_MAX`) : **changement
   de signature d'une fonction publique de `lyxal_outbound`**, seul appelant (`lyxal_connect`)
   mis à jour. Contrôle : `ConnectorPackage` (`src/token_params.rs`) et
   `fn::connect_definition_check` (moteur du Core, règle `forbidden_values`). Une déclaration
   illisible à l'appel rend `CONNECT_DEFINITION_INVALID` sans rien envoyer. Aucun code d'erreur
   nouveau. Essais : paquet refusé `packages_refused/jeton_champ_secret`, `test_auth` (moyen
   `oauth2_client_credentials` déclarant `app_id`, cas `me_get.application`).
2. **Périmètre : 11 opérations PIS** (paiements, reversements, transactions) sous le jeton
   d'application de portée `pis`. Exclues avec leur raison (62) : demande et renouvellement de
   jeton (reçoivent le secret, rendent un jeton), simulations du bac à sable, **virement
   sortant** `request-for-payout` (portée `payout` d'une application de paiement sortant
   inscrite à part : le moyen demande la seule portée `pis`), AIS (parcours d'autorisation
   propre à chaque banque, hors OAuth 2.0 standard), ressources `/res/v1` (en-tête `app_id`
   seul), clients et vérifications (portée `customers`), mandats électroniques (portée
   `e-mandates`), API d'administration OAC (bêta, autre client, création d'application qui rend
   son secret). Aucune opération retenue ne reçoit ni ne rend un secret (entrées, réponses
   décrites et cas relus). Le coordinateur annonçait 12 opérations : le virement sortant est
   retiré pour la raison ci-dessus.
3. **Production seulement** (`api.fintecture.com`) : une étiquette d'adresse vaut un label DNS
   entier et ne peut pas ajouter ni retirer le label `sandbox` ; bac à sable reporté
   (ROADMAP). La signature étant obligatoire en production, la clé de signature de
   l'application doit être rangée avant le premier appel (`CONNECT_SIGNING_KEY_INVALID` sinon).
4. **Écritures sensibles** nommées à la relecture : `pis_connect_create`,
   `pis_request_to_pay_create`, `pis_refund_create`, `pis_payment_update`. Aucun en-tête
   d'idempotence n'est documenté : aucune écriture n'est rejouée après une issue inconnue.
5. **Aucun déclencheur de webhook** : la vérification demande un déchiffrement RSA par la clé
   privée de l'application, que `lyxal_crypto` n'offre pas. **Besoin cryptographique signalé au
   CTO** (`lyxal_standards_and_checklist.md` §11.3), rien n'est écrit (ROADMAP).
6. **Refus de signature** (point 11 du §17.22) : la référence rend ces refus avec un code dans
   `errors[0].code` (`invalid_digest`, `missing_header_*`, `verification_failed`). Le style
   d'erreur déclaré (`json_pointer` sur `/errors/0/code`) le rend dans `provider_code` ; le
   classement par statut est gardé, aucune règle propre.
7. **Entrées** : téléphone du payeur (`psu_phone`, `psu_phone_prefix`) en texte libre (numéro
   national et préfixe envoyés à part, que la règle E.164 du Core refuserait) ; dates des
   filtres au motif `AAAA-MM-JJ` de la référence, dont les exemples (date et heure) sont
   remplacés dans les cas ; exemples personnels remplacés par des valeurs fictives.
8. **Générateur** : cas d'une connexion d'application rejoués avec leur demande de jeton aussi
   quand le moyen déclare `token_params` (champs cherchés dans le formulaire, sans parties
   saisies) ; clé `signature { key_id, headers }` écrite dans chaque cas d'un moyen qui déclare
   `request_signature` (`digest` quand la requête a un corps). Banc de rejeu : connexion
   d'application sans parties, clé de signature d'essai rangée au premier cas signé, demande
   de jeton jamais signée.
9. **Secret client d'une application détruit à sa suppression** (constat sur la PR M3, ajout
   demandé par le coordinateur, validé par le CTO le 2026-12-23, délégation) : `Connections::delete_app` détruit la
   clé de signature, puis le secret client (`fn::connect_app_secret_destroy`, session système,
   `fn::secrets_consumer_secret_destroy` de `lyxal_secrets`, inchangé), puis supprime
   l'application ; un échec du coffre-fort arrête la suppression (`CONNECT_SECRET_UNAVAILABLE`),
   rejouable. Une fiche qui n'est pas celle du seul consommateur `lyxal_connect` (autre
   consommateur, visibilité `revealable`) est **laissée en place** et la suppression continue :
   c'est le cas d'une fiche créée sans `visibility: "restricted"`. **Contrat changé** :
   `fn::connect_app_delete` rend `{ app }` et plus `secret_path` (`AppDeleted`), la route
   `DELETE /api/v1/connect/apps/{id}` ne rend plus de chemin.

**Checklist de CM3** (`lyxal_standards_and_checklist.md` §13) : *Architecture* — `lyxal_outbound`
(champs de la demande `client_credentials`), `lyxal_connect` (déclaration, connecteur,
suppression d'une application) ; aucune dépendance nouvelle. *Core* — entrées de
`fn::connect_app_secret_destroy` par `fn::validation_fields_execute`, forme de `token_params`
par le moteur du Core ; entrées du connecteur en règles du Core ; aucun manque. *SurrealQL* —
une fonction de session système nouvelle, `COMMENT`, banc sous identités ; pas de migration ni
de schéma touché. *Possibilités SurrealDB* — aucune table, aucun champ, aucun index nouveau :
rien à évaluer. *Rust* — `AppSecretDestroyed`, wrapper `store.call_fn`, aucun `panic!`, aucun
secret exposé, tout appel par `lyxal_outbound`. *Erreurs* — aucun code nouveau. *Événements* —
aucun. *Cryptographie* — `lyxal_crypto` inchangé ; besoin signalé (point 5). *Zéro dette* —
contrats changés répercutés sur leurs appelants ; documents à l'état actuel. *Validation CTO* —
décisions ci-dessus **non validées**.

**À confirmer aux essais réels** : portée `pis` acceptée telle quelle (la référence la dit
insensible à la casse), durée du jeton (3 600 s annoncées), tolérance d'horloge sur `Date`,
taille de clé exigée, statut rendu pour une signature refusée, forme de `links.next` de la
liste des transactions (la référence montre un chemin `/v1/transactions`), débit toléré (non
documenté), `PATCH` d'un paiement hors de l'annulation.

### 17.24. Lot C7 ter et fermeture d'une application avant la destruction de ses secrets (faits) — décisions hors plan validées par le CTO le 2026-12-23 (délégation)

Deux travaux dans un même changement. Ce qui existe est décrit par le `README.md` (« Fermeture
d'une application avant la destruction de ses secrets », « Connecteurs du lot C7 ter »,
« Décisions prises au lot C7 ter »), `CONNECTORS.md` (§13) et `ROADMAP.md` (« Compléments du lot
C7 ter »). **Rien n'est changé dans `lyxal_secrets`, `lyxal_crypto`, `lyxal_core` ni
`lyxal_outbound`** ; aucune dépendance nouvelle ; ni le format de paquet ni le code Rust
d'exécution ne changent ; aucun compte créé, aucune API appelée avec des identifiants.

**A. Correction : application fermée avant la destruction de ses secrets.** Constat sur CM3
(§17.23, point 9) : entre `fn::connect_app_signing_key_destroy` / `fn::connect_app_secret_destroy`
(session système) et `fn::connect_app_delete`, `fn::connect_connection_create` acceptait encore
l'application.

1. `fn::connect_app_close($app)` (interne, session système) : `CONNECT_APP_IN_USE` si une
   connexion non supprimée se sert de l'application, sinon `state = "disabled"` et `guarded_at`
   posés ; appelée en tête des deux fonctions de destruction, donc dans la transaction du
   contrôle et avant tout appel au coffre-fort. **À valider** : une destruction en échec laisse
   l'application désactivée (rouverte par `fn::connect_app_update`).
2. Champ `connect_app.guarded_at` (`option<datetime>`) et événement
   `connect_connection_app_guard` sur `connect_connection` : une connexion non supprimée qui se
   rattache à une application (création ; changement d'application à la réautorisation) écrit
   la ligne de l'application (`WHERE state = "active"`), sinon `THROW "CONNECT_APP_DISABLED"`.
   **À valider** : un `DEFINE EVENT` d'une table du module écrit une autre table du même module
   (aucun autre module touché, aucun effet de bord externe) ; c'est la seule façon trouvée de
   faire entrer en conflit deux transactions qui, sinon, ne font que se lire (isolation par
   instantané : les deux étaient validées), l'auteur d'une connexion n'ayant pas le droit
   d'écrire l'application.
3. `connect_app_event` ignore une écriture de garde seule (ni journal ni événement
   `connect.app.*`). **À valider.**
4. Parcours OAuth : `fn::connect_oauth_consume` et `fn::connect_oauth_complete` refusent
   `CONNECT_APP_DISABLED` (code existant) quand l'application du parcours n'est plus active.
   **À valider** : changement de comportement pour une application désactivée à la main pendant
   un parcours (il concluait).
5. Contrats : aucune signature publique changée ; aucun code d'erreur nouveau ; `Connections::delete_app`
   inchangée (documentation seulement) ; aucune migration (schéma déclaré par `schema/`, base
   de développement recréée, §0).

**Prouvé** (binaire `surreal` 3.3.4, module installé, hors dépôt) : moteurs `memory`, `rocksdb`
et `surrealkv` — courses dirigées (les deux transactions ont lu avant l'écriture de l'autre) :
une seule validée, l'autre en conflit ; courses libres (300 sur `memory`, 100 par moteur de
disque) : jamais de connexion vivante sur une application fermée ; la même course sans la garde
laisse cet état dans plus de 97 % des tirages. **Non prouvé** : TiKV (indisponible) ; la garde
repose sur la détection des conflits écriture-écriture du moteur. **Résiduel connu** : une
réautorisation qui bascule une connexion vers une autre application, fermée pendant l'échange,
est refusée par la garde (la connexion garde son ancienne application) ; les jetons obtenus
sont détruits par l'hôte comme pour tout parcours refusé.

*Possibilités SurrealDB évaluées* : événement de table (`DEFINE EVENT`) — **utilisé** pour la
garde (s'exécute sans les permissions de l'appelant, dans sa transaction) ; champ `VALUE` ou
`COMPUTED` — non retenu (n'écrit pas une autre ligne) ; index unique — non retenu (interdit deux
lignes, pas « une connexion vivante et une application fermée ») ; table de relation, plein
texte, `LIVE`, `CHANGEFEED`, séquences, vues, accès, champs souples — sans objet ; transactions
— la garde et le contrôle sont dans la transaction de l'appel ; permissions — inchangées.

**B. Lot C7 ter** (programme France, §8.2 ; quinze services visés).

1. **Livrés** : `ringover` (OpenAPI 3.1.1 « Ringover Public API » 2.1.0, licence propriétaire,
   non recopiée ; clé d'API posée telle quelle, `token_template` `{token}` ; région en étiquette
   d'adresse ; 165 opérations dans 10 services, 36 exclues) et `iadvize` (schéma GraphQL sans
   licence, non recopié, chaîne G2 ; moyen `session` par adresse électronique et mot de passe ;
   55 opérations dans 6 services, 23 exclues). Un cas enregistré par opération, rejoué
   (`recorded_cases_lot_c7_ter`).
2. **À valider — périmètre** : deux connecteurs au lieu des trois à cinq attendus. Didomi et
   Docage ont une description publique mais pas de connecteur honnête avec les formats
   existants (ROADMAP) ; onze services sans description publique lisible par machine.
3. **À valider — catégorie** `telephony` nouvelle (libellés dans `seeds/connect_i18n.surql`).
4. **À valider — Ringover** : région en étiquette d'adresse `config` (liste fermée) ; les 7
   opérations des webhooks exclues (clés de signature rendues) et aucun déclencheur ; codes
   d'accès des conférences et des réunions exclus comme des secrets ; numéros d'exemple
   **entiers** de la description gardés dans les cas (numéros de démonstration du fournisseur,
   que `[cases.replace]` ne remplace pas), adresses, noms et numéros en texte remplacés.
5. **À valider — iAdvize** : texte SDL extrait hors dépôt du script de la documentation
   statique publique (aucun fichier de schéma servi seul) ; moyen `session` employé pour un
   échange OAuth 2.0 par mot de passe ; 8 mutations à `userErrors` et 2 anonymisations exclues
   (un refus sortirait comme un succès) ; `publicKey` de la messagerie authentifiée traité comme
   une clé (mutation exclue, champ jamais sélectionné).
6. **À valider — générateur** (seul changement, testé par `scripts/connect/tests`) : un entier
   d'exemple hors de l'intervalle signé de 64 bits est écarté des cas enregistrés (valeur
   minimale du schéma à la place) : l'exemple `uint64` d'un identifiant de Ringover était lu
   par SurrealDB comme un flottant arrondi et le cas ne se rejouait pas à l'identique. Sortie
   des connecteurs existants inchangée (`check_connectors.py`).
7. **Signalé, rien d'écrit** : un identifiant `uint64` au-delà de 2^63 − 1 rendu en nombre JSON
   par un service est arrondi par la base dans la sortie d'une opération (limite du format,
   pas propre à Ringover) : à confirmer aux essais réels de Ringover (`call_id`, `channel_id`)
   et, s'il se produit, à porter au CTO (lecture en texte par le transport) ; corps de requête
   d'un `GET` (Docage) ; liste de refus rendue à côté d'un objet nul dans un `200` GraphQL
   (iAdvize).

**Checklist** (`lyxal_standards_and_checklist.md` §13) : *Architecture* — tout reste dans
`lyxal_connect` ; aucune dépendance nouvelle. *Core* — aucune entrée nouvelle (fonction interne
appelée avec la ligne lue) ; entrées des connecteurs en règles du Core ; manque déjà connu (UUID
en texte : `regex`). *SurrealQL* — une fonction interne, un champ, un événement ; `COMMENT` ;
écritures vérifiées (`CONNECT_WRITE_FORBIDDEN`) ; bancs sous identités. *Rust* — aucun code
d'exécution changé ; essais `tests/it/app_close.rs`, `tests/it/oauth.rs`. *Erreurs* — aucun code
nouveau. *Événements* — aucun événement `connect.*` nouveau. *Cryptographie* — inchangée.
*Zéro dette* — aucune migration, aucun alias, documents à l'état actuel. *Validation CTO* —
décisions ci-dessus **validées par le CTO le 2026-12-23 (délégation)**.

### 17.25. Lot C7 quater : hébergeurs français (fait) — décisions hors plan validées par le CTO le 2026-12-23 (délégation)

Ce qui existe est décrit par le `README.md` (« Connecteurs du lot C7 quater », « Décisions
prises au lot C7 quater »), `CONNECTORS.md` (§13) et `ROADMAP.md` (« Compléments du lot
C7 quater »). **Rien n'est changé dans `lyxal_crypto`, `lyxal_core`, `lyxal_secrets`,
`lyxal_outbound`, `lyxal_infra` ni `lyxal_booking`** ; aucune dépendance nouvelle ; aucun moyen
d'authentification ni format déclaré nouveau ; ni le format de paquet ni le code Rust
d'exécution ne changent ; aucun compte créé, aucune API appelée avec des identifiants.

1. **Livrés** : `scaleway` (13 descriptions OpenAPI 3.1 par produit, sans licence, non
   recopiées ; clé d'API dans `X-Auth-Token` ; 331 opérations dans 13 services, 62 exclues),
   `infomaniak` (OpenAPI 3.1.0, non recopiée ; jeton d'API en `Bearer` ; 225 opérations dans
   8 services, 1 436 exclues dont 1 400 hors périmètre) et `ovhcloud` (descriptions OpenAPI 3.0
   des API `domain`, `vps` et `me` de l'API v1, Europe, sans licence, non recopiées ; compte de
   service OAuth 2.0 `client_credentials` ; 164 opérations dans 4 services, 427 exclues dont
   392 de l'API `me` hors périmètre). Un cas enregistré par opération, rejoué
   (`recorded_cases_lot_c7_quater`).
2. **Validé par le CTO le 2026-12-23 (délégation) — périmètre du lot** : trois connecteurs sur cinq hébergeurs visés.
   Gandi et IONOS n'ont aucune description lisible sans compte ; Clever Cloud (OAuth 1.0a) et
   Outscale (signature « OSC4 ») demandent un moyen absent ; o2switch non étudié.
3. **Validé par le CTO le 2026-12-23 (délégation) — catégorie** `hosting` nouvelle (libellés dans
   `seeds/connect_i18n.surql`).
4. **Validé par le CTO le 2026-12-23 (délégation) — périmètres par les réglages** : Scaleway, 13 produits sur la
   cinquantaine publiée (`[services.files]` ; Instances, Elastic Metal, Serverless, Object
   Storage et les autres en ROADMAP ; Secret Manager et Key Manager écartés par nature) ;
   Infomaniak, 8 services d'hébergement (`[scope]`, 225 opérations sur 1 661) ; OVHcloud, API
   `domain` et `vps` du point d'accès Europe et `GET /me` seul pour l'essai.
5. **Validé par le CTO le 2026-12-23 (délégation) — licence d'Infomaniak** : la description déclare « MIT License » mais
   l'adresse de licence qu'elle donne répond `404` ; sans texte de licence à recopier avec
   elle, la description n'est **pas recopiée** (`[source] download` et empreinte), comme une
   description sans licence.
6. **Validé par le CTO le 2026-12-23 (délégation) — moyen d'OVHcloud** : `oauth2_client_credentials` (moyen existant)
   déclaré depuis la documentation publique d'OVHcloud (comptes de service : point de jeton
   `https://www.ovh.com/auth/oauth2/token`, identifiants dans le corps, portée `all`), alors
   que les descriptions ne déclarent que le parcours par code. **La signature propre de l'API
   v1 n'est pas écrite** (clé d'application, secret et clé de consommateur, empreinte SHA-1 :
   besoin `lyxal_crypto`, décision réservée au CTO). Le jeton d'un compte de service accepté
   par l'API v1 est à confirmer aux essais réels.
7. **Validé par le CTO le 2026-12-23 (délégation) — exclusions par prudence** (au-delà des entrées et réponses nommées
   comme des secrets) : Scaleway — les six opérations des clés d'API d'IAM (suppression
   comprise), JWT, SCIM et SAML en entier, sauvegardes exportées et journaux des bases (adresse
   de téléchargement signée), données utilisateur des groupes de nœuds en lecture, code de
   coupon ; Infomaniak — sites d'un hébergement web (mots de passe dans les réponses, liste et
   suppression comprises), journaux d'une base, configuration rclone, téléversements encodés
   dans le corps ; OVHcloud — fichiers SMD, jetons de résiliation, `backupftp/password`
   (mot de passe envoyé au titulaire), adresse de la console. Achats et transferts de noms de
   domaine exclus (Infomaniak, OVHcloud). Gardé : champ d'entrée `user_data` de
   `k8s_pool_create` de Scaleway (configuration écrite par l'appelant, jamais rendue).
8. **Validé par le CTO le 2026-12-23 (délégation) — Infomaniak, entrées** : pages `page` / `per_page` par
   `[pagination] default`, `limit`, `skip`, `order_for` et `return` non repris ; motif du nom
   d'un enregistrement DNS réécrit sans anticipation (`[inputs.body_patterns]`, les règles IDN
   laissées au service) ; variantes par invitation gardées pour un projet et un utilisateur
   OpenStack, variantes à mot de passe exclues ; jeton d'API seul (OAuth 2.0 par code reporté :
   portées dans `x-scopes`).
9. **Validé par le CTO le 2026-12-23 (délégation) — générateur** (deux changements, testés par `scripts/connect/tests`,
   `LotC7Quater`) : dans `resolve`, le schéma écrit à côté de la référence d'un paramètre
   (`{"$ref": "…/Page", "schema": {"default": 1}}`, permis par OpenAPI 3.1) est fusionné avec
   celui du paramètre référencé au lieu de le remplacer, et un schéma qui n'est pas un objet
   (`"schema": []`) est ignoré ; sans cela `page`, `per_page` et `order` d'Infomaniak perdaient
   leur type. Une liste de valeurs admises d'un texte dont toutes les valeurs sont écrites
   entre guillemets (`enum: ['"dbaas"', '"kaas"']`) perd ses guillemets (noté dans le rapport).
   Sortie des connecteurs existants inchangée (`check_connectors.py`). Réglages existants
   employés pour Infomaniak : `[cases.input]` (20 cas dont l'exemple contredit son schéma),
   `[inputs] open_values` (listes qui ne sont qu'un exemple), `[inputs] plain` (téléphone au
   format EPP).
10. **Signalé, rien d'écrit** : signature SHA-1 de l'API v1 d'OVHcloud et OAuth 1.0a de Clever
    Cloud (besoins `lyxal_crypto`) ; signature « OSC4 » d'Outscale ; pagination par en-tête de
    curseur (`X-Pagination-Cursor`, API v2 d'OVHcloud) ; portées d'une opération lues dans
    l'extension `x-scopes` ; paramètres de requête `deepObject` (`filter` d'Infomaniak,
    `iamTags` d'OVHcloud) ; règle « UUID en texte » manquante au Core (déjà connue, `regex`).
    Les écritures marquées sensibles ne le sont que dans le rapport `coverage.md`, comme aux
    lots précédents (le format de paquet ne porte pas cette marque).

**Checklist** (`lyxal_standards_and_checklist.md` §13) : *Architecture* — tout reste dans
`lyxal_connect` ; aucune dépendance nouvelle ; aucun lien avec l'adaptateur Scaleway de
`lyxal_infra`. *Core* — entrées des connecteurs en règles du Core ; manque déjà connu (UUID en
texte : `regex`). *SurrealQL* — aucune fonction nouvelle ; seeds rejouables
(`IF !record::exists`). *Rust* — constantes des paquets embarqués seulement ; aucun code
d'exécution changé. *Erreurs* — aucun code nouveau. *Événements* — aucun. *Cryptographie* —
inchangée ; besoins signalés, non écrits. *Zéro dette* — aucune migration, aucun alias,
documents à l'état actuel. *Validation CTO* — décisions ci-dessus **validées par le CTO le 2026-12-23 (délégation)**.

### 17.26. Lot C7 quinquies : relation client et communication, corrections du lot C7 quater (fait) — décisions hors plan validées par le CTO le 2026-12-24 (délégation)

Ce qui existe est décrit par le `README.md` (« Connecteurs du lot C7 quinquies », « Corrections du lot C7 quinquies
aux connecteurs du lot C7 quater », « Décisions prises au lot C7 quinquies »), `CONNECTORS.md` (§11, §13)
et `ROADMAP.md` (« Compléments du lot C7 quinquies »). **Rien n'est changé dans `lyxal_crypto`,
`lyxal_core`, `lyxal_secrets`, `lyxal_outbound`, `lyxal_infra` ni `lyxal_booking`** ; aucune
dépendance nouvelle ; aucun moyen d'authentification ni format déclaré nouveau ; ni le format
de paquet ni le code Rust d'exécution ne changent ; aucun compte créé, aucune API appelée avec
des identifiants.

1. **Livrés** : `agorapulse` (OpenAPI 3.0 sans licence, non recopiée ; clé d'API dans
   `x-api-key` ; 43 opérations dans 5 services, 3 exclues), `mailjet` (OpenAPI 3.1 sans
   licence, non recopiée ; clé d'API et clé secrète en `Basic` ; 101 opérations dans
   8 services dont l'envoi `email_send` écrit à la main, 53 exclues de la génération dont
   29 dépréciées) et `front` (OpenAPI 3.0 d'un dépôt public sans
   licence, non recopiée ; jeton d'API en `Bearer` ou OAuth 2.0 par code ; 227 opérations dans
   12 services dont le « qui suis-je » `me_whoami` écrit à la main, 21 exclues dont
   11 dépréciées). Un cas enregistré par opération, rejoué
   (`recorded_cases_lot_c7_quinquies`).
2. **Validé par le CTO le 2026-12-24 (délégation) — périmètre du lot** : trois connecteurs sur dix services étudiés.
   Aircall, Crisp, Mention et Batch n'ont aucune description lisible par machine ; Livestorm
   demande un réglage JSON:API du générateur (livré au lot C7 septies, §17.30) ; lemlist (`Basic` à identifiant vide, à vérifier)
   et Algolia (étiquette d'adresse et `composite_key`) sont faisables avec les moyens existants
   et reportés (livrés au lot C7 sexies, §17.27). Le lot est nommé « C7 quinquies », à la suite des lots C7 bis, ter et quater, pour ne pas renuméroter les lots C8 et suivants de l'inventaire.
3. **Validé par le CTO le 2026-12-24 (délégation) — corrections du lot C7 quater** (relevées à sa revue) : listes
   paginées sans liste d'éléments — `scaleway` `dns_zone_version_record_list` (sortie
   `/records`), `billing_invoice_export` (pagination retirée : c'est un fichier),
   `infomaniak` `mail_hosting_list`, `domain_zone_list`, `account_user_list` (sortie `/data`,
   que la description ne décrit pas : à confirmer aux essais réels) ; lectures d'une ressource
   unique réduites à un tableau interne — `ovhcloud` `vps_service_info_get`,
   `domain_service_info_get`, `zone_service_info_get`, `zone_option_service_info_get`,
   `domain_claim_notice_get`, `domain_extension_registry_configuration_get`,
   `vps_disk_monitoring_get`, `vps_migration_get` et `scaleway` `vpc_acl_rule_list` (réponse
   entière). Faites par `[output.operations]`, `[pagination.operations]` et `[output]
   list_keys` ; descriptions retéléchargées d'empreintes inchangées ; versions gardées en
   `0.1.0` (§0 : connecteurs jamais livrés) ; nombres d'opérations inchangés.
4. **Validé par le CTO le 2026-12-24 (délégation) — heuristiques du générateur non changées à ce lot** (corrigées au lot F3, §17.28) : la cause des deux
   défauts est dans le générateur (sortie de repli sur l'unique tableau d'une réponse ;
   `offset_limit` et `page_number` déclarés sans liste d'éléments). Les corriger change la
   sortie de connecteurs livrés, dont plusieurs à description recopiée dans le dépôt (environ
   200 lectures et 18 paginations relevées) : la consigne « ne change la sortie d'aucun autre
   connecteur » l'interdit à ce lot. Défaut inscrit en ROADMAP pour un lot propre, avec
   relecture opération par opération.
5. **Validé par le CTO le 2026-12-24 (délégation) — générateur** (quatre changements, testés par
   `scripts/connect/tests`, `LotC7Quinquies`, sortie des connecteurs existants inchangée) :
   `[inputs.list_query]` (paramètres de liste documentés mais non déclarés, ajoutés aux `GET`
   au chemin littéral ; Mailjet) ; `[inputs] skip_binary` (propriété de corps `binary` non
   reprise ; Front) ; cas enregistré d'une liste paginée dont la sortie est déclarée par les
   réglages et dont l'exemple ne porte pas une liste (Infomaniak) ; paramètre de chemin
   déclaré sans schéma lu comme un texte (Agorapulse, `pinterest_board_list` : l'entrée
   n'admettait qu'un objet, défaut trouvé au rejeu du cas).
6. **Validé par le CTO le 2026-12-24 (délégation) — exclusions par prudence** (au-delà des champs nommés comme des
   secrets) : Mailjet — webhooks et Parse API en entier (l'adresse de rappel peut porter des
   identifiants), lectures `dns` (`OwnerShipToken`, publié dans le DNS mais nommé jeton),
   demandes d'inscription (`SignupKey`), vérification de liste (facturée, résultat par adresse
   de téléchargement), import CSV ; Front — création et modification d'un canal, exports
   d'activité, téléchargements binaires ; Agorapulse — création et état d'un média (adresse de
   téléversement signée).
7. **Validé par le CTO le 2026-12-24 (délégation) — Front** : moyens déclarés depuis la documentation publique
   (adresses OAuth 2.0 `app.frontapp.com/oauth/authorize` et `/oauth/token`, client en `Basic`,
   sans PKCE) ; suffixe d'hôte `api.frontapp.com` pour les adresses des pages suivantes ;
   débit déclaré de 1 par seconde (le format n'a pas de débit par minute ; premier palier de
   Front : 50 par minute) ; `conversation_search` déclarée liste paginée. « Qui suis-je »
   `me_whoami` écrit à la main (`functions/front.surql`, essai et `[whoami]`) : la réponse du
   point de jeton de Front ne porte aucun identifiant de compte, une connexion OAuth 2.0 ne
   peut donc aboutir qu'en lisant l'entreprise du jeton par `GET /me` (`id` en compte
   extérieur, `name` en libellé) ; `agorapulse` et `mailjet`, sans OAuth, n'en ont pas besoin.
8. **Validé par le CTO le 2026-12-24 (délégation) — Mailjet** : API de courriel seule ; lectures d'une ressource
   unique au chemin littéral rendues entières (`profile_get`, `user_get`, contenus,
   programmation et état d'un brouillon) ; noms stables écrits à la relecture. Envoi
   `email_send` (Send API v3.1) : requête déclarée, réponse propre (`functions/mailjet.surql`,
   opération gardée par `keep`, `POST /v3.1/send` exclu de la génération). Mailjet traite
   chaque message d'un lot à part et rend un statut par message ; sa description déclare
   qu'une réponse `400` peut mêler messages acceptés et refusés, et sa documentation n'exclut
   pas un `2xx` qui en porte : un `Messages[*].Status` autre que `success`, dans un `2xx` ou
   un `400`, rend `CONNECT_REMOTE_REJECTED` (jamais repris : un message accepté n'est pas
   renvoyé) avec `{ status, accepted, refused, provider_code }`, sans adresse, nom ni libellé
   d'erreur ; aucun code nouveau.
9. **Signalé, rien d'écrit** : téléversement par adresse signée ; abonnement
   de webhook à adresse de rappel portant le secret ; débit par minute dans `rate_limit` ;
   textes sans longueur déclarée bornés à 4 096 caractères. Les écritures marquées sensibles
   ne le sont que dans le rapport `coverage.md`, comme aux lots précédents.

**Checklist** (`lyxal_standards_and_checklist.md` §13) : *Architecture* — tout reste dans
`lyxal_connect` ; aucune dépendance nouvelle. *Core* — entrées des connecteurs en règles du
Core ; aucun manque nouveau. *SurrealQL* — fonctions propres pures des connecteurs `front`
(`me_whoami`) et `mailjet` (réponse de `email_send`), sous la liste blanche de
`ConnectorChecker`, aucune fonction du module nouvelle ; seeds rejouables
(`IF !record::exists`). *Rust* — constantes des paquets embarqués seulement ; aucun code
d'exécution changé. *Erreurs* — aucun code nouveau. *Événements* — aucun. *Cryptographie* —
inchangée. *Zéro dette* — aucune migration, aucun alias, documents à l'état actuel.
*Validation CTO* — décisions ci-dessus **validées par le CTO le 2026-12-24 (délégation)**.

### 17.27. Lot C7 sexies : prospection et recherche (fait) — décisions hors plan validées par le CTO le 2026-12-24 (délégation)

Ce qui existe est décrit par le `README.md` (« Connecteurs du lot C7 sexies », « Décisions
prises au lot C7 sexies »), `CONNECTORS.md` (§11, §13) et `ROADMAP.md` (« Compléments du lot
C7 sexies »). **Rien n'est changé dans `lyxal_crypto`, `lyxal_core`, `lyxal_secrets`,
`lyxal_outbound`, `lyxal_infra` ni `lyxal_booking`** ; aucune dépendance nouvelle ; aucun moyen
d'authentification ni format déclaré nouveau ; ni le format de paquet ni le code Rust
d'exécution ne changent ; aucun compte créé, aucune API appelée avec des identifiants.

1. **Livrés** : `lemlist` (OpenAPI 3.0 sans licence, non recopiée, 279 opérations décrites ;
   clé d'API en `Basic` à nom d'utilisateur vide ; 205 opérations dans 14 services dont le
   « qui suis-je » `team_whoami` écrit à la main, 75 exclues de la génération dont
   9 dépréciées) et `algolia` (OpenAPI 3.0 des API Search et Recommend du dépôt public
   `algolia/api-clients-automation`, licence MIT, recopiées avec le texte de la licence ;
   identifiant de l'application et clé d'API en deux en-têtes, moyen `composite_key`, adresse
   à étiquette `app_id` ; 44 opérations dans 7 services, 40 exclues dont 9 dépréciées). Un cas
   enregistré par opération, rejoué (`recorded_cases_lot_c7_sexies`).
2. **Validé — périmètre du lot** : les deux services reportés au lot C7 quinquies. Le lot
   est nommé « C7 sexies », à la suite des lots C7 bis à quinquies, pour ne pas renuméroter les
   lots C8 et suivants de l'inventaire. Algolia : API Search et Recommend seulement (même hôte
   de l'application) ; Analytics, A/B Testing, Insights, Query Suggestions, Personalization,
   Ingestion, Monitoring et Composition reportées. Catégories existantes (`crm`, `marketing`,
   `developer`).
3. **Validé — générateur** (deux changements, testés par `scripts/connect/tests`,
   `LotC7Sexies`, sortie des connecteurs existants inchangée, prouvée par
   `check_connectors.py`) : `[inputs.body_omitted]` (propriétés de premier niveau du corps
   d'une opération jamais reprises ; schéma partagé intact ; réglage mal formé refusé) ; cas
   enregistré d'un moyen `composite_key` (`credentials.parts` et en-têtes composés attendus :
   aucun connecteur n'avait de cas généré pour ce moyen, le cas de `bridge` est écrit à la
   main).
4. **Validé — relecture des secrets** : toutes les propriétés des entrées et des réponses
   `2xx` des opérations gardées cherchées à toute profondeur sur les noms de secrets, d'adresses
   et de codes, puis relues. Exclues : lemlist — webhooks, `GET /team` générée, comptes
   d'envoi, connexion d'un fournisseur d'enrichissement, exports de statistiques, appels,
   brouillons à pièces jointes ; Algolia — clés d'API, journal des requêtes, méthodes des
   bibliothèques clientes à clé. Adresses de rappel **non reprises** dans des opérations
   gardées : `webhookUrl` des enrichissements (`[inputs] query_omitted`) et `url` d'une étape
   de séquence (`[inputs.body_omitted]`).
5. **Validé — lemlist, authentification et « qui suis-je »** : moyen `basic` existant, nom
   d'utilisateur vide et clé en mot de passe (accepté par la route de création et le moyen à
   la lecture du code ; à confirmer aux essais réels). `team_whoami` écrite à la main
   (`functions/lemlist.surql`, essai et `[whoami]`) : `GET /team` rend aussi les webhooks de
   l'équipe et leurs adresses de rappel ; seuls l'identifiant et le nom de l'équipe sont
   rendus.
6. **Validé — lemlist, refus dans un `2xx`** : 29 écritures déclarent `success_code` (`ok`,
   `success`, `status` d'un signal extérieur, `failed` des limites d'envoi, `isPaused` d'une
   reprise) ; `campaign_step_skip` reste en `http_status` (`skipped` faux n'est pas un refus).
   Les opérations dont le `2xx` porte un résultat par élément sans résultat d'ensemble
   (invitations, enrichissement en masse, recherche de contacts par entreprise, étape passée
   pour plusieurs prospects, fusions par lots) sont **exclues**, jamais annoncées réussies.
7. **Validé — lemlist, autres réglages** : barre oblique finale des deux chemins qui la
   portent gardée (`[paths] trailing_slash`) ; téléphone en texte libre (`[inputs] plain`) ;
   export des prospects en JSON par défaut ; sorties et paginations relues une à une
   (`[output.operations]`, `[pagination.operations]`) ; variables d'un prospect (paramètres de
   requête à noms libres), achats de domaines, vues, tableaux de bord, doublons et opérations
   en bêta exclus ; débit déclaré de 10 par seconde.
8. **Validé — Algolia** : étiquette d'adresse `app_id` (source `config`,
   `^[a-z0-9]{4,32}$`), suffixe d'hôte `algolia.net` ; recherches et enregistrements à corps
   libre bornés à 65 536 octets ; aucune pagination déclarée (pages dans le corps), réponses
   de recherche entières ; sources IP autorisées exclues ; écritures asynchrones rendues
   telles quelles (`taskID`).
9. **Signalé, rien d'écrit** : lecture d'un résultat par élément dans un `2xx` ; liaison de
   paramètres de requête à noms libres ; pagination dont la page ou le curseur est porté dans
   le corps. Les écritures marquées sensibles ne le sont que dans le rapport `coverage.md`,
   comme aux lots précédents.

**Checklist** (`lyxal_standards_and_checklist.md` §13) : *Architecture* — tout reste dans
`lyxal_connect` ; aucune dépendance nouvelle. *Core* — entrées des connecteurs en règles du
Core ; aucun manque nouveau. *SurrealQL* — fonctions propres pures du connecteur `lemlist`
(`team_whoami`, erreurs), sous la liste blanche de `ConnectorChecker`, aucune fonction du
module nouvelle ; seeds rejouables (`IF !record::exists`). *Possibilités SurrealDB* — aucune
table, aucun index, aucun événement ni accès ajoutés : rien à évaluer. *Rust* — constantes
des paquets embarqués seulement ; aucun code d'exécution changé. *Erreurs* — aucun code
nouveau. *Événements* — aucun. *Cryptographie* — inchangée. *Zéro dette* — aucune migration,
aucun alias, documents à l'état actuel. *Validation CTO* — décisions ci-dessus validées par le CTO le 2026-12-24 (délégation).

### 17.28. Lot F3 : corrections des connecteurs livrés (fait) — décisions hors plan validées par le CTO le 2026-12-24 (délégation)

Ce qui existe est décrit par le `README.md` (« Corrections des connecteurs livrés (lot F3) »),
`CONNECTORS.md` (§11, « Sortie » et « Pagination sans liste désignée ») et `ROADMAP.md`
(« Compléments du lot F3 »). Périmètre : deux heuristiques fautives du générateur et contrôles de
réponse par `lyxal_core`. Aucun connecteur nouveau ; ni le code Rust d'exécution, ni le format de
paquet, ni `lyxal_crypto`, `lyxal_core`, `lyxal_secrets`, `lyxal_outbound` ou `lyxal_booking` ne
changent ; aucun compte créé, aucune API appelée avec des identifiants, aucune description sans
licence ajoutée.

**Critère retenu** : une réponse à un seul tableau n'est réduite que si la liste est désignée, si
l'opération est paginée d'après sa propre description, ou si le reste n'est que l'enveloppe de la
liste ; sinon la réponse est entière. C'est le critère le plus sûr : en cas de doute, rien n'est
perdu. Une pagination par rang sans liste désignée arrête la génération. Bilan : 103 lectures
rendues entières dans 20 connecteurs, 13 paginations corrigées dans 6 connecteurs, une pagination
fausse retirée, une opération exclue.

Décisions hors plan, **validées par le CTO le 2026-12-24 (délégation)** :

1. **Réglage `[output] envelope`** (générateur) : propriétés de l'enveloppe propres à un
   fournisseur, pour garder réduites de vraies listes (agorapulse, boxtal, geoplateforme, google,
   ringover, sendcloud, `test_openapi`).
2. **`feed_get` de GitHub exclue** : ses adresses de flux privés portent un jeton, y compris dans la
   sortie réduite d'avant ce lot (1 216 opérations, 77 exclues).
3. **Quatre sorties gardées réduites** parce que la réponse entière porterait un secret ou une
   configuration libre : Qonto `sepa_payee_bulk_verify`, Google `gemini_environment_get`, HubSpot
   `crm_export_async_task_status_list`, GitHub `repo_copilot_cloud_agent_configuration_get`.
4. **Objets portant une liste paginée** : GitHub `repo_commit_get`, `repo_compare_get` et
   `repo_issue_artifact_get`, Brevo `smtp_email_status_get` gardent leur réponse entière et
   désignent leur liste par `items` ; `search_all` de Slack (deux listes), `index_search` de la
   Géoplateforme et `vendor_get` de Procore perdent une pagination sans objet.
5. **Connecteurs corrigés sans régénération** : google, hubspot, pennylane, yousign (empreinte
   changée en ligne), alma, boxtal, qonto, slack (description non téléchargeable telle quelle) ;
   réglages, déclarations, cas et rapport modifiés ensemble, et comparés pour les quatre premiers à
   une génération depuis la description en ligne (opérations touchées identiques).
6. **Réglages devenus inutiles retirés** quand la génération est identique sans eux : agorapulse,
   algolia, brevo, chorus_pro, front, insee_melodi, insee_sirene, judilibre, legifrance, lemlist,
   ovhcloud, scaleway, sellsy, sumup, weezevent.
7. **Contrôles par le Core** : un texte fait seulement d'espaces est désormais refusé (identifiant)
   ou ignoré (code, libellé, curseur) ; les vérifications élément par élément restent écrites dans
   la fonction (coût mesuré, `README.md`).

**Possibilités SurrealDB** : aucune table, aucun index, aucun événement ni accès ajoutés ; rien à
évaluer. **Checklist** : *Core* — primitives existantes (`required_string`, `regex`, `url`), aucun
besoin nouveau ; *Erreurs*, *Événements*, *Cryptographie* — inchangés ; *Zéro dette* — réglages
inutiles retirés, versions gardées ; *Validation CTO* — décisions ci-dessus validées (délégation).

### 17.29. Lot F4 : secrets retirés des réponses (fait) — décisions hors plan validées par le CTO le 2026-12-24 (délégation)

Ce qui existe est décrit par le `README.md` (« Secrets retirés des réponses (lot F4) »),
`CONNECTORS.md` (§5 « Secrets retirés », §11.2) et `ROADMAP.md` (« Compléments du lot F4 »).
Périmètre : champ `output.redact` du format, retrait en Rust, choix exigé par le générateur,
contrôle des cas enregistrés par la CI, correction de tous les connecteurs livrés. Ni
`lyxal_crypto`, ni `lyxal_core`, `lyxal_secrets`, `lyxal_outbound` ou `lyxal_booking` ne changent ;
aucun code d'erreur ajouté ; aucun compte créé, aucune API appelée avec des identifiants, aucune
description sans licence ajoutée.

Bilan : 14 541 opérations au lieu de 14 612 (71 exclues) ; 1 431 opérations livrées déclarent un
retrait ; 69 exceptions motivées.

Décisions hors plan, **validées par le CTO le 2026-12-24 (délégation)** :

1. **Trois formes d'entrée** : nom à toute profondeur, pointeur avec `*`, et pointeur flottant
   `/**/…` (Lucca, Notion, Procore : le nom `url` ou `href` seul est ambigu et l'objet qui le porte
   apparaît à plusieurs profondeurs).
2. **Pages hébergées acceptées** : l'adresse d'une page où un tiers paie, signe ou prouve son
   identité (Stripe, Qonto, Sellsy, Axonaut, Yousign, Alma, Fintecture, Bridge) est rendue : c'est
   l'objet de l'opération et elle n'ouvre pas le compte. À l'inverse, une adresse qui ouvre une
   session du compte sans connexion est exclue (portail de facturation et liens de connexion
   Stripe, gestion de l'utilisateur Bridge, lien d'authentification Qonto).
3. **Données utiles retirées par prudence** : codes de réunion (Google Agenda, Meet, Chat ;
   Microsoft Teams), avatars, photos et vignettes à adresse signée (Procore, Lucca, Google Drive),
   `downloadUrl` de Microsoft, jetons de panier et code de carte cadeau de Shopify, numéro complet
   d'une carte émise par Stripe.
4. **`proof_token` de Qonto gardé** : la vérification d'un bénéficiaire rend la preuve que le
   virement exige en entrée ; sans elle, `sepa_transfer_create` est inutilisable.
5. **Références gardées** : jetons d'achat Google Play, références de fichiers téléversés de Google,
   référence de carte enregistrée de SumUp, reçu Shop Pay : sans effet sans les identifiants de la
   connexion.
6. **Exports comptables de Pennylane exclus** (service `exports` retiré) : leur seul résultat est une
   adresse de téléchargement ; ils reviendront avec le transfert par Rust.
7. **Pagination de WhatsApp changée** : curseur `after` au lieu de l'adresse suivante, qui porte le
   jeton d'accès.
8. **Connecteurs corrigés sans régénération** : abby, boxtal, bridge, google, hubspot, notion,
   pennylane, qonto, shopify, slack, yousign ; réglages, déclarations, cas et rapport modifiés
   ensemble.
9. **Descriptions GraphQL et Stone lues par la garde** (relecture) : la conversion les perdait ;
   l'adresse temporaire d'une facture Swan passait. Retirée, ainsi que l'adresse des mandats.

**Possibilités SurrealDB évaluées** : retrait par une fonction SurrealQL ou par les permissions de
champ — non retenus, le secret serait déjà entré dans la base ; aucune table, aucun index, événement,
accès, relation, vue, séquence ni requête en direct ajoutés : rien d'autre à évaluer. **Checklist** :
*Core* — aucun besoin nouveau ; *Rust* — aucun `panic!`, secret absent de toute erreur et de tout
`Debug` ; *Erreurs* — codes existants ; *Événements*, *Cryptographie* — inchangés ; *Zéro dette* —
aucun ancien format gardé ; *Validation CTO* — décisions ci-dessus validées (délégation).

### 17.30. Lot C7 septies : JSON:API, Livestorm et Ankorstore (fait) — décisions hors plan validées par le CTO le 2026-12-24 (délégation)

Ce qui existe est décrit par le `README.md` (« Connecteurs du lot C7 septies », « Décisions prises
au lot C7 septies »), `CONNECTORS.md` (§11 « JSON:API », §13) et `ROADMAP.md` (« Compléments du lot
C7 septies »). Périmètre : corps JSON:API écrits par le générateur, puis les deux services reportés
pour cette raison. Ni le code Rust d'exécution, ni le format de paquet, ni `lyxal_crypto`,
`lyxal_core`, `lyxal_secrets` ou `lyxal_outbound` ne changent ; aucune dépendance, aucun moyen
d'authentification, aucun code d'erreur nouveau ; aucun compte créé, aucune API appelée avec des
identifiants.

Bilan : `livestorm` (41 opérations, 7 services, 1 exclue ; jeton d'API ou OAuth 2.0 PKCE) et
`ankorstore` (67 opérations, 7 services, 58 exclues dont 43 dépréciées ; `client_credentials` ;
déclencheur `events`), un cas enregistré par opération, rejoué (`recorded_cases_lot_c7_septies`) ;
`test_openapi` étendu (service `workshops`, 22 opérations). Catalogue : 84 connecteurs dont 7
d'essai, 14 653 opérations déclarées.

Décisions hors plan, **validées par le CTO le 2026-12-24 (délégation)** :

1. **Corps d'une ressource mis à plat sans réglage** : une entrée par attribut et par relation,
   `type` fixé, `id` d'un `PATCH` lié au chemin. Écarté : laisser l'enveloppe à l'appelant (il
   devrait connaître JSON:API et recopier un type constant) ; un corps `jsonapi` dans le format et
   en Rust (le gabarit JSON existant suffit). Les documents d'une autre forme gardent leur
   enveloppe et le rapport le signale.
2. **Réponse à ressources liées rendue entière** : `included` décrit, ou paramètre `include`
   déclaré (Livestorm décrit le paramètre sans décrire le membre). Même principe que le lot F3 : en
   cas de doute, rien n'est perdu.
3. **`[inputs.list_query]` à noms à crochets** : la liste des sessions d'un événement de Livestorm
   est paginée sans que sa description déclare `page[number]`.
4. **Livestorm, secrets** : lien de connexion personnel, code d'accès, adresses d'enregistrement et
   adresse de rappel retirés ; salle et page d'inscription, publiques, rendues.
5. **Livestorm, webhooks** : lecture et suppression gardées ; création exclue et aucun déclencheur,
   les appels reçus n'étant pas signés.
6. **Ankorstore, description recopiée modifiée** (CC0 1.0) : chemins de l'import de produits
   préfixés par celui de leur serveur ; exemples semblables à un jeton, à un secret ou à une carte
   remplacés.
7. **Ankorstore, périmètre** : production seule ; inscriptions, vérifications d'adresse, commande de
   test, réglages de la plateforme, abonnements de webhook, export de facturation et médias par
   cookie exclus.
8. **Ankorstore, « qui suis-je »** : première marque de `GET /api/v1/brands/me` ; un compte peut en
   porter plusieurs.

**Signalé, rien d'écrit** : règle du Core pour un UUID gardé en texte (déjà signalé) ; `null`
explicite dans un corps déclaré (un attribut ne peut pas être effacé).

**Possibilités SurrealDB évaluées** : aucune table, aucun champ, index, événement, accès, relation,
vue, séquence, recherche plein texte ni requête en direct ajoutés ou modifiés : les paquets sont lus
par les tables et fonctions existantes ; rien d'autre à évaluer.

**Checklist** (`lyxal_standards_and_checklist.md` §13) : *Architecture* — tout reste dans
`lyxal_connect` et son générateur ; aucune dépendance nouvelle. *Core* — entrées en règles des
catalogues du Core. *SurrealQL* — deux fonctions propres pures, sous la liste blanche de
`ConnectorChecker` ; seeds rejouables. *Rust* — constantes des paquets embarqués seulement ; aucun
`panic!`. *Erreurs* — aucun code nouveau ; un refus n'est jamais un succès (statut HTTP). *Événements*
— aucun. *Cryptographie* — inchangée, vérification `hmac` existante. *Zéro dette* — versions
`0.1.0`, aucun alias, documents à l'état actuel. *Validation CTO* — décisions ci-dessus validées
(délégation).

### 17.31. Lot C8 a : Asana, ClickUp, Calendly, Todoist et Trello (fait) — décisions hors plan validées par le CTO le 2026-12-24 (délégation)

Ce qui existe est décrit par le `README.md` (« Connecteurs du lot C8 a », « Décisions prises au lot
C8 a »), `CONNECTORS.md` (§5 `$optional`, §11 « JSON:API » et `numeric_texts`, §13) et `ROADMAP.md`
(« Compléments du lot C8 a »). Périmètre : cinq services du lot C8 de l'inventaire, et correction
des corps JSON:API du lot C7 septies. Ni le code Rust d'exécution, ni `lyxal_crypto`, `lyxal_core`,
`lyxal_secrets` ou `lyxal_outbound` ne changent ; aucune dépendance, aucun moyen
d'authentification, aucun code d'erreur nouveau ; aucun compte créé, aucune API appelée avec des
identifiants.

Bilan : `asana` (302 opérations, 22 services, 10 exclues), `clickup` (130, 17 services, 9 exclues),
`calendly` (84, 10 services, 5 exclues), `todoist` (104, 9 services, 23 exclues) et `trello` (203,
14 services, 59 exclues), un cas enregistré par opération, rejoué (`recorded_cases_lot_c8_a`) ;
`test_openapi` étendu (23 opérations). Catalogue : 89 connecteurs dont 7 d'essai, 15 477 opérations
déclarées.

Décisions hors plan, validées par le CTO le 2026-12-24 (délégation) :

1. **Trello par clé et jeton dans l'en-tête `Authorization`** (`composite_key`, forme
   `OAuth oauth_consumer_key="…", oauth_token="…"` documentée par Atlassian) : rien ne passe par
   l'adresse. OAuth 1.0a n'est pas écrit (refus du CTO).
2. **Trello sans déclencheur** : sa signature porte sur le corps suivi de l'adresse de rappel ; la
   vérification déclarée ne compose pas ce contenu. Besoin signalé, aucun webhook non vérifié.
3. **Créations et modifications de webhook exclues** chez les quatre autres ; lecture et suppression
   gardées ; secret saisi, ou reçu une seule fois par la poignée de main d'Asana.
4. **Calendly, liens personnels** : annulation, report et accès à la réunion retirés ; un lien de
   réservation est rendu par les créations dont il est l'objet, comme les pages hébergées du lot F4.
5. **Adresses électroniques d'écriture traitées en secrets** (liste et tâche ClickUp, carte et
   tableau Trello) : qui les connaît écrit au nom du titulaire.
6. **Portées** : aucune exigée avant l'appel pour Asana (accès complet ou portées fines, jamais
   ensemble) ni pour les lectures et l'ajout de tâche de Todoist, qui admettent deux portées.
7. **Écritures sensibles** au-delà des suppressions : invitations, rôles, membres, licences,
   fusions, archivages et déplacements en masse, reprise d'un abonnement payant.
8. **Générateur** : `[inputs] numeric_texts` (nombres décrits en textes par Calendly) ; borne
   entière hors de 64 bits écartée ; exemple d'une liste à virgules borné à 4 096 caractères. Sans
   effet sur les autres connecteurs.
9. **JSON:API, conteneur facultatif** : une entrée n'est obligatoire que si `data.required` exige
   son conteneur ; la contrainte conditionnelle est notée au rapport. Exception hors d'un `PATCH`
   pour les attributs : Ankorstore et Livestorm oublient d'exiger `attributes`, et une création sans
   attribut n'a pas de sens.
10. **Marqueur `{ "$optional": { … } }`** dans les gabarits (`fn::connect_declared_template`) : le
    conteneur laissé vide est omis. Écarté : omettre tout objet vide, qui changerait les corps des
    autres connecteurs et les conteneurs obligatoires.
11. **Document réduit à `type` et `id`** : enveloppe constante écrite sans entrée de corps.

**Signalé, rien d'écrit** : HMAC-SHA1 du corps suivi de l'adresse de rappel (Trello ; la primitive de
vérification `verify_external_hmac_sha1` existe dans `lyxal_crypto`) ; retrait de champs dans les
données reçues par webhook (liens de l'invité de Calendly) ; révocation OAuth à corps JSON ou à
client en `Basic` (Calendly, Todoist).

**Possibilités SurrealDB évaluées** : aucune table, aucun champ, index, événement, accès, relation,
vue, séquence, recherche plein texte ni requête en direct ajoutés ou modifiés : les paquets sont lus
par les tables et fonctions existantes ; rien d'autre à évaluer.

**Checklist** (`lyxal_standards_and_checklist.md` §13) : *Architecture* — tout reste dans
`lyxal_connect` et son générateur. *Core* — entrées en règles des catalogues du Core, identifiants
lus par ses primitives. *SurrealQL* — fonctions propres pures, sous la liste blanche de
`ConnectorChecker` ; seeds rejouables. *Rust* — constantes des paquets embarqués seulement ; aucun
`panic!`. *Erreurs* — aucun code nouveau ; un refus n'est jamais un succès. *Événements* — aucun.
*Cryptographie* — inchangée, vérification `hmac` existante. *Zéro dette* — versions gardées ou
`0.1.0`, aucun alias. *Validation CTO* — décisions ci-dessus validées le
2026-12-24 (délégation).

### 17.32. Lot C8 b : Discord, Mailchimp, Webflow, Zoom et monday.com (fait) — décisions hors plan validées par le CTO le 2026-12-24 (délégation)

Ce qui existe est décrit par le `README.md` (« Connecteurs du lot C8 b », « Décisions prises au lot
C8 b »), `CONNECTORS.md` (§11 `[inputs.text_lengths]` et `[inputs.body_omitted]`, §13) et
`ROADMAP.md` (« Compléments du lot C8 b »). Périmètre : cinq services du lot C8 de l'inventaire. Ni
le code Rust d'exécution, ni `lyxal_crypto`, `lyxal_core`, `lyxal_secrets` ou `lyxal_outbound` ne
changent ; aucune dépendance, aucun moyen d'authentification, aucun code d'erreur nouveau ; aucun
compte créé, aucune API appelée avec des identifiants.

Bilan : `discord` (181 opérations, 13 services, 70 exclues), `mailchimp` (288, 10 services, 22
exclues), `webflow` (116, 11 services, 11 exclues), `zoom` (189, 8 services, 505 exclues) et
`monday` (93, 9 services, 246 champs racines exclus), un cas enregistré par opération, rejoué
(`recorded_cases_lot_c8_b`). Catalogue : 94 connecteurs dont 7 d'essai, 16 344 opérations
déclarées.

Décisions hors plan, validées par le CTO le 2026-12-24 (délégation) :

1. **Zoom, liens d'entrée retirés partout**, y compris à la création d'une réunion et à
   l'inscription d'une personne : le lien porte le mot de passe et ouvre la réunion. L'invitation
   part de Zoom. Autre choix possible : le rendre par la seule création dont il est l'objet, comme
   le lien de réservation de Calendly.
2. **Zoom, périmètre** : réunions, webinaires, inscrits, enregistrements, rapports, utilisateurs,
   groupes et part courante de Zoom Phone ; le reste est exclu avec sa raison.
3. **Zoom, mots de passe jamais saisis** : Zoom les tire lui-même (`default_password`).
4. **Zoom sans compte de service** : l'échange `account_credentials` n'a pas de moyen déclaré.
5. **Déclencheur de Mailchimp seulement** ; les quatre autres attendent une vérification, une
   réponse ou un retrait de champs que la réception n'offre pas.
6. **Discord** : opérations à jeton ou à code d'invitation dans le chemin exclues ; OAuth limité à
   l'identité ; valeurs du journal d'audit retirées.
7. **monday.com** : périmètre et sélection bornés (personnes liées jamais développées, budget de
   complexité) ; refus rendus dans `success` exclus ; trois opérations d'éléments déclarées à la
   main pour rendre les valeurs de colonnes ; adresse électronique d'un élément traitée en secret.
8. **Webflow** : portées des offres et des redirections offertes sans être exigées (description et
   documentation se contredisent) ; publications et suppressions par lot exclues.
9. **Générateur** : `[inputs.text_lengths]` et `objet/propriété` dans `[inputs.body_omitted]`,
   facultatifs, sans effet sur les autres connecteurs.

**Signalé, rien d'écrit** : réponse `204` ou `PONG` à Discord ; contenu signé `timestamp:body`
(Webflow) ; jeton JWT HS256 (monday.com) ; retrait de champs dans les données reçues par webhook
(Zoom) ; échange `account_credentials` (Zoom) ; révocation à champ `access_token` (Webflow) ; règle
`enum` à texte vide de `stripe`, `axonaut` et `lemlist`, refusée par le Core à l'appel ; texte long
de Brevo.

**Possibilités SurrealDB évaluées** : aucune table, aucun champ, index, événement, accès, relation,
vue, séquence, recherche plein texte ni requête en direct ajoutés ou modifiés : les paquets sont lus
par les tables et fonctions existantes ; rien d'autre à évaluer.

**Checklist** (`lyxal_standards_and_checklist.md` §13) : *Architecture* — tout reste dans
`lyxal_connect` et son générateur. *Core* — entrées en règles des catalogues du Core, identifiants
lus par ses primitives. *SurrealQL* — fonctions propres pures, sous la liste blanche de
`ConnectorChecker` ; seeds rejouables. *Rust* — constantes des paquets embarqués seulement ; aucun
`panic!`. *Erreurs* — aucun code nouveau ; un refus n'est jamais un succès. *Événements* — aucun.
*Cryptographie* — inchangée, vérification `hmac` existante. *Zéro dette* — versions `0.1.0`, aucun
alias. *Validation CTO* — décisions ci-dessus validées par le CTO le 2026-12-24 (délégation).

### 17.33. Lot C8 c : Typeform, Airtable, Jotform, ActiveCampaign et QuickBooks Online (fait) — décisions hors plan validées par le CTO le 2026-12-24 (délégation)

Ce qui existe est décrit par le `README.md` (« Corrections du lot C8 c aux connecteurs livrés »,
« Connecteurs du lot C8 c », « Décisions prises au lot C8 c »), `CONNECTORS.md` (§11, §13) et
`ROADMAP.md` (« Compléments du lot C8 c »). Périmètre : cinq des six services restants du lot C8 de
l'inventaire, et la correction de connecteurs livrés. Ni le code Rust d'exécution, ni
`lyxal_crypto`, `lyxal_core`, `lyxal_secrets` ou `lyxal_outbound` ne changent ; aucune dépendance,
aucun moyen d'authentification, aucun code d'erreur nouveau ; aucun compte créé, aucune API appelée
avec des identifiants.

Bilan : `typeform` (38 opérations, 8 services, 12 exclues), `airtable` (56, 7 services, 55
exclues), `jotform` (38, 6 services, 22 exclues), `activecampaign` (197, 11 services, 377 exclues)
et `quickbooks` (51, 8 services, écrit à la main), un cas enregistré par opération, rejoué
(`recorded_cases_lot_c8_c`). Catalogue : 99 connecteurs dont 7 d'essai, 16 724 opérations
déclarées. Connecteurs corrigés, versions gardées : listes de valeurs à texte vide (`stripe`,
`sellsy`, `axonaut`, `lemlist`, `zoom`), corps de message longs (`brevo`, `mailjet`, `front`,
`lemlist`, `sellsy`, `evoliz`, `infomaniak`, `microsoft`, `scaleway`), curseur de page et filtre
contraire (`discord`, `github`, `whatsapp`, `zoom`, `lemlist`).

Décisions hors plan, validées par le CTO le 2026-12-24 (délégation) :

1. **QuickBooks écrit à la main**, sans description publique : champs des schémas XSD du SDK Java,
   appels de la ligne de commande officielle (Apache 2.0). Lignes d'un document contrôlées en
   taille seulement ; production seulement ; `realm_id` saisi en étiquette d'adresse.
2. **QuickBooks, identifiants fiscaux, numéros de sécurité sociale et de compte bancaire** retirés partout, jamais
   saisis.
3. **Identité Typeform** : adresse électronique du compte (`GET /me` ne rend aucun identifiant).
   **Identité ActiveCampaign** : identifiant unique dans le compte seulement.
4. **Jotform** : fichiers et signatures des répondants retirés par une fonction propre, qui les
   remplace par `answer_withheld` ; opérations sur les webhooks exclues.
5. **Airtable** : `record_list` déclarée à la main (`POST …/listRecords`) ; format texte des
   cellules non offert ; aucun déclencheur.
6. **Webhook de Typeform** : données rangées telles que reçues, adresses de fichiers comprises
   (elles demandent le jeton d'accès).
7. **Discord** : trois listes à filtres contraires non paginées, tous leurs filtres gardés, plutôt
   que réduites au filtre du curseur.
8. **Longueurs** : 1 000 000 de caractères pour un corps HTML, 200 000 pour un texte brut.
9. **Générateur** : `enum_any` pour une liste de valeurs à texte vide ou fait d'espaces ; corps
   décrit sous le seul type `*/*` lu comme du JSON.
10. **Catégorie `forms`** ajoutée. **Telegram** reporté.

**Signalé, rien d'écrit** : secret posé dans un segment du chemin, avec adresse masquée (Telegram) ;
paramètre de l'adresse de retour OAuth gardé en configuration (`realmId`) ; abonnement de webhook
d'Airtable en Rust ; étiquette d'adresse de plus d'un label (Typeform en Europe) ; retrait de champs
dans les données reçues par webhook ; même défaut de curseur dans `hubspot`, `helloasso`,
`spendesk`, `slack`, `shopify`, `iadvize` et `swan` ; textes longs de `hubspot`, `qonto`,
`pennylane`, `asana`, `github`, `clickup`, `slack` et `sendcloud`.

**Possibilités SurrealDB évaluées** : aucune table, aucun champ, index, événement, accès, relation,
vue, séquence, recherche plein texte ni requête en direct ajoutés ou modifiés : les paquets sont lus
par les tables et fonctions existantes ; rien d'autre à évaluer.

**Checklist** (`lyxal_standards_and_checklist.md` §13) : *Architecture* — tout reste dans
`lyxal_connect` et son générateur. *Core* — entrées en règles des catalogues du Core, identifiants
lus par ses primitives ; rien d'ajouté. *SurrealQL* — fonctions propres pures, sous la liste blanche
de `ConnectorChecker` ; seeds rejouables. *Rust* — constantes des paquets embarqués seulement ;
aucun `panic!`. *Erreurs* — aucun code nouveau ; un refus rendu dans un `2xx` (Jotform, QuickBooks)
n'est jamais un succès. *Événements* — aucun. *Cryptographie* — inchangée, vérification `hmac`
existante. *Zéro dette* — versions `0.1.0`, aucun alias. *Validation CTO* — décisions ci-dessus
validées par le CTO le 2026-12-24 (délégation).

### 17.34. Lot C9 a : Zendesk, Twilio, MailerLite, WooCommerce et Freshdesk (fait) — décisions hors plan validées par le CTO le 2026-12-24 (délégation)

Ce qui existe est décrit par le `README.md` (« Connecteurs du lot C9 a », « Décisions prises au lot
C9 a », « Corrections du lot C9 a aux connecteurs livrés »), `CONNECTORS.md` (§11, §13) et
`ROADMAP.md` (« Compléments du lot C9 a »). Périmètre : cinq services du lot C9 de l'inventaire, et la
correction de connecteurs livrés. Ni le code Rust d'exécution, ni `lyxal_crypto`, `lyxal_core`,
`lyxal_secrets` ou `lyxal_outbound` ne changent ; aucune dépendance, aucun moyen d'authentification,
aucun code d'erreur nouveau ; aucun compte créé, aucune API appelée avec des identifiants.

Bilan : `zendesk` (203 opérations, 9 services, 498 exclues), `twilio` (150, 9 services, 179
exclues), `mailerlite` (61, 5 services, 9 exclues), `woocommerce` (106, 10 services, 10 exclues) et
`freshdesk` (94, 8 services, 6 exclues), un cas enregistré par opération, rejoué
(`recorded_cases_lot_c9_a`). Catalogue : 104 connecteurs dont 7 d'essai, 17 338 opérations
déclarées. Connecteurs corrigés, versions gardées : curseur de page et filtre contraire (`hubspot`,
`helloasso`, `spendesk`, `whatsapp`, `slack`, `shopify`, `iadvize`, `swan`, `asana`, `clickup`,
`github`), textes longs (`hubspot`, `qonto`, `pennylane`, `asana`, `github`, `clickup`, `slack`,
`sendcloud`, `activecampaign`, `microsoft`), listes à plusieurs valeurs (`typeform`,
`activecampaign`), `max_pages` manquant (`airtable`, `jotform`).

Décisions hors plan, validées par le CTO le 2026-12-24 (délégation) :

1. **Descriptions écrites par Lyxal** pour MailerLite, WooCommerce et Freshdesk, d'après leur
   documentation publique : faits seulement (adresses, noms, types, valeurs admises), aucune phrase ni
   exemple recopié ; rangées sous `specs/`.
2. **WooCommerce en adresse choisie** (`user_chosen`), soumise à `http_allowed_hosts` de
   l'installation, `https` seulement.
3. **Zendesk** : portées fines par opération, `users:read` par défaut ; `write`, offerte à
   l'origine, ne l'est plus (§17.35, décision 6).
   **Twilio** : `Basic` seul, compte en étiquette d'adresse ; adresses de rappel ni rendues ni
   saisies ; contrôle d'un code reçu (`VerificationCheck`) exclu.
4. **HTML des messages** de Zendesk et de Freshdesk retiré, texte gardé ; **`meta_data`** de
   WooCommerce retiré partout.
5. **MailerLite** : taille de page par défaut écrite dans l'appel. **Freshdesk** : dix pages au plus
   par recherche.
6. **Connecteurs livrés** : une opération paginée ne garde que le filtre de son curseur (bornes de
   date gardées à côté d'un numéro ou d'un jeton de page) ; `search_messages` de `slack` suivie par
   numéro de page ; six connecteurs corrigés à la main, sans régénération.
7. **Générateur et CI** : réglages `several_hosts`, `destination`, `max_pages` par liste,
   `merge_alternatives = "all"`, retrait d'une propriété dans une liste d'objets, étiquette dans
   `[paths.fixed]` ; refus d'un filtre contraire au curseur et d'une liste sans `max_pages`.
8. **Catégorie `support`** ajoutée. **Acuity Scheduling**, **LinkedIn** et **Zoho** évalués, non
   écrits.

**Signalé, rien d'écrit** : horodatage ISO 8601 dans la vérification `hmac` (Zendesk) ; choix fermé
d'hôtes complets par connexion (Zoho) ; listes répétées dans un corps de formulaire (Twilio) ; arrêt
de pagination sur un booléen de fin de flux (Zendesk) ; résultat par élément d'un appel groupé
(WooCommerce) ; retrait de champs dans les données reçues par webhook.

**Possibilités SurrealDB évaluées** : aucune table, aucun champ, index, événement, accès, relation,
vue, séquence, recherche plein texte ni requête en direct ajoutés ou modifiés : les paquets sont lus
par les tables et fonctions existantes ; rien d'autre à évaluer.

**Checklist** (`lyxal_standards_and_checklist.md` §13) : *Architecture* — tout reste dans
`lyxal_connect` et son générateur. *Core* — entrées en règles des catalogues du Core, identifiants
lus par ses primitives ; rien d'ajouté. *SurrealQL* — trois « qui suis-je » en fonctions pures, sous
la liste blanche de `ConnectorChecker` ; seeds rejouables. *Rust* — constantes des paquets embarqués
seulement ; aucun `panic!`. *Erreurs* — aucun code nouveau ; appels groupés, où un refus se cache dans
un `200`, exclus. *Événements* — aucun. *Cryptographie* — inchangée, vérification `hmac` existante.
*Zéro dette* — versions `0.1.0`, aucun alias. *Validation CTO* — obtenue le
2026-12-24 (délégation).

### 17.35. Lot C10 a : Acuity Scheduling, Linear, Intercom, SendGrid et Box (fait) — décisions hors plan validées par le CTO le 2026-12-25 (délégation)

Ce qui existe est décrit par le `README.md` (« Connecteurs du lot C10 a », « Portées OAuth de
Zendesk », « Décisions prises au lot C10 a »), `CONNECTORS.md` (§4, §11, §13) et `ROADMAP.md`
(« Compléments du lot C10 a »). Ni le code Rust d'exécution, ni `lyxal_crypto`, `lyxal_core`,
`lyxal_secrets` ou `lyxal_outbound` ne changent ; aucune dépendance, aucun moyen d'authentification,
aucun code d'erreur nouveau ; aucun compte créé, aucune API appelée avec des identifiants.

Bilan : `acuity` (30 opérations, 5 services, 7 exclues), `linear` (199, 7 services, 395 champs
racines exclus), `intercom` (213, 7 services, 79 exclues), `sendgrid` (187, 11 services, 26 exclues
et les fichiers à secrets non repris) et `box` (198, 11 services, 189 exclues), un cas enregistré
par opération, rejoué (`recorded_cases_lot_c10_a`). Catalogue : 109 connecteurs dont 7 d'essai,
18 165 opérations déclarées.

Décisions hors plan, validées par le CTO le 2026-12-25 (délégation) :

1. **Acuity Scheduling** : description réécrite par Lyxal d'après la référence publique, sans
   licence ; page de confirmation, code de forfait et lieu retirés.
2. **Linear** : schéma sous licence MIT recopié ; `success` lu à chaque écriture ; liens
   d'invitation, calendriers à jeton et réglages de sécurité jamais demandés.
3. **Intercom** : région des États-Unis seulement ; aucune portée dans la demande OAuth (droits de
   l'application) ; aucun déclencheur.
4. **SendGrid** : clé d'API seule, sans « qui suis-je » ; fichiers de clés, de sous-utilisateurs, de
   coéquipiers et de webhooks non recopiés ; aucun déclencheur.
5. **Box** : portées tirées de la documentation publique ; ni contenu de fichier ni lien partagé ;
   trois modifications en JSON Patch écrites à la main ; aucun déclencheur.
6. **Portées de Zendesk** (décision 3 du §17.34 corrigée) : `write` n'est plus offerte, aucune
   opération ne l'exigeant ; portées fines exigées même avec `read`, qui ne sert qu'à cinq
   opérations. Version gardée en `0.1.0`.
7. **Générateur** : `[graphql] success_field` ; formes sans type lues, et valeurs admises de
   toutes les formes réunies, par `merge_alternatives` (cinq écritures de personnes de `zendesk`
   corrigées, version gardée) ; sigle au pluriel (`IDs`) en un seul segment.
8. **Mailgun**, **Chargebee**, **BambooHR**, **SurveyMonkey** et **Harvest** évalués, non écrits.

**Signalé, rien d'écrit** : portées équivalentes contrôlées localement (Zendesk `read` / `write`, Box
`root_readwrite`, Linear `write`) ; choix fermé d'hôtes complets par connexion (Intercom, SendGrid) ;
requête `HEAD` à la réception des webhooks (Intercom) ; vérification ECDSA P-256 (SendGrid, besoin
`lyxal_crypto`) ; webhooks à deux clés et horodatage ISO 8601 (Box) ; signature écrite dans le corps
(Mailgun) ; téléchargement par redirection (Box) ; adresse signée d'une image dans un texte HTML
(Intercom) ; en-tête rempli par la configuration d'une connexion (Harvest) ; règle du Core pour un
texte UUID (Linear, Intercom : textes bornés aujourd'hui).

**Possibilités SurrealDB évaluées** : aucune table, aucun champ, index, événement, accès, relation,
vue, séquence, recherche plein texte ni requête en direct ajoutés ou modifiés : les paquets sont lus
par les tables et fonctions existantes ; rien d'autre à évaluer.

**Checklist** (`lyxal_standards_and_checklist.md` §13) : *Architecture* — tout reste dans
`lyxal_connect` et son générateur. *Core* — entrées en règles des catalogues du Core, identifiants
lus par ses primitives ; rien d'ajouté. *SurrealQL* — quatre « qui suis-je » en fonctions pures, sous
la liste blanche de `ConnectorChecker` ; seeds rejouables. *Rust* — constantes des paquets embarqués
seulement ; aucun `panic!`. *Erreurs* — aucun code nouveau ; appels groupés à résultat par élément
exclus. *Événements* — aucun. *Cryptographie* — inchangée, vérification `hmac` existante. *Zéro
dette* — versions `0.1.0`, aucun alias. *Validation CTO* — obtenue le
2026-12-25 (délégation).

### 17.36. Lot M4 : choix fermé d'hôtes par connexion (fait) — décisions hors plan validées par le CTO le 2026-12-25 (délégation)

**Besoin.** Intercom, SendGrid et Typeform n'étaient joignables qu'à leur adresse des États-Unis, alors
que les clients de Lyxal sont en Europe. L'étiquette d'adresse du lot A2 ne remplace qu'un label
devant un nom fixe : elle ne sait pas choisir entre des hôtes entiers sans forme commune
(`api.intercom.io` et `api.eu.intercom.io` ; `www.zohoapis.eu` et `www.zohoapis.com.au`).

**Contrat.** Une étiquette de source `config` peut déclarer `hosts` à la place de `pipeline` :

```json
"base_url": "https://{region.api}/v1",
"address_labels": { "region": { "source": "config", "default": "eu", "hosts": {
  "eu": { "api": "api.eu.exemple.com", "comptes": "comptes.exemple.eu" },
  "us": { "api": "api.exemple.com",    "comptes": "comptes.exemple.com" } } } }
```

* La personne ne donne que la **valeur courte** (`eu`), à la création de la connexion ou au début de
  l'autorisation OAuth. Elle est vérifiée par la règle `enum` de `lyxal_core`, gardée dans
  `connect_connection.address` et jamais modifiée ensuite. `default`, facultatif, est la valeur prise
  si rien n'est donné. Aucun hôte n'est jamais saisi.
* `{nom.texte}` occupe **tout l'hôte** d'une adresse (base, autorisation, jeton, révocation, connexion et
  déconnexion d'une session). Un seul choix règle toutes les adresses : l'API d'une région et le
  service de comptes d'une autre ne peuvent pas être mêlés.
* **Contrôle du paquet**, en Rust (`ConnectorPackage`) et à la publication
  (`fn::connect_definition_check`) : 1 à 32 valeurs `snake_case`, les mêmes 1 à 8 textes pour chacune,
  chaque texte étant un nom d'hôte complet déclaré par `hosts` de l'en-tête ; valeur par défaut connue ;
  ni `pointer`, ni `pipeline`, ni autre source. Rust refuse en plus un texte inutilisé et une opération
  à `http.base_url` propre quand l'adresse de base prend un choix.
* **Adresses suivies** : quand l'adresse de base prend un choix, les seuls hôtes permis à l'appel sont
  celui de la connexion (`address::call_hosts`). Une page suivante (`next_url`, en-tête `Link`) vers une
  autre région est refusée (`CONNECT_DESTINATION_FORBIDDEN`) avant tout envoi du jeton.
* **Codes** : aucun nouveau. `CONNECT_ADDRESS_LABEL_INVALID` (valeur absente, inconnue, modifiée ; choix
  mal formé) et `CONNECT_HOST_NOT_DECLARED` (adresse obtenue hors des hôtes déclarés).

**Fonctions du Core réutilisées** : règle `enum` et valeur par défaut du moteur
`fn::validation_object_execute` ; `fn::validation_snake_case_name` ; `fn::validation_hostname` ;
`fn::validation_url_host_whitelist` par `fn::connect_host_declared`. **Fonctions Core manquantes** :
aucune. **Fonctions nouvelles** (internes) : `fn::connect_address_urls`, `fn::connect_address_rule`,
`fn::connect_address_choice_valid`. **Modifiées** : `fn::connect_address_sample`, `_needed`, `_check`,
`_values` ; `fn::connect_definition_check`. Aucune migration : `address` garde sa forme.

**Correction jointe : corps d'une page suivie par une adresse.** `fn::connect_declared_request`
rendait la page suivante de `next_url` et `link_header` sans le corps déclaré : une lecture en POST
repartait sans ses filtres (`singlesend_search` de `sendgrid`). Le corps repart maintenant avec chaque
page ; rien ne change pour un GET. Les 33 lectures en POST de `microsoft` marquées paginées par la
description (`x-ms-pageable`) ne le sont pas d'après leurs pages publiques, qui ne décrivent ni
`@odata.nextLink` ni façon de le suivre : listes bornées par la requête, rendues entières, ou suivies
dans le corps (`search/query`, `from` et `size`). Leur pagination est retirée
(`[pagination.operations] style = "none"`).

**Application** (versions gardées en `0.1.0` ; aucune valeur par défaut : la région décide où sont lues
les données, la personne la choisit) :

| Connecteur | Valeurs | Hôtes |
| :--- | :--- | :--- |
| `intercom` | `us`, `eu`, `au` | API `api.intercom.io`, `api.eu.intercom.io`, `api.au.intercom.io` ; autorisation `app.intercom.com`, `app.eu.intercom.com`, `app.au.intercom.com` ; jeton à `api.intercom.io` pour toutes |
| `sendgrid` | `global`, `eu` | `api.sendgrid.com`, `api.eu.sendgrid.com` |
| `typeform` | `us`, `eu` | `api.typeform.com`, `api.eu.typeform.com` ; OAuth à `api.typeform.com` pour les deux |

Connecteur d'essai `test_region` (3 opérations). Catalogue : 110 connecteurs dont 8 d'essai, 18 168
opérations déclarées.

Décisions hors plan, validées par le CTO le 2026-12-25 (délégation) :

1. **Hôtes complets seulement** : pas de texte partiel (`{region.suffixe}` collé à un nom). Une seule
   forme, contrôlée hôte par hôte.
2. **Hôte de la connexion seul** pour les appels et leurs pages suivantes, plus strict que « les hôtes
   déclarés ».
3. **Aucune valeur par défaut** pour les trois connecteurs livrés : une connexion sans `region` est
   refusée.
4. **Typeform, second centre européen** (`api.typeform.eu`) non offert : l'adresse de son point de jeton
   n'est pas documentée publiquement.
5. **Microsoft** : pagination retirée des 33 lectures en POST, version gardée en `0.2.0`.

**Signalé, rien d'écrit** : Twilio (hôtes `api.<edge>.<région>.twilio.com` documentés, dont l'Irlande ;
produits offerts par région et clés à relire) ; à vérifier dans la documentation avant d'écrire : GitHub Enterprise Cloud à données résidentes
(`api.<sous-domaine>.ghe.com`) ; points d'accès européens de quelques services de Google (`eu-…`) ; Mailjet
a l'inverse (Europe servie, `api.us.mailjet.com` absent) ; zones de Procore (accès à confirmer).

**Risques** : une valeur retirée d'un paquet laisse ses connexions sans hôte (appel refusé, jamais
dirigé ailleurs) ; un hôte changé dans le paquet change celui des connexions existantes, ce qui est
voulu ; un fournisseur dont les pages suivantes nomment un autre hôte que celui appelé verrait ses listes
refusées (SendGrid en région européenne : à confirmer aux essais réels).

**Possibilités SurrealDB évaluées** : *objet imbriqué* utilisé, le choix étant lu avec l'en-tête du
connecteur (`connect_definition.data`) sans requête de plus ; *table ou relation* des régions non
retenue, une ligne par région n'étant jamais cherchée seule ; *champ calculé* pour l'hôte de la
connexion non retenu, il figerait un hôte que le paquet peut corriger ; *index* non retenu, aucune
recherche par région ; *permissions et événements* : `address` garde sa garde de table (jamais modifiée) ;
recherche plein texte, similarité, requêtes en direct, historique, séquences, vues, accès : sans objet.

**Checklist** (`lyxal_standards_and_checklist.md` §13) : *Architecture* — tout reste dans
`lyxal_connect` et son générateur. *Core* — voir ci-dessus ; rien d'ajouté. *SurrealQL* — fonctions
commentées, sous 300 lignes, appelées par `tests/connectors/test_region.test.surql` ; aucun `THROW`.
*Rust* — aucun `panic!`, aucun client HTTP. *Erreurs* — aucun code nouveau ; aucune valeur saisie dans une
erreur. *Événements* — aucun. *Cryptographie* — inchangée. *Zéro dette* — une seule forme, aucun alias,
aucune migration ajoutée. *Validation CTO* — obtenue le 2026-12-25 (délégation).

### 17.37. Lot C10 b : Zoho CRM, Mailgun et Chargebee — décisions hors plan validées par le CTO le 2026-12-25 (délégation)

Ce qui existe est décrit par le `README.md` (« Connecteurs du lot C10 b », « Décisions prises au lot
C10 b »), `CONNECTORS.md` (§5, §11, §13) et `ROADMAP.md` (« Compléments du lot C10 b »). Ni
`lyxal_crypto`, `lyxal_core`, `lyxal_secrets` ou `lyxal_outbound` ne changent ; aucune dépendance,
aucun moyen d'authentification, aucun code d'erreur nouveau ; aucun compte créé, aucune API appelée
avec des identifiants.

Bilan : `zoho_crm` (82 opérations, 7 services, 181 exclues), `mailgun` (118, 9 services, 149 exclues)
et `chargebee` (377, 16 services, 143 exclues), un cas enregistré par opération, rejoué
(`recorded_cases_lot_c10_b`). Catalogue : 113 connecteurs dont 8 d'essai, 18 745 opérations déclarées.

Décisions hors plan, validées par le CTO le 2026-12-25 (délégation) :

1. **Zoho CRM, écritures** : un seul élément par appel, son code lu ; un refus rendu dans un `2xx` donne
   `CONNECT_REMOTE_REJECTED`. Aucune opération sur plusieurs éléments.
2. **Zoho CRM, centres de données** : `us`, `eu`, `in`, `au`, `cn` par le choix du §17.36, sans valeur
   par défaut ; page d'autorisation commune à quatre centres, comme la documentation le demande. Japon,
   Canada, Arabie saoudite et bacs à sable non offerts.
3. **Zoho CRM, portées** : portées générales des modules (`ZohoCRM.modules.READ`…), l'opération
   valant pour tout module ; `ZohoCRM.modules.ALL` pour les étiquettes seulement.
4. **Mailgun** : description sans licence, non recopiée ; formulaire simple au lieu de `multipart`, sans
   fichier ; région `us` ou `eu` sans valeur par défaut ; aucun déclencheur.
5. **Chargebee** : aucune donnée de paiement saisie ni rendue, pages hébergées et portail exclus ;
   encaissements et remboursements offerts, marqués sensibles, sur un moyen de paiement déjà enregistré
   (`payment_source_id`, identifiant interne accepté en entrée) ;
   opérateurs de filtre en double retirés de cinq listes (64 paramètres au plus) ; aucun déclencheur.
6. **Format** : `pagination.stop_on_empty` accepté pour `next_url` (Mailgun rend une adresse suivante
   même après la dernière page). Une ligne du contrôle Rust `ConnectorPackage` change
   (`src/package/mod.rs`), et la condition d'arrêt de `functions/connect_declared.surql`.
7. **Générateur** : `[body] multipart_as_form` ; `[inputs] form_texts`, `single_items` et
   `query_omitted` par opération ; `example: null` d'un champ non nul ignoré (21 cas enregistrés de
   `sendcloud` et de `weezevent` réécrits avec une valeur, paquets inchangés) ; formulaire décrit sans
   champ : aucun corps.

**Fonctions du Core réutilisées** : règles des catalogues du Core pour toutes les entrées, `enum` pour la
région, primitives d'identifiant et de texte dans « qui suis-je ». **Manquantes** : aucune.

**Signalé, rien d'écrit** : signature écrite dans le corps (Mailgun) ; adresse de base par opération
portant une étiquette d'adresse (Chargebee) ; portée d'un seul module acceptée à la place de la portée
générale, et secret d'une application différent par centre de données (Zoho).

**Risques** : les descriptions de Zoho et de Mailgun, sans licence, peuvent changer sans version : leur
empreinte est notée, la régénération montre l'écart ; Mailgun peut refuser un formulaire simple sur une
route non couverte par ses bibliothèques (à confirmer aux essais réels).

**Possibilités SurrealDB évaluées** : aucune table, aucun champ, index, événement, accès, relation, vue,
séquence, recherche plein texte, similarité, requête en direct ni historique ajoutés ou modifiés : les
paquets sont lus par les tables et fonctions existantes ; rien d'autre à évaluer.

**Checklist** (`lyxal_standards_and_checklist.md` §13) : *Architecture* — tout reste dans
`lyxal_connect` et son générateur. *Core* — voir ci-dessus ; rien d'ajouté. *SurrealQL* — un « qui
suis-je » en fonctions pures, sous la liste blanche de `ConnectorChecker` ; seeds rejouables. *Rust* —
contrôle du paquet et constantes des paquets embarqués ; aucun `panic!`. *Erreurs* — aucun code
nouveau. *Événements* — aucun. *Cryptographie* — inchangée. *Zéro dette* — versions `0.1.0`, aucun
alias. *Validation CTO* — obtenue le 2026-12-25 (délégation).

### 17.38. Lot C11 a : Pipedrive, Klaviyo, Figma, Grist et PostHog — décisions hors plan validées par le CTO le 2026-12-25 (délégation)

Ce qui existe est décrit par le `README.md` (« Connecteurs du lot C11 a », « Décisions prises au lot
C11 a »), `CONNECTORS.md` (§11, §13) et `ROADMAP.md` (« Compléments du lot C11 a »). Ni `lyxal_crypto`,
`lyxal_core`, `lyxal_secrets` ou `lyxal_outbound` ne changent ; ni le format déclaré, ni les fonctions
SurrealQL, ni le code Rust d'exécution, hors registre des paquets embarqués ; aucune dépendance, aucun
moyen d'authentification, aucun code d'erreur nouveau ; aucun compte créé, aucune API appelée avec des
identifiants.

Bilan : `pipedrive` (262 opérations, 18 services, 117 exclues), `klaviyo` (234, 20 services, 203
exclues), `figma` (38, 9 services, 22 exclues), `grist` (50, 7 services, 84 exclues) et `posthog` (144,
16 services, 2 946 exclues), un cas enregistré par opération, rejoué (`recorded_cases_lot_c11_a`).
Catalogue : 118 connecteurs dont 8 d'essai, 19 473 opérations déclarées.

Décisions hors plan, validées par le CTO le 2026-12-25 (délégation) :

1. **Pipedrive** : descriptions sans licence, non recopiées ; portées en alternatives réduites à leurs
   portées communes, les autres refus venant de Pipedrive ; webhook vérifié en `shared_token` sur l'en-tête
   `Authorization` entier, faute de signature chez Pipedrive.
2. **Klaviyo** : révision `2026-10-15` fixée ; aucun flux créé, aucun travail groupé, aucune
   saisie du secret d'un webhook ; consentements d'un seul profil par appel, la réussite voulant dire
   travail accepté ; aucun déclencheur.
3. **Figma** : renouvellement du jeton au point de jeton d'après les métadonnées publiques de Figma, la page
   de référence nommant une autre adresse ; rendus d'images exclus.
4. **Grist** : `sql_query` en lecture sur la foi de la documentation (`SELECT` seul) ; deux moyens posés de
   la même façon, les opérations fermées à OAuth étant refusées par Grist.
5. **PostHog** : 144 opérations sur plus de 3 000 ; HogQL exclu ; analyses et cohortes en écriture sensible,
   leur définition pouvant contenir une requête ; région `us` ou `eu` sans valeur par défaut ; clé
   personnelle seule.
6. **Instances hébergées par le client** (Grist, PostHog) : non offertes, aucun hôte libre.
7. **Générateur** : `[paths] skip_external`, `[inputs.list_lengths]` ; sans effet sur les paquets livrés.
8. **Catalogue** : catégorie `analytics`.

**Fonctions du Core réutilisées** : règles des catalogues du Core pour toutes les entrées, `enum` pour la
région, `fn::validation_required_string` et `fn::validation_integer` dans « qui suis-je ».
**Manquantes** : aucune.

**Signalé, rien d'écrit** : portées en alternatives ; adresse de renouvellement distincte ; opération
réservée à un moyen quand deux moyens ont le même `apply` ; horodatage en date HTTP dans `hmac` ; corps de
webhook en tableau à la racine ; client OAuth public sans secret ; clés d'objet propres à un compte.

**Risques** : les descriptions de Pipedrive, de Grist et de PostHog changent sans version : leur empreinte
est notée, la régénération montre l'écart ; la description de PostHog change souvent ; une requête SQL de
Grist lit tout ce que la clé lit, tables internes comprises ; un webhook de Pipedrive n'est protégé que par
un secret partagé, sans horodatage.

**Possibilités SurrealDB évaluées** : aucune table, aucun champ, index, événement, accès, relation, vue,
séquence, recherche plein texte, similarité, requête en direct ni historique ajoutés ou modifiés : les
paquets sont lus par les tables et fonctions existantes ; rien d'autre à évaluer.

**Checklist** (`lyxal_standards_and_checklist.md` §13) : *Architecture* — tout reste dans
`lyxal_connect` et son générateur. *Core* — voir ci-dessus ; rien d'ajouté. *SurrealQL* — cinq « qui
suis-je » et leurs erreurs en fonctions pures, sous la liste blanche de `ConnectorChecker` ; seeds
rejouables. *Rust* — constantes des paquets embarqués seulement ; aucun `panic!`. *Erreurs* — aucun code
nouveau. *Événements* — aucun. *Cryptographie* — inchangée. *Zéro dette* — versions `0.1.0`, aucun alias.
*Validation CTO* — obtenue le 2026-12-25 (délégation).

### 17.39. Lot C11 b : Hunter, Freshservice, Baserow, Tally, Fathom et BambooHR — décisions hors plan validées par le CTO le 2026-12-25 (délégation)

Ce qui existe est décrit par le `README.md` (« Connecteurs du lot C11 b », « Décisions prises au lot
C11 b »), `CONNECTORS.md` (§13) et `ROADMAP.md` (« Compléments du lot C11 b »). Ni `lyxal_crypto`,
`lyxal_core`, `lyxal_secrets` ou `lyxal_outbound` ne changent ; ni le format déclaré, ni le générateur, ni
les fonctions SurrealQL, ni le code Rust d'exécution, hors registre des paquets embarqués ; aucune
dépendance, aucun moyen d'authentification, aucun code d'erreur, aucune catégorie nouveaux ; aucun compte
créé, aucune API appelée avec des identifiants.

Bilan : `hunter` (90 opérations, 8 services, 26 exclues), `freshservice` (166, 10 services, 12 exclues),
`baserow` (11, 2 services, 6 exclues), `tally` (29, 6 services, 10 exclues), `fathom` (8, 4 services, 3
exclues) et `bamboohr` (81, 7 services, 320 exclues ou hors périmètre), un cas enregistré par opération,
rejoué (`recorded_cases_lot_c11_b`). Catalogue : 124 connecteurs dont 8 d'essai, 19 858 opérations déclarées.

Décisions hors plan, **validées par le CTO le 2026-12-25 (délégation)** :

1. **Descriptions écrites** : Hunter et Freshservice ne publient pas de description lisible par machine ;
   une description minimale est écrite depuis leur documentation publique (faits seulement) et rangée dans
   `specs/`.
2. **Essai sans compte extérieur** : Fathom, Baserow et Freshservice n'ont aucune lecture qui désigne le
   compte de la clé ; leur essai lit une liste. OAuth 2.0 n'y est donc pas offert.
3. **Hunter** : vérification en cours (`202`) rendue comme un service indisponible, à reprendre ; ajout à
   une séquence d'un seul destinataire par appel ; envoi de messages offert et sensible ; webhooks non signés
   exclus.
4. **Freshservice** : textes HTML retirés quand le texte simple existe, leurs images portant des adresses
   signées ; administration des agents et effacements définitifs exclus.
5. **Baserow** : jeton de base seul, service hébergé par Baserow seulement ; adresses des fichiers retirées,
   leur `name` laissé.
6. **Tally** : mot de passe d'un formulaire ni lu ni saisi ; membres et invitations exclus.
7. **Fathom** : transcriptions offertes ; liens de partage et d'entrée retirés, mais présents dans le corps
   d'un webhook rangé dans la boîte d'arrivée.
8. **BambooHR** : liste fermée de champs professionnels et de deux tableaux ; paie, numéros d'identité,
   personnes à charge, fichiers et rapports libres exclus ; candidatures et absences offertes.

**Fonctions du Core réutilisées** : règles des catalogues du Core pour toutes les entrées,
`fn::validation_required_string` et `fn::validation_integer` dans les fonctions propres.
**Manquantes** : aucune.

**Signalé, rien d'écrit** : contenu signé « corps suivi de l'horodatage » dans `hmac` (BambooHR) ; champs
d'une fiche choisis par l'administrateur (BambooHR) ; retrait de champs du corps d'un webhook (Fathom).

**Risques** : deux descriptions écrites à la main peuvent s'écarter de l'API, sans empreinte de l'éditeur
pour le voir ; données personnelles nombreuses (prospects, réunions, absences, candidatures) ; une clé a tous
les droits de son propriétaire ; les appels de Hunter consomment des crédits.

**Possibilités SurrealDB évaluées** : aucune table, aucun champ, index, événement, accès, relation, vue,
séquence, recherche plein texte, similarité, requête en direct ni historique ajoutés ou modifiés : les
paquets sont lus par les tables et fonctions existantes ; rien d'autre à évaluer.

**Checklist** (`lyxal_standards_and_checklist.md` §13) : *Architecture* — tout reste dans `lyxal_connect`.
*Core* — voir ci-dessus ; rien d'ajouté. *SurrealQL* — trois « qui suis-je », la réponse de `email_verify` et
leurs erreurs en fonctions pures, sous la liste blanche de `ConnectorChecker` ; seeds rejouables. *Rust* —
constantes des paquets embarqués seulement ; aucun `panic!`. *Erreurs* — aucun code nouveau. *Événements* —
aucun. *Cryptographie* — inchangée. *Zéro dette* — versions `0.1.0`, aucun alias. *Validation CTO* —
obtenue le 2026-12-25 (délégation).

### 17.40. Lot C12 a : Cal.com, Attio, PandaDoc, Bitly et SurveyMonkey — décisions hors plan validées par le CTO le 2026-12-25 (délégation)

Ce qui existe est décrit par le `README.md` (« Connecteurs du lot C12 a », « Décisions prises au lot
C12 a »), `CONNECTORS.md` (§11, §13) et `ROADMAP.md` (« Compléments du lot C12 a »). Ni `lyxal_crypto`,
`lyxal_core`, `lyxal_secrets` ou `lyxal_outbound` ne changent ; ni le format déclaré, ni les fonctions
SurrealQL, ni le code Rust d'exécution, hors registre des paquets embarqués ; aucune dépendance, aucun moyen
d'authentification, aucun code d'erreur, aucune catégorie nouveaux ; aucun compte créé, aucune API appelée
avec des identifiants.

Bilan : `cal_com` (106 opérations, 14 services, 386 exclues), `attio` (98, 14 services, 11 exclues), `pandadoc` (100, 12
services, 37 exclues), `bitly` (135, 10 services, 11 exclues) et `surveymonkey` (128, 14 services, 17 exclues), un cas
enregistré par opération, rejoué (`recorded_cases_lot_c12_a`). Catalogue : 129 connecteurs dont 8 d'essai,
20 425 opérations déclarées.

Décisions hors plan, **validées par le CTO le 2026-12-25 (délégation)** :

1. **Description écrite** : SurveyMonkey ne publie pas de description lisible par machine ; une description
   est écrite depuis sa documentation publique (faits seulement) et rangée dans `specs/`.
2. **Cal.com** : description non recopiée (dépôt sous AGPL-3.0) ; `api.cal.com` seul, l'hôte européen
   `api.cal.eu` n'étant pas nommé par la documentation de l'API ; liens de réunion et identifiants d'agendas
   externes retirés ; organisations, utilisateurs gérés et raccordements exclus.
3. **Attio** : requête SQL libre, courriels et fichiers exclus ; transcriptions offertes ; dix opérations sur les
   attributs sans portée documentée.
4. **PandaDoc** : région `us` ou `eu` en choix fermé sans défaut (hôte `api.pandadoc.eu` connu par Nango et par un
   appel sans identifiants, non par la documentation) ; lien de signature et code d'accès d'un
   destinataire ni lus ni saisis ; téléchargements et
   sessions exclus ; aucun déclencheur.
5. **Bitly** : modifications par lot exclues (résultat par élément) ; PKCE demandé.
6. **SurveyMonkey** : centre de données en choix fermé sans défaut ; mot de passe d'un collecteur ni lu ni
   saisi, remplacement complet d'un collecteur exclu, car il l'effacerait ; ajouts par lot exclus ; aucun
   déclencheur, l'adresse devant répondre à une requête `HEAD`.
7. **Générateur** : `[inputs.maximums]` (borne d'un entier que la description ne déclare pas),
   `[inputs] mixed_items` (liste dont les éléments n'ont pas tous le même type) et `[inputs] headers_fixed`
   (en-tête à valeur imposée opération par opération), avec leurs essais.

**Tailles de page** (constat de revue de la PR 344). Une pagination par rang ou par décalage s'arrête à la
première page plus courte que la taille demandée : une taille que le service réduit coupe la liste sans erreur.
Freshservice : `service_item_search` rend toujours 30 éléments, son entrée `per_page` est retirée et `size = 30`
déclaré ; `solution_article_search` est bornée à 30 ; `ticket_filter` reste à 100, son maximum documenté ; un
essai de `tests/connectors/freshservice.test.surql` prouve qu'une suite est demandée au-delà de 30
résultats. Relus : les cinq autres connecteurs du lot C11 b (BambooHR `timesheet_list` bornée à 200, les autres
conformes) et les cinq de ce lot (tailles bornées au maximum documenté ; SurveyMonkey et ses listes par
adresse suivante ne sont pas exposés à ce défaut). Versions gardées en `0.1.0`.

**Fonctions du Core réutilisées** : règles des catalogues du Core pour toutes les entrées,
`fn::validation_required_string` et `fn::validation_integer` dans les fonctions propres. **Manquantes** : aucune.

**Comparaison avec des projets ouverts** (n8n, Activepieces, Pipedream, Airbyte, Nango ; faits seulement, aucun
code repris) : une correction, la région européenne de PandaDoc ; le reste confirmé ou tranché par la
documentation ; détail dans le `README.md` (« Comparaison avec des projets ouverts »).

**Signalé, rien d'écrit** : signature d'un webhook lue dans l'adresse (PandaDoc) ; réponse à une requête `HEAD`
(SurveyMonkey, comme Intercom) ; corps d'un webhook en tableau à la racine (PandaDoc, comme Grist) ; retrait de
champs du corps d'un webhook (Cal.com, comme Fathom) ; `Retry-After` en date HTTP (Attio) et en-têtes de débit
propres (Cal.com, SurveyMonkey) non lus par `lyxal_outbound` ; tailles de page de connecteurs plus anciens, sans
maximum déclaré.

**Risques** : la description de SurveyMonkey peut s'écarter de l'API, sans empreinte de l'éditeur pour le voir ;
données personnelles nombreuses (participants, destinataires, répondants) ; un jeton de Bitly a tous les droits de
son propriétaire.

**Possibilités SurrealDB évaluées** : aucune table, aucun champ, index, événement, accès, relation, vue,
séquence, recherche plein texte, similarité, requête en direct ni historique ajoutés ou modifiés : les
paquets sont lus par les tables et fonctions existantes ; rien d'autre à évaluer.

**Checklist** (`lyxal_standards_and_checklist.md` §13) : *Architecture* — tout reste dans `lyxal_connect`.
*Core* — voir ci-dessus ; rien d'ajouté. *SurrealQL* — cinq « qui suis-je » et leurs erreurs en fonctions
pures, sous la liste blanche de `ConnectorChecker` ; seeds rejouables. *Rust* — constantes des paquets embarqués
seulement ; aucun `panic!`. *Erreurs* — aucun code nouveau. *Événements* — aucun. *Cryptographie* —
inchangée. *Zéro dette* — versions `0.1.0`, aucun alias. *Validation CTO* — obtenue le 2026-12-25 (délégation).

### 17.41. Lot F5 : réponses, listes, jetons et webhooks corrigés (fait) — décisions hors plan validées par le CTO le 2026-12-25 (délégation)

**Besoin.** La comparaison de nos connecteurs avec des projets d'automatisation existants a montré des
erreurs certaines : une page HTML en `200` prise pour un résultat, des listes tronquées sans le dire,
des autorisations OAuth mal lues, des webhooks refusés ou absents. Chaque écart a été vérifié dans la
documentation de l'éditeur ou par un appel anonyme avant d'être corrigé.

**Contrat.** Format de paquet étendu, sans rupture des déclarations livrées autre que la règle « JSON
par défaut » ; aucune table, aucun code d'erreur, aucune primitive de `lyxal_crypto` ni règle de
`lyxal_core` nouvelle.

| Ajout | Contrôle | Exécution |
| :--- | :--- | :--- |
| `output.format` (`text`, `binary`, `any`, `raw`) | `ConnectorPackage` | `src/response.rs` |
| `pagination.size` facultatif, `max_rank` | `ConnectorPackage` | `fn::connect_declared_next`, `truncated` de `ExecuteOutput` |
| `{ "double_encode": … }` d'un segment | `ConnectorPackage` | `fn::connect_declared_request` |
| `rate_limit.wait` | `ConnectorPackage` | `lyxal_outbound` (`WaitHeader`) |
| `token_params` : `value`, moyen `oauth2_code` | `fn::connect_definition_check`, `src/token_params.rs` | échange du code, demande d'une application |
| Contenus `body+timestamp`, `timestamp:body`, unité `iso8601` | `fn::connect_trigger_problems` | `src/webhook/verify.rs` |
| `items: ""`, `event_id_fields`, `head_ok`, `webhook_id_ping` | `fn::connect_definition_check`, `src/schemes.rs` | `src/webhook/mod.rs` |

`lyxal_outbound` : `gzip` décodé et borné après décompression, encodage inconnu refusé
(`Failure::Unreadable`, traduit par `lyxal_connect`, `lyxal_notification` et `lyxal_infra`),
`Retry-After` en date, refus de jeton lu dans un `200` (`INVALID_GRANTS`), champs supplémentaires de
l'échange du code. Dépendance `miniz_oxide`, Rust pur, déjà présente dans le dépôt.

**Listes à virgules** (Codex, PR 346, élargi par la garde nouvelle du générateur) : dix connecteurs
régénérés, réglage `[inputs] comma_enums`, `metadata` de `pandadoc` retiré.

**Fonctions Core réutilisées.** Règles `enum`, `regex`, `integer`, `max_length`, `array_of_strings`,
`array_length`, `array_unique` et `each` du moteur de validation ; `fn::utils_encode_uri` pour le
premier encodage d'un identifiant de Zoom. Aucune manquante.

**Possibilités SurrealDB évaluées.** Aucune nouvelle table, recherche ni relation : changement de
lecture de déclarations par des fonctions pures. Déduplication des lots par l'index unique existant
de `connect_inbox` ; `LIVE`, `CHANGEFEED`, vues et séquences sans objet.

**Non fait, avec sa raison** (ROADMAP, « Compléments du lot F5 ») : déclencheurs de SendGrid (ECDSA),
de Sellsy (SHA-1 simple) et de BambooHR (forme de l'horodatage non documentée) ; signature secondaire
de Box ; attentes propres de Brevo et de Pipedrive (unité non documentée) ; champs de jeton de Zoom,
Box et Zendesk tirés de la connexion.

**Décisions** : README, « Décisions prises au lot F5 ».

### 17.42. Lot F6 : connecteurs Google et Microsoft corrigés (fait) — décisions hors plan validées par le CTO le 2026-12-25 (délégation)

**Besoin.** La comparaison des deux connecteurs avec la documentation publique des éditeurs a montré des
erreurs certaines : appels toujours refusés (Google Ads, Planner, pièces jointes, colonnes SharePoint),
succès pris pour des échecs (listes vides, fichiers rendus par redirection), échecs pris pour des succès
(lots refusés en partie), données tues (Drive partagés, recherche incomplète). Un écart non confirmé par
la documentation n'a pas été corrigé ; il est noté au README.

**Contrat.** Format de paquet étendu sans rupture ; aucune table, aucun code d'erreur, aucune primitive
de `lyxal_crypto` ni règle de `lyxal_core` nouvelle ; `lyxal_outbound` inchangé.

| Ajout | Contrôle | Exécution |
| :--- | :--- | :--- |
| `scopes_any` | `ConnectorPackage` | `fn::connect_operation_prepare` |
| `input.requires`, `input.zoned` | `ConnectorPackage`, `connect_package.surql` | `fn::connect_input_fields` : champ rendu obligatoire dans le schéma remis au moteur du Core, seul exécuteur |
| `output.empty`, `keep`, `headers` ; `errors.partial` ; `pagination.resume` | `ConnectorPackage` | `fn::connect_declared_response`, `fn::connect_declared_request` |
| `http.redirect` | `ConnectorPackage`, `src/redirect.rs` | `src/client.rs`, seconde requête par `lyxal_outbound` |
| `parts` et `headers` d'`oauth2_code` et `oauth2_jwt_bearer`, `hosts` d'un en-tête joint | `src/composite.rs`, `fn::connect_definition_check` | `src/client.rs`, `src/credentials.rs` |

**Adresse gardée d'une lecture delta.** Appelée avec le jeton, elle est liée à la collection de chaque
opération par une règle `regex` que le générateur tire de son chemin et des formes documentées
(`[pagination.resume.paths]`) ; `ConnectorPackage` refuse une reprise sans motif entier. Essais : 28
opérations (25 reprises, 3 des déclencheurs), chacune acceptant ses adresses et refusant celles des autres.

**Fonctions Core réutilisées.** `fn::validation_object_execute` et les règles `required_string`, `enum`,
`regex`, `iso8601`, `boolean`, `integer`, `array_objects`, `max_serialized_length`, `allowed_types`.
Aucune manquante.

**Besoins crypto.** Aucun.

**Possibilités SurrealDB évaluées.**

| Possibilité | Choix |
| :--- | :--- |
| Relations, plein texte, vecteurs, séquences, vues, `LIVE`, `CHANGEFEED` | Non retenues : le lot lit des déclarations par des fonctions pures, aucune donnée nouvelle |
| Objet souple (`FLEXIBLE`) | Utilisé : `scopes_any` et les nouvelles clés vivent dans `connect_operation.declaration` et `input`, déjà souples, lues en entier à chaque appel |
| Index | Aucun : rien n'est cherché par ces clés |
| Permissions, transactions | Inchangées |

**Essais.** Cas enregistrés rejoués des deux connecteurs, dont un cas par service de liste vide, un par
écriture à refus partiel et ceux des redirections ; `tests/it/formats.rs` (redirection suivie une fois et
sans jeton, lot refusé en partie, portées en alternatives, reprise, `developer-token` vers son seul
hôte) ; `src/package/tests.rs` ; tests SurrealQL ; essais du générateur.

**Checklist.** Architecture : aucune responsabilité déplacée, aucune dépendance ajoutée. Core : contrôles
par ses règles. SurrealQL : fonctions pures, `COMMENT` à jour. Rust : aucun `panic!`, HTTP par
`lyxal_outbound` seulement, jeton jamais transmis à l'hôte d'une redirection. Erreurs : codes existants.
Zéro dette : versions `0.x` gardées, aucun ancien format conservé. Décisions : README,
« Décisions prises au lot F6 ».

### 17.43. Environnements de test de quatorze connecteurs (fait) — décisions hors plan validées par le CTO le 2026-12-25 (délégation)

**Besoin.** Quinze connecteurs ne parlaient qu'au vrai service, alors que les essais réels se font sur des
comptes de test. Quatorze éditeurs documentent publiquement un environnement de test sur d'autres hôtes ;
l'Urssaf (Tiers de prestation) n'en documente aucun : rien n'y change.

**Contrat.** Étiquette d'adresse `environment` (choix fermé d'hôtes du lot M4), `production` par défaut :
une connexion créée sans choix parle au vrai service. Hôtes et sources : README, « Environnements de
test ». Versions des connecteurs gardées. Aucune table, aucun code d'erreur, aucune règle de `lyxal_core`.

| Ajout au format | Pour | Contrôle | Exécution |
| :--- | :--- | :--- | :--- |
| Choix fermé après des étiquettes ordinaires | Lucca | `ConnectorPackage`, `fn::connect_address_sample` | `src/address.rs`, `fn::connect_address_place` |
| `http.base_url` d'une opération prise dans le même choix | QuickBooks | `ConnectorPackage` (adresse écrite refusée) | `address::own_base`, `src/client.rs` |
| `token_request` d'un en-tête joint d'`oauth2_code` | Qonto | `ConnectorPackage`, `fn::connect_definition_check` | `composite::token_headers`, `OAuthClient::headers` de `lyxal_outbound` |
| `hosts` d'un en-tête de `composite_key`, partie alors facultative | Qonto | `ConnectorPackage`, `fn::connect_definition_check`, `fn::connect_catalog_auth_check` | `composite::key_for` |

**Compte extérieur.** La clé unique d'un compte relié (`account_key`) porte aussi l'adresse de la connexion
(`fn::connect_account_key`, interne) : le même compte se relie en test, puis en production.

**Étanchéité.** Les hôtes admis d'un appel sont ceux de la connexion (`call_hosts`) : page suivante,
adresse propre et abonnement de webhook compris. Le jeton de bac à sable de Qonto ne part que vers les
hôtes qui l'exigent ; il manque : rien n'est envoyé.

**Fonctions Core réutilisées.** `fn::validation_object_execute` et les règles `enum`, `boolean`, `regex`,
`array_length`, `array_unique`, `each`. Aucune manquante.

**Besoins crypto.** Aucun.

**Possibilités SurrealDB évaluées.**

| Possibilité | Choix |
| :--- | :--- |
| Relations, plein texte, vecteurs, séquences, vues, `LIVE`, `CHANGEFEED` | Non retenues : le lot lit des déclarations par des fonctions pures, aucune donnée nouvelle |
| Objet souple (`FLEXIBLE`) | Utilisé : la valeur choisie vit dans `connect_connection.address`, déjà souple et fixée à la création |
| Index | Index unique `connect_connection_account` gardé, clé étendue à l'adresse ; aucun nouvel index |
| Permissions, transactions | Inchangées |

**Essais.** Deux cas enregistrés au moins par connecteur (environnement de test et défaut) avec l'hôte de
l'appel, de la demande de jeton et de l'appel de connexion ; `tests/it/environments.rs` ;
`src/package/tests.rs` ; `lyxal_outbound/tests/client.rs` ; tests SurrealQL des connecteurs ; essais du
générateur.

**Checklist.** Architecture : aucune responsabilité déplacée, aucune dépendance ajoutée. Core : contrôles
par ses règles. SurrealQL : fonctions pures, `COMMENT` à jour. Rust : aucun `panic!`, HTTP par
`lyxal_outbound` seulement, secrets en `SecretString`. Erreurs : codes existants. Zéro dette : versions
`0.x` gardées, aucun ancien format conservé. Décisions : README, « Décisions prises pour les environnements
de test ».

### 17.44. Compte extérieur de chaque autorisation OAuth (fait) — décisions hors plan validées par le CTO le 2026-12-25 (délégation)

**Défaut.** `factorial`, `spendesk`, `procore`, `inqom`, `sumup` et `swan` offraient `oauth2_code` sans dire
d'où vient le compte extérieur : le code était échangé, puis le parcours refusé
(`CONNECT_OAUTH_EXCHANGE_FAILED`). Aucune autorisation d'une personne ne se concluait. `http`
(`user_chosen`) n'est pas touché : le compte y est, à défaut, l'application propre à la connexion (essai
ajouté). `test_auth` et `test_discovery` l'étaient : pointeurs `token_fields` déclarés.

**Correction.** Une opération « qui suis-je » écrite à la main par connecteur, d'après la documentation
publique de l'éditeur (tableau et sources : README, « Compte extérieur d'une autorisation »). `sumup` et
`swan` la déclarent dans le moyen (`AuthEntry.whoami`, existant). Portée nouvelle demandée d'office :
`user.profile_readonly` de SumUp. Versions gardées ; aucune table, aucun code d'erreur, aucun champ de
format nouveau.

**Règle.** `ConnectorPackage` refuse un moyen `oauth2_code` d'un connecteur `declared` sans
`token_fields.account_id`, ni `whoami` du moyen, ni `whoami` du connecteur (`oauth::auth_problems`). Un seul
endroit : CI, compilation, installation et publication à chaud y passent.

| Fonction nouvelle (`$p: object`, pure, interne au connecteur) | Sortie |
| :--- | :--- |
| `fn::connect_op_factorial_v0_company_whoami_response`, `fn::connect_op_spendesk_v0_company_whoami_response` | `{ account_id, account_label }` de l'entreprise |
| `fn::connect_op_procore_v0_user_whoami_response`, `fn::connect_op_inqom_v0_user_whoami_response`, `fn::connect_op_swan_v0_user_whoami_response` | de la personne |
| `fn::connect_op_sumup_v0_merchant_whoami_response` | du marchand |
| `fn::connect_op_swan_v0_project_whoami_response` | du projet |

**Fonctions Core réutilisées.** Règles d'identifiant et de libellé des « qui suis-je » existants
(primitives `fn::validation_*`). Aucune manquante. **Besoins crypto.** Aucun.

**Possibilités SurrealDB évaluées.**

| Possibilité | Choix |
| :--- | :--- |
| Relations, plein texte, vecteurs, séquences, vues, `LIVE`, `CHANGEFEED` | Non retenues : fonctions pures sur une réponse, aucune donnée nouvelle |
| Tri | `array::sort` des couples (date, code) du tableau reçu pour le plus ancien marchand, 25 éléments au plus ; `SELECT … ORDER BY` non retenu : une fonction de connecteur ne lit pas de table |
| Index | Index unique `connect_connection_account` inchangé : il lit le compte désormais toujours rempli |
| Événements, permissions, transactions, `FLEXIBLE` | Inchangés |

**Essais.** README, même section : parcours complet par connecteur et par environnement, refus du paquet,
cas enregistrés (dont `401` et plusieurs marchands), tests SurrealQL des réponses et des erreurs.

**Checklist.** Architecture : aucune responsabilité déplacée, aucune dépendance. SurrealQL : fonctions pures
à `COMMENT`. Rust : aucun `panic!`, HTTP par `lyxal_outbound`. Erreurs : codes existants, aucun contenu du
fournisseur recopié. Zéro dette : opérations d'essai remplacées, aucun ancien format gardé.

### 17.45. Lot P1 : sept logiciels à l'adresse saisie (fait) — décisions hors plan validées par le CTO le 2026-12-26 (délégation)

Ce qui existe est décrit par le `README.md` (« Connecteurs du lot P1 », « Décisions prises au lot P1 »),
`CONNECTORS.md` (§5, §11, §13) et `ROADMAP.md` (« Compléments du lot P1 »). Aucune table, aucun code
d'erreur, aucun moyen d'authentification, aucune dépendance nouveaux ; `lyxal_core` et `lyxal_crypto`
inchangés ; aucun compte créé, aucune API appelée avec des identifiants.

Bilan : `opendatasoft` (7 opérations), `data_fair` (17), `odoo` (15), `prestashop` (47), `dolibarr` (71),
`wordpress` (34) et `magento` (41), un cas enregistré par opération au moins. Catalogue : 136 connecteurs
dont 8 d'essai, 20 672 opérations déclarées.

Décisions hors plan, **validées par le CTO le 2026-12-26 (délégation)** :

1. **Portails** : les neuf connecteurs du lot C2 restent (rien à saisir) ; les génériques servent tous les
   autres portails. Clé facultative, documentée par les deux éditeurs.
2. **Odoo** : aucune description lisible par machine ; opérations génériques écrites à la main sur une liste
   fermée de modèles. Un champ qui porte un secret (jeton de portail, code) n'est ni lu, ni cherché, ni écrit.
3. **PrestaShop** : deux moyens, un par API. L'Admin API lit et écrit ; le webservice est seulement lu, car
   ses écritures sont en XML. Commandes et paiements n'existent que dans le webservice. Une permission
   absente, rendue en `401`, est un refus et non une clé périmée.
4. **Dolibarr** : description écrite depuis la documentation et les routes de la version 24, faits seulement.
   Liste vide rendue en `404` lue comme une fin de liste sur son message, jamais un autre `404`. Prix et taux
   de TVA exigés sur chaque ligne. Ligne de contrat exclue (refus sans raison dans un `200`).
5. **WordPress** : ni création de compte, ni champs `meta`, ni mot de passe d'un article ; en-tête
   `cache-control: no-cache` toujours envoyé.
6. **Magento** : périmètre fixé à ce qu'un ERP, une comptabilité ou un transporteur échange. Adresse saisie
   jusqu'à la vue de boutique, car elle décide où une écriture s'applique. Tri fixé sur l'identifiant.
7. **Format** : `success_code` accepte le pointeur vide avec la seule valeur `true`. La réponse de Magento est
   alors le booléen lui-même ; sans cela, `false` passait pour un succès. Contrôlé par `ConnectorPackage`.
8. **Générateur** : `[paths] prefix`, ajouté aux chemins quand l'adresse saisie est la racine du site.
9. **SumUp** : le « qui suis-je » ne suit pas de pagination et l'ordre des accès n'est pas garanti. Au-delà de
   25 accès, ou si le total est illisible, la connexion est refusée (`CONNECT_RESPONSE_TOO_LARGE`) : jamais un
   compte choisi au hasard. Aucune autre identité stable n'est documentée. Ce code entre dans la
   liste fermée des codes qu'une fonction de réponse peut rendre (`RESPONSE_CODES`).
10. **Banc des cas** : une connexion d'application rejouée reçoit `base_url`, comme les connexions par clé.

Correctifs demandés à la relecture : le tri d'`odoo` est contrôlé comme les champs lus ; toute fiche de
`dolibarr` perd les mots de passe, clés d'API, jetons et la clé du webservice d'un fournisseur
(`webservices_key`, réellement rendue par la version 24 avec un tiers) ; une commande de `magento` perd le
moyen de paiement enregistré (`vault_payment_token`) et les codes des cartes cadeaux.

Correctif de la PR 353 : une écriture d'`odoo` contrôlait les noms des champs, jamais leurs valeurs ; une
commande sur une fiche liée (`user_ids: [[1, id, { password }]]` d'un contact) passait la liste fermée des
modèles. Les valeurs sont maintenant contrôlées en profondeur, sur des listes fermées de lignes et de liens
relevées dans les sources d'Odoo 19 (`fn::connect_op_odoo_v0_writable`). Un champ ajouté par l'entreprise
(`x_…`) peut lier des fiches, jamais en écrire.

**Fonctions du Core réutilisées** : règles des catalogues pour toutes les entrées ; `fn::validation_regex`,
`fn::validation_required_string` et `fn::validation_integer` dans les fonctions propres. **Manquantes** :
aucune. **Besoins crypto** : aucun.

| Fonction nouvelle (`$p: object`, pure, interne au connecteur) | Rôle |
| :--- | :--- |
| `fn::connect_op_odoo_v0_*` | requêtes et réponses des fiches, « qui suis-je », erreurs |
| `fn::connect_op_prestashop_v0_client_whoami_response`, `…_webservice_access_get_response`, `…_webservice_record_list_request`, `…_response` | accès de l'Admin API, essai de la clé, fiches du webservice |
| `fn::connect_op_dolibarr_v0_record_list_request`, `…_response` | fiches d'une ressource |
| `fn::connect_op_magento_v0_record_list_request`, `…_response` | fiches d'une ressource |

**Comparaison avec des projets ouverts** : README, même section.

**Signalé, rien d'écrit** : dépôt d'un fichier (WordPress, Dolibarr, images de Magento) ; corps XML
(écritures du webservice de PrestaShop) ; déclencheurs.

**Risques** : une description écrite peut s'écarter du logiciel ; les versions et les extensions changent
d'une installation à l'autre ; données personnelles nombreuses (clients, commandes).

**Possibilités SurrealDB évaluées.**

| Possibilité | Choix |
| :--- | :--- |
| Relations, plein texte, vecteurs, séquences, vues, `LIVE`, `CHANGEFEED` | Non retenues : fonctions pures sur une requête ou une réponse, aucune donnée nouvelle |
| Tables, index, événements, permissions, accès, transactions | Inchangés : les paquets sont lus par les tables existantes |
| Objets imbriqués | Utilisés en constantes dans les fonctions : chemin et identifiant de chaque ressource |

**Essais.** Un fichier SurrealQL par connecteur ; cas rejoués ; `tests/it/typed_address.rs` (réseau interne
refusé, jeton demandé à la boutique saisie) ; `lyxal_outbound` (certificat signé par lui-même : rien n'est
envoyé) ; format (`package/tests.rs`, `declarees.test.surql`).

**Checklist.** Architecture : tout reste dans `lyxal_connect`. SurrealQL : fonctions pures à `COMMENT`, sous la
liste blanche. Rust : constantes des paquets et un contrôle assoupli, aucun `panic!`. Erreurs : codes
existants, aucun message du fournisseur recopié. Événements, cryptographie : inchangés. Zéro dette :
versions `0.1.0`. Validation CTO : obtenue le 2026-12-26 (délégation) pour les
décisions ci-dessus.

### 17.46. Lot P2 : Salesforce, Aircall, Crisp, noCRM.io, folk et Close (fait) — décisions hors plan validées par le CTO le 2026-12-26 (délégation)

Ce qui existe est décrit par le `README.md` (« Connecteurs du lot P2 », « Décisions prises au lot P2 »),
`CONNECTORS.md` (§3.1, §11, §13, §14) et `ROADMAP.md` (« Compléments du lot P2 »). Aucune table, aucun code
d'erreur, aucun moyen d'authentification, aucune dépendance nouveaux ; `lyxal_core` et `lyxal_crypto`
inchangés ; aucun compte créé, aucune API appelée avec des identifiants.

**Pour reprendre.** Fait : les six connecteurs, leurs essais, les documents et les contrôles de la CI. Reste :
essais réels.

Bilan : `salesforce` (35 opérations), `aircall` (131), `crisp` (117), `nocrm` (72), `folk` (90) et `close` (259),
un cas enregistré par opération au moins. Catalogue : 142 connecteurs dont 8 d'essai, 21 376 opérations
déclarées.

Décisions hors plan, validées par le CTO le 2026-12-26 (délégation) :

1. **Format, `{nom.*}`** : Salesforce rend l'adresse de l'entreprise avec le jeton (`instance_url`). Rust en garde
   les un à trois labels qui précèdent le nom fixe (`my.salesforce.com`), les fait vérifier par les règles
   déclarées, puis remplit le gabarit. Toute autre adresse est refusée avant le rangement du jeton
   (`CONNECT_ADDRESS_LABEL_INVALID`). Source `token` seulement ; contrôlé par `ConnectorPackage`.
2. **Générateur** : une entrée `date` ou `date-time` au choix devient un motif qui accepte les deux.
3. **CI** : `scripts/ci/test_lyxal_modules.py` donne chaque règle d'entrée distincte de chaque connecteur à
   `fn::validation_object_execute` et nomme l'opération, le champ et le code refusés (30 secondes). Il compile
   aussi chaque motif : il a trouvé un motif impossible dans `fintecture` (`created_by` d'une demande de
   paiement, qui refusait toute valeur), corrigé.
4. **Salesforce** : écrit à la main, aucune description publique complète. SOQL en lecture seule, borné à 6 000
   caractères ; un nom à secret est refusé partout dans le texte, `FIELDS()` aussi. Écritures sur une liste
   fermée d'objets et sur les objets `…__c`, à valeurs simples ; une fiche liée se désigne par un seul
   identifiant externe. Lots en tout ou rien. Suppression par lot non offerte.
5. **Close** : 44 opérations au corps non décrit retirées. 11 opérations à corps libre passent par des
   fonctions propres : champs documentés, `custom.…` à valeurs simples, contacts sans `id`.
6. **Aircall** : un contact par appel dans une campagne, pour lire son refus. Filtre par étiquette, liens courts
   et adresses de médias non repris.
7. **Crisp** : jeton de site, qu'une personne crée seule ; page donnée par l'appelant, car elle est dans le chemin.
8. **noCRM.io** : ni jeton d'une personne, ni routes des partenaires, ni suppression par lot.

**Fonctions du Core réutilisées** : règles des catalogues pour toutes les entrées ; `fn::validation_regex` dans
les fonctions de Salesforce. **Manquantes** : une règle qui contrôle les clés libres d'un objet par motif
(utile à Close ; aujourd'hui dans la fonction propre). **Besoins crypto** : ci-dessous.

| Fonction nouvelle (`$p: object`, pure, interne au connecteur) | Rôle |
| :--- | :--- |
| `fn::connect_op_salesforce_v0_*` | noms permis, valeurs simples, requêtes des fiches, SOQL et recherche |
| `fn::connect_op_close_v0_*` | corps à champs personnalisés contrôlé champ par champ, 11 requêtes |
| `fn::connect_op_aircall_v0_*` | « qui suis-je » du compte et erreurs |

**Comparaison avec des projets ouverts** : README, même section.

**Signalé, rien d'écrit** : signatures d'alerte non offertes — Close (`close-sig-hash` : clé écrite en
hexadécimal), Crisp (HMAC-SHA256 de `[horodatage;corps]`), noCRM.io (SHA-1 simple d'un identifiant et d'une clé
privée, sans HMAC).

**Risques** : trois descriptions écrites peuvent s'écarter du service ; une entreprise peut nommer un champ
secret d'un nom que rien ne trahit (Salesforce, Close) ; données personnelles nombreuses.

**Possibilités SurrealDB évaluées.**

| Possibilité | Choix |
| :--- | :--- |
| Relations, plein texte, vecteurs, séquences, vues, `LIVE`, `CHANGEFEED` | Non retenues : fonctions pures sur une requête ou une réponse, aucune donnée nouvelle |
| Tables, index, événements, permissions, accès, transactions | Inchangés : les paquets sont lus par les tables existantes |
| Objets imbriqués | Lus en entrée par les fonctions, qui en refusent toute valeur imbriquée non prévue |

**Essais.** Un fichier SurrealQL par connecteur ; l'essai « une écriture n'atteint que la fiche nommée » de
Salesforce et celui des corps de Close échouent sans le contrôle ; cas rejoués ; `tests/it/environments.rs`
(autorisation de Salesforce en production et en bac à sable, adresse d'un autre domaine refusée) ; format
(`address.rs`, `package/tests.rs`, `adresses.test.surql`).

**Checklist.** Architecture : tout reste dans `lyxal_connect`. SurrealQL : fonctions pures à `COMMENT`, sous la
liste blanche. Rust : étiquette `{nom.*}` et constantes des paquets, aucun `panic!`. Erreurs : codes existants,
aucun message du fournisseur recopié. Événements, cryptographie : inchangés. Zéro dette : versions `0.1.0`.
Validation CTO : obtenue le 2026-12-30 (délégation) pour les décisions ci-dessus.

### 17.47. Lot P3 : GoCardless, Mollie, PayPal, PayPlug, Stancer et Square (fait) — décisions hors plan validées par le CTO le 2026-12-30 (délégation)

Ce qui existe est décrit par le `README.md` (« Connecteurs du lot P3 », « Décisions prises au lot P3 »),
`CONNECTORS.md` (§11, §13) et `ROADMAP.md` (« Compléments du lot P3 »). Aucune table, aucun code d'erreur, aucun
moyen d'authentification, aucune dépendance nouveaux ; ni le format de paquet ni le Rust d'exécution ne changent ;
`lyxal_core` et `lyxal_crypto` inchangés ; aucun compte créé, aucune API appelée avec des identifiants.

**Pour reprendre.** Fait : les six connecteurs, leurs essais et les documents. Reste : les essais
réels.

Bilan : `gocardless` (119 opérations), `mollie` (155), `paypal` (137), `payplug` (16), `stancer` (66) et `square`
(294), un cas enregistré par opération au moins. Catalogue : 148 connecteurs dont 8 d'essai, 22 163 opérations
déclarées.

Décisions hors plan, validées par le CTO le 2026-12-30 (délégation) :

1. **Moyens de paiement** : aucun numéro ni code de carte, aucun jeton de carte ou de portefeuille, en entrée ou en
   sortie. Le client paie sur la page du service, ou par un moyen déjà enregistré, désigné par son identifiant.
   Une opération qui n'existe que pour ces données est exclue ; un champ qui les porte n'est pas repris.
2. **Montants** : gardés dans la forme du service (entier ou texte), jamais convertis.
3. **Alertes** : reçues seulement quand la signature se vérifie avec le format actuel (GoCardless, Mollie, Square).
   PayPal, PayPlug et Stancer sont interrogés à la place.
4. **PayPal, transactions** : seules des fenêtres closes depuis trois heures sont lues, car PayPal annonce ce délai
   avant qu'une transaction soit listée. Première passe sans rien signaler ; ni nom ni adresse du payeur.
5. **PayPlug, paiements** : la liste n'a pas de filtre par date de paiement ; les paiements créés jusqu'à
   15 jours avant le curseur sont relus et ceux payés depuis le curseur sont signalés, avec 10 minutes de
   recouvrement. La limite part du curseur, jamais de l'heure de la passe (corrigé au lot P4 : après plus de
   15 jours d'interruption, des paiements étaient perdus).
6. **Compte extérieur** : PayPal, PayPlug et Stancer n'ont pas d'adresse sûre qui nomme le compte ; l'essai fait
   une lecture sans effet et le nom reste vide, plutôt que déduit.
7. **Square** : sans jeton à usage unique ni numéro de carte cadeau ; version d'API fixée.
8. **Mollie** : alertes de nouvelle génération seulement ; les anciennes ne sont pas signées.
9. **Générateur** : OpenAPI 3.2 accepté, une forme propre à cette version (méthode `QUERY`, opérations
   supplémentaires) étant refusée ; réglages `typed_texts`, `integers` avec `integer_bounds` ; une
   propriété obligatoire redéclarée par `[inputs.added]` n'est plus exigée deux fois.
10. **Microsoft, corps libres** : sur 14, les 13 écritures d'extensions ouvertes laissaient envoyer un corps sans
   nom, refusé par Graph. Elles sont écrites à la main (`fn::connect_op_microsoft_v0_*_extension_*_request`) :
   nom et données en entrées, valeurs simples ou listes de valeurs simples, portée de moindre privilège exigée.
   Les colonnes d'un élément de liste SharePoint (`item_field_update` et `fields` à la création) restent libres.

**Fonctions du Core réutilisées** : règles des catalogues pour toutes les entrées. **Manquantes** : aucune.

| Fonction nouvelle (`$p: object`, pure, interne au connecteur) | Rôle |
| :--- | :--- |
| `fn::connect_op_gocardless_v0_*`, `_mollie_v0_*`, `_square_v0_*` | « qui suis-je » |
| `fn::connect_op_paypal_v0_transaction_changes_*` | fenêtre à lire, transactions sans donnée du payeur, curseur |
| `fn::connect_op_payplug_v0_*` | capture, abandon, arrêt d'un échéancier, essai, paiements réussis depuis le curseur |
| `fn::connect_op_stancer_v0_payment_changes_*` | paiements nouveaux depuis le curseur |

**Comparaison avec des projets ouverts** : README, même section.

**Signalé, rien d'écrit** :

* **besoins de `lyxal_crypto`** : signature des requêtes en ECDSA P-521 (RFC 9421) pour les virements sortants de
  GoCardless ; signature par la clé de l'organisation pour les comptes professionnels de Mollie ; vérification
  d'une alerte PayPal (chaîne de certificats X.509 à télécharger, RSA-SHA256, CRC32 du corps) ;
* **format** : clé HMAC écrite en hexadécimal (`secret_encoding: "hex"`) pour Stancer, déjà utile à Close ;
  révocation d'un jeton par `DELETE` (Mollie) ou par un en-tête propre (Square).

**Risques** : la description de PayPlug, écrite d'après sa référence, peut s'écarter du service ; PayPlug n'offre
pas de clé d'idempotence, donc un paiement d'issue inconnue doit être relu avant d'être recommencé ; une
interrogation signale plus tard qu'une alerte ; données de paiement et données personnelles nombreuses.

**Possibilités SurrealDB évaluées.**

| Possibilité | Choix |
| :--- | :--- |
| Relations, plein texte, vecteurs, séquences, vues, `LIVE`, `CHANGEFEED` | Non retenues : fonctions pures sur une requête ou une réponse, aucune donnée nouvelle ; le catalogue garde son index plein texte |
| Tables, index, événements, permissions, accès, transactions | Inchangés : paquets, curseurs et boîte d'arrivée passent par les tables existantes |
| Objets imbriqués | Lus en entrée par les règles du Core ; sorties réduites par les trois fonctions d'interrogation |

**Essais.** Un fichier SurrealQL par connecteur ; cas rejoués (`recorded_cases_lot_p3`) ; essais du générateur
(OpenAPI 3.2, entiers bornés, propriété remplacée).

**Checklist.** Architecture : tout reste dans `lyxal_connect`. SurrealQL : fonctions pures à `COMMENT`, sous la
liste blanche. Rust : constantes des paquets et listes d'essais seulement. Erreurs : codes existants, aucun
message du fournisseur recopié. Événements, cryptographie : inchangés. Zéro dette : versions `0.1.0`.
Validation CTO : à obtenir pour les décisions ci-dessus.

### 17.48. Lot P4 : Chift, Xero, Sage Accounting, Sage Active, MyUnisoft et VosFactures (fait) — décisions hors plan validées par le CTO le 2026-12-30 (délégation)

Ce qui existe est décrit par le `README.md` (« Connecteurs du lot P4 », « Décisions prises au lot P4 »),
`CONNECTORS.md` (§13, §14) et `ROADMAP.md` (« Compléments du lot P4 »). Aucune table, aucun code d'erreur, aucun
moyen d'authentification, aucune dépendance nouveaux ; le format de paquet ne change pas ; `lyxal_core` et
`lyxal_crypto` inchangés ; aucun compte créé, aucune API appelée avec des identifiants.

**Pour reprendre.** Fait : les six connecteurs, leurs essais et les documents. Reste : les essais réels. La suite
est le lot P5 (§17.49).

Bilan : `chift` (237 opérations), `xero` (256), `sage_accounting` (286), `sage_active` (202), `myunisoft` (153) et
`vosfactures` (64), un cas enregistré par opération au moins. Catalogue : 154 connecteurs dont 8 d'essai, 23 361
opérations déclarées.

Décisions hors plan, validées par le CTO le 2026-12-30 (délégation) :

1. **Lot d'alertes vide** (seul changement du Rust d'exécution, `src/webhook/mod.rs`) : un lot vide au pointeur
   `items` déclaré, dont la signature est bonne, répond `200` sans rien ranger. Xero contrôle ainsi l'adresse. Un
   tableau vide à la racine, un lot vide sans signature vérifiée ou dont le jeton est dans le corps restent refusés.
2. **Xero** : portées fines seulement ; paie, relevés bancaires et finance non repris ; connexion d'application non
   offerte, car Xero la réserve à d'autres pays que la France.
3. **Sage Accounting** livré bien que fermé à la France : son autorisation n'accepte que `ca`, `gb` et `ie`.
4. **Sage Active** écrit à la main d'après les pages publiques ; le fichier du schéma est refusé à notre outil et ce
   refus n'a pas été contourné. Donc pas de `generate.toml` ni de `coverage.md` : la liste des écritures sensibles est
   au `README.md`. `sales_document_email` a l'effet « écriture » alors que Sage l'offre en lecture.
5. **Clé d'abonnement de Sage Active** : partie rangée avec le secret de l'application, jointe au jeton (lot M2).
6. **Entreprise, client ou dossier visé** : une entrée de chaque appel (`xero_tenant_id`, `x_business`,
   `organization_id`, `consumer_id`, `society_id`), car une connexion peut en ouvrir plusieurs.
7. **Alertes** : reçues quand la signature se vérifie avec le format actuel (Chift, Xero, MyUnisoft) ; leur création
   chez Chift, MyUnisoft et VosFactures n'est pas reprise, car elle demande un secret en entrée. Interrogation pour
   Sage Accounting, Sage Active, VosFactures, et en plus pour MyUnisoft. Première passe sans rien signaler ;
   ni nom de tiers ni montant dans l'alerte.
8. **Chift, liens d'activation** : rendus, car ils sont le seul moyen de relier un client ; exception motivée dans
   `generate.toml`.
9. **PayPlug (lot P3)** : la limite de relecture part du curseur, plus de l'heure de la passe (§17.47, point 5). Les
   autres interrogations bornées par l'heure ont été relues : aucune autre ne perd d'élément après une interruption,
   sauf `brevo` au-delà de 90 jours (limite de son API) ; `pennylane` signale un curseur trop ancien.

**Fonctions du Core réutilisées** : règles des catalogues pour toutes les entrées. **Manquante, signalée** : un
UUID reçu en texte (la règle `uuid` n'accepte qu'un UUID natif) ; `regex` est utilisée à la place.

| Fonction nouvelle (`$p: object`, pure, interne au connecteur) | Rôle |
| :--- | :--- |
| `fn::connect_op_<id>_v0_error` (`xero`, `sage_accounting`, `sage_active`, `myunisoft`, `vosfactures`) | erreur d'une réponse d'une fonction propre |
| `fn::connect_op_<id>_v0_*_whoami_response` (les mêmes) | « qui suis-je », sans adresse électronique |
| `fn::connect_op_sage_accounting_v0_document_changes_*`, `_sage_active_v0_record_changes_*`, `_myunisoft_v0_entry_changes_*`, `_vosfactures_v0_invoice_changes_*` | interrogation : requête depuis le curseur, éléments réduits, nouveau curseur |
| `fn::connect_op_sage_active_v0_refused` | refus rendu dans un `200` |
| `fn::connect_op_sage_active_v0_sales_document_email_request` | envoi d'un document par courriel |

**Comparaison avec des projets ouverts** : README, même section.

**Signalé, rien d'écrit** :

* **format** : corps binaire brut (22 dépôts de Xero, 12 de MyUnisoft) ;
* **`lyxal_core`** : règle pour un UUID reçu en texte ;
* **`lyxal_crypto`** : aucun besoin.

**Risques** : les descriptions de MyUnisoft, de VosFactures et de Sage Active, écrites d'après leur documentation,
peuvent s'écarter du service ; trois services sans clé d'idempotence, donc une écriture d'issue inconnue
doit être relue avant d'être recommencée ; Sage Active demande de se reconnecter chaque mois ; deux services
demandent un partenariat.

**Possibilités SurrealDB évaluées.**

| Possibilité | Choix |
| :--- | :--- |
| Relations, vecteurs, séquences, vues, `LIVE`, `CHANGEFEED` | Non retenues : fonctions pures sur une requête ou une réponse, aucune donnée nouvelle |
| Plein texte | Utilisé tel quel : les opérations nouvelles entrent dans l'index du catalogue |
| Tables, index, événements, permissions, accès, transactions | Inchangés : paquets, curseurs et boîte d'arrivée passent par les tables existantes |
| Objets imbriqués | Lus en entrée par les règles du Core ; sorties réduites par les quatre fonctions d'interrogation |

**Essais.** Un fichier SurrealQL par connecteur ; cas rejoués (`recorded_cases_lot_p4`) ; signatures des alertes de
Xero (lot vide compris) et de MyUnisoft ; compte extérieur de Xero, de Sage Accounting et de Sage Active.

**Checklist.** Architecture : tout reste dans `lyxal_connect`. SurrealQL : fonctions pures à `COMMENT`, sous la
liste blanche. Rust : lot vide des alertes, constantes des paquets et listes d'essais. Erreurs : codes existants,
aucun message du fournisseur recopié. Événements, cryptographie : inchangés. Zéro dette : versions `0.1.0`.
Validation CTO : obtenue le 2026-12-30 (délégation).

### 17.49. Lot P5 : Jira, Confluence, GitLab, Bitbucket, Miro et Smartsheet (fait) — décisions hors plan validées par le CTO le 2026-12-30 (délégation)

Ce qui existe est décrit par le `README.md` (« Connecteurs du lot P5 », « Décisions prises au lot P5 »),
`CONNECTORS.md` (§13, §14) et `ROADMAP.md` (« Compléments du lot P5 »). Aucune table, aucun code d'erreur, aucun
moyen d'authentification, aucune dépendance nouveaux ; ni le format de paquet, ni le Rust d'exécution, ni
`lyxal_core`, ni `lyxal_crypto` ne changent ; aucun compte créé, aucune API appelée avec des identifiants.

**Pour reprendre.** Fait : les six connecteurs, leurs essais et les documents. Reste : les essais
réels. La suite est le lot P6 (§17.50).

Bilan : `jira` (271 opérations), `confluence` (204), `gitlab` (373), `bitbucket` (190), `miro` (80) et `smartsheet`
(169), soit 1 287, un cas enregistré par opération au moins. Catalogue : 160 connecteurs dont 8 d'essai, 24 620
opérations déclarées (28 retirées des lots précédents, point 9).

Décisions hors plan, validées par le CTO le 2026-12-30 (délégation), avec les corrections du point 9 :

1. **Jira et Confluence, adresse** : `https://api.atlassian.com/ex/<produit>/<cloud_id>` pour les deux moyens. Atlassian y
   sert les jetons OAuth et, depuis les jetons à portées, les jetons d'API. `cloud_id` est une étiquette d'adresse
   saisie. Le jeton sans portées (`<site>.atlassian.net`) n'est pas repris. Les projets ouverts cherchent
   l'identifiant après l'accord (`oauth/token/accessible-resources`) : il faudrait une étape nouvelle du moteur.
2. **Jira, textes riches** : le corps ADF est reçu et rendu tel quel, borné ; aucune conversion depuis du texte simple.
3. **GitLab, périmètre** : 373 opérations sur 1 984, par motifs de chemin (`[scope]`) ; le reste relève de
   l'administration, des secrets ou de services annexes.
4. **GitLab, adresse saisie** (`user_chosen`), pour gitlab.com comme pour un site installé ; OAuth par une application
   propre à la connexion.
5. **GitLab, alertes** : `events` (signature « Standard Webhooks », GitLab 19.1) et `events_token` (jeton comparé, moins
   sûr, pour les sites plus anciens).
6. **Confluence, listes** : 59 fonctions propres d'une ligne, qui appellent une même lecture, car `_links.next` est une
   adresse relative d'où il faut extraire le curseur.
7. **Bitbucket** : jeton d'API à portées ou OAuth ; mots de passe d'application non repris (retirés le 28 juillet 2026).
   Jetons d'un dépôt ou d'un projet non offerts.
8. **Interrogation** pour Confluence (alertes réservées aux modules Connect), Miro (alertes retirées) et Smartsheet
   (défi non géré), et en plus des alertes pour Jira et GitLab. La limite part du curseur, jamais de l'heure ;
   premier passage sans rien signaler ; 10 pages par passe.
9. **Secrets en entrée** (correction demandée à la validation) : un secret ne passe jamais par une opération
   déclarée. `user_create.password` (Jira), `approval_password`, `job_token` et `import_url` (GitLab) sont retirés ;
   `X-Atlassian-Token` (Confluence) est fixé à `no-check`. Le contrôle est durable : `secret_names.in_inputs`, lu par
   le générateur, qui s'arrête sans choix (`[secrets.inputs]`), et par la CI sur les 160 paquets. Il a trouvé des
   fuites dans 15 connecteurs plus anciens. En tout, dans 18 connecteurs, 132 opérations perdent des entrées et 28
   sont exclues ; 58 exceptions portent leur raison ; liste au `README.md`, « Secrets en entrée ».
   Générateur : un secret exigé par la description peut être retiré (HubSpot) ; un corps entièrement retiré disparaît
   (WhatsApp). `hubspot` et `shopify` : descriptions changées depuis, corrigés sans régénération.

**Fonctions du Core réutilisées** : règles des catalogues pour toutes les entrées ; `fn::validation_required_string` et
les lectures de dates dans les fonctions propres. **Manquante, déjà signalée** : un UUID reçu en texte (`cloud_id`) ;
`regex` est utilisée à la place.

| Fonction nouvelle (`$p: object`, pure, interne au connecteur) | Rôle |
| :--- | :--- |
| `fn::connect_op_<id>_v0_error` (`jira`, `confluence`, `gitlab`, `miro`, `smartsheet`) | erreur d'une réponse d'une fonction propre |
| `fn::connect_op_<id>_v0_*_whoami_response` (les six) | « qui suis-je », sans adresse électronique |
| `fn::connect_op_jira_v0_issue_changes_*`, `_confluence_v0_page_changes_*`, `_gitlab_v0_issue_changes_*`, `_gitlab_v0_merge_request_changes_*`, `_miro_v0_board_changes_*`, `_smartsheet_v0_sheet_row_changes_*` | interrogation : requête depuis le curseur, éléments réduits, nouveau curseur |
| `fn::connect_op_confluence_v0_cursor`, `_page` et 59 `_response` | curseur lu dans `_links.next` |
| `fn::connect_op_jira_v0_date`, `fn::connect_op_gitlab_v0_date`, `fn::connect_op_gitlab_v0_changes_*` | dates comparables ; partie commune des deux interrogations |
| `fn::connect_op_bitbucket_v0_repo_file_commit_request` | formulaire d'un commit de fichier |

**Comparaison avec des projets ouverts** : README, même section.

**Signalé, rien d'écrit** :

* **format** : curseur lu dans l'adresse de la page suivante (Confluence) ; défi `Smartsheet-Hook-Challenge` ; corps
  binaire brut (Smartsheet, déjà signalé au lot P4) ;
* **moteur** : recherche de l'identifiant du site Atlassian après l'accord OAuth ;
* **`lyxal_core`** : règle pour un UUID reçu en texte (déjà signalée) ;
* **`lyxal_crypto`** : aucun besoin.

**Risques** : un identifiant de site est difficile à trouver pour un client non technique ; aucun service n'a de clé
d'idempotence ; un jeton Atlassian échu pourrait être refusé en `403` ou `404`, que le moteur ne prend pas pour un
jeton à renouveler (il renouvelle avant l'échéance) ; `events_token` compare un jeton sans vérifier le corps ;
au-delà de 1 000 pages Confluence ou de 500 tableaux Miro modifiés entre deux passages, les plus anciens ne sont pas
signalés.

**Possibilités SurrealDB évaluées.**

| Possibilité | Choix |
| :--- | :--- |
| Relations, vecteurs, séquences, vues, `LIVE`, `CHANGEFEED` | Non retenues : fonctions pures sur une requête ou une réponse, aucune donnée nouvelle |
| Plein texte | Utilisé tel quel : les opérations nouvelles entrent dans l'index du catalogue |
| Tables, index, événements, permissions, accès, transactions | Inchangés : paquets, curseurs et boîte d'arrivée passent par les tables existantes |
| Objets imbriqués | Lus en entrée par les règles du Core (corps ADF compris) ; sorties réduites par les fonctions d'interrogation |

**Essais.** Un fichier SurrealQL par connecteur ; cas rejoués (`recorded_cases_lot_p5_atlassian`,
`recorded_cases_lot_p5`) ; alertes de GitLab ; adresse saisie de GitLab ; compte extérieur des cinq autres.

**Checklist.** Architecture : tout reste dans `lyxal_connect`. SurrealQL : fonctions pures à `COMMENT`, sous la
liste blanche. Rust : constantes des paquets et listes d'essais. Erreurs : codes existants, aucun message du
fournisseur recopié. Événements, cryptographie : inchangés. Zéro dette : versions gardées. Validation CTO :
obtenue le 2026-12-30 (délégation).


### 17.50. Lot P6 : Kizeo Forms, Yuman, Synchroteam, Dashdoc, Mapotempo et Samsara (fait) — décisions hors plan validées par le CTO le 2026-12-30 (délégation)

Ce qui existe est décrit par le `README.md` (« Connecteurs du lot P6 », « Décisions prises au lot P6 »),
`CONNECTORS.md` (§11, §13, §14) et `ROADMAP.md` (« Compléments du lot P6 »). Aucune table, aucun code d'erreur, aucun
moyen d'authentification, aucune dépendance nouveaux ; ni le format de paquet, ni le Rust d'exécution, ni
`lyxal_core`, ni `lyxal_crypto` ne changent ; aucun compte créé, aucune API appelée avec des identifiants.

**Pour reprendre.** Fait : les six connecteurs, leurs essais et les documents. Reste :
les essais réels. La suite est le lot P7 (§17.51).

Bilan : `kizeo_forms` (50 opérations), `yuman` (152), `synchroteam` (107), `dashdoc` (169), `mapotempo` (182) et
`samsara` (268), soit 928, un cas enregistré par opération au moins. Catalogue : 166 connecteurs dont 8 d'essai,
25 548 opérations déclarées.

Décisions hors plan, validées par le CTO le 2026-12-30 (délégation) :

1. **Kizeo Forms et Synchroteam, description écrite par Lyxal** (`specs/`) d'après la documentation publique, comme pour
   MyUnisoft et VosFactures. La description que Kizeo publie n'a ni entrées ni réponses exploitables ; Synchroteam
   n'en publie pas.
2. **Kizeo Forms** : API v3 ; la création d'un utilisateur est exclue (mot de passe exigé). L'événement d'une saisie porte
   ses identifiants et ses dates, jamais les réponses, qui peuvent être personnelles.
3. **Synchroteam, contradictions de la documentation** : la forme des exemples d'appel l'emporte sur le texte (annulation en
   `POST`) ; les deux noms d'entrée documentés pour une demande de pièces sont offerts.
4. **Dashdoc, alertes** : jeton comparé dans `Authorization`, seul contrôle offert ; le corps n'est pas signé.
5. **Mapotempo** : 25 opérations réservées à l'administrateur de la plateforme, l'import FTP, l'import par adresse
   signée et un effacement multiple à la forme non reprise sont écartés ; aucun déclencheur.
6. **Samsara, périmètre** : 268 opérations stables ; 167 opérations d'essai, d'aperçu ou anciennes écartées. Région choisie par la
   personne : Europe, Canada ou États-Unis (choix fermé d'hôtes).
7. **Samsara, déclencheurs** : interrogation des itinéraires et des formulaires, à la place d'alertes dont la signature n'est
   pas admise par le format.
8. **Générateur**, trois ajouts sans effet sur les paquets existants : champs de formulaire lus comme un corps JSON
   (`[source] form_json`, Mapotempo) ; description qui s'annonce OpenAPI 3.0 mais garde la forme de Swagger 2.0,
   remise d'aplomb (Yuman) ; motif de `[inputs.patterns]` qui l'emporte sur le format déclaré (identifiant UUID ou référence
   libre, Dashdoc).

**Fonctions du Core réutilisées** : règles des catalogues pour toutes les entrées ; `fn::validation_iso8601`,
`fn::validation_required_string`, `fn::validation_regex` et `fn::utils_cache_key` dans les fonctions propres. **Manquante, déjà signalée** : un UUID reçu en texte
(Dashdoc, Samsara) ; `regex` est utilisée à la place.

| Fonction nouvelle (`$p: object`, pure, interne au connecteur) | Rôle |
| :--- | :--- |
| `fn::connect_op_<id>_v0_error` (`kizeo_forms`, `yuman`, `synchroteam`, `samsara`) | erreur d'une réponse d'une fonction propre |
| `fn::connect_op_kizeo_forms_v0_user_whoami_response`, `fn::connect_op_samsara_v0_organization_whoami_response` | « qui suis-je », sans adresse électronique |
| `fn::connect_op_kizeo_forms_v0_form_data_changes_*`, `_yuman_v0_workorder_changes_*`, `_synchroteam_v0_job_changes_*`, `_samsara_v0_route_changes_*`, `_samsara_v0_form_submission_changes_*` | interrogation : requête depuis le curseur, éléments réduits, nouveau curseur |
| `fn::connect_op_synchroteam_v0_stamp` | dates de Synchroteam, en deux écritures, rendues comparables |

**Comparaison avec des projets ouverts** : README, même section.

**Signalé, rien d'écrit** :

* **format** : contenu signé `v1:horodatage:corps` avec une clé en Base64 (alertes de Samsara) ;
* **`lyxal_core`** : règle pour un UUID reçu en texte (déjà signalée) ;
* **`lyxal_crypto`** : aucun besoin.

**Risques** : les descriptions de Kizeo Forms et de Synchroteam viennent de textes parfois contradictoires ; aucun service n'a
de clé d'idempotence ; Yuman et Synchroteam sont relus depuis la veille du repère. Au-delà de 10 pages, la page suivante est
gardée et la passe d'après reprend là ; une intervention modifiée entre-temps remonte en tête et est lue ensuite (essai
`yuman_passes_resume_past_ten_pages_without_losing_a_modified_workorder`). Reste un cas : une intervention supprimée chez
le service pendant la lecture décale les pages d'un rang, et une autre peut ne pas être lue. L'adresse de Mapotempo peut
changer avec la reprise du produit par Woop ; le nom du fichier de description de Dashdoc change à chaque version.

**Possibilités SurrealDB évaluées.**

| Possibilité | Choix |
| :--- | :--- |
| Relations, vecteurs, séquences, vues, `LIVE`, `CHANGEFEED` | Non retenues : fonctions pures sur une requête ou une réponse, aucune donnée nouvelle |
| Plein texte | Utilisé tel quel : les opérations nouvelles entrent dans l'index du catalogue |
| Tables, index, événements, permissions, accès, transactions | Inchangés : paquets, curseurs et boîte d'arrivée passent par les tables existantes |
| Objets imbriqués | Lus en entrée par les règles du Core ; sorties réduites par les fonctions d'interrogation |

**Essais.** Un fichier SurrealQL par connecteur ; cas rejoués (`recorded_cases_lot_p6`) ; compte extérieur de `samsara` ;
trois essais du générateur.

**Checklist.** Architecture : tout reste dans `lyxal_connect`. SurrealQL : fonctions pures à `COMMENT`, sous la
liste blanche. Rust : constantes des paquets et listes d'essais. Erreurs : codes existants, aucun message du
fournisseur recopié. Événements, cryptographie : inchangés. Zéro dette : versions neuves en `0.1.0`. Validation CTO :
obtenue le 2026-12-30 (délégation).

### 17.51. Lot P7 : 360Learning, Edusign, Wedof, Dendreo et Moodle (fait) — décisions hors plan validées par le CTO le 2026-12-30 (délégation)

Ce qui existe est décrit par le `README.md` (« Connecteurs du lot P7 », « Décisions prises au lot P7 »),
`CONNECTORS.md` (§13, §14) et `ROADMAP.md` (« Compléments du lot P7 »). Aucune table, aucun code d'erreur, aucune
dépendance nouveaux ; ni le format de paquet, ni le générateur, ni le Rust d'exécution, ni
`lyxal_core`, ni `lyxal_crypto` ne changent ; aucun compte créé, aucune API appelée avec des identifiants.

**Pour reprendre.** Fait : les cinq connecteurs, leurs essais et les documents. Reste :
Digiforma (un compte est nécessaire pour lire son schéma), les essais réels. La suite est le lot P8 (§17.53).

Bilan : `learning360` (148 opérations), `edusign` (240), `wedof` (228), `dendreo` (85) et `moodle` (55), soit 756, un cas
enregistré par opération au moins. Catalogue : 171 connecteurs dont 8 d'essai, 26 304 opérations déclarées.

Décisions hors plan, **validées par le CTO le 2026-12-30** (délégation) :

1. **Moodle, jeton** : Moodle le lit dans l'adresse ou dans le corps (`array_merge($_GET, $_POST)` dans
   `webservice/rest/server.php`), jamais dans un en-tête. Il est posé par Rust dans le corps du formulaire (moyen
   `api_key_form`, §17.54), jamais par une opération : il n'est pas dans le journal d'accès du serveur du client.
2. **Moodle, paquet écrit à la main** : toutes les fonctions ont la même adresse et la même méthode, distinguées par un
   paramètre ; le générateur nomme une opération par sa méthode et son chemin. 55 fonctions courantes, un objet par
   appel ; mot de passe d'une personne créé et envoyé par Moodle.
3. **Dendreo** : API V2 seulement. Contacts, créneaux, inscriptions et règlements n'existent que dans la V1, sans description
   lisible par machine.
4. **Dendreo et Wedof, alertes** : interrogation, faute de calcul de signature publié.
5. **Wedof** : ajouté au lot à la demande du CTO. `GET /users/me` n'est jamais appelé (il rend les clés d'API du
   compte) ; deux envois de fichier écrits à la main ; sept réponses de liste mal décrites corrigées à la génération.
6. **Edusign** : liens et codes de signature exclus, car ils signent à la place d'une personne.
7. **Catégorie** `training`, « Formation ».
8. **Digiforma** : non fait, rien deviné.

**Fonctions du Core réutilisées** : règles des catalogues pour toutes les entrées ; `fn::validation_required_string` et
`fn::validation_iso8601` dans les fonctions propres. Aucune manquante nouvelle.

| Fonction nouvelle (`$p: object`, pure, interne au connecteur) | Rôle |
| :--- | :--- |
| `fn::connect_op_edusign_v0_school_whoami_*`, `_wedof_v0_organism_whoami_*`, `_moodle_v0_site_whoami_*` | « qui suis-je », sans adresse électronique ni clé |
| `fn::connect_op_wedof_v0_registration_folder_changes_*`, `_certification_folder_changes_*`, `_dendreo_v0_action_de_formation_changes_*`, `_participant_changes_*`, `_moodle_v0_submission_changes_*` | interrogation : requête depuis le curseur, éléments réduits, nouveau curseur |
| `fn::connect_op_moodle_v0_refused`, `_error`, `_call` (`$name`, `$fields`) | refus rendu dans un `200`, sans texte du site ; requête d'une fonction |

**Comparaison avec des projets ouverts** : README, même section.

**Signalé, rien d'écrit** :

* **format** : page demandée dans le corps d'un `POST` (listes d'Edusign,
  rendues entières) ;
* **générateur** : opérations distinguées par un paramètre de requête ;
* **`lyxal_core`**, **`lyxal_crypto`** : aucun besoin.

**Risques** : un site Moodle n'ouvre que les fonctions
choisies par son administrateur, un refus n'est donc pas une panne ; l'API V2 de Dendreo change encore ; plusieurs écritures de Wedof
agissent sur un dossier CPF réel ; aucun service n'a de clé d'idempotence. Une liste longue à relire tient dans
10 pages par passe ; la passe suivante reprend à la page gardée, rien n'est perdu.

**Possibilités SurrealDB évaluées.**

| Possibilité | Choix |
| :--- | :--- |
| Relations, vecteurs, séquences, vues, `LIVE`, `CHANGEFEED` | Non retenues : fonctions pures sur une requête ou une réponse, aucune donnée nouvelle |
| Plein texte | Utilisé tel quel : les opérations nouvelles entrent dans l'index du catalogue |
| Tables, index, événements, permissions, accès, transactions | Inchangés : paquets, curseurs et boîte d'arrivée passent par les tables existantes |
| Objets imbriqués | Lus en entrée par les règles du Core ; sorties réduites par les fonctions d'interrogation |

**Essais.** Un fichier SurrealQL par connecteur ; cas rejoués (`recorded_cases_lot_p7`).

**Checklist.** Architecture : tout reste dans `lyxal_connect`. SurrealQL : fonctions pures à `COMMENT`, sous la
liste blanche. Rust : constantes des paquets et listes d'essais. Erreurs : codes existants, aucun message du
fournisseur recopié. Événements, cryptographie : inchangés. Zéro dette : versions neuves en `0.1.0`. Validation CTO :
obtenue le 2026-12-30 (délégation).

### 17.52. Durée d'installation du catalogue — enregistrement en arrière-plan (fait) — validé par le CTO le 2026-12-30 (délégation)

**Constat.** Le hook `install` de `lyxal_connect` enregistre tout le catalogue embarqué
(`PackageRegistry::register_embedded`, une transaction `fn::connect_package_register` par paquet).
Machine chargée, il dépasse les 120 s de `module_install_timeout_seconds` (essais `two_hosts` de
`lyxal-groupware`), et il grandit avec chaque lot. Relever le délai ne ferait que déplacer la
limite. Un paquet refusé fait en outre échouer le démarrage de l'hôte entier.

**Mesures** (4 cœurs partagés avec d'autres compilations, charge d'environ 10 ; banc hors dépôt).
Durée de l'enregistrement seul, tables de `lyxal_connect` déjà installées :

| | P4 (146 paquets, 23 266 opérations) | P6 (158, 25 481) | P7 (163, 26 237) |
| :--- | :--- | :--- | :--- |
| `mem://`, essai, première fois | 45,8 s | 48,9 s | 49,9 s |
| `mem://`, essai, sans changement | 10,5 s | 11,4 s | 11,7 s |
| `mem://`, optimisée, première fois | 36,1 s | 38,6 s | 39,5 s |
| `mem://`, optimisée, sans changement | 7,4 s | 8,1 s | 8,3 s |
| Serveur 3.3.4 RocksDB, essai, première fois | 27,2 s | 29,5 s | 30,3 s |
| Serveur 3.3.4 RocksDB, essai, sans changement | 10,3 s | 11,1 s | 11,3 s |
| Serveur 3.3.4 RocksDB, optimisée, première fois | 21,9 s | 23,5 s | 24,1 s |
| Serveur 3.3.4 RocksDB, optimisée, sans changement | 6,7 s | 7,2 s | 7,4 s |

Répartition avec P7 :

| | Décompression | Contrôle Rust (dont empreinte) | Recompression | Base |
| :--- | :--- | :--- | :--- | :--- |
| `mem://`, essai, première fois | 0,8 s | 3,2 s (0,1) | 3,5 s | 42,4 s |
| `mem://`, essai, sans changement | 0,6 s | 3,0 s | 3,1 s | 5,0 s |
| `mem://`, optimisée, première fois | 0,7 s | 2,2 s (0,1) | 3,0 s | 33,6 s |
| `mem://`, optimisée, sans changement | 0,5 s | 1,9 s (0,1) | 2,5 s | 3,4 s |
| RocksDB, essai, première fois | 0,6 s | 4,1 s (0,3) | 4,5 s | 21,2 s |
| RocksDB, essai, sans changement | 0,5 s | 3,0 s (0,2) | 3,7 s | 4,0 s |
| RocksDB, optimisée, première fois | 0,5 s | 2,2 s (0,1) | 3,2 s | 18,2 s |
| RocksDB, optimisée, sans changement | 0,3 s | 1,7 s (0,1) | 2,8 s | 2,6 s |

« Essai » : version non optimisée, celle des essais ; « optimisée » : celle de la production.
Machine jamais calme : les durées sont des ordres de grandeur, les rapports entre elles sont stables.

* Croissance linéaire : environ 1 ms par opération sur RocksDB et 1,5 à 2 ms sur `mem://`. À 50 000
  opérations, compter environ 45 s sur RocksDB et 75 à 95 s en `mem://` (calcul à partir
  de ces mesures, non mesuré). Trois hooks en même temps sur la même machine
  (version d'essai, `mem://`) : 129 s chacun, ce qui reproduit le dépassement.
* Un paquet « inchangé » n'est reconnu qu'après décompression, contrôle complet, recompression et
  envoi de sa liasse à la base : c'est tout le coût d'une réinstallation.
* La recompression produit des octets identiques à ceux déjà embarqués : 2,5 à 4,5 s sans utilité.
* Écriture, `mem://`, version d'essai : 42 s ; sans l'index plein texte des opérations 27 s ; sans
  les opérations 11 s ; `INSERT` direct par tranches de 200 lignes 10 s. Le temps va donc aux
  lignes de `connect_operation` et à leurs index.
* Lire l'empreinte des 163 paquets en une requête : 0,02 à 0,05 s. Reconnaître que rien n'a changé
  (empreinte des liasses embarquées et lecture d'une ligne) : 0,02 s.
* Même cause ailleurs : le jeton de publication dure 60 s, et l'installation de `google` ou de
  `microsoft` à l'activation l'a dépassé dans 11 essais du lot P7 sur machine chargée
  (`CONNECT_DEFINITION_PUBLISH_EXPIRED`).

**Décisions**

1. **Hook court.** `install` pose les planifications, écrit l'annonce du catalogue de la release
   dans une ligne `connect_catalog:current` (empreinte de l'ensemble des liasses, identifiants et
   empreintes attendus, dates) et demande une exécution immédiate et unique de
   `connect.catalog_install`. Moins d'une seconde quel que soit le nombre de connecteurs.
2. **Enregistrement en arrière-plan, repris paquet par paquet.** La tâche existante lit d'abord les
   empreintes enregistrées en une requête ; un paquet déjà à jour est sauté avant toute
   décompression ; les autres sont enregistrés un par transaction. Un arrêt ne perd que le paquet
   en cours. Un paquet refusé est noté (identifiant et code) et n'arrête ni les autres, ni l'hôte.
   Ensuite seulement viennent les réinstallations d'aujourd'hui.
3. **Activation sans attendre.** Un connecteur choisi avant la fin est enregistré aussitôt depuis
   le binaire par `DefinitionInstaller::ensure_installed`, puis installé comme aujourd'hui.
4. **État visible.** `fn::connect_package_list` et la recherche d'opérations rendent
   `catalog: { state: registering | ready | failed, registered, total }`. Un connecteur attendu
   mais pas encore enregistré rend un code nouveau, `CONNECT_CATALOG_REGISTERING` (reprise
   possible), au lieu de `CONNECT_PACKAGE_NOT_FOUND`. La sonde du module donne l'avancement et
   passe à « dégradé » si un paquet est refusé ou si l'enregistrement dure plus de 30 minutes ;
   `/ready` reste vrai.
5. **Liasse embarquée réutilisée** telle quelle, sans recompression.
6. **Essais des autres modules.** Réglage `[connect] packages` de l'hôte (absent : tous) ; les essais
   qui ne parlent pas des connecteurs prennent un catalogue réduit. Avec le point 1, ils
   n'attendent déjà plus le catalogue ; le réglage évite le travail en arrière-plan.
7. **Jeton de publication.** Porté de 60 s à 5 minutes pour l'origine `release` seulement (session
   système) ; la publication par une personne garde 60 s.

**Pistes non retenues**

* Contrôle complet fait en CI seulement, empreinte vérifiée au démarrage : le contrôle ne coûte que
  2 à 4 s, hors du démarrage avec le point 2, et protège d'un binaire construit sans la CI.
* `INSERT` par tranches sans contrôle ligne à ligne, index construits après coup : gain réel sur
  `mem://` (42 s à 10 s), mais il contourne la vérification du paquet en base. À reprendre
  seulement si le fond devient gênant.
* Relever `module_install_timeout_seconds` : la limite serait atteinte de nouveau.

**Plusieurs hôtes et plusieurs releases.** Le hook reste joué une fois par release. La tâche est
exécutée par un nœud à la fois (réservation du planificateur). Un nœud dont les liasses ne sont pas
celles de l'annonce (ancien binaire encore en marche) ne solde rien : il rend la main et la reprise
va à un nœud de la bonne release.

**Conditions du CTO et essais**

| | Condition | Essai |
| :--- | :--- | :--- |
| a | Un paquet refusé n'arrête plus l'hôte mais arrête la CI | `catalog::the_whole_embedded_catalogue_is_registered_without_refusal` (catalogue embarqué entier, `ready`, aucun refus) ; seul essai qui le paie |
| b | L'ancienne version sert pendant l'enregistrement de la nouvelle ; un paquet retiré reste | `catalog::the_installed_version_keeps_serving_while_the_next_one_is_registered` (opération exécutée en continu) |
| c | Activation et tâche au même instant : un seul enregistrement, aucun conflit | `catalog::an_activation_and_the_task_on_one_package_never_conflict` (trois activations et la tâche) |
| d | Identifiant inconnu refusé, réglage réservé aux essais, sonde « catalogue réduit » | `configuration::an_unknown_connector_of_the_reduced_catalogue_is_refused`, `catalog::a_reduced_catalogue_is_named_by_the_probe` |
| e | Jeton de 5 minutes lié et à usage unique ; 60 s pour une personne | `tests/catalogue.test.surql` |
| f | `/ready` avant la fin ; arrêt au milieu, reprise sans refaire | `startup::the_connector_catalogue_never_delays_readiness_and_resumes_after_a_stop` (un enregistrement par paquet au journal) |
| g | Mesures avant et après | tableau ci-dessous |

Mesures avant et après (catalogue de P6, 158 paquets ; `mem://`, version d'essai ; charge de la
machine d'environ 10 avant, 3 à 6 après : ordres de grandeur) :

| | Avant | Après |
| :--- | :--- | :--- |
| Hook `install`, première fois | 48,9 s | 0,5 s |
| Hook `install`, release rejouée sans changement | 11,4 s | 0,4 s |
| Enregistrement en arrière-plan du catalogue entier | dans le hook | 37 s, l'hôte étant prêt |
| Essai `two_hosts` de `lyxal-server` | environ 110 s | 31 s (catalogue réduit) |
| Essais `two_hosts` de `lyxal-groupware` | environ 110 s chacun | 38 s chacun en moyenne (trois en 113 s, catalogue réduit) |

Les 110 s d'avant sont celles relevées par le CTO, non remesurées ici.

**Contrats touchés.** Tables `connect_catalog` (une ligne) et `connect_catalog_entry` (une par
paquet) ; `fn::connect_catalog_announce`, `_status`, `_refuse` ; `digest` facultatif et action
`not_announced` de `fn::connect_package_register`, `pending` de `fn::connect_package_get`, `catalog`
de `fn::connect_package_list`, `fn::connect_operation_search` et `fn::connect_health` ; code
`CONNECT_CATALOG_REGISTERING` ; Rust : `PackageRegistry::register_pending`, `with_embedded`,
`release_packages`, `EmbeddedPackage::digest`, `PackageOutcome::reinstall_needed` retiré ; hôte :
`[connect] packages`, `modules::packages(client, &connect)`. Aucun changement de `lyxal_runtime`.

**Écarts avec la proposition**, dans son esprit :

* deux tables au lieu d'une : une ligne par paquet, pour que la tâche et une activation de deux
  connecteurs différents n'écrivent jamais la même ligne ;
* empreinte de chaque liasse au lieu d'une empreinte d'ensemble : elle suffit à sauter un paquet ;
* pas de `0001_initial.surql` : le module n'a pas de migration, ses fichiers `schema/` font foi ;
* l'installation en service est elle aussi rejouée quand une autre installation du même connecteur
  passe entre-temps (l'état est relu, rien n'est journalisé comme un échec) ;
* un nœud qui démarre et trouve des paquets en attente relance la tâche ;
* le contrôle des noms de variables réservés demandé pour la CI existait déjà, sur tout le dépôt :
  `scripts/ci/validate_surql.sh`.

**`lyxal_core`.** Réutilisé : `fn::validation_fields_execute`, `fn::validation_hexadecimal` (empreintes),
`fn::validation_snake_case_name`, `fn::validation_array_length`, `_objects`, `_unique`,
`fn::validation_required_string`. Aucun besoin nouveau, aucune cryptographie nouvelle (`sha256` de
`lyxal_crypto`).

**Possibilités SurrealDB évaluées**

| Possibilité | Choix |
| :--- | :--- |
| Transactions | Utilisées : une par paquet, qui solde aussi l'annonce ; annonce et lancement de la tâche ensemble |
| Index `UNIQUE` et identifiants fixes | Utilisés : `connect_catalog:current`, une ligne `connect_catalog_entry:<connecteur>` ; index simple sur l'état |
| Index plein texte | Gardé ; 15 s sur 42 en `mem://`, sorties du démarrage |
| Index construits à part (`CONCURRENTLY`) | Non retenu : il faudrait retirer puis reposer l'index à chaque release, recherche muette pendant ce temps ; `DEFER` n'existe pas en 3.3.4 |
| Vue calculée ou index `COUNT` pour l'avancement | Non retenu : seules les lignes en attente ou refusées sont comptées (index sur l'état), aucune une fois le catalogue complet |
| `LIVE SELECT` pour l'avancement | Non retenu : l'écran relit un état court pendant quelques dizaines de secondes |
| `CHANGEFEED` | Non retenu : le journal chaîné note déjà chaque enregistrement |
| Séquences | Sans objet : aucun numéro à attribuer |
| `DEFINE EVENT` | Non retenu : l'exécution est demandée par `fn::scheduler_run_enqueue`, dont le résultat est vérifié |
| Relations | Sans objet : une opération porte l'identifiant de son paquet |
| Objet souple (`FLEXIBLE`) | Non retenu : liste typée des identifiants et empreintes attendus |

**Risques.** Recherche incomplète pendant l'enregistrement (dit par l'état) ; planificateur arrêté :
le catalogue reste « en cours », la sonde passe à « dégradé », l'activation d'un connecteur marche
toujours ; annonce et tâche écrites dans la même transaction, pour ne jamais annoncer sans lancer.

**Validation CTO.** Points 1 à 7 et conditions a à g : obtenue le 2026-12-30 (délégation).

### 17.53. Lot P8 : Welcome to the Jungle, Teamtailor, Personio, Hibob, Recruitee et Workable (fait) — décisions hors plan validées par le CTO le 2026-12-30 (délégation), sauf HMAC-SHA512

Ce qui existe est décrit par le `README.md` (« Connecteurs du lot P8 », « Décisions prises au lot P8 »),
`CONNECTORS.md` (§13, §14) et `ROADMAP.md` (« Compléments du lot P8 »). Aucune table, aucun code d'erreur, aucun
moyen d'authentification, aucune dépendance nouveaux ; ni le format de paquet, ni le générateur, ni le Rust d'exécution, ni
`lyxal_core`, ni `lyxal_crypto` ne changent ; aucun compte créé, aucune API appelée avec des identifiants.

**Pour reprendre.** Fait : les six connecteurs, leurs essais et les documents. Reste : la décision sur HMAC-SHA512 et les
essais réels. La suite est le lot P9 (§17.56).

Bilan : `welcome_to_the_jungle` (33 opérations), `teamtailor` (197), `personio` (69), `hibob` (202), `recruitee` (227) et
`workable` (101), soit 829, un cas enregistré par opération au moins. Catalogue : 177 connecteurs dont 8 d'essai, 27 133
opérations déclarées.

Décisions hors plan, validées par le CTO le 2026-12-30 (délégation) :

1. **Descriptions converties** : Teamtailor (collection publique), Recruitee (une page) et Welcome to the Jungle (pages en texte)
   n'ont pas d'OpenAPI. La description vient de leur documentation, sans ajout ; elle n'est pas recopiée dans le dépôt.
2. **Personio** : API v2 seule. L'abonnement aux webhooks se crée hors du connecteur, car il reçoit un jeton et rend un
   secret ; il est à confirmer aux essais réels.
3. **Hibob** : webhooks signés en HMAC-SHA512, non offerts. Interrogation des demandes de congé à la place, validée.
   **À décider par le CTO** : admettre HMAC-SHA512 en vérification dans `lyxal_crypto`. Aucun code d'ici là.
4. **Workable** : webhooks non signés selon la documentation, non offerts. Interrogation des candidats.
5. **Recruitee** : groupes du recrutement seuls ; 48 opérations laissées de côté, chacune avec sa raison.
6. **Welcome to the Jungle** : un abonnement suit une offre, l'API ne listant les candidats que par offre.
7. **Données personnelles** : un événement d'interrogation ne porte ni nom, ni adresse, ni motif d'absence.

**Fonctions du Core réutilisées** : règles des catalogues pour toutes les entrées ; `fn::validation_required_string` et
`fn::validation_regex` dans les fonctions propres. Aucune manquante nouvelle.

| Fonction nouvelle (`$p: object`, pure, interne au connecteur) | Rôle |
| :--- | :--- |
| `fn::connect_op_teamtailor_v0_company_whoami_*` | essai et « qui suis-je » : identifiant et nom de l'entreprise |
| `fn::connect_op_teamtailor_v0_job_application_changes_*`, `_workable_v0_candidate_changes_*`, `_welcome_to_the_jungle_v0_candidate_changes_*`, `_hibob_v0_time_off_request_changes_*` | interrogation : requête depuis le curseur, éléments réduits, nouveau curseur |
| `fn::connect_op_<id>_v0_error` (les quatre mêmes) | erreur du service en code `CONNECT_*`, sans son texte |

**Comparaison avec des projets ouverts** : README, même section.

**Signalé, rien d'écrit** :

* **`lyxal_crypto`** : HMAC-SHA512 en vérification (Hibob) ;
* **format** : plusieurs signatures dans un même en-tête (Personio pendant une rotation) ; curseur imbriqué dans le corps
  (`pagination.cursor`, Hibob) ;
* **`lyxal_core`** : aucun besoin.

**Risques** : données très personnelles, à n'ouvrir qu'aux rôles RH du client ; une requête par seconde chez Workable et
Hibob, donc de longues listes sont lentes ; Personio et Hibob rendent moins de champs quand un droit manque, sans erreur ; une
date sans fuseau chez Hibob est lue en UTC, et la relecture d'un jour couvre l'écart.

**Possibilités SurrealDB évaluées.**

| Possibilité | Choix |
| :--- | :--- |
| Relations, vecteurs, séquences, vues, `LIVE`, `CHANGEFEED` | Non retenues : fonctions pures sur une requête ou une réponse, aucune donnée nouvelle |
| Plein texte | Utilisé tel quel : les opérations nouvelles entrent dans l'index du catalogue |
| Tables, index, événements, permissions, accès, transactions | Inchangés : paquets, curseurs et boîte d'arrivée passent par les tables existantes |
| Objets imbriqués | Lus en entrée par les règles du Core ; sorties réduites par les fonctions d'interrogation |

**Essais.** Un fichier SurrealQL par connecteur ; cas rejoués (`recorded_cases_lot_p8`).

**Checklist.** Architecture : tout reste dans `lyxal_connect`. SurrealQL : fonctions pures à `COMMENT`, sous la
liste blanche. Rust : constantes des paquets et listes d'essais. Erreurs : codes existants, aucun message du
fournisseur recopié. Événements, cryptographie : inchangés. Zéro dette : versions neuves en `0.1.0`. Validation CTO :
obtenue le 2026-12-30 (délégation), sauf HMAC-SHA512, à décider.

### 17.54. Corrections après les lots P7 et P8 (fait) — validé par le CTO le 2026-12-30 (délégation)

**1. Interrogation : tout l'existant de la borne est retenu.** L'abonnement ne gardait que ses 500 dernières clés. Avec un
curseur inclusif et plus de 500 éléments à la même date, les clés évincées revenaient comme des nouveautés. Le défaut
était général.

* Table `connect_poll_seen` : une ligne par clé, identifiant `[abonnement, clé]`, sans donnée de l'élément. Le champ `seen` de
  l'abonnement disparaît.
* Premier passage en deux lectures : la seconde part du curseur rendu par la première, sans rien signaler. Beaucoup de
  connecteurs ne rendent aucun élément au premier passage puis relisent une borne inclusive : sans elle, l'existant de la borne
  était signalé à la deuxième passe, même sous 500 éléments. La reprise d'un curseur refusé suit le même chemin.
* Conséquences : un appel de plus par abonnement neuf ou curseur repris ; un changement survenu entre les deux lectures
  (quelques secondes) est pris pour l'existant.
* Purge : une clé que le service ne rend plus depuis 7 jours de passes réussies ; toutes celles d'un abonnement supprimé.
  Celles d'un abonnement à l'arrêt sont gardées.
* Écarté : ranger ces clés dans la boîte d'arrivée, marquées « déjà vues ». Sa purge suit l'âge du message : la borne d'un
  service peu actif y serait oubliée, puis signalée. Il aurait fallu une seconde règle de purge et un filtre dans chaque
  lecture.

**2. Moyen `api_key_form`** (§17.51, point 1) : clé posée par Rust dans un champ du formulaire (`CONNECTORS.md`, §8). Le nom
du champ est réservé, dans le paquet et à chaque requête ; un corps qui n'est pas un formulaire est refusé. `moodle` y passe,
`api_key_query` n'y reste pas. Aucune primitive cryptographique. Preuve : `test_auth` (clé absente de l'adresse, des erreurs, du
journal et de la fiche de la connexion).

**3. Écritures sensibles** de `wedof` (132 relues), `edusign` (157) et `dendreo` (46) : état officiel d'un dossier, présence
déclarée, envois aux apprenants, comptes, webhooks vers une adresse libre.

**4. Cas de `jira`** : 146 réponses étaient un texte JSON, l'éditeur écrivant ainsi ses exemples. Le générateur les décode
quand le schéma décrit un objet ou une liste. Seul `jira` est touché. Les corps **envoyés** étaient bons : leurs exemples sont
des objets, et les trois opérations dont l'exemple est un texte (plans, `json-patch`) ne sont pas offertes.

**5. Relecture du lot P8.**

* `workable` : la signature d'une évaluation est retirée (`review_cycle_task_sign`) ; elle signe à la place d'une personne.
* Écritures sensibles ajoutées : `hibob` 11, `personio` 3, `workable` 2, `welcome_to_the_jungle` 2, `teamtailor` 10,
  `recruitee` 7. Vérifié à la source : l'exemple de Workable rend une demande de congé déjà `approved` ; un déplacement peut y
  pourvoir une demande de recrutement avec un salaire ; créer ou modifier une offre peut la publier (Welcome to the Jungle,
  Teamtailor) ; créer un candidat ou une candidature peut lui envoyer un courriel (Teamtailor).
* Laissée hors liste : `application_create` de Personio. L'API ne dit pas si le candidat est prévenu ; l'aide de l'éditeur ne
  cite que le formulaire et le courriel. À confirmer aux essais réels.
* « token » : chez Personio, le jeton que nos alertes devraient présenter. Chez Recruitee, une valeur portée par un entretien,
  une grille ou une lettre d'offre ; la page ne dit pas son usage, et ce n'est pas une suite de page. Tous deux sont retirés des
  réponses et jamais demandés en entrée.

**Possibilités SurrealDB évaluées.**

| Possibilité | Choix |
| :--- | :--- |
| Identifiant composé `[abonnement, clé]` | Utilisé : lecture et écriture par identifiant, unicité sans index de plus |
| Index | Utilisé : `seen_at`, pour la purge |
| Transaction | Utilisée : clés notées, éléments rangés et curseur avancé dans la même écriture gardée par la génération |
| Objet imbriqué (liste dans la fiche) | Retiré : borné, réécrit en entier à chaque page |
| Relations | Non retenues : aucun parcours, une clé n'est lue que par son abonnement |
| Durée de vie automatique d'une ligne | N'existe pas : purge par `connect.purge` |
| Plein texte, vecteurs, séquences, vues, `LIVE`, `CHANGEFEED` | Sans objet |
| Moyen à champ secret, écritures sensibles, générateur | Aucune donnée ni fonction SurrealQL nouvelle |

**Core réutilisé** : contrôles existants de `fn::connect_poll_commit` ; aucun besoin nouveau.

### 17.55. Champs secrets du corps et connexion en `GET` (fait) — validé par le CTO le 2026-12-30 (délégation)

Deux ajouts de moyens demandés par le lot P9. Forme et règles : `CONNECTORS.md`, §8.1 et §8.5.

**1. `body_key` remplace `api_key_form`** (§17.54, point 2) : un seul mécanisme pour 1 à 4 valeurs posées au premier niveau du
corps, en formulaire ou en objet JSON. `moodle` y passe ; `api_key_form` n'existe plus. Mews lit ses deux jetons dans le corps
JSON de chacune de ses requêtes.

| Garantie demandée | Où |
| :--- | :--- |
| Noms réservés refusés au contrôle du paquet | `src/body_key.rs` |
| Noms réservés refusés à l'exécution, fonctions propres comprises | `src/request.rs` (`RequestRules::body_key`) |
| Valeur jamais dans l'adresse ni vue d'une fonction | `lyxal_outbound` (`Auth::BodyFields`), ajoutée au dernier moment |
| Corps jamais journalisé ni rendu dans une erreur | aucune erreur ne porte le corps ; `Debug` masqué |
| Valeur retirée d'une réponse qui la répète | `src/redact.rs` (`hide`) |

**2. Connexion d'un moyen `session` en `GET`** (Beds24) : `login.method` écrit en toutes lettres. Sans corps, au moins un
en-tête, et une adresse sans paramètre ni partie saisie : le paquet est refusé sinon.

**Générateur** : cas des deux formes ; champs secrets retirés des entrées ; `[inputs.fixed."*"]` pour une propriété fixée dans
toutes les opérations qui la décrivent.

**Core réutilisé** : contrôles de `fn::connect_definition_check` et des connexions ; aucun besoin nouveau. **Cryptographie** :
aucune primitive ; valeurs en `SecretString`. **Contrat** : `Auth::ApiKeyForm` et `form_key` supprimés, tous les appelants mis à
jour.

**Possibilités SurrealDB évaluées.**

| Possibilité | Choix |
| :--- | :--- |
| Tables, champs, index | Inchangés : parties rangées dans `lyxal_secrets`, déclaration dans l'objet du moyen |
| Objets imbriqués | Utilisés : `body_key` et `login.method` dans la déclaration existante |
| Permissions, transactions, événements | Inchangés : mêmes fonctions de création et de préparation |
| Relations, plein texte, vecteurs, séquences, vues, `LIVE`, `CHANGEFEED` | Sans objet : aucune donnée nouvelle |

**Essais.** `test_auth` (formulaire : valeur absente de l'adresse, des erreurs, du journal et de la réponse ; déclarations
refusées) ; contrôle du paquet ; `lyxal_outbound` (JSON, formulaire, `GET`) ; cas rejoués de `mews` (JSON) et `beds24` (`GET`).

### 17.56. Lot P9 : Mews, Cloudbeds, Guesty, Hostaway et Beds24 (fait) — validé par le CTO le 2026-12-31 (délégation)

Ce qui existe est décrit par le `README.md` (« Connecteurs du lot P9 », « Décisions prises au lot P9 »),
`CONNECTORS.md` (§13, §14) et `ROADMAP.md` (« Compléments du lot P9 »). Aucune table, aucun code d'erreur, aucune dépendance
nouveaux ; ni `lyxal_core`, ni `lyxal_crypto` ne changent. Les deux ajouts de moyens sont au §17.55. Aucun compte créé, aucune
API appelée avec des identifiants.

**Pour reprendre.** Fait : les cinq connecteurs, leurs essais et les documents. Reste : les essais
réels. La suite est le lot P10 (§17.58).

Bilan : `mews` (204 opérations), `cloudbeds` (277), `guesty` (335), `hostaway` (108) et `beds24` (26), soit 950, un cas
enregistré par opération au moins. Catalogue : 182 connecteurs dont 8 d'essai, 28 084 opérations déclarées.

**Validé par le CTO le 2026-12-30 (délégation)** : 1. Mews par `body_key` ; 2. Beds24 en écriture, connexion en `GET` ; 3. Smoobu
non réalisé, sa signature de requête restant une décision cryptographique du CTO.

**Validé par le CTO le 2026-12-31 (délégation)** :

4. **Catégorie `hospitality`** ajoutée au catalogue, avec ses libellés français et anglais.
5. **Cloudbeds** : clé d'API seule. Laissées de côté : API des agences en ligne, de la place de marché, des moyens de
   paiement, et neuf opérations de serrures. L'abonnement aux alertes se crée hors du connecteur, car il porte le secret.
6. **Guesty** : webhooks, codes de serrure, liens d'agenda ouverts et exports par courriel exclus ; versions dépréciées aussi.
7. **Hostaway** : description écrite depuis la page publique, sans ajout ; elle n'est pas recopiée dans le dépôt.
8. **Beds24** : suppression de réservations par lot, paiement par carte et réglages des canaux exclus.
9. **Données personnelles** : un événement d'interrogation ne porte ni nom, ni prix, ni note, ni code de porte.

**Générateur** : réglage `single_root` (Beds24) : un corps qui est une liste d'objets devient un seul objet, envoyé dans une liste
d'un élément. Une écriture par appel : son issue se lit sans ambiguïté.
Un membre fixe du corps (« Client » de Mews) peut être retiré d'un élément où il est répété ; une liste d'objets sans champ, donnée
en textes par son exemple, est lue comme une liste de textes (Guesty). Les entrées des 950 cas sont acceptées par leur schéma.

**Fonctions du Core réutilisées** : règles des catalogues pour toutes les entrées ; `fn::validation_required_string` et
`fn::validation_regex` dans les fonctions propres. Aucune manquante nouvelle.

| Fonction nouvelle (`$p: object`, pure, interne au connecteur) | Rôle |
| :--- | :--- |
| `fn::connect_op_mews_v0_enterprise_whoami_*`, `_cloudbeds_v0_account_whoami_*`, `_guesty_v0_account_whoami_*`, `_hostaway_v0_account_whoami_*`, `_beds24_v0_account_whoami_*` | essai et « qui suis-je » |
| `fn::connect_op_<id>_v0_reservation_changes_*` (`_beds24_v0_booking_changes_*`) | interrogation : requête depuis le curseur, éléments réduits, nouveau curseur |
| `fn::connect_op_<id>_v0_error` (les cinq) | erreur du service en code `CONNECT_*`, sans son texte |

**Signalé, rien d'écrit** :

* **`lyxal_crypto` ou `lyxal_outbound`** : signature HMAC propre de chaque requête (Smoobu ; ajout A8) ;
* **format** : curseur imbriqué dans un objet du corps (Mews ; aussi Hibob, §17.53) : la page suivante est demandée par
  l'appelant ; webhook protégé par `Basic` (Hostaway) ;
* **jeton entre deux redémarrages** : un jeton d'application n'est gardé qu'en mémoire ; Guesty n'en donne que cinq par jour.

**Risques** : double débit si une écriture d'issue inconnue est relancée à la main ; prix et disponibilités envoyés aussitôt aux
sites de réservation ; connexion Guesty bloquée jusqu'à 24 heures après cinq redémarrages ; heure des modifications de Cloudbeds et de
Hostaway sans fuseau : le curseur est la valeur rendue par le service, jamais comparée à l'heure de Lyxal.

**Possibilités SurrealDB évaluées.**

| Possibilité | Choix |
| :--- | :--- |
| Relations, vecteurs, séquences, vues, `LIVE`, `CHANGEFEED` | Non retenues : fonctions pures sur une requête ou une réponse, aucune donnée nouvelle |
| Plein texte | Utilisé tel quel : les opérations nouvelles entrent dans l'index du catalogue |
| Tables, index, événements, permissions, accès, transactions | Inchangés : paquets, curseurs, clés vues et boîte d'arrivée passent par les tables existantes |
| Objets imbriqués | Lus en entrée par les règles du Core ; sorties réduites par les fonctions d'interrogation |

**Essais.** Un fichier SurrealQL par connecteur ; cas rejoués (`recorded_cases_lot_p9`).

**Checklist.** Architecture : tout reste dans `lyxal_connect`. SurrealQL : fonctions pures à `COMMENT`, sous la liste blanche.
Rust : constantes des paquets et listes d'essais. Erreurs : codes existants, aucun message du fournisseur recopié. Événements :
inchangés. Cryptographie : aucune. Zéro dette : versions neuves en `0.1.0`. Validation CTO : points 1 à 3 obtenus le 2026-12-30,
4 à 9 le 2026-12-31 (délégation).

### 17.57. Corrections après la relecture des lots P7 et P8 (fait) — validé par le CTO le 2026-12-31 (délégation)

| Défaut | Constat | Correction |
| :--- | :--- | :--- |
| Étiquette envoyée telle quelle | 360Learning `group_catalog_id_list` et `group_library_id_list` : `{contentType}-ids` pris pour un texte | Segment composé `join` ; générateur : paramètre au milieu d'un segment lu, plusieurs dans un segment refusés ; `ConnectorPackage` refuse toute accolade dans un texte de chemin (décision de contrôle, essai) |
| Entrée obligatoire jamais employée | 25 entrées de cinq connecteurs, aucune autre dans le catalogue, facultatives comprises | Wedof (3), Workable (17, sous-domaine déjà dans l'adresse de la connexion `https://{subdomain}.workable.com`) et Abby (1, `frequencyId` que l'API dit ignorer) : entrée retirée. Yuman (2) : la même donnée demandée deux fois, `workorder_id` liée au chemin et `path_workorder_id` retirée. Générateur : paramètre absent du chemin retiré et noté, entrée non employée refusée ; `ConnectorPackage` refuse de même, donc la CI |
| « Créé » dit deux fois | Dendreo : comparaison au début de la lecture, deux heures avant le curseur. Comparaison `>=` au curseur, une répétition possible pour la fiche qui l'a donné : GitLab, Jira, Miro, Moodle, Smartsheet, Synchroteam, Yuman | Date de création strictement postérieure au curseur, à sa précision, ou fiche jamais modifiée |
| « Créé » jamais dit | Fiche créée puis modifiée entre deux passes : Teamtailor, Welcome to the Jungle, Workable, Kizeo Forms, Confluence (version 1 seulement) | Même règle |

Heure répétée d'octobre (Dendreo, dates en heure de Paris sans décalage) : curseur à 02:50 (heure
d'été), fiche créée à 02:10 (heure d'hiver) : lue grâce à la marge et dite « créée » si elle n'a pas
été modifiée depuis ; déjà modifiée, elle est dite « modifiée ». Rien n'est perdu ni dit deux fois.

Abby : la description téléchargée le 2026-12-22 n'est plus servie à l'identique ; l'entrée a été
retirée à la main, comme le ferait le générateur, sans reprendre les autres changements du service.

Pour reprendre : les autres interrogations du catalogue ne disent que « modifié », ou un type
rendu par le service ; relues, aucune n'est touchée.

### 17.58. Lot P10 : Lightspeed Retail, Lightspeed Restaurant, TheFork, Innovorder et HubRise (fait) — validé par le CTO le 2026-12-31 (délégation)

Ce qui existe est décrit par le `README.md` (« Connecteurs du lot P10 », « Décisions prises au lot P10 »),
`CONNECTORS.md` (§5, §8.4, §13, §14) et `ROADMAP.md` (« Compléments du lot P10 »). Aucune table, aucun code d'erreur, aucune
dépendance nouveaux ; ni `lyxal_core`, ni `lyxal_crypto` ne changent. Aucun compte créé, aucune API appelée avec des identifiants.

**Pour reprendre.** Fait : les cinq connecteurs, les deux ajouts de format, leurs essais et les documents. Reste : les
essais réels. La suite est le lot P11 (expédition et places de marché).

Bilan : `lightspeed_retail` (196 opérations), `lightspeed_restaurant` (72), `thefork` (17), `innovorder` (120) et `hubrise` (62),
soit 467, un cas enregistré par opération au moins. Catalogue : 187 connecteurs dont 8 d'essai, 28 551 opérations déclarées.

**Validé par le CTO le 2026-12-31 (délégation)** :

1. **`token_params.value` admet une adresse HTTPS fixe du paquet** (`audience` de TheFork) : 256 caractères au plus, hôte DNS (ni
   adresse IP, ni port, ni identifiant), sans paramètre ni fragment, jamais saisie ni à étiquette. Même contrôle, mêmes essais de refus à
   trois endroits : `ConnectorPackage` (`src/token_params.rs`), `fn::connect_definition_check` et `lyxal_outbound`. Cette valeur est
   un champ de formulaire, jamais une destination.
2. **`next_header` du style `cursor_param`** (HubRise), exclusif de `next` : nom d'en-tête en minuscules, jamais un en-tête qui porte
   un secret ; valeur bornée, sans caractère de contrôle ; absente ou vide, la liste est finie ; égale à la précédente, la lecture
   s'arrête en erreur (`CONNECT_RESPONSE_INVALID`).
3. **Interrogation seule** pour les cinq services, aucun webhook.

Décisions hors plan, **validées par le CTO le 2026-12-31 (délégation)** :

4. **Catégorie `point_of_sale`** ajoutée au catalogue, avec ses libellés français et anglais.
5. **HubRise** : niveau établissement seulement. Une demande ne porte qu'une portée `location[…]` ; aucune n'est donc mise par
   défaut, et la personne choisit l'une des quatre offertes (lecture ; commandes en écriture ; tout en écriture ; tout en écriture, création de catalogues et de listes de clients comprise).
6. **Innovorder** : 267 opérations exclues sur 385, chacune avec sa raison (utilisateurs et mots de passe, paiement par carte, accès de
   caisse, remises à zéro, administration de la plateforme).
7. **Lightspeed Restaurant** : réservations de plateforme, webhooks à mot de passe et logiciels hôteliers laissés de côté.
8. **Lightspeed Retail** : facturation des partenaires, règles distantes, webhooks et envoi d'images laissés de côté.
9. **TheFork** : opérations de caisse et recherche d'un client par téléphone dans l'adresse laissées de côté. Le service n'a pas de
   « qui suis-je » : l'essai lit une réservation qui n'existe pas, et le refus attendu prouve l'accès.
10. **`step_by_size` du style `offset_limit`** (Innovorder) : le service compte rang et total avant de réunir les versions d'une
    commande ; le décalage avance donc de la taille demandée, et seul le total finit la liste. Exige `total` et une taille connue.

**Générateur** : `next_header` dans les réglages et les cas ; valeur d'un `token_params` cherchée encodée dans le formulaire.

**Fonctions du Core réutilisées** : règles des catalogues pour toutes les entrées ; `fn::validation_regex`
(Lightspeed Restaurant, Innovorder) et `fn::validation_iso8601` (HubRise) dans les fonctions propres. **Manquante, signalée** : UUID en texte (la règle `uuid`
n'accepte qu'un UUID natif) ; `regex` la remplace dans `thefork` et `innovorder`.

| Fonction nouvelle (`$p: object`, pure, interne au connecteur) | Rôle |
| :--- | :--- |
| `fn::connect_op_<id>_v0_account_whoami_*` (`_thefork_v0_service_check_*`) | essai et « qui suis-je » (TheFork : essai seulement) |
| `fn::connect_op_<id>_v0_sale_changes_*`, `_reservation_changes_*`, `_order_changes_*` | interrogation : requête depuis le curseur, éléments réduits, nouveau curseur |
| `fn::connect_op_<id>_v0_error` (les cinq) | erreur du service en code `CONNECT_*`, sans son texte |

**Signalé, rien d'écrit** :

* **curseur du corps (`next`)** : aucune comparaison avec le curseur précédent n'existait pour ce champ ; l'arrêt en erreur n'est posé
  que pour `next_header`. L'extension à `next` est validée (2026-12-31, délégation) et faite au début du lot P11 (§17.59) ;
* **format** : webhook protégé par `Basic` (Lightspeed Restaurant, comme Hostaway).

**Risques** : commande envoyée deux fois si une écriture d'issue inconnue est relancée à la main ; prix et cartes visibles aussitôt par
les clients ; accès de TheFork, d'Innovorder et de Lightspeed Restaurant soumis à l'accord de l'éditeur ; description d'Innovorder tirée
d'exemples : un type peut différer en réel.

**Possibilités SurrealDB évaluées.**

| Possibilité | Choix |
| :--- | :--- |
| Relations, vecteurs, séquences, vues, `LIVE`, `CHANGEFEED` | Non retenues : fonctions pures sur une requête ou une réponse, aucune donnée nouvelle |
| Plein texte | Utilisé tel quel : les opérations nouvelles entrent dans l'index du catalogue |
| Tables, index, événements, permissions, accès, transactions | Inchangés : paquets, curseurs, clés vues et boîte d'arrivée passent par les tables existantes |
| Objets imbriqués | Lus en entrée par les règles du Core ; sorties réduites par les fonctions d'interrogation |

**Essais.** Un fichier SurrealQL par connecteur ; refus des deux ajouts en Rust et en SurrealQL ; cas rejoués
(`recorded_cases_lot_p10_retail`, `recorded_cases_lot_p10_restaurant`).

**Checklist.** Architecture : tout reste dans `lyxal_connect`, et l'envoi du formulaire dans `lyxal_outbound`. SurrealQL : fonctions
pures à `COMMENT`, sous la liste blanche. Rust : constantes des paquets, deux contrôles, listes d'essais. Erreurs : codes existants,
aucun message du fournisseur recopié. Événements : inchangés. Cryptographie : aucune. Zéro dette : versions neuves en `0.1.0`. Validation
CTO : obtenue pour les points 1 à 9 (2026-12-31, délégation).

### 17.59. Lot P11 : Shippo, Back Market, Lengow, UPS, eBay et Colissimo (fait)

**But.** Six connecteurs d'expédition et de places de marché, dans cet ordre, Colissimo en dernier. Aucune table, aucun code
d'erreur, aucune dépendance nouveaux ; ni `lyxal_core`, ni `lyxal_crypto` ne changent. Aucun compte créé, aucune API appelée avec
des identifiants.

**Fait avant le lot.** Un curseur du corps (`next`) égal à celui de la page demandée, quand la page a des éléments, est refusé en
`CONNECT_RESPONSE_INVALID` (`cursor_param`, `page_token`), comme pour `next_header`. Une page vide au même curseur reste une fin de
liste. Validé par le CTO le 2026-12-31 (délégation).

| Connecteur | Source | Authentification | Repris | Laissé de côté |
| :--- | :--- | :--- | :--- | :--- |
| `shippo` | OpenAPI de l'éditeur | jeton d'API (`ShippoToken`) | envois, tarifs, étiquettes, suivi, douane, commandes | comptes de transporteur en écriture (identifiants), webhooks, jeton JWT |
| `back_market` | OpenAPI de l'éditeur | jeton du back-office, plateforme choisie | annonces, commandes, retours, reprises | versions dépréciées, envois de fichiers |
| `lengow` | page de documentation, description écrite par nous | moyen `session` | commandes, actions, places de marché, logistique | dépôt de fichiers |
| `ups` | une description par API | `oauth2_client_credentials`, production ou essai | suivi, tarifs, délais, expédition, enlèvement, points relais | API à adresse de rappel ou réservées à des partenaires |
| `ebay` | OpenAPI par API de vente | OAuth 2.0 par code, production ou bac à sable | commandes, stock, offres, compte vendeur | appels à signature de message, fichiers |
| `colissimo` | Swagger 2.0 de l'éditeur | clé dans l'en-tête `apikey` | étiquettes, bordereaux, passage en boîte aux lettres | `generateToken` (rend un jeton), opérations internes |

**Ajout de format, validé par le CTO le 2026-12-31 (délégation) : `output.format = "multipart"`.** Colissimo répond en
`multipart/mixed` : une partie JSON et des fichiers. La réponse devient un objet par nom de partie : la valeur d'une partie JSON,
`{ size, content_type, content_base64 }` pour toute autre (`CONNECTORS.md` §5). Précisions du CTO :

* lecture dans un seul fichier Rust à part, sans dépendance nouvelle, règles partagées avec l'écriture `multipart_*` ; rien de `lyxal_mail_proto` ;
* séparateur de 1 à 70 caractères (RFC 2046), 8 parties, 16 en-têtes et 8 Kio d'en-têtes par partie, séparateur final exigé, lecture
  linéaire ; `7bit`, `8bit` et `binary` rendus tels quels, `base64` décodé, tout autre encodage refusé ;
* limite de taille sur les octets décodés **et** sur la forme Base64 rendue, temps mesuré à la limite ;
* mêmes règles quel que soit le statut : le code d'une erreur rendue en plusieurs parties est lu ;
* `output.redact` avant toute fonction SurrealQL ; noms et types des parties contrôlés et bornés, jamais au journal ;
* clé posée par le moyen d'authentification, jamais par une entrée ; étiquettes marquées sensibles, jamais rejouées à issue inconnue.

**Réponses aux questions du CTO.** Aucun lecteur de réponse en plusieurs parties n'existait dans `lyxal_connect` ni `lyxal_outbound` ;
les règles de noms et de types sont celles de l'écriture (`src/encoder.rs`). La clé de Colissimo se pose dans l'en-tête `apikey` : ni
identifiant ni mot de passe dans le corps. Sans clé, le service répond un refus en JSON simple (400 ou 500) ; la forme d'un refus
de `generateLabel` n'est pas documentée : les deux sont lues.

**Fait autrement que prévu.** eBay : l'autorisation par code n'est pas offerte (nom de redirection `RuName` à la place de l'adresse de
retour) ; un jeton de renouvellement du vendeur la remplace. Colissimo : environnement d'essai ajouté (`config.environment`).

**Bilan.** 307 opérations : `shippo` 58, `back_market` 37, `lengow` 21, `ups` 31, `ebay` 151, `colissimo` 9 ; un cas enregistré
par opération, quatre déclencheurs par interrogation. UPS : ses longueurs minimales et ses maximums de nombres, démentis par ses
propres exemples (« 03 » sous une longueur de 3), ne sont pas repris. Reste : les essais réels.

**Décisions 3 à 9 du `README.md`** (« Décisions prises au lot P11 ») : validées par le CTO le 2026-12-31 (délégation), la 3
changée — `7bit` et `8bit` admis, contenu tel quel.

**Besoin cryptographique signalé : signature des messages d'eBay** (« Digital Signatures for APIs », lu le 2026-12-31 ; rien n'est
écrit). Exigée pour les vendeurs de l'Union européenne et du Royaume-Uni sur toute l'API Finances, `issueRefund` de l'API
Fulfillment et les remboursements de l'API Post-Order.

* Algorithme : signature de messages HTTP de la RFC 9421, au choix de l'application **Ed25519** (EdDSA, courbe edwards25519) ou
  RSASSA-PKCS1-v1_5 avec SHA-256 (clé choisie à sa création par l'API Key Management).
* Texte signé : base de signature de la RFC 9421 §2.5 sur `"content-digest" "x-ebay-signature-key" "@method" "@path" "@authority"`
  avec `created` (secondes) ; sans corps, `content-digest` est omis. En-têtes envoyés : `Content-Digest: sha-256=:…:` (RFC 9530),
  `x-ebay-signature-key` (la clé publique en JWE rendue par eBay, recopiée telle quelle : aucun déchiffrement chez nous),
  `Signature-Input` et `Signature: sig1=:…:`.
* **`lyxal_crypto` suffit** : `Ed25519SigningKey::import_pkcs8` (eBay rend la clé privée en PKCS#8) puis `sign`, et `sha256` pour
  l'empreinte du corps ; aucune primitive à ajouter. À faire, sur décision : le schéma RFC 9421 dans `lyxal_outbound`, à côté de
  `auth::http_signature` (brouillon plus ancien, `rsa-sha256`, texte et en-têtes différents), sa déclaration dans `request_signature`
  et le rangement de la clé et du JWE dans `lyxal_secrets`. La clé privée n'est rendue qu'une fois par eBay.
* À confirmer aux essais réels : la lecture par `aws-lc-rs` d'une clé PKCS#8 d'eBay sans clé publique jointe (version 1), et l'écart
  d'horloge admis sur `created`.

**Reprise : fin d'une liste sur une page courte.** Toutes les fonctions propres ont été relues. Une page de moins d'éléments que
la limite n'est la dernière que si le service le dit.

| Connecteur | Ce que dit la source | Suite |
| :--- | :--- | :--- |
| `miro` `board_changes` | `total` : « If the value of the `total` parameter is higher than the value of the `size`… there are more results » (description OpenAPI) | `total`, rang avancé de la limite |
| `cloudbeds` `reservation_changes` | `total` de `getReservations`, déjà suivi par `reservation_list` | `total` |
| `synchroteam` `job_changes` | `recordsTotal`, « total number of records available » (documentation publique) | `recordsTotal` |
| `gitlab` `issue_changes`, `merge_request_changes` | en-têtes `Link` (`rel="next"`) et `x-next-page` ; certains absents sur GitLab.com (documentation REST) | `Link`, sinon `x-next-page` |
| `dolibarr` `record_list` | une fiche illisible est sautée après la lecture ; `pagination_data` rend `page_count` (code source, versions 24.0 et `develop`) | `page_count`, sinon page pleine (`bankaccounts`, `boms`, `mos` et versions qui l'ignorent) |
| `brevo` `email_event_changes`, `vosfactures` `invoice_changes`, `prestashop` `webservice_record_list` | ni total, ni suite, ni page courte annoncés | inchangé |
| `jotform` listes de réponses | `resultSet.count` est le nombre de la page, aucun total | inchangé |
| `quickbooks` `record_list` | `maxResults` est le nombre de la page ; total par une seconde requête `count(*)` seulement | inchangé |
| `smartsheet` `sheet_row_changes` | `totalRowCount` compte toute la feuille, pas les lignes filtrées par `rowsModifiedSince` | inchangé |
| `innovorder`, `hubrise` | corrigés dans la PR du lot P10 | — |

**Pointeur d'une liste.** Les 5 241 réponses enregistrées d'opérations paginées ont été comparées à leur pointeur de liste. Sept n'y
trouvaient pas de liste. `check_connectors.py` (`unlisted_pages`) refuse désormais ce cas, sauf raison écrite dans
`[pagination.exceptions]`.

| Opération | Documentation | Suite donnée |
| :--- | :--- | :--- |
| `edusign` `event_list` | page « Get all events » : liste dans `result.data`, à côté de `total`, `page`, `limit` | corrigé (`/result/data`), essai ajouté |
| `lightspeed_retail` `quote_list`, `service_list` | `Quotes` et `jobs`, suite par `HasNext` et `has_next` | corrigés à la reprise du lot P10 |
| `customer_io` `collection_row_list` | sans `limit`, la réponse est un texte (une ligne JSON par rangée) ; avec, un objet `rows` | corrigé : `limit` exigé |
| `cal_com` `team_member_list` | schéma : un objet ; texte : des membres, par pages (`take`, `skip`) | exception, à confirmer aux essais réels |
| `activecampaign` `deal_activity_list` | exemple mal formé, mais nommant la liste `dealActivities` | exception |
| `close` `event_list` | exemple réduit à `cursor_next` ; le texte nomme la liste `data` | exception |

Un total ou un en-tête absent de la réponse laisse la règle de la page pleine. Les autres fonctions propres suivent déjà un curseur,
un « encore » ou un total, ou vont jusqu'à la page vide.

**Fonctions du Core réutilisées** : règles des catalogues pour toutes les entrées ; `fn::validation_regex` et
`fn::validation_iso8601` dans les fonctions propres.

**Possibilités SurrealDB évaluées.**

| Possibilité | Choix |
| :--- | :--- |
| Relations, vecteurs, séquences, vues, `LIVE`, `CHANGEFEED` | Non retenues : fonctions pures sur une requête ou une réponse, aucune donnée nouvelle |
| Plein texte | Utilisé tel quel : les opérations nouvelles entrent dans l'index du catalogue |
| Tables, index, événements, permissions, accès, transactions | Inchangés : paquets, curseurs, clés vues et boîte d'arrivée passent par les tables existantes |
| Objets imbriqués | Lus en entrée par les règles du Core ; sorties réduites par les fonctions d'interrogation |

### 17.60. Lot P12 : smsmode, Octopush, Systeme.io, Batch, La Growth Machine et Customer.io (fait)

**But.** Six connecteurs de SMS et de marketing, dont quatre services français. Aucune table, aucun code d'erreur, aucune
dépendance nouveaux ; ni `lyxal_core`, ni `lyxal_crypto`, ni le code Rust d'exécution ne changent. Aucun compte créé, aucune API
appelée avec des identifiants.

| Connecteur | Source | Authentification | Repris | Laissé de côté |
| :--- | :--- | :--- | :--- | :--- |
| `smsmode` | deux descriptions OpenAPI de l'éditeur (SMS, gestion) | clé `X-Api-Key` | messages, campagnes, simulations, organisations, canaux, consommations, transferts de crédit | clés d'accès (secrets), adresses de rappel non signées |
| `octopush` | blocs OpenAPI des pages de la référence | deux en-têtes `api-login` et `api-key` (`composite_key`) | SMS, voix, multicanal, courriels, contacts, conversations, crédit | jeton de transfert de crédit, codes à usage unique, envoi de fichiers |
| `systeme_io` | blocs OpenAPI des pages de la référence | clé `X-API-Key` | contacts, étiquettes, ventes, cours, communautés, tunnels, courriels | opérations dépréciées, guides pour IA, création de webhook à secret |
| `batch` | description OpenAPI de la plateforme par projet | clé en `Bearer` et projet dans `X-Batch-Project` | profils, audiences, campagnes, catalogues, orchestrations, exports | API par application (clé dans l'adresse), téléchargement de fichiers |
| `la_growth_machine` | description OpenAPI de l'éditeur | clé en `Bearer` | audiences, contacts, campagnes, messagerie, tâches | rappels de visiteurs (clé dans l'adresse), webhooks à jeton non rendu |
| `customer_io` | description OpenAPI de l'éditeur | clé privée en `Bearer`, région choisie | API App et Track : personnes, événements, segments, envois, rapports, modèles | API Pipelines (double de Track), jetons de session, liens de partage, téléchargements |

**Déclencheurs.** Webhook saisi et signé quand il existe : `systeme_io` (HMAC-SHA256 du corps), `customer_io` (contenu
`v0:horodatage:corps`), `batch` (secret partagé dans un en-tête, un événement ou un lot). Interrogation sinon : `smsmode`
(réponses reçues), `la_growth_machine` (conversations). `octopush` ne date ni n'ordonne ses réponses : webhook saisi à secret partagé dans un en-tête.

**Générateur.** Un corps décrit sous `application/merge-patch+json` (Systeme.io) est déclaré par l'en-tête `content-type` de
l'opération, comme `application/vnd.api+json` ; le Rust l'envoie déjà tel quel.

**Écritures sensibles** (jamais rejouées à issue inconnue) : tout envoi de message, lancement de campagne, transfert de crédit,
enrichissement payant et suppression en masse.

**Fonctions du Core réutilisées** : règles des catalogues pour toutes les entrées ; `fn::validation_regex`,
`fn::validation_iso8601` et `fn::validation_required_string` dans les fonctions propres. Aucune fonction manquante connue.

**Possibilités SurrealDB évaluées.**

| Possibilité | Choix |
| :--- | :--- |
| Relations, vecteurs, séquences, vues, `LIVE`, `CHANGEFEED` | Non retenues : fonctions pures sur une requête ou une réponse, aucune donnée nouvelle |
| Plein texte | Utilisé tel quel : les opérations nouvelles entrent dans l'index du catalogue |
| Tables, index, événements, permissions, accès, transactions | Inchangés : paquets, curseurs, clés vues et boîte d'arrivée passent par les tables existantes |
| Objets imbriqués | Lus en entrée par les règles du Core ; sorties réduites par les fonctions d'interrogation |

**Bilan.** 569 opérations : `smsmode` 29, `la_growth_machine` 63, `systeme_io` 172, `octopush` 47, `batch` 28, `customer_io` 230.
Chacune a son cas enregistré, rejoué. Un essai du générateur couvre le merge-patch. Six fiches d'essais réels ajoutées
(B37 à B40, E40, F34).

**Descriptions tierces.** Aucune n'est versée au dépôt : elles sont gardées dans un dossier de travail hors dépôt. Pour les
reconstruire, relire les pages publiques, préparer comme ci-dessous, puis lancer `generate.py`. Une page modifiée depuis donne
des écarts à relire dans `coverage.md`.

| Connecteur | Pages publiques | Préparation avant `generate.py` |
| :--- | :--- | :--- |
| `lightspeed_retail` (P10) | `x-series-api.lightspeedhq.com/llms.txt`, puis chaque page `/reference/*.md` | bloc OpenAPI de chaque page réuni ; portées lues dans la ligne « Requires » de la description |
| `innovorder` (P10) | `developers.innovorder.io/llms-full.txt`, à partir de la section « Authentication » | tables des paramètres et des corps, exemples JSON pour les types ; étiquette = chemin de la page dans `llms.txt` |
| `smsmode` | `dev.smsmode.com` : `sms/openapi/rest-sms.yml` et `commons/openapi/rest-commons.yml` | deux fichiers réunis |
| `octopush` | `octopush-api.readme.io/llms.txt`, puis chaque page | bloc OpenAPI de chaque page réuni |
| `systeme_io` | `developer.systeme.io/llms.txt`, puis chaque page `/reference/*.md` | bloc OpenAPI de chaque page réuni |
| `batch` | `doc.batch.com/developer/api/cep` | description OpenAPI de l'éditeur |
| `la_growth_machine` | `docs.lagrowthmachine.com` | description OpenAPI de l'éditeur |
| `customer_io` | `docs.customer.io/integrations/api/` | description OpenAPI de l'éditeur, API App et Track seulement ; `limit` exigé pour les rangées d'une collection |

La description préparée au lot P10 pour Lightspeed Retail et Innovorder a été perdue avec la machine, puis reconstruite ainsi. La
génération redonne Lightspeed Retail à l'identique. Pour Innovorder, trois opérations changent : `order_list` exige une `limit` d'au
moins 1, `external_id_set` accepte un fournisseur nul et `product_list` offre `should_include_vat_and_dates`.

**Listes sans suite** (relecture de Lightspeed Retail). Une liste qui offre `after`, `offset` ou `page` sans déclarer de suite rend sa
première page comme si c'était tout.

* `lightspeed_retail` : suite déclarée pour `product_list`, `gift_card_list`, `fulfillment_list`, `product_category_list`,
  `customer_service_item_list` et `payment_type_list` ; `price_book_entry_list` envoie toujours `page_size`, sans lequel le service
  ignore `offset`. `promotion_promo_code_list` et `variant_attribute_list` n'ont aucune entrée de page dans la référence.
* **`increasing` du style `cursor_param`** (validé par le CTO le 2026-12-31, délégation) : le curseur entier doit dépasser celui
  de la page demandée. Zéro ou borne qui n'avance pas : fin sur une page vide, `CONNECT_RESPONSE_INVALID` sur une page qui porte
  des éléments. Pour les moyens de paiement de Lightspeed Retail, dont un filtre peut vider une page avant la fin. Contrôle du
  paquet et fonctions SurrealQL ; l'exécution en Rust ne change pas.
* **Contrôle durable** : `check_connectors.py` refuse une opération `*_list` qui a une entrée de page sans suite ni raison écrite.
  Les 101 listes sans raison connue à ce moment ont été relues au lot F7 (§17.61).

Points non confirmés et décisions : `README.md`, « Connecteurs du lot P12 ».

### 17.61. Lot F7 — suites des listes, déclencheurs lus par date, Innovorder

Plan validé par le CTO le 2026-12-31 (délégation). Aucun ajout de format, de dépendance, de Core ni de cryptographie ; le code Rust
d'exécution ne change pas.

**1. Les 101 listes sans suite.** Documentation de chaque service relue. 57 suites déclarées, chacune avec un cas enregistré qui
porte la page suivante ; 44 raisons écrites dans `[pagination.exceptions]`. La mention provisoire et son compteur sont retirés de
`check_connectors.py`.

| Connecteur | Suites déclarées | Style | Génération |
| :--- | :-: | :--- | :--- |
| `github` | 19 | `link_header` | rejouée, description du dépôt |
| `brevo`, `intercom`, `pandadoc`, `surveymonkey`, `vosfactures`, `xero` | 1 chacun | `offset_limit`, `next_url`, `page_number`, `cursor_param` | rejouée, description du dépôt |
| `discord` | 7 | `cursor_param` sur le dernier élément | rejouée, description du dépôt |
| `samsara` ; `clickup`, `miro`, `trello` | 3 ; 1 chacun | `cursor_param` ; `page_number`, `cursor_param` | rejouée, description retéléchargée, empreinte identique |
| `google` | 8 | `page_token`, `offset_limit` | non rejouée : la description a changé chez l'éditeur |
| `guesty` | 5 | `offset_limit`, `cursor_param` | non rejouée : description hors du dépôt |
| `cloudbeds`, `hubspot`, `posthog`, `welcome_to_the_jungle`, `workable`, `zoho_crm` | 1 chacun | `page_number`, `cursor_param`, `next_url`, `offset_limit` | non rejouée : description hors du dépôt ou changée |

Quand la génération n'est pas rejouée, le réglage, le fichier du service, le cas enregistré et `coverage.md` sont modifiés
ensemble à la main : une régénération future redonne la même suite.

| Raison des 44 autres | Listes |
| :--- | :--- |
| Numéro ou rang de page dans le corps ou les variables GraphQL : pas exprimable | `legifrance` 8, `monday` 8, `posthog` 1 |
| Suite à deux paramètres : pas exprimable | `clickup` 3 |
| Suite en chaîne de requête entière, valable une minute | `judilibre` 1 |
| Seul l'appelant fait avancer la liste (`before`, `after`), ou liste entière sans page | `discord` 3, `algolia` 1, `ebay` 1 |
| Suite non documentée ou contradictoire, à confirmer aux essais réels | `trello` 3, `guesty` 3, `hubspot` 3, `discord` 2, `jira` 2, `monday` 1, `cloudbeds` 1, `google` 1, `infomaniak` 1, `zendesk` 1 |

**Besoin de format signalé, non écrit** : un entier de page ou de rang posé dans un corps JSON ou une variable GraphQL, et une suite à
deux paramètres. Il couvrirait 20 de ces listes.

Ajout validé par le CTO le 2027-01-01 (délégation), réalisé au lot F8 (§17.62).

**2. Déclencheurs lus par numéro de page.** `gitlab` (`issue_changes`, `merge_request_changes`) et `sage_accounting`
(`document_changes`) lisent une liste triée par date de modification croissante. Un élément modifié pendant la lecture passe en fin de
liste et décale les pages : un autre pouvait être sauté. Les deux services filtrent par date, borne comprise (`updated_after`,
`updated_or_created_since`). La page suivante repart donc de la dernière date rendue ; la clé écarte les doublons. Le numéro de page
n'avance que si la page entière porte la même date. `sage_accounting` garde aussi le numéro quand la page n'est pas dans l'ordre
demandé, que la documentation ne garantit pas, et finit alors la passe par numéro. Le parcours par clé de GitLab n'est pas pris : le filtre par date suffit et vaut
pour les sites plus anciens.

**3. Innovorder.** Les 53 points d'accès des guides, ni couverts ni exclus au lot P10, sont triés : 16 couverts, 37 exclus avec leur
raison. Deux lectures des notes des plats, décrites en tableau seulement, sont ajoutées : 18 opérations nouvelles, trois services.

| Service | Opérations |
| :--- | :--- |
| `reservations` | réservations d'un restaurant (liste ; confirmer, annuler, pointer), règles, créneaux |
| `guests` | messages aux convives (liste, lecture, brouillon, modification, publication), notes des plats |
| `reports` | e-reporting d'une journée, clôtures de caisse et leurs commandes |

Exclus : écrans et paiements du convive (son propre jeton), jetons de session à usage unique, mise en service de l'application, crédit
de solde déjà offert par `balance_transaction_create`, export e-reporting (jusqu'à 150 secondes, un appel en a 30). La bibliothèque
de plats et l'édition des menus de la semaine, décrites par une ligne de tableau sans corps ni réponse, ne sont pas reprises. Le rapport
de trésorerie est exclu : un hôte de production à part le sert, sans adresse de préproduction documentée, et le contrôle du paquet
refuse à raison qu'une connexion de préproduction y envoie son jeton.

Préparation de la description (dossier hors du dépôt) : celle du §17.60, puis les titres des guides sous `/guest-app/`,
`/v1/ereporting/`, `/reports/treasury` et `/customers/transactions` ; les paramètres et réponses donnés en prose (listes des
réservations, des messages et des notes, valeurs admises, longueurs, langues) y sont recopiés sans rien ajouter.

**4. Dates reçues** (relecture de la PR 395, validé par délégation). Treize connecteurs contrôlaient la date d'un élément par sa
seule forme : `beds24`, `cloudbeds`, `dendreo`, `guesty`, `hibob`, `hostaway`, `innovorder`, `kizeo_forms`, `lightspeed_restaurant`, `mews`,
`teamtailor`, `welcome_to_the_jungle`, `workable`. Un mois 13 arrêtait la passe sans `CONNECT_RESPONSE_INVALID`, ou restait dans le
curseur. Ils appellent maintenant `fn::validation_iso8601` ; `notion`, qui ne contrôlait que la longueur, aussi. Dix-sept connecteurs qui
l'appelaient déjà acceptaient une date entourée d'espaces, que `<datetime>` refuse : `brevo`, `confluence`, `gitlab`, `hubrise`, `hubspot`,
`jira`, `miro`, `paypal`, `pennylane`, `qonto`, `sage_accounting`, `sage_active`, `samsara`, `smartsheet`, `vosfactures`, `wedof`, `yuman`.
Un essai par interrogation : date juste lue, mois 13 et espaces refusés (aussi pour `smsmode` et `synchroteam`, déjà justes).
Contrôle nouveau de `check_connectors.py` : `unchecked_dates`. `back_market`, `ebay`, `lengow` et `shippo` sont corrigés par la PR 395.

**Fonctions du Core réutilisées** : celles des connecteurs repris (`fn::validation_iso8601`, `fn::validation_required_string`).
Aucune fonction nouvelle, aucune manquante.

**Possibilités SurrealDB évaluées** : sans objet nouveau. Aucune table, requête ni événement n'est ajouté ; les suites et les deux
déclencheurs restent des fonctions pures, et la déduplication reste celle de `connect_poll_seen` (lecture par identifiant).

**Décisions, validées par le CTO le 2027-01-01 (délégation)** : reprise des déclencheurs `gitlab` et `sage_accounting` par la dernière
date rendue ; rapport de trésorerie d'Innovorder exclu ; export e-reporting d'Innovorder exclu.

Points non confirmés : `README.md`, « Lot F7 ».

### 17.62. Lot F8 — page suivante posée dans le corps, curseur à deux paramètres

Ajout de format validé dans son principe par le CTO le 2027-01-01 (délégation). Aucune dépendance, aucune cryptographie, aucun code
d'erreur nouveau.

**1. Format.**

| Ajout | Style | Règle |
| :--- | :--- | :--- |
| `field` à la place de `param` | `page_number`, `offset_limit` | Champ de premier niveau du corps JSON, ou variable GraphQL employée par le document. Lié à une entrée. Numéro écrit en nombre |
| `increasing` | `body_cursor` | Rang rendu par le service, écrit en nombre, supérieur à celui de la page lue |
| `tie = { param, next }` | `cursor_param` avec `next` | Seconde valeur prise sur le même élément que le curseur, envoyée avec lui |

**2. Une suite qui n'avance pas s'arrête.** Rang qui n'augmente pas, départage absent ou couple égal à celui de la page lue :
`CONNECT_RESPONSE_INVALID`. Service qui ignore le numéro posé dans le corps : deux pages de suite aux éléments égaux, même code. Ce
dernier contrôle est en Rust (`src/client.rs`) et ne voit que les pages d'un même appel. Budget de temps et `max_pages` inchangés.

**3. Déclaration contrôlée deux fois**, avec les mêmes règles : `ConnectorPackage` (Rust), puis `fn::connect_operations_register` à la
publication (`CONNECT_OPERATION_DECLARATION_INVALID`). Un champ non lié à une entrée, ou une variable que le document n'emploie pas, est
refusé : sinon le service relirait la première page.

**4. Application.** Les 20 listes qui attendaient ce format le reçoivent ; leurs raisons sont retirées (24 restent).

| Connecteur | Listes | Déclaration | Génération |
| :--- | :-: | :--- | :--- |
| `legifrance` | 8 | `page_number`, `pageNumber` ; total rendu et taille pour 7, page vide pour `jorf_summary_list` (taille facultative) | rejouée ; taille bornée à 100, maximum documenté |
| `monday` | 8 | `page_number`, variable `page`, jusqu'à une page vide | non reprise : schéma changé chez l'éditeur |
| `posthog` | 1 | `body_cursor`, `offset` depuis `/nextOffset`, tant que `/hasMore` | non reprise : description changée |
| `clickup` | 3 | `cursor_param`, `start` et `start_id` du dernier commentaire | rejouée, même empreinte |

**Fonctions nouvelles, internes** : `fn::connect_declared_given`, `fn::connect_declared_page_valid`. **Core réutilisé** :
`fn::validation_required_string`. Aucune fonction du Core manquante.

**Possibilités SurrealDB évaluées** : aucune table, requête, séquence ni événement ajouté. La suite d'une liste reste une fonction pure sur la
réponse. Garder les pages lues en base pour les comparer (table, `CHANGEFEED`) n'est pas retenu : il y faudrait une écriture par page, pour
un contrôle que Rust fait en mémoire.

**Essais** : `declarees.test.surql`, `catalogue.test.surql`, connecteurs d'essai `test_echo` et `test_shop`, `pages_placed_in_the_body_or_tied_advance_or_fail`
(requêtes HTTP réelles), générateur. Cas enregistrés à deux pages pour `legifrance`, `monday`, `posthog`, `clickup` ; « la page n'avance pas »
pour `posthog` et `clickup`.

**À confirmer aux essais réels** : `clickup`, le commentaire de repère n'est pas rendu de nouveau par la page suivante (sinon la dernière
page finirait en erreur) ; `monday`, une page au-delà de la dernière est vide.

### 17.63. Lot P13 : Avis Vérifiés, Partoo, Trustpilot, Mention, Buffer et Pinterest (fait)

**But.** Six connecteurs d'avis clients, de présence locale et de réseaux sociaux, dont trois services français. Aucune table, aucun code
d'erreur, aucune dépendance nouveaux ; ni `lyxal_core`, ni `lyxal_crypto`, ni le code Rust d'exécution ne changent. Aucun compte créé,
aucune API appelée avec des identifiants.

| Connecteur | Source | Authentification | Repris | Laissé de côté |
| :--- | :--- | :--- | :--- | :--- |
| `avis_verifies` | OpenAPI 3.1 de Skeepers | `oauth2_client_credentials` | avis et notes de produits et de marque, demande d'avis | rien |
| `partoo` | OpenAPI de l'éditeur | clé `x-apikey`, environnement choisi | établissements, présence, avis, messages, enquêtes, comptes | clés d'API, jetons de connexion, webhooks, code de vérification Google, opérations dépréciées, mot de passe d'un utilisateur |
| `trustpilot` | référence en pages | clé et secret, ou clé seule | avis, réponses, invitations, établissements, consommateurs | « Data Solutions » (autre produit), accord par code, webhooks (signature non documentée) |
| `mention` | référence en pages, version 1.21 | jeton, ou code | compte, alertes, mentions, tâches, statistiques | création et suppression de compte, flux continu |
| `buffer` | référence GraphQL en Markdown | clé d'API, ou code avec PKCE | publications, idées, contenus, étiquettes, notes, commentaires | téléversement, lectures `configuration` et `instagramAudioPreview` |
| `pinterest` | OpenAPI v5 de l'éditeur | code ; environnement choisi | compte, tableaux, épingles, tendances, catalogues, publicité en lecture | écritures publicitaires (dépense), rapports différés à jeton, téléversement signé, code de vérification d'un site, bilan des défauts d'un catalogue (filtre en objet dans l'adresse, écriture non documentée) |

**Déclencheurs.** `partoo` : webhook saisi, signé en Ed25519 ; la clé publique de l'éditeur est saisie comme secret et vérifiée par le schéma
`ed25519` existant. Interrogation : `avis_verifies`, `partoo`, `trustpilot`, `mention`, `buffer`. La relecture part du curseur, le premier
passage ne signale rien. `mention` garde le plus grand numéro vu ; une page pleine qui ne monte pas finit en `CONNECT_RESPONSE_INVALID`.
`pinterest` n'en a pas : ordre non documenté, aucun filtre par date.

**Projets ouverts lus** (faits et comportements seulement ; code écrit par nous).

| Projet | Ce qu'il montre | Chez nous |
| :--- | :--- | :--- |
| Airbyte, `source-trustpilot` et `source-mention` | adresses, moyens, pages | confirme la clé jointe au jeton et la suite `_links.more.href` |
| Airbyte, `source-pinterest` | attente lue dans `X-RateLimit-Reset` ; « Retry after » lu dans un refus 400 ; 409 des groupes de produits ignoré | attente déclarée (`rate_limit.wait`) ; les deux autres restent des refus visibles |
| Activepieces, `pinterest` et `buffer` | déclencheurs par relecture de toute la liste | non repris : coût et ordre non garantis |
| n8n | aucun nœud pour ces services dans la liste relevée | — |

**Fonctions du Core réutilisées** : règles des catalogues pour toutes les entrées ; `fn::validation_iso8601` et
`fn::validation_required_string` dans les fonctions propres. Aucune fonction manquante connue.

**Possibilités SurrealDB évaluées.**

| Possibilité | Choix |
| :--- | :--- |
| Relations, vecteurs, séquences, vues, `LIVE`, `CHANGEFEED` | Non retenues : fonctions pures sur une requête ou une réponse, aucune donnée nouvelle |
| Plein texte | Utilisé tel quel : les opérations nouvelles entrent dans l'index du catalogue |
| Tables, index, événements, permissions, accès, transactions | Inchangés : paquets, curseurs, clés vues et boîte d'arrivée passent par les tables existantes |
| Objets imbriqués | Lus en entrée par les règles du Core ; sorties réduites par les fonctions d'interrogation |

**Bilan.** 432 opérations : `avis_verifies` 8, `partoo` 142, `trustpilot` 77, `mention` 35, `buffer` 74, `pinterest` 96. Chacune a son cas
enregistré. Six fiches d'essais réels ajoutées (C26, C27, F35 à F38).

**Descriptions tierces.** Aucune n'est versée au dépôt. Pour les reconstruire, relire les pages publiques, préparer comme ci-dessous, puis
lancer `generate.py`. Une page modifiée depuis donne des écarts à relire dans `coverage.md`.

| Connecteur | Pages publiques | Préparation avant `generate.py` |
| :--- | :--- | :--- |
| `avis_verifies` | `developers.skeepers.io`, fichier `verified-reviews-api.yaml` | un paramètre par opérateur de date ; réponse XML écartée |
| `partoo` | `developers.partoo.co/assets/openapi/openapi-bundled.yaml` | clés, jetons, webhooks et opérations dépréciées écartés ; listes à virgules déclarées ; format `date-time` |
| `trustpilot` | `developers.trustpilot.com`, pages de référence | tables des paramètres lues page à page ; types des réponses tirés des exemples |
| `mention` | `dev.mention.com/current/`, pages de référence | description écrite page à page |
| `buffer` | `developers.buffer.com/reference.md` | types et opérations du Markdown écrits en schéma SDL |
| `pinterest` | `pinterest/api-description`, `v5/openapi.yaml` (5.32.0) | sécurités réduites au parcours par code ; formes d'un flux de produits réunies, sans `credentials` |

Points non confirmés et décisions, validées par le CTO le 2027-01-01 (délégation) : `README.md`, « Connecteurs du lot P13 ».

### 17.64. Lot P14 : Docusign, Dropbox Sign, Goodflag, Universign, DocuSeal et PDFMonkey

Liste des connecteurs validée par le CTO avec le plan par secteur (délégation). Décisions hors plan : **à valider par le CTO**, `README.md`,
« Décisions prises au lot P14 ».

**But.** Cinq services de signature électronique, dont deux français, et un service français de création de PDF. Aucune table, aucun code
d'erreur, aucune dépendance nouveaux ; ni `lyxal_core`, ni `lyxal_crypto`, ni le code Rust d'exécution ne changent. Aucun compte créé,
aucune API appelée avec des identifiants.

**Règle du lot.** Aucune opération ne signe, ne refuse ni n'approuve à la place d'une personne. Aucun lien de signature, code d'accès ou jeton
de signataire n'est rendu : `output.redact`, ou opération exclue. Envoi, modification, relance et annulation sont des écritures sensibles.

| Connecteur | Source | Authentification | Repris | Laissé de côté |
| :--- | :--- | :--- | :--- | :--- |
| `docusign` | Swagger eSignature v2.1 de l'éditeur | code avec PKCE ; environnement, serveur et compte en étiquettes | enveloppes, destinataires, documents, modèles, envoi en nombre, dossiers, groupes | vues et signature embarquée, verrous, administration, facturation, PowerForms, cachets |
| `dropbox_sign` | OpenAPI de l'éditeur | clé en Basic | demandes, modèles, envoi en nombre, fax, équipe, rapports | clés d'API, applications, OAuth, embarqué, brouillons par adresse, fichiers par adresse |
| `goodflag` | OpenAPI de l'éditeur, v1.22 | jeton en Bearer, adresse saisie | parapheurs, documents, contacts, organisations, modèles | liens d'invitation et de face à face, refus, visionneuse, jetons, réglages, journaux |
| `universign` | référence en pages | clé en Bearer, environnement choisi | transactions, documents, champs, participants, modèles, archives | cachets, pièces d'identité, contrôle d'accès, webhooks |
| `docuseal` | OpenAPI de l'éditeur | clé `x-auth-token`, région choisie | demandes, signataires, modèles | documents signés (adresses signées), instances du client |
| `pdfmonkey` | référence en pages | clé en Bearer | documents, modèles, dossiers, extraits, compte | création synchrone, partage public, mot de passe du PDF |

**Déclencheurs.** Webhooks saisis : `docusign` (HMAC-SHA256) et `goodflag` (secret partagé), par les schémas existants. Interrogation :
`docusign`, `universign`, `docuseal`, `pdfmonkey`. La relecture part du curseur, le premier passage ne signale rien. Pour `docusign`, chaque
page reprend les dix dernières lignes de la précédente : une enveloppe qui change d'état pendant la lecture ne fait sauter personne.

**Projets ouverts lus** (faits et comportements seulement ; code écrit par nous).

| Projet | Ce qu'il montre | Chez nous |
| :--- | :--- | :--- |
| Nango, `docusign` | compte par défaut lu dans `/oauth/userinfo` ; toutes les signatures `x-docusign-signature-<n>` essayées | compte saisi, pour ne pas choisir à la place du client ; clé n° 1 seulement |
| Nango, `dropbox-sign` | renouvellement à `…/oauth/token?refresh` ; attente lue dans `x-ratelimit-reset` | accord par code non offert ; attente déclarée (`rate_limit.wait`) |
| Nango, `docuseal` | région choisie | même choix fermé d'hôtes |
| Airbyte, `source-dropbox-sign` et `source-docuseal` | clé en Basic, pages de 20 ; toutes les listes relues puis filtrées par date | pages de 100 ; relecture complète non reprise |
| Pipedream, `docusign` | suite des enveloppes par rang ; comptes lus à la connexion | même rang, avec recouvrement |
| DocuSeal, envoi des webhooks | secret recopié dans un en-tête, contenu avec adresses signées | webhook non offert |

**Fonctions du Core réutilisées** : règles des catalogues pour toutes les entrées ; `fn::validation_iso8601` et
`fn::validation_required_string` dans les fonctions propres. Aucune fonction manquante connue.

**Possibilités SurrealDB évaluées.**

| Possibilité | Choix |
| :--- | :--- |
| Relations, vecteurs, séquences, vues, `LIVE`, `CHANGEFEED` | Non retenues : fonctions pures sur une requête ou une réponse, aucune donnée nouvelle |
| Plein texte | Utilisé tel quel : les opérations nouvelles entrent dans l'index du catalogue |
| Tables, index, événements, permissions, accès, transactions | Inchangés : paquets, curseurs, clés vues et boîte d'arrivée passent par les tables existantes |
| Objets imbriqués | Lus en entrée par les règles du Core ; sorties réduites par les fonctions d'interrogation |

**Bilan.** 240 opérations : `docusign` 56, `dropbox_sign` 46, `goodflag` 51, `universign` 40, `docuseal` 23, `pdfmonkey` 24. Chacune a son cas
enregistré. Six fiches d'essais réels ajoutées (B41 à B43, D27, F39, F40).

**Descriptions tierces.** Aucune n'est versée au dépôt. Pour les reconstruire, relire les pages publiques, préparer comme ci-dessous, puis
lancer `generate.py`. Une page modifiée depuis donne des écarts à relire dans `coverage.md`.

| Connecteur | Pages publiques | Préparation avant `generate.py` |
| :--- | :--- | :--- |
| `docusign` | `docusign/OpenAPI-Specifications`, `esignature.rest.swagger-v2.1.json` | 54 opérations réécrites, chaque adresse, paramètre et champ vérifié contre le fichier ; signataire embarqué et code d'accès absents des entrées |
| `dropbox_sign` | `hellosign/hellosign-openapi`, `openapi.yaml` et `examples/json/` | exemples remis en place, personnes remplacées ; champs de document réunis en une forme ; `pin` et `client_id` des envois retirés |
| `goodflag` | `docs.goodflag.com/wm`, description publiée | `If-Match` facultatif ; état écrit limité à brouillon, lancé, arrêté ; filtres `data1` à `data16` et administration écartés |
| `universign` | `apps.universign.com/docs/api` | description écrite page à page |
| `docuseal` | `console.docuseal.com/openapi.yml` | état « terminé » et lien partagé absents des entrées |
| `pdfmonkey` | `pdfmonkey.io/docs/api` | description écrite page à page |

**NAF 2025.** Bascule de l'API Sirene le 5 janvier 2027 et retrait du champ temporaire de `recherche_entreprises` : `README.md`, « NAF 2025 : ce
qui change en janvier 2027 ». Aucun code modifié, aucune option ajoutée.

Points non confirmés et besoins signalés : `README.md`, « Connecteurs du lot P14 ».

## Annexe A — Décisions L1 à L32 en vigueur

Validées par le CTO le 2026-11-30 (L31 et L32 après la PR 1) ; textes complets dans l'historique
Git de ce fichier et repris par le `README.md`.

| N° | Sujet | Décision (résumé) | Effet de ce plan |
| :- | :--- | :--- | :--- |
| L1 | Découpage | `lyxal_outbound` (transport) et `lyxal_connect` (état) | — |
| L2 | Place, licence | Au-dessus de `lyxal_crypto` / après `lyxal_scheduler` ; `MIT OR Apache-2.0` ; `lyxal-server` | — |
| L3 | Bascule | Tout appel HTTP sortant par `lyxal_outbound` | — |
| L4 | Erreurs de `lyxal_outbound` | Sans code, traduites par chaque module | — |
| L5 | Destinations | Fixe, déclarée, choisie (SSRF) | étiquettes d'adresse (L42) |
| L6 | Reprises | Lectures et écritures idempotentes ; `outcome_unknown` jamais rejoué | — |
| L7 | Débit | Seaux par connexion, application, fournisseur, divisés par nœuds | — |
| L8 | Catalogue | Fichier de fonctions pures par connecteur | **modifiée** (L33 à L36) |
| L9 | Cas particuliers | Liste fermée de schémas spéciaux en Rust | **élargie** (L43 à L45, §5.7) |
| L10 | Entrées | Schéma au format du Core, validé à la préparation | — |
| L11 | Applications OAuth | Installation et organisation | locataire (L42) |
| L12 | Jetons | `lyxal_secrets` seulement ; réservation à génération | — |
| L13 | Parcours OAuth | PKCE S256, `state` haché, témoin de navigateur | — |
| L14 | Webhooks | Routes Rust, adresse opaque, signature obligatoire, boîte d'arrivée | `GET` des poignées de main (L43) |
| L15 | `http::*` | Non utilisé | — |
| L16 | SurrealDB | Permissions, événements, réservations, plein texte | — |
| L17 | Droits | Permissions `connect.*` | — |
| L18 | Journal | Chaîné, sans corps ni secret | — |
| L19 | Connecteurs | V1 : six connecteurs | **remplacée** par le lot B et les lots C |
| L20 | Gmail | Message par `lettre` | — |
| L21 | Interrogation | Déduplication déclarée, premier passage silencieux | déclencheurs générés (§6.1) |
| L22 | Découpage | PR 0 à 6 | **remplacée** (§13) |
| L23 | `lyxal_auth` | Connexion à Lyxal hors `lyxal_connect` | — |
| L24 | Suppression | Révocation au mieux puis destruction | ordre précisé (§5.5, §15 point 4) |
| L25 | Portées OAuth | `fn::validation_regex` du Core | — |
| L26 | `from_jwk` | Non demandée en V1 | demandée avec ES256 (§10.4) |
| L27 | Modèle hybride | SurrealQL décrit, Rust fait | — |
| L28 | Publication à chaud | Droit propre, versions, empreintes | paquets |
| L29 | Garde-fous | Liste blanche, identité sans droits | JSON contrôlé en plus |
| L30 | `managed_token` | Sorte légère de `lyxal_secrets` | — |
| L31 | Mode strict | Base en mode strict | — |
| L32 | Boucles | Aucune boucle dans un connecteur | — |

## Checklist (`.agents/rules/lyxal_standards_and_checklist.md` §13)

* [ ] **Architecture** : responsabilités dans `lyxal_connect` et `lyxal_outbound` seulement ;
  aucune dépendance nouvelle entre modules ; aucun paquet AGPL ; métier en SurrealQL (déclarations
  lues par des fonctions pures), protocoles en Rust ; changement signalé pour `lyxal_runtime`.
* [ ] **Core** : primitives et moteur réutilisés (§10.1) ; entrées de chaque opération au format du
  Core ; aucun validateur réécrit ; besoins signalés (§10.3), non ajoutés.
* [ ] **SurrealQL** : fonctions publiques `fn::connect_*($params: object)`, `COMMENT`, moins de
  300 lignes, écriture vérifiée (`CONNECT_WRITE_FORBIDDEN`), banc sous identités ; une seule
  migration réécrite en place ; fonctions des connecteurs sous la liste blanche.
* [ ] **Rust** : `XxxParams` / `XxxResult` (§12), `store.call_fn`, aucun `panic!`, aucun secret
  exposé, aucun `raw_query()` métier, aucun `tokio::spawn` hors des workers et tâches.
* [ ] **Erreurs** : codes du §11 en master data `fr` / `en` ; aucune erreur silencieuse.
* [ ] **Événements** : `fn::event_publish` vérifié ; aucun consommateur connu.
* [ ] **Cryptographie** : aucune primitive nouvelle sans validation (§10.4).
* [ ] **Zéro dette** : format des connecteurs remplacé sans compatibilité ; six connecteurs
  convertis ; `ROADMAP.md` tenue ; ce plan supprimé une fois exécuté, avec
  `RECHERCHE_SOURCES.md` (ce qui reste vrai repris dans le `README.md` et `CONNECTORS.md`) ;
  `CATALOGUE_INVENTAIRE.md` gardé et mis à jour à chaque lot (état des connecteurs).
* [x] **Validation CTO** : décisions L33 à L46 et points du §15 (2026-12-01, selon les
  recommandations).
