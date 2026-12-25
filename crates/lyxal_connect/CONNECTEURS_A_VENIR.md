# Connecteurs à venir : lots P1 à P24, ajouts et accès

Liste ordonnée des services à connecter, établie le 2026-12-25 à la demande du CTO : les connecteurs que
tout le monde utilise, et ceux du marché français dans tous les secteurs. Une ligne est retirée quand son
connecteur est livré (décrit alors par le `README.md` et `CONNECTORS.md`). L'inventaire large reste
[`CATALOGUE_INVENTAIRE.md`](CATALOGUE_INVENTAIRE.md) ; le plan **par secteur d'activité** (22 sections de la NAF 2025, services manquants
aux lots ci-dessous, ordre des secteurs) est dans [`CONNECTEURS_PAR_SECTEUR.md`](CONNECTEURS_PAR_SECTEUR.md).

**Avant P1**, dans l'ordre :

1. **F5** : corrections tirées de la comparaison avec cinq projets d'automatisation (forme des réponses,
   listes tronquées, portées, jetons, webhooks en tableau, réponses compressées).
2. **F6** : corrections de Google et de Microsoft (liste vide rendue comme une panne, partage Drive, Business
   Profile, colonnes SharePoint, téléchargements OneDrive, pièces jointes, `If-Match` de Planner, plages
   Excel, lectures delta).
3. **Bacs à sable** : environnement de test, quand l'éditeur en a un, pour Qonto, Urssaf Tiers de
   prestation, Lucca, Factorial, Spendesk, HelloAsso, QuickBooks, Procore, Inqom, Fintecture, Alma,
   Ankorstore, Boxtal, Légifrance et INPI, qui ne parlent aujourd'hui qu'au vrai service.

**Méthode de chaque lot** : comparer aux projets cités les traitements faits avant l'appel et après la
réponse ; la documentation du service tranche ; tout s'écrit dans l'architecture Lyxal. Aucun essai réel
d'API n'a encore été fait pour ces services.

**Marques** : **[V]** vérifié (fichier téléchargé, page ouverte ou code du projet ouvert lu) ; **[S]** supposé (connaissance générale ou déduction, à confirmer avant d'écrire le connecteur). « op. » = opérations ; un nombre sans [S] vient d'un comptage du fichier, un nombre précédé de « ~ » d'un comptage de pages ou de citations. Les essais réels d'API n'ont été faits pour aucun service.

**Sources de présence** : n8n, AP (Activepieces), PD (Pipedream), AB (Airbyte), NG (Nango), Z (Zapier, avec rang de popularité : petit = plus utilisé), MK (Make). Les rangs Zapier et les listes Zapier et Make viennent de l'inventaire du dépôt ; ils n'ont pas été relus.

## 1. Présence dans les projets ouverts

| Projet | Commit lu | Noms distincts |
|---|---|---|
| n8n | 06cd637 | 533 (nœuds internes compris) |
| Activepieces | bc53407 | 808 |
| Pipedream | 0241cc94 | 3 382 |
| Airbyte (nouveau) | ab668d2 | 640, dont 529 avec un `manifest.yaml` lisible (adresse, authentification, pagination, flux) |
| Nango | 65fa432 | 1 931 |

- Réunion avec l'inventaire : 5 670 noms, avec quelques doublons d'écriture. 1 364 sont dans au moins deux des cinq projets, 427 dans trois, 106 dans quatre, 68 dans les cinq.
- Chez nous : 121 connecteurs réels, ceux du lot C12 a compris (Cal.com, Attio, PandaDoc, Bitly, SurveyMonkey), non reproposés.
- Manquants présents dans au moins 4 des 7 sources : **517**, ces 5 compris. Liste en annexe A.
- Présents dans les 7 sources et manquants : Salesforce, OpenAI, Xero, LinkedIn, Wufoo, Clockify, Customer.io, PagerDuty, Copper, Harvest, GitLab, Okta, Reddit.
- 179 services présents dans au moins deux projets ouverts manquaient à notre inventaire ; notables : Akeneo, TikTok Ads, Lightspeed Retail, Sage HR, Zoho Expense, Fleetio, Plaid, Pretix, Threads, Saleor, BigQuery.

**Limite importante** : ces projets couvrent mal la France. Sont absents des sources lues : Silae, Cegid, EBP, Libeo, Agicap, Swile, Edenred, Skello, Docage, Universign, Goodflag, Zelty, Zenchef, Hiboutik, Mondial Relay, Chronopost, Doctolib, Digiforma, Dendreo, Yuman, Dashdoc, Partoo, Mapotempo, Lengow, Innovorder. Pour eux, seule la documentation de l'éditeur fait foi.

**Ce que ces projets apportent en plus de la liste.** Airbyte montre l'authentification, la pagination et le découpage par date, mais seulement en lecture. n8n et Activepieces montrent les traitements avant et après l'appel, sur 10 à 80 opérations. Nango montre l'authentification et le renouvellement des jetons. Aucun ne remplace une description complète : ils servent de contre-preuve.

## 2. Usage en France : ce qui est chiffré et ce qui ne l'est pas

- **E-commerce** (baromètre Friends of Presta, mars 2026, 125 512 sites) : WooCommerce 47,4 %, Shopify 22,2 %, PrestaShop 19,3 %, Magento 1,2 %, WiziShop 1 %. PrestaShop est premier en chiffre d'affaires cumulé (7,96 Md€). Source : <https://www.ecommerce-nation.fr/barometre-cms-ecommerce-shopify-creations-prestashop-chiffre-affaires/>. **PrestaShop est donc le plus gros manque mesuré.**
- **Comptabilité** : pas de part de marché publique trouvée. Cegid (EBP racheté, Quadratus), Sage et Pennylane sont cités partout. L'étude chiffrée est payante (Xerfi, <https://www.xerfi.com/presentationetude/le-marche-des-logiciels-comptables_sae105>).
- **Immobilier** : Hektor (La Boîte Immo) revendique plus de 8 000 agences (chiffre de l'éditeur, <https://partenaires.unis-immo.fr/docs/hektor.pdf>). Aucune API publique vue pour Hektor, Netty (devenu Modelo Office) ni Périclès. Apimo a une page d'API (`apimo.com/api/webservice`).
- **Associations** : AssoConnect revendique 30 000 à 40 000 associations selon la page. Une API est annoncée, aucune référence technique trouvée. HelloAsso est déjà livré.
- **Paie, caisse, hôtel, formation, santé, automobile, agriculture, assurance** : recherches faites, aucun chiffre fiable trouvé. L'ordre s'y appuie sur la présence de l'éditeur français et sur l'existence d'une documentation : c'est un **jugement**, pas une mesure.

## 3. Lots proposés, dans l'ordre

Règle d'ordre : usage en France d'abord, puis popularité, à source technique vérifiée. Les lots P1 à P24 n'exigent pas d'ajout au format, **sauf** les cas notés dans la dernière colonne. « Description à écrire » = même méthode que WooCommerce et Freshdesk.

### Lot P1 — Logiciels libres et installés chez le client (besoin commun : adresse saisie `user_chosen`, déjà livrée avec WooCommerce)


| Service | Présence, rang Zapier | Secteur, pourquoi | Source technique | Authentification | Taille | Ce qui bloque |
|---|---|---|---|---|---|---|
| **PrestaShop** | 2/7 (AB MK) | E-commerce France : 19,3 % des boutiques et premier chiffre d'affaires cumulé (baromètre 2026) | [V] Airbyte `source-prestashop/manifest.yaml` (56 flux) ; doc de l'Admin API 9 `devdocs.prestashop-project.org/9/admin-api/` ; `PrestaShop/ps_apiresources` | [V] clé en Basic (webservice) ; client_credentials sur `/admin-api/access_token` (version 9) | [S] 60 à 120 op. | Écriture par le webservice = XML : lecture seule d'abord, écriture par l'Admin API 9 |
| **Dolibarr** | 3/7 (AB MK PD) | ERP libre français, TPE et associations | [V] `Dolibarr/dolibarr` `htdocs/api/index.php` et classes `api_*.class.php` ; Airbyte `source-dolibarr` (13 flux) ; Pipedream `components/dolibarr` (13) | [V] clé d'API en en-tête | [S] 150 à 300 op. | Description à écrire depuis les annotations PHP ; ou celle que sert une instance (à lancer chez nous) |
| **Odoo** | 5/7 (AP MK n8n NG PD) | ERP libre très présent en PME | [V] doc « External JSON-2 API » `odoo.com/documentation/19.0/developer/reference/external_api.html` ; Activepieces `odoo` (67 fichiers) ; n8n `nodes/Odoo/v1` | [V] clé en Bearer, en-tête `X-Odoo-Database` facultatif | [S] 15 à 40 op. génériques (rechercher, lire, créer, modifier) + modèles usuels | [V] Clé valable 3 mois au plus ; API absente des offres One App et Standard ; versions avant 19 en JSON-RPC (non retenues) |
| **Magento / Adobe Commerce** | 4/7 (AB MK n8n NG) | E-commerce ETI : 1,2 % des boutiques France | [V] référence `adobe-commerce.redoc.ly/2.4.9-admin/` qui offre le `swagger.json` en téléchargement (fichier non pris) ; n8n `nodes/Magento` | [S] jeton d'intégration en Bearer | [S] plusieurs centaines d'op., périmètre à fixer | Adresse exacte du fichier à relever |
| **WordPress** | 6/7 (AB AP MK n8n NG Z) Z111 | Premier CMS en France | [V] index des routes `public-api.wordpress.com/wp/v2/` (JSON) ; n8n `nodes/Wordpress` | [S] mot de passe d'application en Basic | [S] 60 à 100 op. | Envoi de médias (fichier binaire) reporté |


### Lot P2 — Vente, téléphonie, relation client


| Service | Présence, rang Zapier | Secteur, pourquoi | Source technique | Authentification | Taille | Ce qui bloque |
|---|---|---|---|---|---|---|
| **Salesforce** | 7/7 (AB AP MK n8n NG PD Z) Z30 | CRM, premier service manquant du classement | [V] n8n `nodes/Salesforce` ; Activepieces `salesforce` (126 fichiers) ; Pipedream `salesforce_rest_api` (81) ; OpenAPI seulement générée par organisation (bêta) | [S] OAuth 2.0 code, adresse d'instance rendue avec le jeton | [S] 40 à 80 op. (objets, SOQL, composite, bulk) | Description à écrire ; `instance_url` à lire dans la réponse du jeton (étiquettes de source `token` déjà offertes, à vérifier sur ce cas) |
| **Aircall** | 6/7 (AB AP MK NG PD Z) Z402 | Téléphonie, éditeur français | [V] `developers.aircall.io/api-references` (123 chemins distincts) ; Airbyte certifié (25 flux) ; Activepieces (15) ; Pipedream (14) | [V] Basic (clé, secret) ; OAuth 2.0 [S] | 123 chemins | Description à écrire |
| **Crisp** | 5/7 (AP MK NG PD Z) Z647 | Messagerie client, éditeur français | [V] bibliothèque officielle `crisp-im/node-crisp-api` ; Activepieces (11) ; Pipedream (9) | [S] identifiant et clé en Basic + en-tête `X-Crisp-Tier` | [S] 150 à 200 op. | Description à écrire |
| **noCRM.io** | 4/7 (MK NG PD Z) Z636 | CRM français | [V] `www.nocrm.io/en/api` (HTML, environ 107 appels cités) ; Airbyte `source-nocrm` (14 flux) | [V] clé, adresse `{sous-domaine}.nocrm.io` | ~100 op. | Description à écrire |
| **Folk** | 4/7 (AP MK NG Z) Z590 | CRM français | [V] `developer.folk.app/llms.txt` : 117 pages à bloc OpenAPI ; Activepieces (56) | [S] clé en Bearer | ~60 op. | — |
| **Close** | 4/7 (AP NG PD Z) Z105 | CRM de vente | [V] `developer.close.com/openapi.json` | [V] Basic ou Bearer | 308 op. | — |


### Lot P3 — Encaissement


| Service | Présence, rang Zapier | Secteur, pourquoi | Source technique | Authentification | Taille | Ce qui bloque |
|---|---|---|---|---|---|---|
| **GoCardless** | 3/7 (AB MK Z) Z302 | Prélèvement SEPA, très utilisé en France | [V] `docs.gocardless.com/openapi-schema-public.json` | [V] Bearer | 139 op. | — |
| **Mollie** | 5/7 (AP MK NG PD Z) Z693 | Paiement en ligne européen | [V] `docs.mollie.com/llms.txt` : 268 pages à bloc OpenAPI | [S] Bearer, OAuth 2.0 | ~130 op. | — |
| **PayPal** | 6/7 (AB MK n8n NG PD Z) Z169 | Paiement grand public | [V] `paypal/paypal-rest-api-specifications` (`openapi/*.json`, un fichier par API) | [V] client_credentials | 22 + 9 op. lues, total à faire | — |
| **PayPlug** | absent des sources | Paiement français (PME) | [V] `docs.payplug.com/api/apiref.html` (HTML) | [S] Bearer | [S] 20 à 30 op. | Description à écrire |
| **Stancer** | absent des sources | Paiement français (groupe Iliad) | [V] `docs.stancer.com/api/openapi.json` | [V] Basic ou Bearer | 78 op. | — |
| **Square** | 6/7 (AB AP MK NG PD Z) Z74 | Encaissement en magasin | [V] `square/connect-api-specification` `api.json` | [V] OAuth 2.0 | 332 op. | — |


### Lot P4 — Comptabilité et facturation


| Service | Présence, rang Zapier | Secteur, pourquoi | Source technique | Authentification | Taille | Ce qui bloque |
|---|---|---|---|---|---|---|
| **Chift** | 1/7 (AB) | API unique vers de nombreux logiciels de compta, caisse, hôtel et facturation européens : seule voie publique trouvée vers Sage 100 France | [V] `docs.chift.eu/api-reference/openapi.json` ; Airbyte `source-chift` | [V] jeton de session | 248 op. | Service payant : contrat du client ou de l'éditeur |
| **Sage Accounting** | 3/7 (AP PD Z) Z1165 | Compta en ligne Sage (n'est pas Sage 50 ni 100) | [V] `developer.sage.com/accounting/llms.txt` : pages à bloc OpenAPI 3.1 | [S] OAuth 2.0 code | [S] ~250 op. (839 pages sur plusieurs versions) | — |
| **MyUnisoft** | absent des sources | Compta des cabinets français | [V] collection Postman officielle, 167 requêtes ; portail `partners.api.myunisoft.fr` | [V] Bearer ; appels d'authentification cabinet puis utilisateur | 167 op. | Clé de partenaire pour s'en servir ; conversion Postman à écrire |
| **VosFactures** | 2/7 (MK PD) | Facturation TPE française | [V] `vosfactures/api` README officiel | [V] jeton, sous-domaine | [S] 40 à 60 op. | Description à écrire |
| **Xero** | 7/7 (AB AP MK n8n NG PD Z) Z78 | Compta, 7 sources sur 7 (usage France faible) | [V] `XeroAPI/Xero-OpenAPI` `xero_accounting.yaml` | [V] OAuth 2.0 ; en-tête `Xero-tenant-id` par appel [S] | 235 op. | — |
| **Sage Active** | absent des sources | Nouvelle offre cloud Sage en France | [V] documentation GraphQL `developer.sage.com/active/docs/latest/…` | [S] OAuth 2.0 | à mesurer | Schéma complet non trouvé en fichier |


### Lot P5 — Travail d'équipe et développement


| Service | Présence, rang Zapier | Secteur, pourquoi | Source technique | Authentification | Taille | Ce qui bloque |
|---|---|---|---|---|---|---|
| **Jira** | 5/7 (AB AP n8n NG PD) | Gestion de projet, support | [V] `developer.atlassian.com/cloud/jira/platform/swagger-v3.v3.json` | [S] Basic (adresse + jeton) ou OAuth 2.0 | [S] 500 à 600 op. | — |
| **Confluence** | 6/7 (AB AP MK n8n NG PD) | Documentation d'équipe | [V] `dac-static.atlassian.com/cloud/confluence/openapi-v2.v3.json` | [S] idem | 260 op. | — |
| **GitLab** | 7/7 (AB AP MK n8n NG PD Z) Z485 | Code, 7 sources sur 7, cloud ou installé | [V] `doc/api/openapi/openapi_v3.yaml` du dépôt GitLab | [V] jeton ou OAuth 2.0 | 1 984 op. (périmètre à fixer) | — |
| **Bitbucket** | 4/7 (MK n8n NG PD) | Code Atlassian | [V] `api.bitbucket.org/swagger.json` | [V] Basic, OAuth 2.0 | 298 op. | — |
| **Miro** | 4/7 (AB MK NG Z) Z686 | Tableau blanc | [V] `miroapp/api-clients` `spec.json` | [S] OAuth 2.0 | 197 op. | — |
| **Smartsheet** | 5/7 (AP MK NG PD Z) Z129 | Tableur de projet | [V] `developers.smartsheet.com/_bundle/api/smartsheet/openapi.json` | [V] Bearer, OAuth 2.0 | 189 op. | — |


### Lot P6 — Terrain, artisans et transport (BTP compris)


| Service | Présence, rang Zapier | Secteur, pourquoi | Source technique | Authentification | Taille | Ce qui bloque |
|---|---|---|---|---|---|---|
| **Kizeo Forms** | 4/7 (AP MK PD Z) Z1722 | Formulaires de chantier, français | [V] `forms.kizeo.com/rest/v3/swagger.json` ; Activepieces (18), Pipedream (7) | [V] clé dans Authorization | 44 op. | — |
| **Yuman** | absent des sources | Gestion de maintenance, français | [V] `api.yuman.io/v1/openapi` | [V] clé dans Authorization | 151 op. | — |
| **Synchroteam** | absent des sources | Planification d'interventions, français | [V] `api.synchroteam.com/` (HTML, ~106 appels cités) | [S] Basic | ~100 op. | Description à écrire |
| **Dashdoc** | absent des sources | Transport routier, français | [V] `api.dashdoc.com/files-static/api-documentation/v4.….json` | [V] jeton | 176 op. | Nom du fichier versionné (suivi) |
| **Mapotempo** | absent des sources | Optimisation de tournées, français | [V] `app.mapotempo.com/api/0.1/swagger_doc` | [V] clé | 211 op. | — |
| **Samsara** | 3/7 (NG PD Z) Z1679 | Suivi de flotte | [V] `developers.samsara.com` : 452 pages à bloc OpenAPI | [S] Bearer | ~250 op. | Présence France non mesurée |


### Lot P7 — Formation


| Service | Présence, rang Zapier | Secteur, pourquoi | Source technique | Authentification | Taille | Ce qui bloque |
|---|---|---|---|---|---|---|
| **Digiforma** | absent des sources | Organismes de formation, français | [V] adresse GraphQL `app.digiforma.com/api/v1/graphql` répond ; schéma non lu | [S] Bearer | à mesurer | Introspection sans compte non essayée ; jeton délivré par leur support |
| **Dendreo** | absent des sources | Organismes de formation, français | [V] `developers.dendreo.com` (HTML, ~262 appels cités) | [S] clé, sous-domaine | ~200 op. | Description à écrire |
| **Edusign** | 3/7 (MK PD Z) Z2881 | Émargement, français | [V] `developers.edusign.com/llms.txt` : 362 pages à bloc OpenAPI ; Pipedream (16) | [V] jeton (refus « no token ») | [S] ~300 op. | — |
| **360Learning** | absent des sources | Formation en entreprise, français | [V] `360learning.readme.io/reference/llms.txt` : 226 pages à bloc OpenAPI | [S] client_credentials | ~200 op. | — |
| **Moodle** | 3/7 (MK PD Z) Z2001 | Plateforme libre d'enseignement | [S] services web de l'instance ; doc officielle non lisible (403) | [S] jeton | à mesurer | Jeton passé en paramètre d'adresse [S] |


### Lot P8 — RH et recrutement


| Service | Présence, rang Zapier | Secteur, pourquoi | Source technique | Authentification | Taille | Ce qui bloque |
|---|---|---|---|---|---|---|
| **Welcome to the Jungle** | absent des sources | Recrutement, français | [V] `developers.welcomekit.co/llms.txt` (Markdown, sans bloc OpenAPI) | [S] jeton | [S] ~40 op. | Description à écrire |
| **Teamtailor** | 4/7 (AB MK NG Z) Z895 | Recrutement | [V] collection Postman officielle, 197 requêtes | [S] jeton, en-tête de version, corps JSON:API (déjà géré) | 197 op. | Conversion Postman |
| **Personio** | 4/7 (MK NG PD Z) Z552 | SIRH européen | [V] `personio/api-docs` `personio-personnel-data-api-oa3.yaml` | [S] appel de connexion | 29 op. (+ API v2) | — |
| **Hibob** | 4/7 (AB MK NG Z) Z496 | SIRH | [V] `apidocs.hibob.com/reference/llms.txt` : 322 pages à bloc OpenAPI | [S] Basic | ~250 op. | — |
| **Recruitee** | 4/7 (AB NG PD Z) Z426 | Recrutement | [V] pages à bloc OpenAPI (14 listées) | [S] Bearer | à mesurer | Liste des pages incomplète |
| **Workable** | 6/7 (AB AP MK n8n NG Z) Z837 | Recrutement | [V] 110 pages à bloc OpenAPI | [S] Bearer, sous-domaine | ~100 op. | — |


### Lot P9 — Hôtellerie et location saisonnière


| Service | Présence, rang Zapier | Secteur, pourquoi | Source technique | Authentification | Taille | Ce qui bloque |
|---|---|---|---|---|---|---|
| **Mews** | 2/7 (PD Z) Z579 | PMS hôtelier très présent en Europe | [V] `api.mews.com/Swagger/connector/swagger.json` ; Pipedream (30) | [S] deux jetons dans le corps de chaque appel | 225 op. | Secrets dans le corps : à vérifier contre notre format (voir ajout A1) |
| **Cloudbeds** | 5/7 (AB MK NG PD Z) Z547 | PMS | [V] `llms.txt` : 710 pages à bloc OpenAPI | [S] OAuth 2.0 ou clé | [S] 300+ op. | — |
| **Guesty** | 2/7 (MK Z) Z471 | Location saisonnière | [V] 391 pages à bloc OpenAPI | [S] client_credentials | ~350 op. | — |
| **Smoobu** | absent des sources | Location saisonnière | [V] `docs.smoobu.com` (HTML, ~41 appels) | [S] clé en en-tête | ~40 op. | Description à écrire |
| **Beds24** | absent des sources | Location saisonnière | [V] `api.beds24.com/v2/apiV2.yaml` | [S] jeton renouvelé par appel | 38 op. | — |
| **Hostaway** | 3/7 (MK PD Z) Z370 | Location saisonnière | [V] `api.hostaway.com/documentation` (HTML, ~137 appels) | [S] client_credentials | ~130 op. | Description à écrire |


### Lot P10 — Caisse et restauration


| Service | Présence, rang Zapier | Secteur, pourquoi | Source technique | Authentification | Taille | Ce qui bloque |
|---|---|---|---|---|---|---|
| **Lightspeed (X-Series)** | 2/7 (AB NG) | Caisse commerce | [V] `llms.txt` : 219 pages à bloc OpenAPI ; Airbyte `source-lightspeed-retail` (24 flux) | [S] OAuth 2.0 ou jeton, sous-domaine | ~200 op. | — |
| **Lightspeed Restaurant (K-Series)** | 1/7 (NG) | Caisse restaurant, plusieurs milliers de clients en France (éditeur) | [V] `api-portal.lsk.lightspeed.app/llms.txt` | [S] OAuth 2.0 | à mesurer | Pas de bloc OpenAPI dans la page lue |
| **Innovorder** | absent des sources | Caisse restaurant, français | [V] `developers.innovorder.io/llms-full.txt` | [V] Bearer ou X-API-Key selon les appels | [S] ~400 op. (528 chemins cités) | Description à écrire |
| **HubRise** | 1/7 (NG) | Relie caisses françaises et plateformes de livraison | [V] `hubrise.com/developers/api/…` (HTML) | [S] OAuth 2.0, jeton en en-tête | [S] ~60 op. | Description à écrire |
| **TheFork** | absent des sources | Réservation de restaurant | [V] `docs.thefork.io/B2B-API/` | [S] client_credentials | à mesurer | Accès partenaire probable |


### Lot P11 — Expédition et places de marché


| Service | Présence, rang Zapier | Secteur, pourquoi | Source technique | Authentification | Taille | Ce qui bloque |
|---|---|---|---|---|---|---|
| **Colissimo** | absent des sources | Premier réseau colis en France | [V] `colissimo.fr/doc-colissimo/yaml/fr` (Swagger 2.0) — était classé « compte nécessaire » | [S] identifiants dans le corps ou clé | 16 op. | Réponse d'étiquette en plusieurs parties [S] |
| **Shippo** | 5/7 (AB AP MK NG Z) Z406 | Multi-transporteurs | [V] `docs.goshippo.com/spec/shippoapi/public-api.yaml` | [S] jeton « ShippoToken » | 72 op. | — |
| **UPS** | 1/7 (PD) | Transporteur | [V] `UPS-API/api-documentation` (un YAML par API) | [S] client_credentials | [S] ~40 op. | YAML à tabulations, à convertir |
| **Lengow** | absent des sources | Flux marchands, français | [V] `docs.lengow.io` (HTML 245 Ko) | [S] appel de connexion | à mesurer | Description à écrire |
| **Back Market** | 1/7 (NG) | Reconditionné, français | [V] `api.backmarket.dev/bundled_openapi.yaml` | [V] Basic, Bearer | 42 op. | — |
| **eBay** | 4/7 (MK NG PD Z) Z233 | Place de marché | [V] un fichier OpenAPI par API (`sell_fulfillment_v1_oas3.json` : 15 op.) | [S] OAuth 2.0 | [S] ~200 op. | — |


### Lot P12 — SMS et marketing français


| Service | Présence, rang Zapier | Secteur, pourquoi | Source technique | Authentification | Taille | Ce qui bloque |
|---|---|---|---|---|---|---|
| **smsmode** | 2/7 (AP Z) Z2884 | SMS, français | [V] `dev.smsmode.com/sms/openapi/rest-sms.yml` et `/commons/openapi/rest-commons.yml` | [S] clé `X-Api-Key` | 12 + 19 op. | — |
| **Octopush** | 3/7 (AP PD Z) Z2563 | SMS, français | [V] `dev.octopush.com` (HTML) | [S] deux en-têtes (login, clé) | [S] ~25 op. | Description à écrire |
| **Systeme.io** | 4/7 (AP MK PD Z) Z124 | Tunnel de vente, fondateur français | [V] `developer.systeme.io/llms.txt` : 196 pages à bloc OpenAPI | [S] clé `X-API-Key` | ~100 op. | — |
| **Batch** | absent des sources | Push et CRM mobile, français | [V] `doc.batch.com/developer/api/llms.txt` : 97 pages (sans bloc OpenAPI) | [S] clé + jeton d'application | [S] ~50 op. | Description à écrire |
| **La Growth Machine** | 4/7 (MK NG PD Z) Z926 | Prospection, français | [V] `developers.lagrowthmachine.com/llms-full.txt` | [S] clé | ~65 op. | Clé en paramètre d'adresse possible [S] |
| **Customer.io** | 7/7 (AB AP MK n8n NG PD Z) Z250 | Marketing automatisé, 7 sources sur 7 | [V] `docs.customer.io/openapi.json` (2,5 Mo) | [S] Bearer | 279 op. | — |


### Lot P13 — Visibilité, avis et réseaux sociaux sans agrément lourd


| Service | Présence, rang Zapier | Secteur, pourquoi | Source technique | Authentification | Taille | Ce qui bloque |
|---|---|---|---|---|---|---|
| **Partoo** | absent des sources | Présence locale et avis, français | [V] `developers.partoo.co/assets/openapi/openapi-bundled.yaml` | [V] `x-APIKey` | 168 op. | — |
| **Avis Vérifiés (Skeepers)** | absent des sources | Avis clients, français | [V] fichier OpenAPI 3.1 du site `developers.skeepers.io` | [V] client_credentials | 6 op. | — |
| **Trustpilot** | 5/7 (AB MK NG PD Z) Z287 | Avis | [S] site de doc injoignable d'ici ; Airbyte `source-trustpilot` | [S] clé, OAuth 2.0 | à mesurer | Doc à relire |
| **Pinterest** | 6/7 (AB AP MK NG PD Z) Z382 | Réseau social | [V] `pinterest/api-description` v5 | [S] OAuth 2.0 | 324 op. | — |
| **Buffer** | 4/7 (AP MK NG Z) Z88 | Publication sur plusieurs réseaux | [V] référence GraphQL `developers.buffer.com/reference.md` | [S] Bearer | [S] ~30 op. | Schéma à reconstituer |
| **Mention** | 1/7 (AB) | Veille, français | [V] Airbyte `source-mention/manifest.yaml` (10 flux) | [V] Bearer | ~10 lectures | Pas de doc publique lue : lectures seules |


### Lot P14 — Signature et documents


| Service | Présence, rang Zapier | Secteur, pourquoi | Source technique | Authentification | Taille | Ce qui bloque |
|---|---|---|---|---|---|---|
| **Docusign** | 5/7 (AP MK NG PD Z) Z104 | Signature la plus répandue | [V] `docusign/OpenAPI-Specifications` `esignature.rest.swagger-v2.1.json` | [S] OAuth 2.0, adresse de compte rendue après connexion | 414 op. | Compte et adresse à lire par un second appel |
| **Dropbox Sign** | 5/7 (AB MK NG PD Z) Z691 | Signature | [V] `hellosign/hellosign-openapi` | [V] Basic, OAuth 2.0 [S] | 83 op. | Fichiers par adresse seulement avant l'ajout A2 |
| **Goodflag (ex-Lex Persona)** | absent des sources | Signature qualifiée, français | [V] `docs.goodflag.com/…/llms.txt` | [S] Bearer, adresse du client | à mesurer | OpenAPI annoncée mais non servie ; envoi de fichier (A2) |
| **Universign** | absent des sources | Signature, français | [V] `apps.universign.com/docs/api` | [S] Bearer | [S] ~40 op. | Description à écrire ; envoi de fichier (A2) |
| **DocuSeal** | 5/7 (AB MK NG PD Z) Z756 | Signature libre | [V] Airbyte `source-docuseal` ; doc officielle non lue | [S] `X-Auth-Token` | [S] ~25 op. | Source à confirmer |
| **PDFMonkey** | 5/7 (AP MK NG PD Z) Z367 | Génération de PDF, français | [V] Activepieces, Pipedream ; doc officielle en HTML | [S] Bearer | [S] ~20 op. | Description à écrire |


### Lot P15 — Paiement, suite


| Service | Présence, rang Zapier | Secteur, pourquoi | Source technique | Authentification | Taille | Ce qui bloque |
|---|---|---|---|---|---|---|
| **HiPay** | absent des sources | Paiement, français | [V] `docs.hipay.com/llms.txt` : 78 pages à bloc OpenAPI | [S] Basic | ~70 op. | — |
| **Lemonway** | absent des sources | Paiement des places de marché, français | [V] `documentation.lemonway.com/llms.txt` : 124 pages à bloc OpenAPI | [S] client_credentials | ~110 op. | — |
| **Worldline Direct** | absent des sources | Banques et commerce en France | [V] contrat public `…/v1/public-contract-definition.yaml` | [S] signature HMAC propre de chaque requête | 66 op. | Schéma de signature à ajouter |
| **Adyen** | 3/7 (MK NG PD) | Paiement grands comptes | [V] `Adyen/adyen-openapi` (un fichier par API) | [S] `X-API-Key`, adresse propre en production | 28 op. (Checkout) | — |
| **Powens** | absent des sources | Agrégation bancaire, français | [V] `docs.powens.com/api-reference/llms.txt` (sans bloc OpenAPI) | [S] jeton d'utilisateur, domaine client | [S] ~100 op. | Description à écrire |
| **Paddle** | 6/7 (AB AP MK n8n NG PD) | Vente de logiciels | [V] `PaddleHQ/paddle-openapi` | [S] Bearer | 126 op. | — |


### Lot P16 — Temps et projets


| Service | Présence, rang Zapier | Secteur, pourquoi | Source technique | Authentification | Taille | Ce qui bloque |
|---|---|---|---|---|---|---|
| **Clockify** | 7/7 (AB AP MK n8n NG PD Z) Z246 | Temps, 7 sources sur 7 | [V] `docs.clockify.me/openapi.json` | [V] `X-Api-Key` | 175 op. | — |
| **Basecamp** | 4/7 (AB NG PD Z) Z179 | Projets | [V] `basecamp/basecamp-sdk` `openapi.json` | [S] OAuth 2.0, compte dans le chemin | 339 op. | — |
| **Wrike** | 6/7 (AB AP MK NG PD Z) Z453 | Projets | [V] 248 pages à bloc OpenAPI | [S] OAuth 2.0, hôte rendu avec le jeton | ~200 op. | — |
| **Teamwork** | 6/7 (AB AP MK NG PD Z) Z359 | Projets | [V] `apidocs.teamwork.com` (HTML, une page par opération) | [S] OAuth 2.0 ou Basic | à mesurer | Extraction à écrire |
| **Toggl** | 5/7 (AB MK n8n NG PD) | Temps | [V] n8n, Airbyte `source-toggl` ; `engineering.toggl.com/docs` | [S] Basic | [S] ~150 op. | Fichier OpenAPI non trouvé |


### Lot P17 — Suite Zoho (application OAuth commune avec Zoho CRM)


| Service | Présence, rang Zapier | Secteur, pourquoi | Source technique | Authentification | Taille | Ce qui bloque |
|---|---|---|---|---|---|---|
| **Zoho Books** | 6/7 (AB AP MK NG PD Z) Z244 | Compta | [V] `zoho.com/books/api/v3/openapi-all.zip` (45 fichiers) | [S] OAuth 2.0 Zoho déjà livré | ~890 op. | — |
| **Zoho Invoice** | 6/7 (AB AP MK NG PD Z) Z398 | Facturation | [V] `zoho.com/invoice/api/v3/openapi-all.zip` | idem | ~270 op. | — |
| **Zoho Inventory** | 5/7 (AB MK NG PD Z) Z866 | Stock | [V] `zoho.com/inventory/api/v1/openapi-all.zip` | idem | ~590 op. | — |
| **Zoho Expense** | 2/7 (AB PD) | Notes de frais | [V] `zoho.com/expense/api/v1/openapi-all.zip` | idem | ~150 op. | — |
| **Zoho Billing** | 1/7 (AB) | Abonnements | [V] `zoho.com/billing/api/v1/openapi-all.zip` | idem | ~280 op. | — |
| **Zoho Desk** | 6/7 (AB AP MK NG PD Z) Z320 | Support | [S] fichier non trouvé ; Airbyte, Activepieces | idem | à mesurer | Doc à relire |


### Lot P18 — Support et relation client internationaux


| Service | Présence, rang Zapier | Secteur, pourquoi | Source technique | Authentification | Taille | Ce qui bloque |
|---|---|---|---|---|---|---|
| **Gorgias** | 6/7 (AB AP MK NG PD Z) Z744 | Support e-commerce, éditeur franco-américain | [V] `developers.gorgias.com/llms.txt` : pages à bloc OpenAPI (167 liens) | [S] Basic, sous-domaine | ~110 op. | — |
| **Help Scout** | 6/7 (AB AP MK n8n PD Z) Z289 | Support | [V] `developer.helpscout.com/llms.txt` | [S] OAuth 2.0 | [S] ~120 op. | Description à écrire |
| **Kommo** | 5/7 (AP MK NG PD Z) Z198 | CRM par messagerie | [V] `developers.kommo.com/llms.txt` : pages à bloc OpenAPI (296 liens) | [S] OAuth 2.0, sous-domaine | ~150 op. | — |
| **Copper** | 7/7 (AB AP MK n8n NG PD Z) Z277 | CRM, 7 sources sur 7 | [V] n8n `nodes/Copper` ; Airbyte (4 flux) ; `developer.copper.com` | [S] trois en-têtes (`composite_key` devrait suffire) | [S] ~80 op. | À vérifier : une partie est une adresse e-mail non secrète |
| **Freshsales** | 6/7 (AB AP MK n8n NG PD) | CRM Freshworks | [V] doc HTML ; Airbyte | [S] jeton, adresse saisie, comme Freshdesk | [S] ~80 op. | Description à écrire |
| **RingCentral** | 6/7 (AB AP MK NG PD Z) Z123 | Téléphonie | [V] `netstorage.ringcentral.com/…/rc-platform.yml` | [S] OAuth 2.0 | 487 op. | — |


### Lot P19 — Logiciels installés chez le client, suite


| Service | Présence, rang Zapier | Secteur, pourquoi | Source technique | Authentification | Taille | Ce qui bloque |
|---|---|---|---|---|---|---|
| **Mattermost** | 6/7 (AP MK n8n NG PD Z) Z825 | Messagerie libre, secteur public français | [V] `mattermost/mattermost` `api/v4/source/` (morceaux à réunir) | [S] Bearer | [S] ~500 op. | — |
| **GLPI** | absent des sources | Parc et support, libre, d'origine française | [V] `glpi-project/glpi` `apirest.md` | [V] jeton + ouverture de session | ~25 op. génériques | Description à écrire |
| **Nextcloud** | 3/7 (MK n8n PD) | Fichiers, administrations | [V] `nextcloud/server` `openapi.json` | [V] Basic ou Bearer | 303 op. | Fichiers eux-mêmes en WebDAV (hors format) |
| **NocoDB** | 6/7 (AP MK n8n NG PD Z) Z2292 | Base sans code | [V] `swagger-v3.json` | [S] `xc-token` | 117 op. | — |
| **Discourse** | 6/7 (AP MK n8n NG PD Z) Z1177 | Forum | [V] `docs.discourse.org/openapi.json` | [S] deux en-têtes | 95 op. | — |
| **Metabase** | 6/7 (AB AP MK n8n NG PD) | Tableaux de bord | [V] `metabase.com/docs/latest/api.json` | [S] `x-api-key` | 730 op. (périmètre à fixer) | — |


### Lot P20 — E-mail et marketing, suite


| Service | Présence, rang Zapier | Secteur, pourquoi | Source technique | Authentification | Taille | Ce qui bloque |
|---|---|---|---|---|---|---|
| **GetResponse** | 5/7 (AP MK n8n PD Z) Z217 | Emailing | [V] `apireference.getresponse.com/open-api.json` | [V] `X-Auth-Token`, OAuth 2.0 | 221 op. | — |
| **Resend** | 5/7 (AP MK NG PD Z) Z384 | E-mail transactionnel | [V] `resend/resend-openapi` | [S] Bearer | 150 op. | — |
| **Postmark** | 6/7 (AB AP MK n8n NG PD) | E-mail transactionnel | [V] `postmarkapp.com/swagger/server.yml` | [S] en-tête de serveur | 43 op. | — |
| **Constant Contact** | 5/7 (AP MK NG PD Z) Z98 | Emailing | [V] référence HTML ; fichier non trouvé | [S] OAuth 2.0 | à mesurer | Source à trouver |
| **MailerSend** | 5/7 (AB MK NG PD Z) Z890 | E-mail et SMS | [V] `developers.mailersend.com/llms.txt` | [S] Bearer | [S] ~100 op. | Description à écrire |
| **Canva** | 5/7 (AP MK NG PD Z) Z413 | Visuels | [V] `canva.dev/sources/connect/api/latest/api.yml` | [S] OAuth 2.0 PKCE | 71 op. | Envoi de fichier (A2) |


### Lot P21 — Informatique et hébergement


| Service | Présence, rang Zapier | Secteur, pourquoi | Source technique | Authentification | Taille | Ce qui bloque |
|---|---|---|---|---|---|---|
| **Okta** | 7/7 (AB AP MK n8n NG PD Z) Z946 | Identités | [V] `okta-management-openapi-spec` | [S] jeton « SSWS », sous-domaine | 726 op. | — |
| **PagerDuty** | 7/7 (AB AP MK n8n NG PD Z) Z275 | Alertes | [V] `PagerDuty/api-schema` | [S] en-tête à gabarit | 477 op. | — |
| **Clever Cloud** | absent des sources | Hébergeur français | [V] `api.clever-cloud.com/openapi.json` | [V] Bearer (OAuth 1.0a n'est plus la seule voie) | 407 op. | — |
| **Datadog** | 6/7 (AB AP MK NG PD Z) Z1467 | Supervision | [V] `datadog-api-client-python` schémas v1 | [S] deux en-têtes, région | à compter | — |
| **Sentry** | 4/7 (AB MK NG PD) | Erreurs applicatives | [V] `getsentry/sentry-api-schema` | [S] Bearer | à compter | — |
| **Netlify** | 6/7 (AP MK n8n NG PD Z) Z95 | Sites | [V] `netlify/open-api` | [S] OAuth 2.0 | 190 op. | — |


### Lot P22 — IA et lecture de documents


| Service | Présence, rang Zapier | Secteur, pourquoi | Source technique | Authentification | Taille | Ce qui bloque |
|---|---|---|---|---|---|---|
| **Mistral AI** | 6/7 (AP MK n8n NG PD Z) Z2023 | IA, français | [V] `docs.mistral.ai/openapi.yaml` | [V] Bearer | 376 op. | Réponses en flux et envois de fichier exclus |
| **OpenAI** | 7/7 (AB AP MK n8n NG PD Z) Z48 | IA, 2e service manquant du classement | [V] `openai/openai-openapi` `openapi.yaml` | [V] Bearer | 437 op. | idem |
| **Anthropic Claude** | 5/7 (AP MK NG PD Z) Z89 | IA | [V] `platform.claude.com/llms.txt` (fichier OpenAPI non cherché) | [S] `x-api-key` + en-tête de version | [S] ~40 op. | idem |
| **Mindee** | 4/7 (AP MK n8n PD) | Lecture de factures, français | [V] `api-v2.mindee.net/openapi.json` | [V] clé dans Authorization | 21 op. | Envoi de fichier (A2) |
| **DeepL** | 6/7 (AP MK n8n NG PD Z) Z2918 | Traduction | [V] `DeepLcom/openapi` | [S] « DeepL-Auth-Key » | 66 op. | Traduction de fichier (A2) |
| **Dust** | 5/7 (AB AP MK PD Z) Z1281 | Agents IA, français | [V] Airbyte, Activepieces, Pipedream | [S] Bearer | [S] ~30 op. | Source à confirmer |


### Lot P23 — Commerce international et événementiel


| Service | Présence, rang Zapier | Secteur, pourquoi | Source technique | Authentification | Taille | Ce qui bloque |
|---|---|---|---|---|---|---|
| **Akeneo** | 2/7 (AB PD) | Référentiel produits, français | [V] `akeneo/pim-api-docs` (Swagger en morceaux) | [S] OAuth 2.0 par mot de passe (moyen `session`) | [S] ~150 op. | — |
| **Amazon Seller** | 2/7 (NG PD) | Place de marché | [V] `amzn/selling-partner-api-models` (un fichier par API) | [S] jeton dans `x-amz-access-token` | [S] ~200 op. | Agrément développeur Amazon |
| **Etsy** | 3/7 (MK NG PD) | Place de marché artisans | [V] `etsy.com/openapi/generated/oas/3.0.0.json` | [S] OAuth 2.0 PKCE + clé | 108 op. | Validation de l'application |
| **Wix** | 4/7 (MK NG PD Z) Z67 | Sites et boutiques | [V] `dev.wix.com/docs/llms.txt` | [S] clé ou OAuth 2.0 | à mesurer | Extraction à écrire |
| **Eventbrite** | 6/7 (AB MK n8n NG PD Z) Z113 | Billetterie | [V] `eventbrite.com/platform/api` (HTML) | [S] Bearer | [S] ~100 op. | Description à écrire |
| **Pretix** | 2/7 (AB PD) | Billetterie libre | [V] `docs.pretix.eu/dev/api/` | [S] « Token » | [S] ~150 op. | Description à écrire |


### Lot P24 — Grands comptes et Microsoft hors Graph


| Service | Présence, rang Zapier | Secteur, pourquoi | Source technique | Authentification | Taille | Ce qui bloque |
|---|---|---|---|---|---|---|
| **Power BI** | 5/7 (AP MK NG PD Z) Z2075 | Tableaux de bord | [V] `microsoft/PowerBI-CSharp` `swagger.json` | [S] application Microsoft déjà livrée | 287 op. | — |
| **Azure DevOps** | 5/7 (AP MK NG PD Z) Z548 | Développement | [V] `MicrosoftDocs/vsts-rest-api-specs` (un fichier par domaine ; `core` : 19 op.) | [V] Basic, OAuth 2.0 | [S] plusieurs centaines | — |
| **Dynamics 365 Business Central** | 3/7 (AP MK Z) Z1869 | ERP PME, présent en France | [S] fichier attendu introuvable à l'adresse essayée | [S] application Microsoft | [S] ~200 op. | Source à trouver |
| **ServiceNow** | 6/7 (AP MK n8n NG PD Z) Z1141 | Support grands comptes | [V] n8n, Activepieces, Pipedream | [S] Basic ou OAuth 2.0, sous-domaine | [S] ~30 op. génériques | Description à écrire |
| **NetSuite** | 6/7 (AB AP MK NG PD Z) Z356 | ERP | [S] navigateur d'API non lu | [S] OAuth 2.0 (OAuth 1.0a exclu) | à mesurer | Par compte |
## 4. Lots qui demandent un ajout chez nous, groupés par ajout

Ordre conseillé : A2 et A5 d'abord, car ils débloquent le plus. Chaque ajout relève d'un plan validé par le CTO.

| Ajout | Débloque | Preuve du besoin |
|---|---|---|
| **A1** — valeur de la configuration posée dans un en-tête ; secret posé dans le corps | Harvest (`Harvest-Account-Id`), Copper si `composite_key` ne suffit pas, Mews (deux jetons dans le corps) | `ROADMAP.md` ; Airbyte `source-harvest`, `source-copper` ; corps de Mews [S] |
| **A2** — envoi de fichier en plusieurs parties, fichiers de plus de 4 Mio, GET à corps | Docage (1 152 op., `api.docage.com/openapi/v2-fr.json`), Universign, Goodflag, Dropbox Sign complet, Mindee, Canva, DeepL fichiers, médias WordPress ; complète aussi des connecteurs livrés (Sellsy, Factorial, Procore, Evoliz) | `ROADMAP.md`, descriptions lues |
| **A3** — page suivante lue dans des en-têtes de réponse | Fieldwire (`X-Has-More`), OVHcloud API v2 | `ROADMAP.md` ; `developers.fieldwire.com/llms.txt` |
| **A4** — secret dans le chemin de l'adresse | Telegram (rang Zapier 57, 6 sources sur 7) | description non officielle `PaulSonOfLars/telegram-bot-api-spec` `api.json` ; n8n, Activepieces (48) |
| **A5** — réseaux sociaux : identifiant rendu dans un en-tête, en-tête de version, jeton de page tiré du jeton d'utilisateur | LinkedIn (7 sources sur 7), Facebook Pages (rang 60), Instagram (80), Facebook Lead Ads (rang 14), Meta Ads, TikTok | `ROADMAP.md` pour LinkedIn ; jeton de page [S]. Agrément de l'éditeur aussi nécessaire (§5) |
| **A6** — corps et réponses XML, SOAP | Mondial Relay (API 2 en XML sur HTTP, recherche de point relais encore en SOAP), Chronopost, écriture PrestaShop avant la version 9, Amazon S3 | PDF Mondial Relay `storage.mondialrelay.fr/Présentation des WebServices V1.2-1.pdf` (lu par la recherche web) ; Chronopost non vérifié. Contournement déjà livré : Sendcloud et Boxtal |
| **A7** — variantes de signature des webhooks (date ISO, corps + date, corps + adresse, HMAC-SHA512, ECDSA, PBKDF2) | déclencheurs de connecteurs livrés : Zendesk, Webflow, Klaviyo, BambooHR, Trello, SendGrid, Weezevent | `ROADMAP.md`. Les trois dernières variantes relèvent de `lyxal_crypto` |
| **A8** — signature HMAC propre de chaque requête | Worldline Direct, ancienne API d'OVHcloud, Outscale | schéma Worldline [S]. Besoin `lyxal_crypto` à étudier |
| **A9** — conversion de collections Postman | MyUnisoft (167 requêtes), Teamtailor (197) | collections lues. Outil de génération seulement |

**Hors du modèle HTTP, décision à part** : bases de données (PostgreSQL, MySQL, SQL Server, MongoDB), SFTP / FTP, IMAP et SMTP génériques. Elles sont très utilisées dans n8n et demandées par les ETI (export Sage ou EBP par fichier), mais relèvent d'autres briques que `lyxal_connect`.

## 5. Accès à demander par le CTO

Par ordre d'intérêt. Les adresses exactes, le message à copier et le suivi de chaque demande sont au §7.H de
[`PLAN_ESSAIS_REELS.md`](../../docs/14-roadmap/PLAN_ESSAIS_REELS.md).

| Éditeur | Demande, en une phrase | Constat |
|---|---|---|
| Cegid | Compte développeur et clé d'essai Loop, puis Quadra, Flow et Talentsoft | [V] `developers.cegid.com` : API Loop documentée ; clé standard gratuite créée par le cabinet, clé d'abonnement donnée par un contact Cegid |
| EBP (groupe Cegid) | Compte sur le portail développeur | [V] `developpeurs.ebp.com` répond, liste des API vide sans connexion |
| Sage France | Contrat partenaire pour Sage 100 et Sage 50 | Sage 100 passe par une bibliothèque Windows (« Objets Métiers ») selon Chift et le forum Sage ; aucune API web publique trouvée |
| Silae | Convention partenaire et environnement d'essai | Documentation derrière connexion |
| AFNOR | Fichiers associés à la norme XP Z12-013 | Le texte se lit gratuitement en ligne ; les fichiers associés s'achètent. Un seul connecteur générique servirait toutes les plateformes agréées |
| Tiime | Inscription à la bêta | [V] réservée aux cabinets inscrits ; 10 pages publiques |
| Iopole (bac à sable en libre inscription), Docoon, Esker, Generix, Libeo, iPaidThat | Accès partenaire facturation électronique | Pas de description lisible ; Iopole a une documentation courte |
| MyUnisoft | Clé de partenaire | [V] la description suffit pour écrire, pas pour essayer |
| Doctolib | Agrément « Partner API » | [V] documentation `partner-api.doctolib.com`, réservée aux partenaires approuvés |
| La Poste (portail développeurs), France Travail, Météo-France | Compte gratuit | Descriptions servies à un compte |
| Swile, Edenred, Skello, Combo, Eurecia, Nibelis, Kelio | Accès partenaire RH et titres-restaurant | Injoignable d'ici ou derrière connexion |
| Agicap, Mangopay, Lyra, Monext, Shine | Accès développeur | Mangopay : fichier refusé sans connexion [V] |
| Zelty, Zenchef, L'Addition, Hiboutik, Cashpad, TheFork | Accès partenaire caisse et réservation | Hiboutik : vraie description servie par compte [V] |
| Mirakl, Cdiscount (Octopia), leboncoin, ManoMano | Accès partenaire place de marché | Descriptions non servies ou injoignables |
| Hektor (La Boîte Immo), Modelo / Netty, Périclès, Apimo | Accès passerelle immobilier | Seul Apimo a une page publique |
| Pappers | Clé d'essai | Refus depuis cet environnement (403) |
| PlanRadar, Finalcad, Archireport, Praxedo, Extrabat, Batappli, Obat, Tolteck, Graneet | Accès partenaire BTP | Rien de public trouvé, sauf la page d'aide de PlanRadar |
| Diabolocom, Sarbacane, Plezi, Kaspr, Axeptio | Documentation d'API | Injoignable ou derrière connexion |
| LinkedIn, Meta, TikTok, Amazon | Validation de l'application Lyxal | Nécessaire même avec le format prêt [S] |
| Urssaf (tierce déclaration), net-entreprises (DSN, DPAE) | Habilitation | Plan propre déjà prévu |

## 6. Services reportés dans `ROADMAP.md` : verdict

| Verdict | Services | Preuve |
|---|---|---|
| **Faisable maintenant** (description lisible trouvée depuis) | Stancer, HiPay, Lemonway, Colissimo, Clever Cloud, Mattermost, Okta, Discourse, NocoDB, 5 services Zoho | adresses en partie 3 |
| **Faisable maintenant** (adresse saisie depuis WooCommerce) | Dolibarr, PrestaShop, Odoo, Magento, WordPress | partie 3, lot P1 |
| **Faisable en écrivant la description** (documentation HTML ou Markdown précise) | Aircall, Crisp, noCRM.io, PayPlug, VosFactures, Copper, Welcome to the Jungle, Powens, Batch, Universign, Goodflag, Lightspeed, Salesforce, Mention (lectures) | partie 3 |
| **Faisable, intérêt à décider** | Societe.com (référence HTML de 1 Mo, API payante), Didomi (`api.didomi.io/docs`, description inexacte à corriger à la main) | vérifié |
| **Petit ajout nécessaire** | Telegram (A4), Harvest (A1), Fieldwire (A3), Docage (A2), LinkedIn (A5), Mondial Relay et Chronopost (A6), Outscale (A8) | partie 4 |
| **Description prête, essai avec accès** | MyUnisoft (A9 + clé) | collection Postman |
| **Accès de l'éditeur nécessaire** | Cegid, EBP, Sage 50 et 100, Silae, Tiime, Iopole, Libeo, Esker, Generix, Docoon, iPaidThat, Edenred, Swile, Combo, Skello, Mangopay, Lyra, Monext, Shine, Agicap, Mirakl, Cdiscount, leboncoin, Hiboutik, Zelty, Zenchef, PlanRadar, Finalcad, Archireport, Divalto, Diabolocom, Sarbacane, Plezi, Kaspr, Pappers, La Poste (hors Colissimo), France Travail, Météo-France, Urssaf, XP Z12-013, autres API de Chorus Pro | partie 5 |
| **Rien de neuf trouvé ou non réexaminé en détail** | Expensya, N2F, WiziShop, Oodrive Sign, Contralia, Axeptio, Gandi (HTML), IONOS (401), Sitadel, Gels des avoirs | — |
| **Écarté, inchangé** | Treezor (certificat client), DSN et DPAE (plan propre) | `ROADMAP.md` |

## 7. Où s'arrête l'utile

**À couvrir, en deuxième vague**, lots à composer après P24 dès qu'une source est vérifiée. Aucune source n'a été contrôlée pour cette liste :
- Marketing et vente : Manychat, Keap, Drip, Omnisend, Campaign Monitor, Instantly, Apollo, Reply.io, Salesloft, Outreach, Gong, Zendesk Sell, Capsule, Insightly, Mautic, Mixpanel, Amplitude, Segment, Iterable, Braze.
- Formulaires, contenu et événements : Wufoo, Gravity Forms, Formstack, Paperform, Ghost, Contentful, Bubble, Softr, Luma, Vimeo, Thinkific, Circle.
- Gestion : FreshBooks, FreeAgent, Holded, bexio, Moneybird, Invoice Ninja, Quaderno, Recurly, ChartMogul, Sage Intacct, Brex, Expensify.
- RH et terrain : Deputy, Greenhouse, Ashby, Lever, Deel, Connecteam, Jobber, 7shifts, SmartRecruiters (`llms.txt` vu), Flatchr (français, documentation à relire).
- Commerce : BigCommerce, Squarespace, Loyverse, ShipStation, DHL, FedEx, Vinted Pro (documentation vue), Recharge.
- Téléphonie : Telnyx, 3CX (OpenAPI de 606 op. vue), CallRail, JustCall, Dialpad, CloudTalk, Vonage.
- Données : BigQuery, Snowflake, Databricks, Supabase, Tableau, Looker.
- Publics français : API Association (DJEPVA), vue par recherche seulement.

**À ne pas faire d'avance :**
1. **Services présents dans une seule source** : 5 670 noms au total, mais seulement 1 364 dans deux projets ou plus. Le reste est surtout du nord-américain de niche, des doublons ou des services disparus. Le connecteur `http`, le connecteur `webhook` et la publication à chaud d'un paquet couvrent la demande au cas par cas.
2. **Assistants et enrobages d'IA de courte durée** (dizaines de noms dans Activepieces) : garder les fournisseurs de modèles et la lecture de documents.
3. **Logiciels sans API** (nombreux outils BTP, médicaux, automobiles et agricoles français) : aucun connecteur possible sans accord. Passer par import de fichier, ou par un agrégateur comme Chift.
4. **Doublons d'un agrégateur livré** : les transporteurs de Sendcloud et Boxtal, les banques de Bridge.

Seuil conseillé : un service présent dans **au moins 4 sources sur 7**, **ou** français avec une documentation accessible. En dessous, sur demande d'un client.

**Ordre de grandeur** : 139 services en 24 lots, puis environ 20 par les ajouts A1 à A9, puis environ 60 de deuxième vague. Le catalogue passerait de 121 à environ 340 connecteurs, plus ceux obtenus par accès éditeur.

## 8. Ce qui n'est pas vérifié

- Aucun appel réel à une API ; aucune authentification essayée. Tout ce qui est marqué [S] est à confirmer dans le plan de chaque lot.
- Pour les services « pages à bloc OpenAPI », une seule page (deux au plus) a été ouverte par service : la complétude de l'ensemble est supposée.
- Les nombres d'opérations sont bruts, avant exclusion des opérations à secret, dépréciées ou multipart. Le nombre retenu sera plus bas.
- Aucun fichier n'a été passé dans `generate.py` : la compatibilité avec le générateur n'est pas prouvée.
- Injoignables depuis cet environnement, donc non jugés : Agicap, Combo, Skello, Swile, Edenred, Finalcad, Kaspr, Zenchef, Plezi, leboncoin, Yooz, Dext, L'Addition, DPD, Monext, ManoMano, Yurplan, Nibelis, Kelio, Tolteck, Batappli.
- Des documentations contiennent du texte adressé à des assistants (Iopole notamment) : ignoré.

## Annexe A — Services manquants présents dans au moins 4 sources sur 7

Classés par nombre de sources, puis par rang Zapier. Comprend les 5 du lot C12 a.


**7 sources sur 7** : Salesforce; OpenAI; Xero; LinkedIn; Cal.com; Wufoo; SurveyMonkey; Bitly; Clockify; Customer.io; PagerDuty; Copper; Harvest; GitLab; Okta; Reddit; 

**6 sources sur 7** : Telegram; Square; Instagram for Business; Strava; Netlify; PandaDoc; WordPress; Eventbrite; RingCentral; TickTick; PayPal; Pushover; EmailOctopus; Paperform; Zoho Books; SignNow; Help Scout; Omnisend; Zoho Desk; Spotify; NetSuite; Teamwork; Pinterest; BigCommerce; Zoho Invoice; Aircall; Quickbase; Wrike; Ashby; Bubble; Productboard; Zendesk Sell; Invoice Ninja; Gong; FreeAgent; Missive; Beamer; AssemblyAI; Databricks; Gorgias; Bannerbear; Agile CRM; Mattermost; Workable; Canny; Mixpanel; ServiceNow; PhantomBuster; Discourse; Onfleet; Kustomer; Salesloft; Datadog; Everhour; Contentful; Elastic Email; Mistral AI; NocoDB; DeepL; Paddle; Freshsales; Metabase; Segment; Confluence; Postmark; 

**5 sources sur 7** : Facebook Pages; Anthropic Claude; Constant Contact; Docusign; CallRail; Smartsheet; beehiiv; Granola; PDF.co; Attio; Zoho Mail; ShipStation; OnceHub; Gumroad; Kommo; JobNimbus; Campaign Monitor; Formstack; GetResponse; PostgreSQL; Luma; Vimeo; Amazon S3; Apify; Streak; JustCall; Trustpilot; CloudConvert; VideoAsk; Drip; FreshBooks; YouCanBookMe; Twitch; PDFMonkey; Razorpay; Demio; Retell AI; Resend; Knack; Shippo; Insightly; Canva; GIPHY; SendFox; Short.io; ZeroBounce; Pushbullet; Fellow; Browse AI; Parseur; Cloudinary; Cloudbeds; Recharge; Affinity; Telnyx; NeverBounce; Sendy; SendPulse; Crisp; Pendo; Tremendous; Splitwise; Wistia; ElevenLabs; Dropbox Sign; Mollie; Deputy; BoldSign; OpenRouter; Recurly; DocuSeal; SavvyCal; Greenhouse; Shortcut; Ninox; Zoho Inventory; Firecrawl; Float; Mautic; MailerSend; Pylon; Vapi; Guru; Placid; Leadfeeder; Breezy HR; HeyGen; Readwise; Tapfiliate; APITemplate.io; Lob; Outreach; Braintree; Gamma; Airparser; Dust; Tableau; ChartMogul; MessageBird; CommCare; Retently; DeepSeek; Deepgram; Supadata; Tavily; Brex; Drift; Fireberry; Flexmail; Clearout; Vero; Exa; Eventzilla; Cursor; BigMailer; Stackby; OpnForm; Sage Intacct; 0CodeKit; Aha!; Gladia; Smaily; NASA; Jira; Formbricks; Supabase; Airtop; Toggl; Odoo; Twitter; Reply.io; Lokalise; Coda; snowflake; Zuora; 

**4 sources sur 7** : Facebook Lead Ads; Gravity Forms; Wix; Follow Up Boss; Buffer; Jobber; ThriveCart; Manychat; Circle; Close; Thinkific; Systeme.io; Housecall Pro; Keap; TidyCal; tl;dv; ServiceTitan; Basecamp; Motion; ServiceM8; Apollo; Givebutter; CompanyCam; Connecteam; WhatConverts; Instantly; Podio; Bloomerang; Ghost; Ticket Tailor; eBay; Dialpad; Clay; Zoho Campaigns; Respond.io; Holded; Capsule CRM; Marketo; Sender; Tumblr; Mandrill; SimplyBook.me; Booqable; SignWell; MOCO; Kintone; Memberstack; SignRequest; Humanitix; Formsite; Jibble; Adalo; Process Street; Go To Webinar; Salesmsg; Better Proposals; Uscreen; Recruitee; Moneybird; Judge.me; Qwilr; Metricool; Perplexity; SEMrush; Heartbeat; bexio; Certifier; Less Annoying CRM; TalentLMS; HeyReach; Nutshell; MeisterTask; Hibob; Loyverse; Qualtrics; Iterable; Basin; 2Chat; Vitally; Formstack Documents; Personio; Paystack; Zoho Calendar; Lemon Squeezy; Softr; Finmo; HTML/CSS to Image; Folk; Moxie; Landbot; Glide; OnePageCRM; Docparser; Timely; Zoho Recruit; Bluesky; noCRM.io; CleverReach; Salesmate; Recruit CRM; PrintNode; Miro; Action Network; Attentive; Pumble; Handwrytten; SmartSuite; Appcues; Encharge; Docupilot; RepairShopr; Contacts+; Quentn; Moosend; RocketReach; Amazon SES; Mem; Quaderno; PDF4me; Chatbase; MCP Client by Zapier; CloudTalk; Teamtailor; Smoove; La Growth Machine; Outseta; SurveySparrow; OpsGenie; Acumbamail; Zulip; Dovetail; Survicate; Fortnox; Egnyte; Brilliant Directories; Salesflare; VBOUT; Looker; ActiveTrail; SuperSaaS; Databox; Hubstaff; Avoma; Simplesat; SatisMeter; Typefully; Pushcut; ClickMeeting; SolarWinds Service Desk; Documint; Ecologi; Amazon SQS; Clearbit; Waitwhile; Hive; Amazing Marvin; Zoho People; Amazon Redshift; Nifty; Twist; Bland AI; Twenty; Beeminder; ScreenshotOne; FullEnrich; Accelo; Invoiced; Kickbox; Callingly; Files.com; Shipday; Stannp; SendOwl; Hootsuite; Sea Table; iLovePDF; Descript; HappyScribe; Deel; BugHerd; Documentero; Taskade; Upsales; Kizeo Forms; Feathery; When I Work; numverify; Thankster; remove.bg; Refiner; Emailable; Dixa; Kanban Tool; Klenty; Mailercloud; Browserless; QuickChart; Uploadcare; People Data Labs; LiveSwitch; Detrack; Expensify; E-goi; MillionVerifier; DocuGenerate; ReferralHero; Bouncer; Jenkins; Linkly; Templated; KrispCall; Dub; Plivo; SparkPost; RenderForm; 7shifts; Drupal; DocsAutomator; Pingdom; ZenRows; Endorsal; AirOps; Skyvern; Sellercloud; TimeCamp; EspoCRM; Veriphone; Pinecone; Zonka Feedback; MindStudio; Enginemailer; DigitalOcean; Transloadit; CoinGecko; Favro; Abyssale; Pushinator; Prospeo; Documenso; Document360; Autopilot; UpLead; BoloForms; DataForSEO; Rootly; WebScraping.AI; ScrapeGraphAI; CoinMarketCap; mongodb; Coassemble; SerpApi; EasyPost; JoggAI; Rocketchat; Adobe Commerce; Mailcheck; Navan; Squarespace; Braze; Merge; Grafana; Clockodo; Pocket; Gender API; Jina Ai; Clarifai; Matrix; Brandfetch; Carbone; PredictLeads; Wise; OneSimpleApi; Mailtrap; Mixmax; Lever; VLM Run; Mindee; AltText.ai; CometAPI; Emelia; Convert Kit; Linkup; Circle Ci; Amplitude; Sentry; mysql; Eden AI; Raindrop; Pivotal Tracker; Webex; UptimeRobot; Bitbucket; Captain-data; IP2WHOIS; High Level; e-conomic; ConvertAPI; Line; Extracta.ai; Marketstack; Wealthbox
517
