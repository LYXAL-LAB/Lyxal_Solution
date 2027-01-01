# Inventaire du catalogue de connecteurs

Inventaire des services à connecter, établi le 2026-12-01 pour le programme « catalogue complet » de
`lyxal_connect` ([`implementation_plan.md`](implementation_plan.md)). Il fusionne les listes publiques de
six plateformes d'automatisation et une liste de services français. **Seuls des noms, des métadonnées
publiques (catégories, mode d'authentification, compteurs) et des documentations d'API ont été lus** : aucun
code de ces plateformes n'a été lu ni recopié (n8n : licence Sustainable Use ; Activepieces, Pipedream,
Nango : licences propres). Chaque connecteur Lyxal s'écrit depuis la documentation ou la spécification
publiée par le service lui-même.

## Sources

| Sigle | Plateforme | Ce qui a été lu | Adresse | Nombre |
| :-- | :-- | :-- | :-- | --: |
| N8 | n8n (nœuds officiels) | Liste des nœuds et des identifiants de `packages/nodes-base/package.json` (noms de fichiers seulement) | https://raw.githubusercontent.com/n8n-io/n8n/master/packages/nodes-base/package.json | 432 nœuds, 414 identifiants ; 279 services après retrait des nœuds généraux (If, Code, HTTP…) et des protocoles (SQL, FTP, IMAP…) |
| AP | Activepieces (pièces) | Annuaire public des pièces : nom, catégories, type d'authentification, nombre d'actions et de déclencheurs, nombre de projets | https://cloud.activepieces.com/api/v1/pieces | 779 pièces ; 736 services |
| ZP | Zapier | Annuaire public des applications, trié par popularité : nom, catégories, site, nombre de Zaps | https://zapier.com/api/v4/apps/ | 10 646 applications ; les 3 000 premières lues ; 2 964 services |
| MK | Make | Arbre public de la documentation des applications (`apps.make.com`) ; la page `make.com/en/integrations` refuse les robots (403) | https://apps.make.com/ | 3 521 applications (« Built-in apps » retirées) ; 3 170 services |
| PD | Pipedream | Plans du site publics (applications, actions, déclencheurs) | https://pipedream.com/sitemap.xml | 3 220 applications, 11 751 actions, 3 289 déclencheurs ; 3 193 services |
| NG | Nango | Fichier public des fournisseurs : nom, catégories, mode d'authentification, adresse de base, routage des webhooks | https://raw.githubusercontent.com/NangoHQ/nango/master/packages/providers/providers.yaml | 1 579 fournisseurs ; 1 346 services |
| — | APIs.guru | Annuaire de spécifications OpenAPI (indicateur : souvent ancien) | https://api.apis.guru/v2/list.json | 2 529 API |
| — | DGFiP | Liste des plateformes agréées de facturation électronique (liste du 2026-12-18, relue le 2026-12-21) | https://www.impots.gouv.fr/je-consulte-la-liste-des-plateformes-agreees | 159 opérateurs |
| — | data.gouv.fr | Catalogue des API publiques (fiches `dataservices` : type d'accès, adresse de base, description lisible par machine, demande d'accès), lu le 2026-12-21 | https://www.data.gouv.fr/api/1/dataservices/ | 1 652 fiches |

Non consultés ou bloqués : Make (page des intégrations, 403 ; remplacée par sa documentation), GitHub API
(403 : listes des dépôts non parcourues, fichiers lus par leur adresse brute), Windmill et Airbyte (non
lus dans le temps imparti : leurs catalogues recoupent ceux ci-dessus), recherche d'API de plusieurs
éditeurs français (adresses non joignables depuis l'environnement, notées « nj »).

**Spécifications lues** (téléchargées le 2026-12-01, comptées) : Stripe 612 opérations ; GitHub 1 288 ;
HubSpot 131 spécifications, 1 454 opérations ; Brevo 292 ; Notion 68 ; WhatsApp Business (Meta) 113 ;
Dropbox ≈ 230 routes (Stone) ; Shopify GraphQL Admin 298 requêtes et 532 mutations ; Microsoft Graph v1.0
18 094 opérations ; Google : 316 API dans le service Discovery ; Qonto ≈ 190 opérations et Pennylane ≈ 190
(références publiques, index `llms.txt`).

## Méthode

* **Dédoublonnage** : nom ramené en minuscules ASCII, sans « by Zapier », « (Legacy) », « OAuth », « API »,
  « App », suffixe « by <éditeur> » (Make) ; table d'alias (Sendinblue → Brevo, X → Twitter, Excel 365 →
  Microsoft Excel…). Des doublons restent possibles pour des noms très différents.
* **Résultat** : 7535 services ; 2314 présents dans au moins deux
  plateformes (78 dans 6, 131 dans 5, 277 dans 4, 580 dans 3, 1248 dans 2) ;
  5221 dans une seule (annexe). Services français ou très utilisés en France ajoutés à la main : 137 le
  2026-12-01 ; revue du 2026-12-21 : 35 lignes d'administrations, d'opérateurs publics et de flux
  réglementés, 123 éditeurs et services privés, 21 lignes ajoutées à l'inventaire dédoublonné.
* **Catégorie** : déduite des catégories des plateformes (règles fixes), corrigée à la main pour les services
  français. **Authentification** : modes déclarés par Nango, Activepieces et les identifiants de n8n
  (« personnalisée » : formulaire propre, souvent plusieurs champs). **OpenAPI** : spécification officielle
  connue (✓ : téléchargée et comptée), sinon entrée d'APIs.guru par domaine (indicateur, souvent ancienne),
  sinon « — » (aucune trouvée). **Déclencheurs** : schéma de signature connu pour les services étudiés ;
  sinon nombre de déclencheurs dans les plateformes (N8 : nœud « Trigger » ; AP ; PD) et routage des
  webhooks chez Nango (NG).
* **Présence** : nombre de plateformes (0 à 6) qui proposent le service, indicateur de demande. Zapier donne en
  plus son rang de popularité.
* **Intérêt pour la France** (très fort, fort, moyen, faible) : très fort pour les services français de la
  liste établie à la main (facturation électronique et Chorus Pro, paie, compta et signature en tête) ; fort
  pour la banque, la compta, la paie, la facturation, le commerce, la signature, le BTP, la logistique et les
  outils très répandus dans les PME (présents dans 4 plateformes au moins, ou 5 pour les outils de projet et
  de bureautique) ; faible pour l'IA, le développement, les objets connectés et les services surtout
  américains. Indicateur calculé, à relire avant chaque lot.
* **Lot** : B (lot validé par le CTO), V1 (complétion d'un connecteur existant : un service d'une famille
  Google ou Microsoft rejoint ce connecteur), puis C1 à C153 : 15 connecteurs par lot, triés par
  intérêt pour la France puis par demande. Un service d'une famille (Zoho, Atlassian, Meta, AWS, Salesforce,
  Intuit) rejoint le connecteur de sa famille, au lot du premier service de la famille. « sans API publique » :
  service à suivre, sans connecteur possible aujourd'hui. Les lots C2 à C7 quater forment le programme
  France (revue du 2026-12-21, `ROADMAP.md` « Programme France ») : regroupés par conditions d'accès
  et par domaine plutôt que par demande, de taille variable ; « plan propre » : connecteur écrit à la
  main dans un plan soumis au CTO ; « hors cible » : réservé aux administrations ou à des opérateurs
  agréés ; « hors modèle » : protocole que la chaîne ne sait pas porter.

## Résumé par catégorie

| Catégorie | Services (≥ 2 plateformes ou liste française) | Intérêt fort ou très fort |
| :-- | --: | --: |
| CRM, ventes, prospection | 239 | 55 |
| Marketing, e-mailing, SMS | 230 | 55 |
| Développement, hébergement, supervision | 179 | 5 |
| Messagerie, chat, visio | 166 | 40 |
| Autre | 160 | 0 |
| Commerce en ligne, caisse, places de marché | 142 | 29 |
| Fichiers, documents, GED | 136 | 43 |
| IA | 111 | 0 |
| Bureautique, notes, tableurs, bases | 101 | 10 |
| Paie, RH, temps, recrutement | 96 | 33 |
| Projets, tâches, temps | 96 | 18 |
| Formulaires, sondages | 86 | 18 |
| Analytique, BI | 85 | 10 |
| Téléphonie, SMS, centre d'appels | 75 | 14 |
| Comptabilité, trésorerie, dépenses | 70 | 34 |
| Support client | 67 | 15 |
| Paiement, encaissement | 56 | 22 |
| Agenda, rendez-vous, réservation | 47 | 12 |
| Réseaux sociaux, publicité | 39 | 5 |
| Sites web, CMS | 39 | 3 |
| ERP, gestion commerciale | 31 | 5 |
| Formation, éducation | 30 | 0 |
| Facturation, devis, facturation électronique | 29 | 16 |
| Signature électronique | 26 | 14 |
| Administration, données publiques, entreprises | 23 | 23 |
| Événements, webinaires, billetterie | 22 | 3 |
| BTP, chantier, terrain | 19 | 19 |
| Identité, sécurité | 14 | 2 |
| Banque, agrégation bancaire | 13 | 9 |
| Objets connectés | 12 | 0 |
| Transport, expédition, flotte | 7 | 5 |
| Juridique | 4 | 3 |
| Voyage, mobilité | 4 | 0 |
| Santé | 2 | 2 |

## Services français ou très utilisés en France (liste établie à la main)

Liste revue le 2026-12-21 sur les sources officielles : catalogue des API publiques de data.gouv.fr
(`https://www.data.gouv.fr/api/1/dataservices/`, 1 652 fiches lues : type d'accès, adresse de base,
description lisible par machine, adresse de la demande d'accès), pages des opérateurs (impots.gouv.fr,
net-entreprises.fr, douane.gouv.fr, entreprise.api.gouv.fr, impots.gouv.fr/specifications-externes-b2b)
et documents publics téléchargés puis lus (guide d'implémentation de l'API DSN v6.9 du 2026-09-04,
spécifications externes de la facturation électronique v3.3 du 2026-12-18, modalités d'accès aux API
de l'EDI Douane v1.10). Chaque description citée a été téléchargée le 2026-12-21 et ses opérations
comptées ; aucune n'est recopiée dans le dépôt. Aucun compte n'a été créé : ce qui n'est visible
qu'avec un compte est noté « non vérifié » avec sa raison. Non joignables depuis l'environnement le
2026-12-21 : `portailapi.urssaf.fr` (503 puis coupure), `piste.gouv.fr` (503),
`communaute.chorus-pro.gouv.fr` (503), `gels-avoirs.dgtresor.gouv.fr`.

### Administrations, opérateurs publics et flux réglementés

Accès : **ouvert** (aucune démarche), **compte** (inscription libre et gratuite sur un portail),
**habilitation** (demande instruite : DataPass, souscription, convention), **réservé** (administrations
seulement, ou opérateurs agréés). Modèle HTTP : le connecteur s'écrit avec la chaîne actuelle (« oui »),
ou ce qui manque.

| Service (connecteur prévu) | Ce que permet l'API | Accès et authentification | Description lisible par machine | Essai | Modèle HTTP | Lot |
| :-- | :-- | :-- | :-- | :-- | :-- | :-- |
| API Recherche d'entreprises (DINUM) | Recherche d'entreprises par nom, SIREN, SIRET, dirigeant, lieu ; état, siège, établissements | ouvert, sans clé | [OpenAPI 3.0](https://recherche-entreprises.api.gouv.fr/openapi.json) (2 op., licence MIT) | production seulement (lecture) | oui | C2 (recherche_entreprises) |
| API Géo (DINUM) | Communes, EPCI, départements, régions, codes postaux, contours | ouvert, sans clé | [Swagger 2.0](https://geo.api.gouv.fr/definition.yml) (13 op.) | — | oui | C2 (api_geo) |
| Géoplateforme IGN : géocodage de la Base adresse nationale, autocomplétion, recherche | Adresse → coordonnées et inverse, saisie assistée des adresses de chantier (remplace l'API Adresse d'adresse.data.gouv.fr) | ouvert, sans clé | [géocodage](https://data.geopf.fr/geocodage/openapi.yaml) (OpenAPI 3.1, 15 op., Licence ouverte 2.0), [autocomplétion](https://data.geopf.fr/geocodage/completion/openapi.yaml) (2 op.), [recherche](https://data.geopf.fr/recherche/v3/api-docs) (6 op.) | — | oui | C2 (geoplateforme) |
| API Carto IGN et API Cadastre (Etalab) | Parcelles cadastrales, zonage et servitudes du PLU (Géoportail de l'urbanisme), codes postaux, limites administratives, espaces naturels | ouvert, sans clé | une description YAML par module (`https://apicarto.ign.fr/api/doc/<module>.yml` : cadastre 5 op., gpu 17, codes-postaux 1, limites-administratives 3, nature 9, rpg 2) ; [cadastre Etalab](https://raw.githubusercontent.com/datagouv/cadastre-bundler-api/master/definition.yml) | — | oui | C2 (api_carto) ; Cadastre d'Etalab reporté (fichiers entiers) |
| Jours fériés (DINUM) | Jours fériés par zone (métropole, Alsace-Moselle, outre-mer) : plannings, délais | ouvert, sans clé | [OpenAPI 3.0](https://calendrier.api.gouv.fr/jours-feries/openapi.yml) (2 op.) | — | oui | C2 (jours_feries) |
| Portails Opendatasoft publics : BODACC, BOAMP, BALO et annonces des associations (DILA), annuaire de l'administration (service-public.gouv.fr), open.urssaf.fr, data.economie.gouv.fr (dont les données essentielles de la commande publique), info-financiere.gouv.fr | BODACC : procédures collectives, ventes, immatriculations, radiations (surveillance des clients et fournisseurs) ; BOAMP : avis de marchés publics (veille des appels d'offres du BTP) ; annuaire : services publics compétents d'une commune | ouvert, clé facultative | même description « Explore API » d'Opendatasoft sur chaque portail ([BODACC](https://bodacc-datadila.opendatasoft.com/api/v2/swagger.json), [BOAMP](https://boamp-datadila.opendatasoft.com/api/v2/swagger.json), [annuaire](https://api-lannuaire.service-public.gouv.fr/api/explore/v2.1/swagger.json), [data.economie](https://data.economie.gouv.fr/api/explore/v2.1/swagger.json) ; OpenAPI 3.0.3, 16 op., « Copyright Opendatasoft » : non recopiable, `[source] download`) | — | oui ; un paquet par portail (hôte fixe), générés depuis la même description | C2 (bodacc, boamp, journal_officiel, annuaire_administration, open_urssaf, data_economie, info_financiere) |
| Jeux data-fair de l'ADEME (entreprises RGE, DPE des logements et du tertiaire) et de La Poste (base officielle des codes postaux) | Vérifier la qualification RGE d'un artisan (aides MaPrimeRénov'), DPE d'un bâtiment | ouvert, sans clé | une description par jeu (`…/data-fair/api/v1/datasets/<jeu>/api-docs.json` : [RGE](https://data.ademe.fr/data-fair/api/v1/datasets/liste-des-entreprises-rge-2/api-docs.json) 14 op., [DPE](https://data.ademe.fr/data-fair/api/v1/datasets/dpe-france/api-docs.json) 12 op.) | — | oui ; un paquet par instance (description Data Fair commune), jeu de données en entrée | C2 (data_ademe, data_laposte : description Data Fair de l'instance) |
| API Mon entreprise (URSSAF) | Simulateurs de l'URSSAF : coût d'un salarié, cotisations d'un indépendant, revenu après impôt | ouvert, sans clé | [OpenAPI 3.0](https://mon-entreprise.urssaf.fr/api/v1/openapi.json) (6 op.) | — | oui | C2 (mon_entreprise) |
| API RNB (Référentiel national des bâtiments) | Identifiant unique d'un bâtiment depuis une adresse ou un point (rattachement des chantiers) ; écritures par jeton | lecture ouverte ; écriture par jeton (compte) | [OpenAPI 3.1](https://rnb-api.beta.gouv.fr/api/alpha/schema/) (29 op., version « alpha ») | bac à sable `sandbox.rnb-api.beta.gouv.fr` | oui | C2 (rnb : 18 lectures ouvertes ; écritures par jeton reportées) |
| API Gels des avoirs (DG Trésor) | Contrôle des personnes et entités sous gel des avoirs (lutte anti-blanchiment) | ouvert | page Swagger `gels-avoirs.dgtresor.gouv.fr/ApiPublic/index.html` : non vérifié (hôte non joignable le 2026-12-21) | — | à confirmer | C2 reporté (hôte injoignable) |
| Sitadel (SDES, plateforme DiDo) | Permis de construire, d'aménager et de démolir déposés et autorisés (prospection du BTP) | ouvert (source tierce) | non vérifié : aucune description trouvée sur `data.statistiques.developpement-durable.gouv.fr/dido/api/v1/` (404 sur `openapi.json` et `apidoc.json`) | — | à confirmer | C2 reporté (aucune description) |
| Légifrance (DILA, par PISTE) | Codes, lois, conventions collectives (KALI), JORF : recherche et textes consolidés | compte PISTE gratuit et acceptation des CGU de l'API ; OAuth 2.0 `client_credentials` | Swagger 2.0 sur PISTE ; copie publique [api-legifrance-v2.json](https://raw.githubusercontent.com/betagouv/api_gouv_swaggers/main/swaggers/api-legifrance-v2.json) (61 op., Licence ouverte 2.0) | bac à sable `sandbox-api.piste.gouv.fr` | oui | C3 (legifrance ; production, bac à sable reporté) |
| Judilibre (Cour de cassation, par PISTE) | Décisions de justice pseudonymisées : recherche plein texte | compte PISTE gratuit ; OAuth 2.0 `client_credentials` (ou clé `KeyId`) | [OpenAPI 3.0](https://raw.githubusercontent.com/Cour-de-cassation/judilibre-search/dev/public/JUDILIBRE-public.json) (8 op.) | bac à sable PISTE | oui | C3 (judilibre ; clé `KeyId`, OAuth reporté) |
| INSEE (Melodi, séries chronologiques, métadonnées) | Indices (dont BT01 et index du bâtiment pour la révision des prix), nomenclatures, géographie | compte sur le portail API de l'INSEE | descriptions servies par le portail (`api-apimanager.insee.fr`), comme Sirene | — | oui ; complète `insee_sirene` | C3 (insee_melodi, insee_series, insee_metadonnees ; accès libre) |
| Météo-France | Observations, vigilance, climatologie, prévisions (intempéries et arrêts de chantier) | compte gratuit sur `portail-api.meteofrance.fr` ; clé d'application (mode exact non vérifié) | une description par API, téléchargeable sans compte (`…/devportal/v3/apis/<id>/swagger` : observations 9 op., vigilance 16, climatologie 10 ; 20 API publiques) | — | oui | C3 reporté (descriptions sans hôte ni réponses décrites, en-tête de la clé non documenté) |
| France Travail (francetravail.io) | ROME 4.0, marché du travail, La Bonne Boîte, informations territoriales, référentiel des agences, Anotéa, événements ; offres d'emploi (lecture) | compte gratuit, OAuth 2.0 `client_credentials` ; API Offres d'emploi en **habilitation** (usage instruit, 10 appels/s) | documentation par API sur francetravail.io (pages en JavaScript) : non vérifié | — | oui | C3 reporté (descriptions servies à un compte seulement) |
| La bonne alternance (DINUM, apprentissage) | Offres d'alternance, formations, dépôt d'offres d'apprentissage | compte ; clé `api-key` | [OpenAPI 3.1](https://api.apprentissage.beta.gouv.fr/api/swagger.json) (18 op., Etalab-2.0) | — | oui | C3 (la_bonne_alternance) |
| BDNB (CSTB) | Base de données nationale des bâtiments : caractéristiques, énergie, risques | Open : ouvert ; Open Plus et Expert : compte | page de documentation Gravitee (`api-management-api.bdnb.io`) : non vérifié | — | à confirmer | C3 (bdnb ; API Open, plans à clé reportés) |
| Webstat (Banque de France) | Séries statistiques (taux, crédit, conjoncture) | compte gratuit ; 10 000 appels par jour | non vérifié (`developer.webstat.banque-france.fr` non joignable) | — | à confirmer | C3 (webstat) |
| La Poste (Okapi : Suivi v2, ControlAdresse, Géolocalisation, Lettre recommandée en ligne, Digiposte) | Suivi des lettres, colis Colissimo et Chronopost ; contrôle d'adresse ; recommandé en ligne | compte développeur `developer.api.laposte.fr`, offres gratuites et payantes ; clé `X-Okapi-Key` (source tierce) | catalogue en JavaScript : non vérifié | non vérifié | oui | C3 reporté (descriptions servies à un compte seulement) |
| INPI, Registre national des entreprises (RNE) | Fiche d'entreprise du RNE (`/api/companies/{siren}`), actes et comptes annuels | compte INPI et accès API à demander ; `POST /api/sso/login` (identifiant, mot de passe) puis jeton Bearer | aucune : documentation PDF (« API formalités » et « API Actes » v3.0) | pré-production `registre-national-entreprises-pprod.inpi.fr` | manque : connexion par identifiant et mot de passe qui rend un jeton de session (moyen nouveau) | C3 bis (moyen « session », plan propre) |
| Plateformes agréées (norme AFNOR XP Z12-013) | Émettre et recevoir les factures électroniques B2B, statuts du cycle de vie, e-reporting, annuaire : obligation de réception au 2026-09-01 et d'émission en 2026-2027 selon la taille | selon la plateforme (contrat de l'entreprise avec **sa** plateforme agréée) ; liste DGFiP du 2026-12-18 : 159 opérateurs | norme de décembre 2026 « téléchargeable gratuitement sur le site de l'AFNOR » (impots.gouv.fr) ; fichiers associés à la norme (format non vérifié : compte AFNOR nécessaire) | selon la plateforme | oui si la norme livre une description OpenAPI ; un connecteur générique, adresse de la plateforme en étiquette | C4 reporté (fichiers associés à la norme servis à un compte AFNOR seulement) |
| Chorus Pro (AIFE, par PISTE) | Dépôt et suivi des factures adressées au secteur public (B2G), structures, engagements | ouvert à tous les fournisseurs ; compte PISTE, raccordement API déclaré dans Chorus Pro et **compte technique** ; OAuth 2.0 `client_credentials` plus en-tête `cpro-account` (identifiant et mot de passe du compte technique en Base64) | Swagger sur PISTE (compte) ; copie publique partielle [api-chorus-pro.json](https://raw.githubusercontent.com/betagouv/api_gouv_swaggers/main/swaggers/api-chorus-pro.json) (Factures, Swagger 2.0, 22 op., sans licence) ; spécifications externes Chorus Pro v1.2 du 2026-12-18 | qualification (`sandbox-api.piste.gouv.fr`) | en-tête du compte technique joint au jeton OAuth (lot M2) | CM2 (chorus_pro : API « Factures », 22 op. ; autres API à lire avec un compte PISTE) |
| Annuaire du portail public de facturation (PPF) | Destinataires des factures électroniques et leur plateforme de réception | **réservé** aux plateformes agréées et solutions compatibles habilitées et raccordées ; consultation libre par le site seulement | [OpenAPI 3.0.3 publiée](https://www.impots.gouv.fr/specifications-externes-b2b) dans le paquet des spécifications v3.3 (`ppf-openapi-annuaire-api-public-1.11.0`, 20 op.) | qualification PISTE | hors cible : l'entreprise passe par l'annuaire de sa plateforme agréée | hors cible |
| API DSN (GIP-MDS, net-entreprises et MSA) | Dépôt des DSN (et signalements), accusés d'enregistrement, certificats de conformité, comptes rendus métier (URSSAF, Agirc-Arrco, France Travail, prévoyance), bordereaux d'indemnités journalières de la CNAM, fiches de paramétrage des organismes complémentaires | inscription du déclarant au service DSN de net-entreprises ; `POST /authentifier/1.0/` (XML : SIRET, nom, prénom, mot de passe, code du service) puis `Authorization: DSNLogin jeton=…` ; tiers déclarant : **charte concentrateur** signée et inscription comme concentrateur | aucune : guide PDF v6.9 du 2026-09-04 (`net-entreprises.fr/media/documentation/dsn-guide-implementation-API.zip`), bouchons sur GitHub `ArchitectureDSN/dsn-api` ; fichier DSN selon le cahier technique annuel (norme NEODeS) | environnement de test éditeurs (`test-services.net-entreprises.fr`, `depot-edit.dsnrg.net-entreprises.fr`, codes de service 97 et 94) | HTTP, mais manquent : connexion par identifiants rendant un jeton à schéma propre, corps texte compressé en gzip, port 8443 de certains services ; production du fichier DSN = moteur de paie (hors connecteur) | C5 (plan propre) |
| API DPAE (URSSAF) | Déclaration préalable à l'embauche en masse, accusés et comptes rendus | habilitation (comptes du déclarant), même modèle que l'API DSN | Swagger 2.0 « API DPAE » servi par `portailapi.urssaf.fr` : non vérifié (portail non joignable) | non vérifié | comme l'API DSN | C5 (plan propre) |
| URSSAF, API Tierce déclaration (auto-entrepreneur, Cesu, Pajemploi) | Pour le compte d'un auto-entrepreneur ou d'un particulier employeur : déclarations, montants des cotisations, paiement, mandats SEPA | **habilitation** : demande de souscription sur `portailapi.urssaf.fr` (questions : `habilitation-api@urssaf.fr`) ; OAuth 2.0 `client_credentials` | Swagger sur le portail : non vérifié ; copie publique [Pajemploi](https://raw.githubusercontent.com/betagouv/api_gouv_swaggers/main/swaggers/api-pajemploi.json) (12 op., flux OAuth par code et implicite à des adresses internes `provider.urssaf.recouv`) | non vérifié | oui | C5 reporté (Pajemploi : adresses d'autorisation internes seules déclarées ; Cesu et auto-entrepreneur : descriptions sur le portail) |
| URSSAF, API Tiers de prestation (avance immédiate du crédit d'impôt) | Services à la personne : inscrire un client, transmettre les demandes de paiement, suivre leur statut | **habilitation** (souscription, CGU de l'API) ; OAuth 2.0 | copie publique [api-tiers-de-prestation.json](https://raw.githubusercontent.com/betagouv/api_gouv_swaggers/main/swaggers/api-tiers-de-prestation.json) (3 op., sans licence) ; connecteur `urssaf_tiers_prestation` (lot C5) ; `client_credentials`, point de jeton `api.urssaf.fr/api/oauth/v1/token` | non vérifié | oui | C5 (urssaf_tiers_prestation) |
| EDI Douane par API (DGDDI : Delta H7, Delta IE, Gamma 2, ANTES) | Déclarations en douane et leurs réponses (import, export, accises) | compte API demandé au service de certification de la Douane ; OAuth 2.0 ; **certification de la solution logicielle** ; la Douane rappelle le système de l'opérateur avec un jeton | aucune : contrats de service PDF par téléprocédure, messages XML | tests libres puis certification | HTTP, messages XML ; points d'arrivée appelés par la Douane | plan propre |
| EBICS (banques françaises) | Relevés et virements de masse par les banques | contrat EBICS de chaque banque ; certificats X.509, signatures XML | protocole EBICS 3.0, pas d'OpenAPI | selon la banque | hors modèle : signatures et chiffrement EBICS absents de `lyxal_crypto` | hors modèle |
| API DSP2 des banques (comptes et paiements) | Comptes et initiation de paiement en direct auprès de chaque banque | **réservé** aux prestataires agréés par l'ACPR (AISP, PISP) avec certificats eIDAS (QWAC, QSealC) | selon la banque | selon la banque | hors cible : passer par un agrégateur agréé (Bridge, Powens) | hors cible |
| FranceConnect, ProConnect | Connexion des particuliers (FranceConnect) et des professionnels (ProConnect) par OpenID Connect | **habilitation** DataPass | OpenID Connect (découverte standard) | environnement d'intégration | hors connecteurs : fournisseur d'identité de `lyxal_auth` (plan propre de `lyxal_auth`) | hors cible |
| API réservées aux administrations : API Entreprise (attestations de vigilance et fiscale, Qualibat, RGE, carte professionnelle des travaux publics, CIBTP, extraits RCS…), API Particulier, Impôt particulier, R2P, FICOBA, SFiP, CNAM (droits, indemnités journalières), Ingres, API DECP, Chorus Pro G2B | Données administratives d'entreprises et de particuliers pour un téléservice public | **réservé** : administrations, et éditeurs de logiciels destinés aux administrations (API Entreprise) ; DataPass | [API Entreprise](https://entreprise.api.gouv.fr/open-api-without-deprecated-paths.yml) (OpenAPI 3.0.1, 47 op.), [API Particulier](https://particulier.api.gouv.fr/open-api-without-deprecated-paths.yml) (43 op., AGPL-3.0) ; autres dans `betagouv/api_gouv_swaggers` | `staging.entreprise.api.gouv.fr` | hors cible tant que Lyxal ne sert pas d'administration | hors cible |
| Agirc-Arrco, prévoyance, MSA, CNAM côté employeur | Retours vers l'employeur | par l'API DSN (comptes rendus métier, bordereaux d'indemnités, fiches de paramétrage ; dépôt du régime agricole sur `dsnra`) | aucune API propre trouvée | — | voir API DSN | C5 (plan propre) |

### Éditeurs et services privés français

État de la documentation : « doc » = page d'API publique joignable ; « nj » = adresse non joignable
depuis l'environnement de recherche (à vérifier) ; « priv » = pas d'API publique connue. Lignes
vérifiées le 2026-12-21 : description téléchargée et comptée (✓), ou absence d'API constatée sur le
site de l'éditeur et par recherche ; les autres datent du 2026-12-01.
| Service | Catégorie | Authentification | Documentation | État | OpenAPI | Webhooks | Note |
| :-- | :-- | :-- | :-- | :-- | :-- | :-- | :-- |
| Qonto | Banque, agrégation bancaire | OAuth2 (PKCE) / clé | https://docs.qonto.com/ | doc | référence publique (index https://docs.qonto.com/llms.txt) ; OpenAPI à obtenir | webhooks signés (abonnements par API) | Business API ≈ 190 opérations |
| Shine | Banque, agrégation bancaire | OAuth2 | https://developers.shine.fr/ | doc | à vérifier | à vérifier | API réservée aux partenaires |
| Swan | Banque, agrégation bancaire | OAuth2 (client_credentials et utilisateur) | https://docs.swan.io/ | doc | GraphQL : [schéma SDL](https://github.com/swan-io/swan-partner-frontend) ✓ (215 requêtes et mutations, MIT) | webhooks | banque embarquée (BaaS), GraphQL |
| Bridge (Bankin') | Banque, agrégation bancaire | client_id/secret + jeton utilisateur | https://docs.bridgeapi.io/ | doc | référence readme.io : un bloc OpenAPI 3.1 par opération (44 pages `/reference/` de https://docs.bridgeapi.io/llms.txt), réunis au lot CM2 (bridge, 39 op.) ; vérifié le 2026-12-23 | webhooks signés | agrégation bancaire DSP2 (agrément de Bridge) ; contrat commercial de l'entreprise |
| Powens (Budget Insight) | Banque, agrégation bancaire | jeton | https://docs.powens.com/ | doc | référence GitBook (https://docs.powens.com/api-reference/llms.txt) ; aucune description publiée par Powens (celle d'APIs.io est générée par un tiers) : non vérifié le 2026-12-21 | webhooks | agrégation bancaire DSP2 (agrément de Powens) ; contrat commercial |
| Fintecture | Paiement, encaissement | OAuth2 client_credentials (champ `app_id` de la demande de jeton) + signature HTTP de chaque requête | https://doc.fintecture.com/ | doc | référence readme.io : un bloc OpenAPI 3.0.3 par opération (73 pages `/reference/` de https://doc.fintecture.com/llms.txt), réunis au lot CM3 (fintecture, 11 op. PIS) ; vérifié le 2026-12-23 | webhooks chiffrés par la clé publique de l'application (non vérifiables aujourd'hui) | paiement par virement (initiation DSP2) ; production seulement, bac à sable et virement sortant reportés |
| Treezor | Banque, agrégation bancaire | OAuth2 client_credentials | https://docs.treezor.com/ | doc | à confirmer | webhooks signés | BaaS |
| Stancer | Paiement, encaissement | clé (Basic) | https://www.stancer.com/documentation/ | doc | à confirmer | à vérifier | PSP français |
| PayPlug | Paiement, encaissement | clé (Bearer) | https://docs.payplug.com/ | doc | à confirmer | notification sans signature (relire l'objet par l'API) | PSP français |
| Lyra / PayZen / Systempay | Paiement, encaissement | Basic | https://docs.lyra.com/ | doc | à confirmer | IPN signée (HMAC-SHA256) | PSP français (banques populaires, caisses d'épargne) |
| Monext (Payline) | Paiement, encaissement | Basic | https://docs.monext.fr/ | nj | à vérifier | à vérifier | PSP français |
| Alma | Paiement, encaissement | clé | https://docs.almapay.com/ | doc | à confirmer | webhooks | paiement fractionné |
| Lemonway | Paiement, encaissement | OAuth2 client_credentials | https://documentation.lemonway.com/ | doc | à confirmer | notifications | paiement pour places de marché |
| Mangopay | Paiement, encaissement | OAuth2 client_credentials | https://docs.mangopay.com/ | doc | à confirmer | notifications (GET sans signature) | paiement pour places de marché |
| HiPay | Paiement, encaissement | Basic | https://developer.hipay.com/ | doc | à confirmer | notifications signées (SHA) | PSP français |
| SumUp | Paiement, encaissement | OAuth2 / clé | https://developer.sumup.com/ | doc | [OpenAPI 3.0.3](https://developer.sumup.com/openapi.json) ✓ (48 op., Apache 2.0) | webhooks | terminaux de paiement des artisans |
| Edenred (Ticket Restaurant) | Paie, RH, temps, recrutement | OAuth2 | https://developer.edenred.com/ | nj | catalogue d'API à accès sur demande ; aucune description servie sans compte (2026-12-22) | à vérifier | titres-restaurant |
| Swile | Paie, RH, temps, recrutement | OAuth2 | https://developers.swile.co/ | nj | aucune description publique de l'API française ; passerelle pour le Brésil seule décrite (2026-12-22) | à vérifier | titres-restaurant, avantages salariés |
| Pennylane | Comptabilité, trésorerie, dépenses | OAuth2 / jeton d'entreprise ou de cabinet | https://pennylane.readme.io/ | doc | référence readme.io (index https://pennylane.readme.io/llms.txt) ; OpenAPI v2 téléchargeable depuis la référence (à confirmer) | webhooks signés (abonnements par API) | API v2 ≈ 190 opérations ; plateforme agréée |
| Tiime | Comptabilité, trésorerie, dépenses | OAuth2 | https://developers.tiime.fr/ | doc | API v2 en bêta pour les cabinets comptables ; description non téléchargeable sans compte (2026-12-22) | à vérifier | plateforme agréée |
| Indy | Comptabilité, trésorerie, dépenses | — | https://www.indy.fr/ | priv | — | — | pas d'API publique connue ; plateforme agréée |
| Dougs | Comptabilité, trésorerie, dépenses | — | https://www.dougs.fr/ | priv | — | — | pas d'API publique connue ; plateforme agréée |
| MyUnisoft | Comptabilité, trésorerie, dépenses | clé + jeton de cabinet | https://partenaires.api.myunisoft.fr/ | doc | documentation Postman, sans OpenAPI (2026-12-23) ; clé de partenaire `X-Third-Party-Secret` | — | logiciel des cabinets comptables ; plateforme agréée |
| Chift | Comptabilité, trésorerie, dépenses | clé en trois parties | https://docs.chift.eu/ | OpenAPI | https://docs.chift.eu/api-reference/openapi.json | x-chift-signature (HMAC-SHA256) | API unique vers d'autres logiciels ; lot P4 livré (chift : 237 opérations) |
| Sage Active | Comptabilité, trésorerie, dépenses | OAuth2 + clé d'abonnement | https://developer.sage.com/active/ | GraphQL | schéma refusé à notre outil (403) | — | offre en ligne de Sage en France ; lot P4 livré (sage_active : 202 opérations) |
| Inqom | Comptabilité, trésorerie, dépenses | OAuth2 | https://api.inqom.com/api/documentation | doc | OpenAPI 3.0 inscrite dans la page (comptabilité : 886 opérations dont l'API interne ; facturation, paiement et analytique décrits à part) | — | cabinets comptables ; connecteur `inqom` (lot C7) |
| ACD Groupe | Comptabilité, trésorerie, dépenses | — | https://www.acd-groupe.fr/ | priv | — | — | cabinets comptables ; API sur partenariat |
| Cegid (Loop, Quadra, XRP) | Comptabilité, trésorerie, dépenses | OAuth2 | https://developers.cegid.com/ | doc | à confirmer | à vérifier | plateforme agréée |
| Sage (France : Sage 50, 100, Generation Experts) | Comptabilité, trésorerie, dépenses | OAuth2 | https://developer.sage.com/ | nj | OpenAPI par produit (à confirmer) | à vérifier | plateforme agréée |
| EBP | Comptabilité, trésorerie, dépenses | OAuth2 | https://developpeurs.ebp.com/ | doc | à confirmer | à vérifier | TPE et artisans (EBP Bâtiment) |
| Axonaut | ERP, gestion commerciale | clé (userApiKey) | https://axonaut.com/api/v2/doc | doc | [OpenAPI 3.0](https://axonaut.com/api/v2/doc.json) ✓ (136 op., sans licence) ; connecteur `axonaut` (lot C4) | webhooks | CRM et facturation des TPE ; plateforme agréée |
| Sellsy | CRM, ventes, prospection | OAuth2 (PKCE) / client_credentials | https://api.sellsy.com/doc/v2/ | doc | [OpenAPI v2](https://docs.sellsy.com/api/v2/dist/sellsy.v2.latest.yaml) ✓ (449 op.) ; connecteur `sellsy` (lot C4, 429 op.) | webhooks | CRM et facturation ; plateforme agréée (TeamSystem Sellsy) |
| Evoliz | Facturation, devis, facturation électronique | clé + secret | https://www.evoliz.io/documentation | doc | [OpenAPI](https://www.evoliz.io/api-docs/api-docs.yaml) ✓ (236 op., sans licence) ; jeton par `POST /api/login` : moyen « session » | à vérifier | facturation des TPE |
| VosFactures | Facturation, devis, facturation électronique | jeton | https://vosfactures.fr/api | doc | — (documentation HTML seulement, 2026-12-22) | webhooks | plateforme agréée |
| Abby | Facturation, devis, facturation électronique | clé (Bearer) ; OAuth2 (PKCE) des applications tierces | https://docs.abby.fr/ | doc | [OpenAPI 3.0](https://api.abby.fr/api-docs/public.json) ✓ (166 op., sans licence) ; connecteur `abby` (lot C4, 147 op.) | webhooks signés (HMAC-SHA256) | plateforme agréée |
| Henrri | Facturation, devis, facturation électronique | — | https://www.henrri.com/ | priv | — | — | pas d'API publique connue |
| Zervant | Facturation, devis, facturation électronique | — | https://www.zervant.com/ | priv | — | — | pas d'API publique connue |
| Docoon | Facturation, devis, facturation électronique | à vérifier | https://docoon.com | doc | aucun portail de développeur public trouvé (2026-12-22) | — | plateforme agréée |
| Generix (Invoice Services) | Facturation, devis, facturation électronique | à vérifier | https://www.generixgroup.com/ | doc | aucun portail de développeur public trouvé (2026-12-22) | — | plateforme agréée |
| Esker | Facturation, devis, facturation électronique | à vérifier | https://www.esker.fr | doc | aucun portail de développeur public trouvé (2026-12-22) | — | plateforme agréée |
| Iopole | Facturation, devis, facturation électronique | OAuth2 | https://docs.iopole.com/ | doc | documentation joignable le 2026-12-21 ; description lisible par machine non trouvée (`api.iopole.com/v1/openapi.json` : 401 sans jeton, 2026-12-22) | à vérifier | plateforme agréée orientée API |
| Libeo | Facturation, devis, facturation électronique | OAuth2 | https://docs.libeo.io/ | nj | injoignable le 2026-12-22 | à vérifier | paiement des fournisseurs |
| Agicap | Comptabilité, trésorerie, dépenses | OAuth2 | https://developer.agicap.com/ | nj | à vérifier | à vérifier | trésorerie ; plateforme agréée |
| Spendesk | Comptabilité, trésorerie, dépenses | OAuth2 | https://developer.spendesk.com/ | doc | à confirmer | webhooks | dépenses ; plateforme agréée |
| Mooncard | Comptabilité, trésorerie, dépenses | — | https://www.mooncard.co/ | priv | — | — | API sur partenariat |
| N2F | Comptabilité, trésorerie, dépenses | clé | https://www.n2f.com/ | nj | aucune description publique (`api.n2f.com` : 403, 2026-12-22) | — | notes de frais ; plateforme agréée |
| Expensya | Comptabilité, trésorerie, dépenses | OAuth2 | https://developers.expensya.com/ | nj | aucune description publique trouvée (2026-12-22) | à vérifier | notes de frais |
| iPaidThat | Comptabilité, trésorerie, dépenses | à vérifier | https://www.ipaidthat.io/ | doc | aucune description publique trouvée (2026-12-22) | — | collecte de factures ; plateforme agréée |
| Fygr | Comptabilité, trésorerie, dépenses | — | https://www.fygr.io/ | priv | — | — | trésorerie ; pas d'API publique connue |
| PayFit | Paie, RH, temps, recrutement | OAuth2 / clé | https://developers.payfit.io/ | doc | OpenAPI Partner ✓ (connecteur `payfit`, lot C1) | webhooks | paie des PME |
| Lucca | Paie, RH, temps, recrutement | clé (jeton d'API) | https://developers.lucca.fr/ | doc | OpenAPI 2024-11-01 ✓ (connecteur `lucca`, lot C1) | webhooks | congés, temps, notes de frais ; plateforme agréée |
| Silae | Paie, RH, temps, recrutement | OAuth2 | https://www.silae.fr/api/ | doc | documentation derrière une connexion (`silae-api.document360.io`) ; aucune description servie sans compte (2026-12-22) | — | paie (cabinets et entreprises) |
| Combo (ex-Snapshift) | Paie, RH, temps, recrutement | clé | https://developers.combohr.com/ | nj | aucun portail de développeur public trouvé (2026-12-22) | à vérifier | plannings (restauration, commerce) |
| Skello | Paie, RH, temps, recrutement | clé | https://developers.skello.io/ | nj | aucun portail de développeur public trouvé (2026-12-22) | à vérifier | plannings |
| Factorial | Paie, RH, temps, recrutement | OAuth2 / clé | https://apidoc.factorialhr.com/ | doc | [OpenAPI 3.1](https://api.factorialhr.com/oas) ✓ (version 2026-10-01, 615 op., sans licence ; démonstration `api.eu2.demo.factorial.dev`) ; connecteur `factorial` (lot C5, 601 op.) | webhooks | SIRH des PME |
| Eurecia | Paie, RH, temps, recrutement | — | https://www.eurecia.com/ | priv | — | — | SIRH |
| OpenPaye | Paie, RH, temps, recrutement | — | https://www.openpaye.co/ | priv | — | — | paie |
| HelloWork | Paie, RH, temps, recrutement | — | https://www.hellowork.com/ | priv | — | — | recrutement ; diffusion par partenariat |
| Welcome to the Jungle (Welcome Kit) | Paie, RH, temps, recrutement | jeton | https://developers.welcomekit.co/ | doc | documentation en pages, jeton sur demande (2026-12-30) ; connecteur livré au lot P8 | webhooks | ATS |
| Malt | Paie, RH, temps, recrutement | — | https://www.malt.fr/ | priv | — | — | pas d'API publique connue |
| Pappers | Administration, données publiques, entreprises | clé | https://www.pappers.fr/api/documentation | nj | documentation refusée depuis l'environnement (403 le 2026-12-23), aucune description servie sans clé trouvée | — | données légales des entreprises ; reporté au lot C7 ter |
| Societe.com | Administration, données publiques, entreprises | clé | https://api.societe.com/apisite/documentations/v1/documentation-api.html | doc | référence en une page HTML, aucune description lisible par machine | — | données des entreprises ; reporté au lot C7 ter |
| Infogreffe | Administration, données publiques, entreprises | — | https://www.infogreffe.fr/ | priv | — | — | API sur contrat |
| Yousign | Signature électronique | clé (Bearer) | https://developers.yousign.com/ | doc | OpenAPI v3 ✓ (connecteur `yousign`, lot C1) | webhooks signés (HMAC-SHA256) | signature électronique française |
| Universign | Signature électronique | Basic / jeton | https://apps.universign.com/docs/api | doc | référence en pages HTML, aucune description lisible par machine | webhooks | signature et horodatage qualifiés ; lot P14 livré |
| Docage | Signature électronique | Basic (adresse électronique et clé) | https://api.docage.com/ | doc | OpenAPI 3.1.1 publique (`api.docage.com/openapi/v2-fr.json`, sans licence) | webhooks | signature électronique française ; reporté au lot C7 ter (listes en `GET` à corps de requête, dépôts de documents en multipart) |
| Contralia (Docapost) | Signature électronique | Basic | https://www.contralia.fr/ | nj | aucune description publique trouvée (2026-12-23) | à vérifier | signature électronique ; reporté au lot C7 ter |
| Oodrive Sign | Signature électronique | à vérifier | https://www.oodrive.com/ | nj | aucune description publique trouvée (2026-12-23) | — | signature électronique ; reporté au lot C7 ter |
| Lex Persona | Signature électronique | à vérifier | https://www.lex-persona.com/ | nj | devenu Goodflag : description OpenAPI publique (`docs.goodflag.com`) | — | signature électronique ; lot P14 livré (goodflag : 51 opérations) |
| Batappli | BTP, chantier, terrain | — | https://www.batappli.fr/ | priv | — | — | vérifié le 2026-12-21 : aucune documentation d'API sur le site de l'éditeur ni par recherche ; partenariat à demander |
| Obat | BTP, chantier, terrain | — | https://www.obat.fr/ | priv | — | — | vérifié le 2026-12-21 : aucune documentation d'API sur le site de l'éditeur ni par recherche ; partenariat à demander |
| Tolteck | BTP, chantier, terrain | — | https://www.tolteck.com/ | priv | — | — | vérifié le 2026-12-21 : aucune documentation d'API sur le site de l'éditeur ni par recherche ; partenariat à demander |
| Extrabat | BTP, chantier, terrain | clé (sur demande) | https://www.extrabat.com/ | priv | — | — | vérifié le 2026-12-21 : aucune documentation d'API sur le site de l'éditeur ni par recherche ; partenariat à demander |
| Graneet | BTP, chantier, terrain | — | https://www.graneet.com/ | priv | — | — | vérifié le 2026-12-21 : aucune documentation d'API sur le site de l'éditeur ni par recherche ; partenariat à demander |
| Sage Batigest | BTP, chantier, terrain | — | https://www.sage.com/fr-fr/ | priv | — | — | pas d'API publique connue |
| EBP Bâtiment | BTP, chantier, terrain | OAuth2 (EBP) | https://developpeurs.ebp.com/ | doc | à confirmer | — | voir EBP |
| Onaya | BTP, chantier, terrain | — | https://www.onaya.com/ | priv | — | — | vérifié le 2026-12-21 : aucune documentation d'API sur le site de l'éditeur ni par recherche ; partenariat à demander (Orisha Construction) |
| Finalcad | BTP, chantier, terrain | OAuth2 | https://www.finalcad.com/ | doc | documentation Postman, sans OpenAPI (2026-12-23) | à vérifier | suivi de chantier ; API de l'offre Entreprise |
| Archipad | BTP, chantier, terrain | — | https://www.archipad.com/ | priv | — | — | suivi de chantier |
| PlanRadar | BTP, chantier, terrain | clé | https://www.planradar.com/ | doc | OpenAPI servie dans l'application seulement (401 sans compte, 2026-12-23) | webhooks | suivi de chantier (Autriche, très présent en France) |
| Procore | BTP, chantier, terrain | OAuth2 | https://developers.procore.com/ | doc | OpenAPI 3.0 complète (`/api/v1/resource_groups/full_oas?version=1`, 3 463 opérations) | webhooks | gestion de chantier (grands comptes) ; connecteur `procore` (lot C7, périmètre) |
| Fieldwire | BTP, chantier, terrain | jeton | https://developers.fieldwire.com/ | doc | 634 blocs OpenAPI de la référence ; suite des listes dans les en-têtes `X-Has-More` et `X-Last-Synced-At` | webhooks | suivi de chantier |
| Batiprix | BTP, chantier, terrain | — | https://www.batiprix.com/ | priv | — | — | bibliothèque de prix ; pas d'API publique connue |
| PrestaShop | Commerce en ligne, caisse, places de marché | clé (webservice) | https://devdocs.prestashop-project.org/ | doc | webservice XML (pas d'OpenAPI) | modules | boutique hébergée par le marchand (adresse saisie) ; livré au lot P1 |
| WiziShop | Commerce en ligne, caisse, places de marché | à vérifier | https://www.wizishop.fr/ | doc | aucune description publique (documentation en application JavaScript, 403 le 2026-12-23) | — | reporté au lot C7 bis |
| Mirakl | Commerce en ligne, caisse, places de marché | clé (en-tête Authorization sans préfixe) | https://developer.mirakl.com/ | doc | OpenAPI par API, servie derrière l'authentification du portail (401 le 2026-12-23) | — | places de marché ; adresse propre à chaque opérateur ; reporté au lot C7 bis |
| Cdiscount Marketplace | Commerce en ligne, caisse, places de marché | OAuth2 | https://dev.cdiscount.com/ | nj | référence publique d'Octopia en pages (developer.octopia-io.net), aucune description lisible par machine trouvée | — | reporté au lot C7 bis |
| leboncoin (pro) | Commerce en ligne, caisse, places de marché | à vérifier | https://developers.leboncoin.fr/ | nj | à vérifier | — | API réservée aux partenaires ; reporté au lot C7 bis |
| Ankorstore | Commerce en ligne, caisse, places de marché | OAuth2 client_credentials | https://ankorstore.github.io/api-docs/ | doc | OpenAPI 3.1 inscrite dans la page (124 opérations, CC0 1.0 ; corps JSON:API `application/vnd.api+json`) | webhooks (HMAC-SHA256) | grossiste en ligne ; lot C7 septies livré (ankorstore : 67 opérations) |
| Hiboutik | Commerce en ligne, caisse, places de marché | Basic | https://www.hiboutik.com/api | doc | description JSON servie dans chaque compte seulement (Paramètres, API) | webhooks | caisse des commerçants ; adresse `{compte}.hiboutik.com` ; reporté au lot C7 bis |
| Zelty | Commerce en ligne, caisse, places de marché | jeton | https://api.zelty.fr/ | nj | documentation non joignable sans compte (403 le 2026-12-23) | webhooks | caisse des restaurants ; reporté au lot C7 bis |
| Lightspeed (caisse) | Commerce en ligne, caisse, places de marché | OAuth2 | https://developers.lightspeedhq.com/ | doc | plusieurs produits et API distincts (Retail R-Series et X-Series, K-Series, eCom), à étudier un par un | webhooks | caisse ; reporté au lot C7 bis |
| Zenchef | Agenda, rendez-vous, réservation | jeton | https://docs.zenchef.com/ | nj | documentation non joignable (502 et 404 le 2026-12-23) | webhooks | réservation de restaurants ; reporté au lot C7 bis |
| Mondial Relay | Transport, expédition, flotte | clé (webservice) | https://api.mondialrelay.com/ | doc | webservice SOAP / XML | — | points relais ; reporté au lot C7 bis (SOAP) |
| Chronopost | Transport, expédition, flotte | compte (webservice) | https://www.chronopost.fr/ | nj | SOAP | — | reporté au lot C7 bis (SOAP) |
| Boxtal | Transport, expédition, flotte | Basic (clés de l'application) / jeton | https://developer.boxtal.com/fr/fr/api-v3 | doc | OpenAPI 3.0.1 « API v3 » servie à l'application de documentation (14 opérations, sans licence) | webhooks signés (HMAC-SHA256, `x-bxt-signature`, encodage non documenté) | comparateur de transporteurs ; connecteur `boxtal` (lot C7 bis) |
| Sendcloud | Transport, expédition, flotte | OAuth2 client_credentials / Basic | https://sendcloud.dev/api/v3 | doc | OpenAPI 3.1, 34 fichiers (`sendcloud.dev/.openapi/v3/<domaine>/openapi.yaml`, Apache 2.0) | webhooks signés (HMAC-SHA256 hexadécimal du corps, `Sendcloud-Signature`) | connecteur `sendcloud` (lot C7 bis) |
| HelloAsso | Paiement, encaissement | OAuth2 client_credentials | https://dev.helloasso.com/ | doc | Swagger publié (à confirmer) | notifications | associations |
| Weezevent | Événements, webinaires, billetterie | OAuth2 client_credentials | https://docapi.weezevent.com/ | doc | OpenAPI 3.1 par API (WeezTicket, WeezAccess, WeezPay ; Apache 2.0) | webhooks créés par Weezevent, signés par PBKDF2-HMAC-SHA256 (`SIGNATURE_256`) | billetterie, contrôle d'accès, paiement sans espèces ; connecteur `weezevent` (lot C7 bis) |
| noCRM.io | CRM, ventes, prospection | clé | https://www.nocrm.io/api | doc | à confirmer | webhooks | CRM français ; livré (`nocrm`) |
| Axeptio | Marketing, e-mailing, SMS | à vérifier | https://www.axept.io/ | nj | aucune description publique trouvée (404 le 2026-12-23) | webhooks | consentement (RGPD) ; reporté au lot C7 ter |
| Didomi | Marketing, e-mailing, SMS | clé d'API échangée contre un jeton d'une heure (`POST /v1/sessions`) | https://developers.didomi.io/ | doc | OpenAPI 3.0.2 publique (`api.didomi.io/docs`, sans licence), inexacte (listes, pagination, schémas manquants) | webhooks | consentement (RGPD) ; reporté au lot C7 ter (description à corriger à la main) |
| Sarbacane | Marketing, e-mailing, SMS | clé | https://developers.sarbacane.com/ | doc | référence en pages HTML, aucune description lisible par machine | webhooks | e-mailing français ; reporté au lot C7 ter |
| iAdvize | Support client | jeton de 12 heures par adresse électronique et mot de passe (`oauth2/token`, moyen « session ») | https://docs.iadvize.dev/ | doc | schéma GraphQL (SDL) dans la documentation statique `graphql.iadvize.dev` (38 requêtes, 40 mutations, sans licence) ; API REST historique | webhooks | conversation client ; connecteur `iadvize` (lot C7 ter) |
| Agorapulse | Marketing, e-mailing, SMS | clé d'API dans l'en-tête `x-api-key` | https://api.agorapulse.com/docs | doc | OpenAPI 3.0 « Agorapulse Open API » (46 opérations, sans licence) | webhooks signés (`X-Hook-Signature`, HMAC-SHA256 ; aucun point d'abonnement décrit) | gestion des réseaux sociaux, éditeur français ; connecteur `agorapulse` (lot C7 quinquies) |
| Ringover | Téléphonie, SMS, centre d'appels | clé d'API dans `Authorization` (sans préfixe) | https://developer.ringover.com/ | doc | OpenAPI 3.1.1 « Ringover Public API » 2.1.0 (201 opérations, licence propriétaire) | webhooks signés (clé de signature rendue à la création) | téléphonie d'entreprise française ; connecteur `ringover` (lot C7 ter) |
| Diabolocom | Téléphonie, SMS, centre d'appels | à vérifier | https://www.diabolocom.com/ | doc | collection Postman seulement, aucune description OpenAPI publique | webhooks | centre de contact ; reporté au lot C7 ter |
| Kaspr | CRM, ventes, prospection | clé | https://developers.kaspr.io/ | nj | aucune description publique trouvée (2026-12-23) | — | enrichissement de contacts ; reporté au lot C7 ter |
| Dropcontact | CRM, ventes, prospection | clé | https://developer.dropcontact.com/ | doc | OpenAPI ✓ (connecteur `dropcontact`, lot C1) | — | enrichissement d'adresses e-mail (RGPD) |
| Plezi | Marketing, e-mailing, SMS | clé | https://www.plezi.co/ | nj | portail des développeurs injoignable, description de l'application en erreur (500 le 2026-12-23) | webhooks | marketing automation des PME ; reporté au lot C7 ter |
| OVHcloud | Développement, hébergement, supervision | compte de service OAuth 2.0 `client_credentials` (retenu) ; clé applicative signée (SHA-1) ; OAuth 2.0 par code | https://eu.api.ovh.com/console/ | doc | OpenAPI 3.0 par API (v1, sans licence) ✓ (connecteur `ovhcloud`, lot C7 quater) ; OpenAPI (v2) | — | signature SHA-1 des requêtes v1 non écrite (besoin crypto réservé au CTO) ; API v2 reportée (pagination par en-tête) |
| Scaleway | Développement, hébergement, supervision | clé (X-Auth-Token) | https://www.scaleway.com/en/developers/api/ | nj | OpenAPI 3.1 par produit (sans licence) ✓ (connecteur `scaleway`, lot C7 quater) | — | 13 produits retenus ; adaptateur propre de lyxal_infra à part |
| Gandi | Développement, hébergement, supervision | jeton (PAT) | https://api.gandi.net/docs/ | doc | référence en pages HTML (sources RAML non publiées), `openapi.json` servi 401 sans clé (2026-12-23) | webhooks | noms de domaine ; reporté au lot C7 quater |
| Infomaniak | Développement, hébergement, supervision | jeton d'API (retenu) ; OAuth 2.0 par code | https://developer.infomaniak.com/ | doc | OpenAPI 3.1.0 publique (`developer.infomaniak.com/openapi.json`, « MIT License » déclarée, texte introuvable) ✓ (connecteur `infomaniak`, lot C7 quater) | — | hébergement suisse très utilisé en France ; 8 services retenus |
| IONOS | Développement, hébergement, supervision | clé | https://developer.hosting.ionos.fr/ | nj | descriptions servies 401 sans compte (2026-12-23) | — | reporté au lot C7 quater |
| Doctolib | Santé | — | https://www.doctolib.fr/ | priv | — | — | pas d'API publique (intégrations réservées aux éditeurs partenaires) |
| Maiia | Santé | — | https://www.maiia.com/ | priv | — | — | pas d'API publique |
| Planity | Agenda, rendez-vous, réservation | — | https://www.planity.com/ | priv | — | — | pas d'API publique |
| Alan | Paie, RH, temps, recrutement | — | https://alan.com/ | priv | — | — | mutuelle ; API sur partenariat |
| Legalstart | Juridique | — | https://www.legalstart.fr/ | priv | — | — | pas d'API publique |
| Dolibarr | ERP, gestion commerciale | clé (DOLAPIKEY) | https://wiki.dolibarr.org/index.php/Module_Web_Services_API_REST_(developer) | doc | Swagger intégré à chaque instance (/api/index.php/explorer), aucune description statique (explorateur de la démonstration en 500 le 2026-12-23) | déclencheurs (modules) | ERP libre très utilisé par les TPE ; adresse saisie ; livré au lot P1 |
| Odoo | ERP, gestion commerciale | clé (JSON-2) / session | https://www.odoo.com/documentation/ | doc | JSON-RPC et API JSON-2 (pas d'OpenAPI ; modèles lus par l'API) | actions automatisées (webhooks sortants) | ERP (belge) très répandu ; adresse saisie ; livré au lot P1 |
| Divalto | ERP, gestion commerciale | — | https://www.divalto.com/ | doc | — | — | ERP ; API sur partenariat |
| WaveSoft | ERP, gestion commerciale | — | https://www.wavesoft.fr/ | priv | — | — | ERP des PME |
| Taleez | Paie, RH, temps, recrutement | clé secrète (en-tête `X-taleez-api-secret`) ou clé publique (`X-taleez-api-key`, lectures publiques) | https://api.taleez.com/ | doc | [OpenAPI 3.1](https://api.taleez.com/openapi.json) ✓ (41 op., sans licence, vérifié le 2026-12-22) ; connecteur `taleez` (lot C5, 38 op.) | à vérifier | logiciel de recrutement (ATS) français |
| Archireport | BTP, chantier, terrain | à vérifier | https://api.archireport.com/ | doc | non vérifié : service d'API joignable (version 6.40.0 le 2026-12-23), documentation derrière un jeton (401) | à vérifier | rapports et réserves de chantier ; présent dans Zapier |

## Inventaire dédoublonné

Trié par lot, puis intérêt, puis demande. Présence : N8 n8n, AP Activepieces, ZP Zapier, MK Make,
PD Pipedream, NG Nango.

Lignes « V1 (google) » couvertes par le connecteur `google` (PR V1-3, README « Connecteurs de la
V1, PR V1-3 ») : 36 services ; Google+ arrêté par Google (aucune API, aucune opération) ; Google
My Business couvert par les API Business Profile (`business_profile`) ; Google Workspace couvert
par les services de l'espace et `workspace_events` ; Google Maps limité à Places et Address
Validation (Routes et Geocoding absents de Discovery) ; Google Groups par Cloud Identity
(`groups`) et l'API d'administration (`admin`).

Lignes « V1 (microsoft) » et connecteur `microsoft` (PR V1-4, README « Connecteurs de la V1, PR
V1-4 ») : 29 services de Microsoft Graph v1.0. Couvertes : Teams (`teams`, `chats`, `teamwork`,
réunions et appels dans `communications` ; Teams Events par les événements virtuels de
`communications`, Teams Bot par les notifications d'activité seulement), Outlook (`outlook`) et
Outlook Calendar (`calendar`), Excel (`excel`, classeurs d'un fichier), OneDrive et OneDrive for
Business (`onedrive`), To Do (`todo`), SharePoint (`sharepoint`), Entra ID (`users`, `groups`,
`directory`, `applications`, `identity`, `role_management`, `devices`), Word (fichiers par
`onedrive` seulement : Graph n'a pas d'API d'édition de documents Word), Planner (`planner`),
People (`people`), OneNote (`onenote`), Graph Security (`security`), Intune (`intune`). Hors de
Graph, non faites (ROADMAP) : Power BI, Azure DevOps, Clarity, Dynamics 365 Business Central,
Dataverse, Dynamics 365 CRM, Azure Blob Storage et Azure Storage, Azure OpenAI, SQL Server,
Cosmos DB (API propres à chaque produit, autres hôtes et autres autorisations).

| # | Service | Catégorie | Authentification | OpenAPI ou spécification | Webhooks, déclencheurs | Présence | Rang Zapier | Intérêt FR | Lot |
| --: | :-- | :-- | :-- | :-- | :-- | :-- | --: | :-- | :-- |
| 1 | Pennylane | Comptabilité, trésorerie, dépenses | OAuth2 / clé/jeton | [référence](https://pennylane.readme.io/llms.txt) ✓ (≈ 190 op.) ; OpenAPI à confirmer | signature des abonnements (à confirmer) | 4 : MK NG PD ZP | 639 | très fort | B |
| 2 | Qonto | Banque, agrégation bancaire | — | [référence](https://docs.qonto.com/llms.txt) ✓ (≈ 190 op.) ; OpenAPI à obtenir | signature des abonnements (à confirmer) | 2 : MK ZP | 581 | très fort | B |
| 3 | Notion | Bureautique, notes, tableurs, bases | OAuth2 / clé/jeton / personnalisée | [openapi.json](https://developers.notion.com/openapi.json) ✓ (68 op.) | X-Notion-Signature (sha256=) + jeton de vérification | 6 : AP MK N8 NG PD ZP | 18 | fort | B |
| 4 | HubSpot | CRM, ventes, prospection | OAuth2 / clé/jeton / personnalisée | [catalogue des spécifications](https://api.hubspot.com/public/api/spec/v1/specs) ✓ (131 API, 1 454 op.) | X-HubSpot-Signature-v3 (HMAC-SHA256 Base64, méthode + adresse + corps + horodatage) | 6 : AP MK N8 NG PD ZP | 15 | fort | B |
| 5 | Shopify | Commerce en ligne, caisse, places de marché | OAuth2 / OAuth2 client_credentials / clé/jeton / personnalisée | [GraphQL Admin](https://shopify.dev/docs/api/admin-graphql) ✓ (298 requêtes, 532 mutations) | X-Shopify-Hmac-Sha256 (Base64) | 6 : AP MK N8 NG PD ZP | 42 | fort | B |
| 6 | Dropbox | Fichiers, documents, GED | OAuth2 / clé/jeton | [Stone](https://github.com/dropbox/dropbox-api-spec) ✓ (≈ 230 routes) | X-Dropbox-Signature (HMAC-SHA256 hex) + défi GET | 6 : AP MK N8 NG PD ZP | 68 | fort | B |
| 7 | Brevo | Marketing, e-mailing, SMS | clé/jeton | [swagger v3](https://api.brevo.com/v3/swagger_definition_v3.yml) ✓ (292 op.) | sans signature (jeton ou Basic sur l'adresse) | 6 : AP MK N8 NG PD ZP | 49 | fort | B |
| 8 | WhatsApp Business | Messagerie, chat, visio | clé/jeton / personnalisée | [facebook/openapi](https://github.com/facebook/openapi) ✓ (113 op.) | X-Hub-Signature-256 + défi GET hub.challenge | 5 : AP MK NG PD ZP | 165 | fort | B |
| 9 | GitHub | Développement, hébergement, supervision | OAuth2 / application (GitHub App) / clé/jeton / personnalisée | [rest-api-description](https://github.com/github/rest-api-description) ✓ (1 288 op.) | X-Hub-Signature-256 (sha256=, sans horodatage) | 6 : AP MK N8 NG PD ZP | 125 | moyen | B |
| 10 | Google Sheets | Bureautique, notes, tableurs, bases | OAuth2 / personnalisée | [Discovery](https://www.googleapis.com/discovery/v1/apis) ✓ | décl. N8, AP 4, PD 8 | 6 : AP MK N8 NG PD ZP | 1 | fort | V1 (google) |
| 11 | Gmail | Messagerie, chat, visio | OAuth2 / personnalisée | [Discovery](https://www.googleapis.com/discovery/v1/apis) ✓ | décl. N8, AP 4, PD 5 ; webhooks (NG) | 6 : AP MK N8 NG PD ZP | 2 | fort | V1 (google) |
| 12 | Google Drive | Fichiers, documents, GED | OAuth2 / personnalisée | [Discovery](https://www.googleapis.com/discovery/v1/apis) ✓ | décl. N8, AP 3, PD 17 ; webhooks (NG) | 6 : AP MK N8 NG PD ZP | 13 | fort | V1 (google) |
| 13 | Slack | Messagerie, chat, visio | OAuth2 / clé/jeton / deux étapes / personnalisée | [documentation des méthodes](https://docs.slack.dev/reference/methods) ✓ (384 méthodes, 304 op.) ; [slack-api-specs](https://github.com/slackapi/slack-api-specs) (ancienne, exemples) | v0 (V1 ✓) | 6 : AP MK N8 NG PD ZP | 8 | fort | V1 (slack) |
| 14 | Google Calendar | Agenda, rendez-vous, réservation | OAuth2 / personnalisée | [Discovery](https://www.googleapis.com/discovery/v1/apis) ✓ | canal watch (V1 ✓) | 6 : AP MK N8 NG PD ZP | 11 | fort | V1 (google) |
| 15 | Stripe | Paiement, encaissement | Basic / OAuth2 / clé/jeton | [stripe/openapi](https://github.com/stripe/openapi) ✓ (612 op.) | Stripe-Signature (HMAC-SHA256 horodaté) | 6 : AP MK N8 NG PD ZP | 20 | fort | V1 (stripe) |
| 16 | Google Docs | Fichiers, documents, GED | OAuth2 / personnalisée | [Discovery](https://www.googleapis.com/discovery/v1/apis) ✓ | décl. AP 1, PD 2 | 6 : AP MK N8 NG PD ZP | 31 | fort | V1 (google) |
| 17 | Google Tasks | Projets, tâches, temps | OAuth2 | [Discovery](https://www.googleapis.com/discovery/v1/apis) ✓ | décl. AP 1, PD 2 | 6 : AP MK N8 NG PD ZP | 52 | fort | V1 (google) |
| 18 | Google Contacts | CRM, ventes, prospection | OAuth2 | [Discovery](https://www.googleapis.com/discovery/v1/apis) ✓ | décl. AP 1, PD 4 | 6 : AP MK N8 NG PD ZP | 54 | fort | V1 (google) |
| 19 | Microsoft Teams | Messagerie, chat, visio | OAuth2 | [msgraph-metadata](https://github.com/microsoftgraph/msgraph-metadata) ✓ (18 094 op.) | décl. N8, AP 4, PD 6 ; webhooks (NG) | 6 : AP MK N8 NG PD ZP | 87 | fort | V1 (microsoft) |
| 20 | Google Chat | Messagerie, chat, visio | OAuth2 | [Discovery](https://www.googleapis.com/discovery/v1/apis) ✓ | décl. AP 2, PD 1 | 6 : AP MK N8 NG PD ZP | 101 | fort | V1 (google) |
| 21 | Google Slides | Fichiers, documents, GED | OAuth2 / personnalisée | [Discovery](https://www.googleapis.com/discovery/v1/apis) ✓ | décl. PD 1 | 6 : AP MK N8 NG PD ZP | 153 | fort | V1 (google) |
| 22 | Google Forms | Formulaires, sondages | OAuth2 / personnalisée | [Discovery](https://www.googleapis.com/discovery/v1/apis) ✓ | décl. AP 1, PD 2 | 5 : AP MK NG PD ZP | 17 | fort | V1 (google) |
| 23 | Microsoft Outlook | Marketing, e-mailing, SMS | OAuth2 | [msgraph-metadata](https://github.com/microsoftgraph/msgraph-metadata) ✓ (18 094 op.) | abonnement Graph (V1 ✓) | 5 : AP N8 NG PD ZP | 23 | fort | V1 (microsoft) |
| 24 | Google Ads | Réseaux sociaux, publicité | OAuth2 | [Discovery](https://www.googleapis.com/discovery/v1/apis) ✓ | décl. AP 1, PD 2 | 5 : AP N8 NG PD ZP | 37 | fort | V1 (google) |
| 25 | Microsoft Excel | Analytique, BI | OAuth2 | [msgraph-metadata](https://github.com/microsoftgraph/msgraph-metadata) ✓ (18 094 op.) | décl. AP 4, PD 4 | 5 : AP N8 NG PD ZP | 56 | fort | V1 (microsoft) |
| 26 | YouTube | Messagerie, chat, visio | OAuth2 | [Discovery](https://www.googleapis.com/discovery/v1/apis) ✓ | décl. AP 1 | 5 : AP MK N8 NG ZP | 61 | fort | V1 (google) |
| 27 | Microsoft One Drive | Fichiers, documents, GED | OAuth2 | [msgraph-metadata](https://github.com/microsoftgraph/msgraph-metadata) ✓ (18 094 op.) | décl. N8, AP 1, PD 2 | 5 : AP MK N8 PD ZP | 100 | fort | V1 (microsoft) |
| 28 | Microsoft To Do | Projets, tâches, temps | OAuth2 | [msgraph-metadata](https://github.com/microsoftgraph/msgraph-metadata) ✓ (18 094 op.) | décl. AP 4, PD 2 | 5 : AP MK N8 PD ZP | 108 | fort | V1 (microsoft) |
| 29 | Google BigQuery | Bureautique, notes, tableurs, bases | OAuth2 / personnalisée | [Discovery](https://www.googleapis.com/discovery/v1/apis) ✓ | décl. AP 4 | 5 : AP N8 NG PD ZP | 192 | fort | V1 (google) |
| 30 | Google Analytics | Analytique, BI | OAuth2 | [Discovery](https://www.googleapis.com/discovery/v1/apis) ✓ | décl. PD 1 | 5 : MK N8 NG PD ZP | 228 | fort | V1 (google) |
| 31 | Microsoft Power BI | Analytique, BI | OAuth2 | [msgraph-metadata](https://github.com/microsoftgraph/msgraph-metadata) ✓ (18 094 op.) | décl. PD 3 | 5 : AP MK NG PD ZP | 2075 | fort | V1 (microsoft) |
| 32 | Microsoft Share Point | Fichiers, documents, GED | OAuth2 | [msgraph-metadata](https://github.com/microsoftgraph/msgraph-metadata) ✓ (18 094 op.) | décl. N8, AP 8, PD 5 | 4 : AP N8 PD ZP | 116 | fort | V1 (microsoft) |
| 33 | Google Meet | Messagerie, chat, visio | — | [Discovery](https://www.googleapis.com/discovery/v1/apis) ✓ | — | 4 : MK NG PD ZP | 587 | fort | V1 (google) |
| 34 | Google Search Console | Marketing, e-mailing, SMS | OAuth2 | [Discovery](https://www.googleapis.com/discovery/v1/apis) ✓ | — | 4 : AP MK NG PD |  | fort | V1 (google) |
| 35 | Google Cloud Storage | Fichiers, documents, GED | OAuth2 / OIDC | [Discovery](https://www.googleapis.com/discovery/v1/apis) ✓ | décl. AP 2 | 4 : AP MK N8 NG |  | fort | V1 (google) |
| 36 | Google+ | Messagerie, chat, visio | OAuth2 | [Discovery](https://www.googleapis.com/discovery/v1/apis) ✓ | — ; webhooks (NG) | 3 : MK NG PD |  | fort | V1 (google) |
| 37 | Azure DevOps | Autre | Basic / personnalisée | [msgraph-metadata](https://github.com/microsoftgraph/msgraph-metadata) ✓ (18 094 op.) | décl. AP 2, PD 1 | 5 : AP MK NG PD ZP | 548 | moyen | V1 (microsoft) |
| 38 | Microsoft Entra ID | Identité, sécurité | — | [msgraph-metadata](https://github.com/microsoftgraph/msgraph-metadata) ✓ (18 094 op.) | — | 4 : MK NG PD ZP | 710 | moyen | V1 (microsoft) |
| 39 | Google Business Profile | Commerce en ligne, caisse, places de marché | OAuth2 | [Discovery](https://www.googleapis.com/discovery/v1/apis) ✓ | décl. N8 | 3 : MK N8 ZP | 53 | moyen | V1 (google) |
| 40 | Microsoft Word | Bureautique, notes, tableurs, bases | — | [msgraph-metadata](https://github.com/microsoftgraph/msgraph-metadata) ✓ (18 094 op.) | — | 3 : NG PD ZP | 967 | moyen | V1 (microsoft) |
| 41 | Microsoft Clarity | Analytique, BI | clé/jeton | [msgraph-metadata](https://github.com/microsoftgraph/msgraph-metadata) ✓ (18 094 op.) | — | 3 : NG PD ZP | 1627 | moyen | V1 (microsoft) |
| 42 | Microsoft Dynamics 365 Business Central | CRM, ventes, prospection | OAuth2 | [msgraph-metadata](https://github.com/microsoftgraph/msgraph-metadata) ✓ (18 094 op.) | décl. AP 1 | 3 : AP MK ZP | 1869 | moyen | V1 (microsoft) |
| 43 | Microsoft 365 Planner | Bureautique, notes, tableurs, bases | OAuth2 | [msgraph-metadata](https://github.com/microsoftgraph/msgraph-metadata) ✓ (18 094 op.) | décl. AP 3, PD 3 | 3 : AP MK PD |  | moyen | V1 (microsoft) |
| 44 | Microsoft 365 People | CRM, ventes, prospection | OAuth2 | [msgraph-metadata](https://github.com/microsoftgraph/msgraph-metadata) ✓ (18 094 op.) | décl. AP 1, PD 1 | 3 : AP MK PD |  | moyen | V1 (microsoft) |
| 45 | Google Translate | Fichiers, documents, GED | OAuth2 | [Discovery](https://www.googleapis.com/discovery/v1/apis) ✓ | — | 3 : AP MK N8 |  | moyen | V1 (google) |
| 46 | Microsoft Dataverse | CRM, ventes, prospection | OAuth2 | [msgraph-metadata](https://github.com/microsoftgraph/msgraph-metadata) ✓ (18 094 op.) | — | 3 : N8 NG PD |  | moyen | V1 (microsoft) |
| 47 | Microsoft Teams Bot | Messagerie, chat, visio | OAuth2 / personnalisée | [msgraph-metadata](https://github.com/microsoftgraph/msgraph-metadata) ✓ (18 094 op.) | — ; webhooks (NG) | 3 : AP NG PD |  | moyen | V1 (microsoft) |
| 48 | Microsoft OneNote | Bureautique, notes, tableurs, bases | OAuth2 | [msgraph-metadata](https://github.com/microsoftgraph/msgraph-metadata) ✓ (18 094 op.) | décl. AP 1 | 2 : AP ZP | 168 | moyen | V1 (microsoft) |
| 49 | Microsoft Dynamics 365 CRM | CRM, ventes, prospection | — | [msgraph-metadata](https://github.com/microsoftgraph/msgraph-metadata) ✓ (18 094 op.) | — | 2 : MK ZP | 204 | moyen | V1 (microsoft) |
| 50 | Google Groups | Bureautique, notes, tableurs, bases | — | [Discovery](https://www.googleapis.com/discovery/v1/apis) ✓ | — | 2 : MK ZP | 469 | moyen | V1 (google) |
| 51 | Microsoft Teams Events | Messagerie, chat, visio | — | [msgraph-metadata](https://github.com/microsoftgraph/msgraph-metadata) ✓ (18 094 op.) | — | 2 : PD ZP | 1037 | moyen | V1 (microsoft) |
| 52 | Google My Business | Marketing, e-mailing, SMS | OAuth2 | [Discovery](https://www.googleapis.com/discovery/v1/apis) ✓ | décl. AP 1, PD 3 | 2 : AP PD |  | moyen | V1 (google) |
| 53 | Microsoft Outlook Calendar | Bureautique, notes, tableurs, bases | OAuth2 | [msgraph-metadata](https://github.com/microsoftgraph/msgraph-metadata) ✓ (18 094 op.) | décl. PD 4 | 2 : AP PD |  | moyen | V1 (microsoft) |
| 54 | Google Photos (legacy) | Fichiers, documents, GED | — | [Discovery](https://www.googleapis.com/discovery/v1/apis) ✓ | — | 2 : MK PD |  | moyen | V1 (google) |
| 55 | Google Workspace | Bureautique, notes, tableurs, bases | OAuth2 / personnalisée | [Discovery](https://www.googleapis.com/discovery/v1/apis) ✓ | décl. AP 3, PD 4 | 2 : AP PD |  | moyen | V1 (google) |
| 56 | Google Cloud Vision | Analytique, BI | — | [Discovery](https://www.googleapis.com/discovery/v1/apis) ✓ | — | 2 : MK PD |  | moyen | V1 (google) |
| 57 | Google Merchant Center | Commerce en ligne, caisse, places de marché | — | [Discovery](https://www.googleapis.com/discovery/v1/apis) ✓ | décl. PD 1 | 2 : MK PD |  | moyen | V1 (google) |
| 58 | Microsoft Dynamics Crm | CRM, ventes, prospection | OAuth2 | [msgraph-metadata](https://github.com/microsoftgraph/msgraph-metadata) ✓ (18 094 op.) | décl. AP 5 | 2 : AP N8 |  | moyen | V1 (microsoft) |
| 59 | Azure Blob Storage | Fichiers, documents, GED | personnalisée | [msgraph-metadata](https://github.com/microsoftgraph/msgraph-metadata) ✓ (18 094 op.) | — | 2 : AP NG |  | moyen | V1 (microsoft) |
| 60 | Google Keep | Fichiers, documents, GED | — | [Discovery](https://www.googleapis.com/discovery/v1/apis) ✓ | — | 2 : MK PD |  | moyen | V1 (google) |
| 61 | Google Maps | Voyage, mobilité | clé/jeton | [Discovery](https://www.googleapis.com/discovery/v1/apis) ✓ | — | 2 : MK NG |  | moyen | V1 (google) |
| 62 | OneDrive for Business | Fichiers, documents, GED | — | [msgraph-metadata](https://github.com/microsoftgraph/msgraph-metadata) ✓ (18 094 op.) | — | 2 : MK NG |  | moyen | V1 (microsoft) |
| 63 | Google Workspace Admin | Développement, hébergement, supervision | — | [Discovery](https://www.googleapis.com/discovery/v1/apis) ✓ | — | 3 : MK NG ZP | 299 | faible | V1 (google) |
| 64 | Google Vertex AI | IA | personnalisée | [Discovery](https://www.googleapis.com/discovery/v1/apis) ✓ | — | 3 : AP PD ZP | 1513 | faible | V1 (google) |
| 65 | Azure OpenAI | IA | personnalisée | [msgraph-metadata](https://github.com/microsoftgraph/msgraph-metadata) ✓ (18 094 op.) | — | 3 : AP MK ZP | 1436 | faible | V1 (microsoft) |
| 66 | Google Gemini | Développement, hébergement, supervision | clé/jeton | [Discovery](https://www.googleapis.com/discovery/v1/apis) ✓ | — | 3 : AP NG PD |  | faible | V1 (google) |
| 67 | Microsoft SQL Server | Autre | personnalisée | [msgraph-metadata](https://github.com/microsoftgraph/msgraph-metadata) ✓ (18 094 op.) | décl. AP 1, PD 2 | 2 : AP PD |  | faible | V1 (microsoft) |
| 68 | Azure Storage | Autre | OAuth2 / clé/jeton | [msgraph-metadata](https://github.com/microsoftgraph/msgraph-metadata) ✓ (18 094 op.) | décl. PD 3 | 2 : N8 PD |  | faible | V1 (microsoft) |
| 69 | Google Classroom | Formation, éducation | — | [Discovery](https://www.googleapis.com/discovery/v1/apis) ✓ | décl. PD 4 | 2 : MK PD |  | faible | V1 (google) |
| 70 | Azure Cosmos Db | Autre | — | [msgraph-metadata](https://github.com/microsoftgraph/msgraph-metadata) ✓ (18 094 op.) | — | 2 : N8 PD |  | faible | V1 (microsoft) |
| 71 | Google Books | Autre | OAuth2 | [Discovery](https://www.googleapis.com/discovery/v1/apis) ✓ | — | 2 : N8 PD |  | faible | V1 (google) |
| 72 | Google Perspective | Autre | OAuth2 | [Discovery](https://www.googleapis.com/discovery/v1/apis) ✓ | — | 2 : N8 PD |  | faible | V1 (google) |
| 73 | google-play | Développement, hébergement, supervision | OAuth2 | [Discovery](https://www.googleapis.com/discovery/v1/apis) ✓ | — | 2 : NG PD |  | faible | V1 (google) |
| 74 | Microsoft Graph Security | Autre | OAuth2 | [msgraph-metadata](https://github.com/microsoftgraph/msgraph-metadata) ✓ (18 094 op.) | — | 2 : N8 PD |  | faible | V1 (microsoft) |
| 75 | Microsoft Intune | Développement, hébergement, supervision | — | [msgraph-metadata](https://github.com/microsoftgraph/msgraph-metadata) ✓ (18 094 op.) | — | 2 : MK NG |  | faible | V1 (microsoft) |
| 76 | PayFit | Paie, RH, temps, recrutement | OAuth2 | [OpenAPI Partner](https://developers.payfit.io/openapi/partner-api.json) ✓ (30 op. dont 1 propre ; 3 exclues) | webhooks | 2 : MK NG |  | très fort | C1 (payfit) |
| 77 | Lucca | Paie, RH, temps, recrutement | — | [OpenAPI 2024-11-01](https://developers.luccasoftware.com/openapi-specs/lucca-api@2024-11-01.json) ✓ (Apache 2.0 ; 76 op. dont 1 propre ; 3 exclues) | webhooks | 1 : PD |  | très fort | C1 (lucca) |
| 78 | Yousign | Signature électronique | — | [OpenAPI v3](https://developers.youtrust.com/openapi/public-api-v3.json) ✓ (161 op. ; 17 exclues) | X-Yousign-Signature-256 | 1 : MK |  | très fort | C1 (yousign) |
| 79 | Dropcontact | CRM, ventes, prospection | clé/jeton | [OpenAPI](https://developer.dropcontact.com/openapi.json) ✓ (6 op.) | — | 5 : MK N8 NG PD ZP | 2116 | très fort | C1 (dropcontact) |
| 80 | INSEE Sirene | Administration, données publiques, entreprises | clé (portail API INSEE) | [OpenAPI Sirene 3.11](https://api-apimanager.insee.fr/) ✓ (8 op.) | — | 0 : — |  | très fort | C1 (insee_sirene) |
| 81 | API Recherche d'entreprises | Administration, données publiques, entreprises | aucune | [OpenAPI 3.0](https://recherche-entreprises.api.gouv.fr/openapi.json) ✓ (2 op., MIT) | — | 0 : — |  | très fort | C2 (recherche_entreprises) |
| 82 | Géoplateforme IGN (géocodage de la Base adresse nationale) | Administration, données publiques, entreprises | aucune | [OpenAPI 3.1](https://data.geopf.fr/geocodage/openapi.yaml) ✓ (15 op., Licence ouverte 2.0) | — | 0 : — |  | très fort | C2 (geoplateforme) |
| 83 | ADEME (DPE, entreprises RGE) | BTP, chantier, terrain | aucune | data-fair `api-docs.json` par jeu ✓ (RGE 14 op., DPE 12 op.) | — | 0 : — |  | très fort | C2 (data_ademe) |
| 84 | API Carto IGN (cadastre, urbanisme) | Administration, données publiques, entreprises | aucune | YAML par module ✓ (37 op.) | — | 0 : — |  | très fort | C2 (api_carto) |
| 85 | API Géo (découpage administratif) | Administration, données publiques, entreprises | aucune | [Swagger 2.0](https://geo.api.gouv.fr/definition.yml) ✓ (13 op.) | — | 0 : — |  | très fort | C2 (api_geo) |
| 86 | Jours fériés (calendrier.api.gouv.fr) | Administration, données publiques, entreprises | aucune | [OpenAPI 3.0](https://calendrier.api.gouv.fr/jours-feries/openapi.yml) ✓ (2 op.) | — | 0 : — |  | très fort | C2 (jours_feries) |
| 87 | Portails Opendatasoft publics (BODACC, BOAMP, BALO, annuaire de l'administration, open.urssaf.fr, data.economie.gouv.fr) | Administration, données publiques, entreprises | aucune (clé facultative) | Explore API v2 d'Opendatasoft ✓ (16 op., non recopiable) | — | 0 : — |  | très fort | C2 (7 connecteurs, un par portail) ; P1 (connecteur générique) |
| 88 | API Mon entreprise (URSSAF) | Administration, données publiques, entreprises | aucune | [OpenAPI 3.0](https://mon-entreprise.urssaf.fr/api/v1/openapi.json) ✓ (6 op.) | — | 0 : — |  | très fort | C2 (mon_entreprise) |
| 89 | API RNB (Référentiel national des bâtiments) | BTP, chantier, terrain | aucune (lecture) / jeton (écriture) | [OpenAPI 3.1](https://rnb-api.beta.gouv.fr/api/alpha/schema/) ✓ (29 op.) | — | 0 : — |  | très fort | C2 (rnb, lectures) |
| 90 | API Gels des avoirs (DG Trésor) | Administration, données publiques, entreprises | aucune | non vérifié (hôte non joignable) | — | 0 : — |  | très fort | C2 reporté |
| 91 | Sitadel (permis de construire, SDES) | BTP, chantier, terrain | aucune | non vérifié (aucune description trouvée) | — | 0 : — |  | très fort | C2 reporté |
| 92 | La Poste (Colissimo, suivi, adresses) | Transport, expédition, flotte | clé | catalogue Okapi (non vérifié) | — | 0 : — |  | très fort | lot P11 livré pour les étiquettes (colissimo : 9 opérations) ; suivi et adresses reportés (Okapi) |
| 93 | France Travail (ex-Pôle emploi) | Paie, RH, temps, recrutement | OAuth2 client_credentials | documentation par API (non vérifié) | — | 0 : — |  | très fort | C3 reporté (descriptions servies à un compte) |
| 94 | Météo-France | Administration, données publiques, entreprises | clé (portail) | Swagger par API ✓ (20 API publiques) | — | 0 : — |  | très fort | C3 reporté (descriptions incomplètes, clé non documentée) |
| 95 | Légifrance (DILA, PISTE) | Juridique | OAuth2 client_credentials (compte PISTE) | [Swagger 2.0](https://raw.githubusercontent.com/betagouv/api_gouv_swaggers/main/swaggers/api-legifrance-v2.json) ✓ (61 op., Licence ouverte 2.0) | — | 0 : — |  | très fort | C3 (legifrance) |
| 96 | Judilibre (Cour de cassation, PISTE) | Juridique | OAuth2 client_credentials (compte PISTE) | [OpenAPI 3.0](https://raw.githubusercontent.com/Cour-de-cassation/judilibre-search/dev/public/JUDILIBRE-public.json) ✓ (8 op.) | — | 0 : — |  | très fort | C3 (judilibre) |
| 97 | INSEE (Melodi, séries chronologiques, métadonnées) | Administration, données publiques, entreprises | clé (portail API INSEE) | descriptions du portail API INSEE | — | 0 : — |  | très fort | C3 (insee_melodi, insee_series, insee_metadonnees) |
| 98 | La bonne alternance | Paie, RH, temps, recrutement | clé (compte) | [OpenAPI 3.1](https://api.apprentissage.beta.gouv.fr/api/swagger.json) ✓ (18 op., Etalab-2.0) | — | 0 : — |  | très fort | C3 (la_bonne_alternance) |
| 99 | BDNB (CSTB) | BTP, chantier, terrain | aucune / clé (compte) | non vérifié (portail Gravitee) | — | 0 : — |  | très fort | C3 (bdnb) |
| 100 | Webstat (Banque de France) | Administration, données publiques, entreprises | clé (compte) | non vérifié | — | 0 : — |  | très fort | C3 (webstat) |
| 101 | INPI (Registre national des entreprises) | Administration, données publiques, entreprises | identifiant et mot de passe → jeton de session | documentation PDF seulement (connecteur écrit à la main, lectures) | — | 0 : — |  | très fort | CM1 (inpi_rne) |
| 102 | Plateformes agréées (norme AFNOR XP Z12-013) | Facturation, devis, facturation électronique | OAuth2 (selon la plateforme) | norme de décembre 2026 téléchargeable gratuitement sur le site de l'AFNOR ; fichiers associés (format non vérifié) | selon la plateforme | 0 : — |  | très fort | C4 reporté (compte AFNOR) |
| 103 | Chorus Pro (AIFE) | Facturation, devis, facturation électronique | OAuth2 client_credentials (PISTE) + compte technique | Swagger sur PISTE ; copie publique partielle (Factures, 22 op.) | — | 0 : — |  | très fort | CM2 (chorus_pro : API « Factures ») |
| 104 | Sellsy | CRM, ventes, prospection | OAuth2 / OAuth2 client_credentials | [OpenAPI v2](https://docs.sellsy.com/api/v2/dist/sellsy.v2.latest.yaml) ✓ (449 op. décrites) | — ; webhooks (NG) | 4 : MK NG PD ZP | 702 | très fort | C4 (sellsy) |
| 105 | Axonaut | ERP, gestion commerciale | clé (userApiKey) | [OpenAPI 3.0](https://axonaut.com/api/v2/doc.json) ✓ (136 op.) | webhooks | 3 : MK PD ZP | 549 | très fort | C4 (axonaut) |
| 106 | VosFactures | Facturation, devis, facturation électronique | — | — | webhooks | 2 : MK PD |  | très fort | lot P4 livré (vosfactures : 64 opérations) |
| 107 | Evoliz | Facturation, devis, facturation électronique | clé + secret (jeton par appel de connexion) | [OpenAPI](https://www.evoliz.io/api-docs/api-docs.yaml) ✓ (236 op.) | à vérifier | 1 : ZP | 1186 | très fort | CM1 (evoliz) |
| 108 | Abby | Facturation, devis, facturation électronique | clé (Bearer) / OAuth2 | [OpenAPI 3.0](https://api.abby.fr/api-docs/public.json) ✓ (166 op.) | webhooks | 1 : MK |  | très fort | C4 (abby) |
| 109 | Tiime | Comptabilité, trésorerie, dépenses | — | à vérifier | à vérifier | 1 : MK |  | très fort | C4 reporté (description servie à un compte) |
| 110 | Docoon | Facturation, devis, facturation électronique | à vérifier | à vérifier | — | 0 : — |  | très fort | C4 reporté (aucune description publique) |
| 111 | Esker | Facturation, devis, facturation électronique | à vérifier | à vérifier | — | 0 : — |  | très fort | C4 reporté (aucune description publique) |
| 112 | Generix (Invoice Services) | Facturation, devis, facturation électronique | à vérifier | à vérifier | — | 0 : — |  | très fort | C4 reporté (aucune description publique) |
| 113 | Iopole | Facturation, devis, facturation électronique | OAuth2 | à vérifier | à vérifier | 0 : — |  | très fort | C4 reporté (description servie à un jeton) |
| 114 | iPaidThat | Comptabilité, trésorerie, dépenses | à vérifier | à vérifier | — | 0 : — |  | très fort | C4 reporté (aucune description publique) |
| 115 | Libeo | Facturation, devis, facturation électronique | OAuth2 | à vérifier | à vérifier | 0 : — |  | très fort | C4 reporté (documentation injoignable) |
| 116 | Silae | Paie, RH, temps, recrutement | OAuth2 | à confirmer | — | 0 : — |  | très fort | C5 reporté (documentation derrière une connexion) |
| 117 | Factorial | Paie, RH, temps, recrutement | OAuth2 / clé/jeton | [OpenAPI 3.1](https://api.factorialhr.com/oas) ✓ (615 op.) | webhooks | 3 : MK NG ZP | 1937 | très fort | C5 (factorial) |
| 118 | Welcome to the Jungle (Welcome Kit) | Paie, RH, temps, recrutement | jeton | à confirmer | webhooks | 0 : — |  | très fort | lot P8 livré (welcome_to_the_jungle : 33 opérations) |
| 119 | Combo (ex-Snapshift) | Paie, RH, temps, recrutement | clé | à vérifier | à vérifier | 0 : — |  | très fort | C5 reporté (aucune description publique) |
| 120 | Edenred (Ticket Restaurant) | Paie, RH, temps, recrutement | OAuth2 | à vérifier | à vérifier | 0 : — |  | très fort | C5 reporté (description servie à un compte) |
| 121 | Expensya | Comptabilité, trésorerie, dépenses | OAuth2 | à vérifier | à vérifier | 0 : — |  | très fort | C5 reporté (aucune description publique) |
| 122 | N2F | Comptabilité, trésorerie, dépenses | clé | à vérifier | — | 0 : — |  | très fort | C5 reporté (aucune description publique) |
| 123 | Skello | Paie, RH, temps, recrutement | clé | à vérifier | à vérifier | 0 : — |  | très fort | C5 reporté (aucune description publique) |
| 124 | Swile | Paie, RH, temps, recrutement | OAuth2 | à vérifier | à vérifier | 0 : — |  | très fort | C5 reporté (aucune description publique de l'API française) |
| 125 | URSSAF (API Tierce déclaration, API Tiers de prestation) | Administration, données publiques, entreprises | OAuth2 client_credentials | Swagger sur le portail (non vérifié) ; copies publiques partielles (Pajemploi 12 op., Tiers de prestation 3 op.) | — | 0 : — |  | très fort | C5 (urssaf_tiers_prestation) ; Tierce déclaration reportée |
| 126 | API DSN (net-entreprises, MSA) | Administration, données publiques, entreprises | identifiants du déclarant ou du concentrateur → jeton DSNLogin | guide PDF v6.9 (pas de description lisible par machine) | — | 0 : — |  | très fort | C5 (plan propre) |
| 127 | API DPAE (URSSAF) | Administration, données publiques, entreprises | identifiants du déclarant → jeton (modèle de l'API DSN) | Swagger sur le portail URSSAF (non vérifié) | — | 0 : — |  | très fort | C5 (plan propre) |
| 128 | Taleez | Paie, RH, temps, recrutement | clé secrète (en-tête) | [OpenAPI 3.1](https://api.taleez.com/openapi.json) ✓ (41 op.) | à vérifier | 0 : — |  | très fort | C5 (taleez) |
| 129 | HelloAsso | Paiement, encaissement | OAuth2 client_credentials / code PKCE (partenaire) | [OpenAPI 3.0.1](https://api.helloasso.com/v5/swagger/public/swagger.json) ✓ (36 op., sans licence) | notifications signées (HMAC-SHA256, `x-ha-signature`) | 2 : MK ZP | 717 | très fort | C6 (helloasso) |
| 130 | SumUp | Paiement, encaissement | clé (Bearer) / OAuth2 | [OpenAPI 3.0.3](https://developer.sumup.com/openapi.json) ✓ (48 op., Apache 2.0) | webhooks | 1 : PD |  | très fort | C6 (sumup) |
| 131 | Bridge (Bankin') | Banque, agrégation bancaire | en-têtes Client-Id et Client-Secret + jeton d'utilisateur par appel | blocs OpenAPI 3.1 de la référence readme.io ✓ (44 op.) | webhooks signés | 1 : PD |  | très fort | CM2 (bridge) |
| 132 | Mangopay | Paiement, encaissement | OAuth2 client_credentials / Basic | description refusée sans compte (401) | notifications (GET sans signature) | 1 : MK |  | très fort | C6 reporté (aucune description servie sans compte) |
| 133 | Spendesk | Comptabilité, trésorerie, dépenses | OAuth2 client_credentials (clé d'API) / code PKCE | [OpenAPI 3.1](https://developer.spendesk.com/openapi/spendesk-public-api.json) ✓ (124 op., sans licence) | webhooks signés (secret rendu à la création) | 1 : NG |  | très fort | C6 (spendesk) |
| 134 | Alma | Paiement, encaissement | clé (`Authorization: Alma-Auth`) | blocs OpenAPI de la référence readme.io (17 op., sans licence) | webhooks | 0 : — |  | très fort | CM1 (alma) |
| 135 | Fintecture | Paiement, encaissement | OAuth2 client_credentials + signature HTTP | blocs OpenAPI 3.0.3 de la référence readme.io ✓ (73 op.) | webhooks chiffrés (reportés) | 0 : — |  | très fort | CM3 (fintecture) |
| 136 | HiPay | Paiement, encaissement | Basic | documentation HTML seule | notifications signées (SHA) | 0 : — |  | très fort | C6 reporté (aucune description lisible par machine) |
| 137 | Lemonway | Paiement, encaissement | OAuth2 client_credentials | fichiers listés par la référence, non servis sans compte (404) | notifications | 0 : — |  | très fort | C6 reporté (aucune description servie sans compte) |
| 138 | Lyra / PayZen / Systempay | Paiement, encaissement | Basic | documentation HTML seule | IPN signée (HMAC-SHA256) | 0 : — |  | très fort | C6 reporté (aucune description lisible par machine) |
| 139 | PayPlug | Paiement, encaissement | clé (Bearer) | documentation HTML seule | notification sans signature (relire l'objet par l'API) | 0 : — |  | très fort | lot P3 livré (payplug : 16 opérations) |
| 140 | Powens (Budget Insight) | Banque, agrégation bancaire | jeton | non trouvée sans compte | webhooks | 0 : — |  | très fort | C6 reporté (aucune description servie sans compte) |
| 141 | Shine | Banque, agrégation bancaire | OAuth2 | référence readme.io, aucune description servie | à vérifier | 0 : — |  | très fort | C6 reporté (aucune description lisible par machine) |
| 142 | Stancer | Paiement, encaissement | clé (Basic) | description refusée sans compte (401) | à vérifier | 0 : — |  | très fort | lot P3 livré (stancer : 66 opérations) |
| 143 | Swan | Banque, agrégation bancaire | OAuth2 client_credentials (jeton de projet) / code (jeton d'utilisateur) | GraphQL : schéma SDL public (swan-io/swan-partner-frontend, MIT) ✓ (215 requêtes et mutations) | webhooks (secret partagé `x-swan-secret`) | 0 : — |  | très fort | C6 bis (swan) |
| 144 | Treezor | Banque, agrégation bancaire | OAuth2 client_credentials + certificat client | non servie sans compte | webhooks signés | 0 : — |  | très fort | C6 reporté (certificat client TLS : CTO) |
| 145 | Agicap | Comptabilité, trésorerie, dépenses | OAuth2 | portail injoignable | à vérifier | 0 : — |  | très fort | C6 reporté (aucune description servie sans compte) |
| 146 | Monext (Payline) | Paiement, encaissement | Basic | référence readme.io (Monext Retail), aucune description servie ; `docs.monext.fr` injoignable | à vérifier | 0 : — |  | très fort | C6 reporté (aucune description lisible par machine) |
| 147 | Cegid (Loop, Quadra, XRP) | Comptabilité, trésorerie, dépenses | OAuth2 | à confirmer | à vérifier | 0 : — |  | très fort | C7 reporté (portail partenaire : inscription de Lyxal) |
| 148 | EBP | Comptabilité, trésorerie, dépenses | OAuth2 | à confirmer | à vérifier | 0 : — |  | très fort | C7 reporté (portail partenaire : inscription de Lyxal) |
| 149 | Odoo | ERP, gestion commerciale | OAuth2 / clé/jeton / deux étapes / personnalisée | JSON-RPC et API JSON-2 (pas d'OpenAPI ; modèles lus par l'API) | actions automatisées (webhooks sortants) | 5 : AP MK N8 NG PD |  | très fort | P1 (livré) |
| 150 | Sage (France : Sage 50, 100, Generation Experts) | Comptabilité, trésorerie, dépenses | OAuth2 | OpenAPI par produit (à confirmer) | à vérifier | 0 : — |  | très fort | C7 reporté (portail inaccessible ; Sage 50 et 100 sans API publique) |
| 151 | noCRM.io | CRM, ventes, prospection | clé/jeton | documentation HTML seulement | webhooks | 4 : MK NG PD ZP | 636 | très fort | lot P2 livré (nocrm : 72 opérations) |
| 152 | Procore | BTP, chantier, terrain | OAuth2 | OpenAPI 3.0 complète (`full_oas`, 3 463 opérations, 687 étiquettes) | webhooks | 4 : MK NG PD ZP | 819 | très fort | C7 (procore : 574 opérations du cœur d'un chantier, périmètre [scope] ; reste reporté) |
| 153 | Dolibarr | ERP, gestion commerciale | clé (DOLAPIKEY) | Swagger intégré à chaque instance (/api/index.php/explorer), aucune description statique | déclencheurs (modules) | 2 : MK PD |  | très fort | P1 (livré) |
| 154 | Fieldwire | BTP, chantier, terrain | jeton d'API échangé contre un jeton d'accès | 634 blocs OpenAPI de la référence | webhooks | 1 : MK |  | très fort | C7 reporté ; faisable depuis le lot P10 (`next_header`) |
| 155 | Divalto | ERP, gestion commerciale | — | — | — | 0 : — |  | très fort | C7 reporté (aucun portail public, API sur partenariat) |
| 156 | EBP Bâtiment | BTP, chantier, terrain | OAuth2 (EBP) | à confirmer | — | 0 : — |  | très fort | C7 reporté (voir EBP) |
| 157 | Finalcad | BTP, chantier, terrain | OAuth2 | documentation Postman, sans OpenAPI | à vérifier | 0 : — |  | très fort | C7 reporté (aucune description lisible par machine ; offre Entreprise) |
| 158 | PlanRadar | BTP, chantier, terrain | clé | OpenAPI servie dans l'application (401 sans compte) | webhooks | 0 : — |  | très fort | C7 reporté (description derrière un compte) |
| 159 | Inqom | Comptabilité, trésorerie, dépenses | OAuth2 | OpenAPI 3.0 (`api.inqom.com/api/documentation`, 886 opérations dont l'API interne) | — | 0 : — |  | très fort | C7 (inqom : 69 opérations ; facturation, paiement et analytique reportés) |
| 160 | MyUnisoft | Comptabilité, trésorerie, dépenses | clé + jeton de cabinet | documentation Postman, sans OpenAPI | — | 0 : — |  | très fort | lot P4 livré (myunisoft : 153 opérations) |
| 161 | Archireport | BTP, chantier, terrain | à vérifier | non vérifié (service joignable, documentation derrière un jeton, 401 le 2026-12-23) | à vérifier | 0 : — |  | très fort | C7 reporté (aucune documentation publique) |
| 162 | Sendcloud | Transport, expédition, flotte | OAuth2 client_credentials / Basic | OpenAPI 3.1, 34 fichiers (Apache 2.0) | webhooks signés (HMAC-SHA256) | 3 : MK NG PD |  | très fort | C7 bis (sendcloud : 117 opérations) |
| 163 | Weezevent | Événements, webinaires, billetterie | OAuth2 client_credentials | OpenAPI 3.1 par API (Apache 2.0) | webhooks (PBKDF2-HMAC-SHA256) | 1 : ZP | 1322 | très fort | C7 bis (weezevent : 127 opérations ; webhooks reportés) |
| 164 | Mirakl | Commerce en ligne, caisse, places de marché | — | OpenAPI par API, derrière l'authentification du portail | — | 1 : MK |  | très fort | C7 bis reporté (description servie à un compte ; adresse par opérateur) |
| 165 | PrestaShop | Commerce en ligne, caisse, places de marché | — | webservice XML (pas d'OpenAPI) | modules | 1 : MK |  | très fort | P1 (livré) |
| 166 | WiziShop | Commerce en ligne, caisse, places de marché | — | aucune description publique | — | 1 : MK |  | très fort | C7 bis reporté (aucune description publique) |
| 167 | Ankorstore | Commerce en ligne, caisse, places de marché | OAuth2 client_credentials | OpenAPI 3.1 (CC0 1.0, JSON:API) | webhooks (HMAC-SHA256) | 0 : — |  | très fort | lot C7 septies livré (ankorstore : 67 opérations ; bac à sable, abonnements de webhook et exports reportés) |
| 168 | Boxtal | Transport, expédition, flotte | Basic / jeton | OpenAPI 3.0.1 « API v3 » (sans licence) | webhooks | 0 : — |  | très fort | C7 bis (boxtal : 7 opérations ; souscriptions aux webhooks reportées) |
| 169 | Hiboutik | Commerce en ligne, caisse, places de marché | Basic | description servie dans chaque compte | webhooks | 0 : — |  | très fort | C7 bis reporté (description servie à un compte) |
| 170 | Lightspeed (caisse) | Commerce en ligne, caisse, places de marché | OAuth2 | plusieurs API distinctes | webhooks | 0 : — |  | très fort | lot P10 livré (lightspeed_retail : 196 opérations ; lightspeed_restaurant : 72) ; R-Series et eCom à étudier |
| 171 | Mondial Relay | Transport, expédition, flotte | clé (webservice) | SOAP / XML | — | 0 : — |  | très fort | C7 bis reporté (SOAP) |
| 172 | Cdiscount Marketplace | Commerce en ligne, caisse, places de marché | OAuth2 | référence Octopia en pages, sans description lisible par machine | — | 0 : — |  | très fort | C7 bis reporté (aucune description lisible par machine) |
| 173 | Chronopost | Transport, expédition, flotte | compte (webservice) | SOAP | — | 0 : — |  | très fort | C7 bis reporté (SOAP) |
| 174 | leboncoin (pro) | Commerce en ligne, caisse, places de marché | à vérifier | à vérifier | — | 0 : — |  | très fort | C7 bis reporté (API réservée aux partenaires) |
| 175 | Zelty | Commerce en ligne, caisse, places de marché | jeton | documentation non joignable sans compte | webhooks | 0 : — |  | très fort | C7 bis reporté (aucune description publique) |
| 176 | Zenchef | Agenda, rendez-vous, réservation | jeton | documentation non joignable | webhooks | 0 : — |  | très fort | C7 bis reporté (aucune description publique) |
| 177 | Ringover | Téléphonie, SMS, centre d'appels | clé | OpenAPI 3.1.1 (licence propriétaire) | webhooks | 4 : MK NG PD ZP | 1333 | très fort | C7 ter (ringover : 165 opérations ; webhooks reportés) |
| 178 | Pappers | Administration, données publiques, entreprises | — | aucune description servie sans clé trouvée | — | 2 : MK ZP | 2728 | très fort | C7 ter reporté (aucune description publique) |
| 179 | Sarbacane | Marketing, e-mailing, SMS | — | référence en pages HTML | webhooks | 1 : ZP | 1644 | très fort | C7 ter reporté (aucune description lisible par machine) |
| 180 | Plezi | Marketing, e-mailing, SMS | — | portail injoignable | webhooks | 1 : ZP | 1855 | très fort | C7 ter reporté (aucune description publique) |
| 181 | Diabolocom | Téléphonie, SMS, centre d'appels | — | collection Postman seulement | webhooks | 1 : MK |  | très fort | C7 ter reporté (aucune description OpenAPI) |
| 182 | Societe.com | Administration, données publiques, entreprises | — | référence en une page HTML | — | 1 : MK |  | très fort | C7 ter reporté (aucune description lisible par machine) |
| 183 | Didomi | Marketing, e-mailing, SMS | clé contre jeton (session) | OpenAPI 3.0.2 (sans licence, inexacte) | webhooks | 0 : — |  | très fort | C7 ter reporté (description à corriger à la main) |
| 184 | Docage | Signature électronique | Basic | OpenAPI 3.1.1 (sans licence) | webhooks | 0 : — |  | très fort | C7 ter reporté (listes en GET à corps, dépôts multipart) |
| 185 | iAdvize | Support client | session (adresse électronique et mot de passe) | schéma GraphQL (sans licence) | webhooks | 0 : — |  | très fort | C7 ter (iadvize : 55 opérations ; mutations à userErrors reportées) |
| 186 | Lex Persona | Signature électronique | à vérifier | aucune description publique trouvée | — | 0 : — |  | très fort | C7 ter reporté (aucune description publique) |
| 187 | Oodrive Sign | Signature électronique | à vérifier | aucune description publique trouvée | — | 0 : — |  | très fort | C7 ter reporté (aucune description publique) |
| 188 | Universign | Signature électronique | Basic / jeton | référence en pages HTML | webhooks | 0 : — |  | très fort | lot P14 livré (universign : 40 opérations) |
| 189 | Axeptio | Marketing, e-mailing, SMS | à vérifier | aucune description publique trouvée | webhooks | 0 : — |  | très fort | C7 ter reporté (aucune description publique) |
| 190 | Contralia (Docapost) | Signature électronique | Basic | aucune description publique trouvée | à vérifier | 0 : — |  | très fort | C7 ter reporté (aucune description publique) |
| 191 | Kaspr | CRM, ventes, prospection | clé | aucune description publique trouvée | — | 0 : — |  | très fort | C7 ter reporté (aucune description publique) |
| 192 | IONOS | Développement, hébergement, supervision | — | descriptions servies à un compte | — | 1 : MK |  | très fort | C7 quater reporté (aucune description lisible sans compte) |
| 193 | Gandi | Développement, hébergement, supervision | jeton (PAT) | référence en pages HTML | webhooks | 0 : — |  | très fort | C7 quater reporté (aucune description lisible sans compte) |
| 194 | Infomaniak | Développement, hébergement, supervision | jeton | OpenAPI 3.1.0 (MIT déclarée, texte introuvable) | — | 0 : — |  | très fort | C7 quater (infomaniak : 225 opérations ; reste de l'API reporté) |
| 195 | OVHcloud | Développement, hébergement, supervision | compte de service OAuth2 | OpenAPI 3.0 par API (v1, sans licence) | — | 0 : — |  | très fort | C7 quater (ovhcloud : 164 opérations ; signature v1 et API v2 reportées) |
| 196 | Scaleway | Développement, hébergement, supervision | clé (X-Auth-Token) | OpenAPI 3.1 par produit (sans licence) | — | 0 : — |  | très fort | C7 quater (scaleway : 331 opérations ; autres produits reportés) |
| 197 | Telegram | Messagerie, chat, visio | clé/jeton | [APIs.guru : telegram.org](https://api.apis.guru/v2/specs/telegram.org/5.0.0/openapi.json) | jeton partagé (secret_token) | 6 : AP MK N8 NG PD ZP | 57 | fort | reporté au lot C8 c (jeton du robot dans le chemin de l'adresse : forme à ajouter) |
| 198 | Airtable | Bureautique, notes, tableurs, bases | clé/jeton / OAuth2 (PKCE) | [OpenAPI 3.1 de la référence](https://airtable.com/developers/web/api/introduction) ✓ (sans licence) | X-Airtable-Content-MAC (hmac-sha256=) | 6 : AP MK N8 NG PD ZP | 28 | fort | lot C8 c livré (airtable : 56 opérations ; webhooks reportés) |
| 199 | Mailchimp | Marketing, e-mailing, SMS | clé/jeton / OAuth2 | [Swagger 2.0](https://api.mailchimp.com/schema/3.0/Swagger.json) ✓ (licence propriétaire) | X-Mailchimp-Signature (t=, v1=) | 6 : AP MK N8 NG PD ZP | 19 | fort | lot C8 b livré (mailchimp : 288 opérations) |
| 200 | Trello | Projets, tâches, temps | clé composée (en-tête OAuth, clé et jeton) | [OpenAPI 3.0](https://developer.atlassian.com/cloud/trello/swagger.v3.json) ✓ (sans licence) | X-Trello-Webhook (HMAC-SHA1 corps + adresse) | 6 : AP MK N8 NG PD ZP | 29 | fort | lot C8 a livré (trello : 203 opérations ; webhooks au lot F5) |
| 201 | ClickUp | Projets, tâches, temps | clé/jeton / OAuth2 | [OpenAPI](https://developer.clickup.com/) ✓ (API v2, sans licence) | X-Signature (HMAC-SHA256) | 6 : AP MK N8 NG PD ZP | 45 | fort | lot C8 a livré (clickup : 130 opérations) |
| 202 | Discord | Messagerie, chat, visio | jeton de robot / OAuth2 (PKCE) | [discord/discord-api-spec](https://github.com/discord/discord-api-spec) ✓ (MIT) | Ed25519 (interactions, événements) | 6 : AP MK N8 NG PD ZP | 55 | fort | lot C8 b livré (discord : 181 opérations ; événements reportés) |
| 203 | QuickBooks | Comptabilité, trésorerie, dépenses | OAuth2 | schémas XSD du [SDK Java](https://github.com/intuit/QuickBooks-V3-Java-SDK) ✓ (Apache 2.0) | intuit-signature (HMAC-SHA256 Base64) | 6 : AP MK N8 NG PD ZP | 59 | fort | lot C8 c livré (quickbooks : 51 opérations, écrit à la main) |
| 204 | Calendly | Agenda, rendez-vous, réservation | clé/jeton / OAuth2 (PKCE) | [OpenAPI](https://developer.calendly.com/) ✓ (API v2, sans licence) | Calendly-Webhook-Signature (t=, v1=) | 6 : AP MK N8 NG PD ZP | 25 | fort | lot C8 a livré (calendly : 84 opérations) |
| 205 | Typeform | Formulaires, sondages | clé/jeton / OAuth2 | [OpenAPI 3.0](https://www.typeform.com/developers/openapi.json) ✓ (sans licence) | Typeform-Signature (sha256= Base64) | 6 : AP MK N8 NG PD ZP | 27 | fort | lot C8 c livré (typeform : 38 opérations) |
| 206 | Asana | Projets, tâches, temps | clé/jeton / OAuth2 (PKCE) | [Asana/openapi](https://github.com/Asana/openapi) ✓ (Apache 2.0) | X-Hook-Secret (poignée de main) + X-Hook-Signature | 6 : AP MK N8 NG PD ZP | 36 | fort | lot C8 a livré (asana : 302 opérations) |
| 207 | monday.com | Projets, tâches, temps | clé/jeton / OAuth2 (PKCE) | [schéma GraphQL](https://api.monday.com/v2/get_schema?format=sdl) ✓ (2026-10, sans licence) | jeton JWT (HS256) | 6 : AP MK N8 NG PD ZP | 34 | fort | lot C8 b livré (monday : 93 opérations ; webhooks reportés) |
| 208 | Zoom | Messagerie, chat, visio | OAuth2 | [OpenAPI](https://developers.zoom.us/docs/api/) ✓ (sans licence) | x-zm-signature (v0) + défi endpoint.url_validation | 6 : AP MK N8 NG PD ZP | 43 | fort | lot C8 b livré (zoom : 189 opérations ; webhooks et compte de service reportés) |
| 209 | Todoist | Projets, tâches, temps | clé/jeton / OAuth2 (PKCE) | [OpenAPI](https://developer.todoist.com/api/v1/) ✓ (API v1, sans licence) | X-Todoist-Hmac-SHA256 (Base64) | 6 : AP MK N8 NG PD ZP | 77 | fort | lot C8 a livré (todoist : 104 opérations) |
| 210 | Webflow | Sites web, CMS | clé/jeton / OAuth2 | [webflow/openapi-spec](https://github.com/webflow/openapi-spec) ✓ (Data API v2, MIT) | x-webflow-signature (HMAC-SHA256) | 6 : AP MK N8 NG PD ZP | 35 | fort | lot C8 b livré (webflow : 116 opérations ; webhooks au lot F5) |
| 211 | ActiveCampaign | Marketing, e-mailing, SMS | clé/jeton (Api-Token) | [OpenAPI par page](https://developers.activecampaign.com/) ✓ (API v3, sans licence) | aucune signature | 6 : AP MK N8 NG PD ZP | 46 | fort | lot C8 c livré (activecampaign : 197 opérations) |
| 212 | Jotform | Formulaires, sondages | clé/jeton (APIKEY) | [OpenAPI 3.0](https://www.jotform.com/developers/api/openapi.json) ✓ (sans licence) | aucune signature | 6 : AP MK N8 NG PD ZP | 32 | fort | lot C8 c livré (jotform : 38 opérations) |
| 213 | LinkedIn | Réseaux sociaux, publicité | OAuth2 | documentation HTML ([Microsoft Learn](https://learn.microsoft.com/en-us/linkedin/)) | décl. PD 1 | 6 : AP MK N8 NG PD ZP | 114 | fort | C9, évalué (lot C9 a) : agrément du programme exigé, identifiant rendu dans un en-tête |
| 214 | Twilio | Téléphonie, SMS, centre d'appels | Basic / clé/jeton | [twilio-oai](https://github.com/twilio/twilio-oai) ✓ (MIT, recopiée) | X-Twilio-Signature (HMAC-SHA1 Base64 adresse + paramètres) | 6 : AP MK N8 NG PD ZP | 70 | fort | lot C9 a livré (twilio : 150 opérations) |
| 215 | Zendesk | Support client | Basic / OAuth2 / clé/jeton / personnalisée | [oas.yaml](https://developer.zendesk.com/zendesk/oas.yaml) ✓ (sans licence) | X-Zendesk-Webhook-Signature (Base64, horodaté en ISO 8601 : non vérifiable aujourd'hui) | 6 : AP MK N8 NG PD ZP | 90 | fort | lot C9 a livré (zendesk : 203 opérations) |
| 216 | Acuity Scheduling | Agenda, rendez-vous, réservation | OAuth2 / clé/jeton | [OpenAPI 3.1 par page](https://developers.acuityscheduling.com/) (sans licence ; réécrite par Lyxal) | X-Acuity-Signature (HMAC-SHA256 Base64) | 6 : AP MK N8 NG PD ZP | 66 | fort | lot C10 a livré (acuity : 30 opérations) |
| 217 | MailerLite | Marketing, e-mailing, SMS | clé/jeton | aucune ; description écrite par Lyxal | Signature (HMAC-SHA256 hexadécimal) | 6 : AP MK N8 NG PD ZP | 62 | fort | lot C9 a livré (mailerlite : 61 opérations) |
| 218 | WooCommerce | Commerce en ligne, caisse, places de marché | Basic / clé/jeton / personnalisée | aucune ; description écrite par Lyxal | X-WC-Webhook-Signature (Base64) | 6 : AP MK N8 NG PD ZP | 85 | fort | lot C9 a livré (woocommerce : 106 opérations) |
| 219 | Zoho CRM | CRM, ventes, prospection | OAuth2 | [zoho/crm-oas](https://github.com/zoho/crm-oas) ✓ (sans licence) | notifications à jeton recopié dans le corps, sans signature | 6 : AP MK N8 NG PD ZP | 75 | fort | lot C10 b livré (zoho_crm : 82 opérations) |
| 220 | Freshdesk | Support client | Basic / clé/jeton / personnalisée | aucune ; description écrite par Lyxal | aucune signature | 6 : AP MK N8 NG PD ZP | 181 | fort | lot C9 a livré (freshdesk : 94 opérations) |
| 221 | Zoho Books | Comptabilité, trésorerie, dépenses | OAuth2 | — | décl. PD 4 | 5 : AP MK NG PD ZP | 244 | fort | C9 (zoho) |
| 222 | Zoho Mail | Messagerie, chat, visio | OAuth2 | — | décl. AP 1, PD 1 | 5 : AP MK NG PD ZP | 178 | fort | C9 (zoho) |
| 223 | Zoho Desk | Support client | OAuth2 | — | décl. PD 12 | 5 : AP MK NG PD ZP | 320 | fort | C9 (zoho) |
| 224 | Zoho Invoice | Comptabilité, trésorerie, dépenses | OAuth2 | — | décl. AP 1, PD 2 | 5 : AP MK NG PD ZP | 398 | fort | C9 (zoho) |
| 225 | Zoho Campaigns | Marketing, e-mailing, SMS | OAuth2 | — | décl. AP 3, PD 2 | 4 : AP MK PD ZP | 272 | fort | C9 (zoho) |
| 226 | Zoho Calendar | Agenda, rendez-vous, réservation | — | — | décl. PD 2 | 4 : MK NG PD ZP | 563 | fort | C9 (zoho) |
| 227 | Zoho Recruit | Paie, RH, temps, recrutement | — | — | décl. PD 2 | 4 : MK NG PD ZP | 632 | fort | C9 (zoho) |
| 228 | Zoho Inventory | Commerce en ligne, caisse, places de marché | — | — | décl. PD 4 | 4 : MK NG PD ZP | 866 | fort | C9 (zoho) |
| 229 | Zoho People | Paie, RH, temps, recrutement | — | — | — | 4 : MK NG PD ZP | 1259 | fort | C9 (zoho) |
| 230 | Zoho Forms | Formulaires, sondages | — | — | décl. PD 1 | 3 : MK PD ZP | 175 | moyen | C9 (zoho) |
| 231 | Zoho Sheet | Bureautique, notes, tableurs, bases | — | — | décl. PD 3 | 3 : MK PD ZP | 293 | moyen | C9 (zoho) |
| 232 | Zoho Bookings | Agenda, rendez-vous, réservation | OAuth2 | — | — | 3 : AP PD ZP | 394 | moyen | C9 (zoho) |
| 233 | Zoho Sign | Signature électronique | — | — | décl. PD 3 | 3 : MK PD ZP | 511 | moyen | C9 (zoho) |
| 234 | Zoho Cliq | Messagerie, chat, visio | — | — | décl. PD 2 | 3 : MK PD ZP | 542 | moyen | C9 (zoho) |
| 235 | Zoho WorkDrive | Fichiers, documents, GED | — | — | décl. PD 2 | 3 : MK PD ZP | 685 | moyen | C9 (zoho) |
| 236 | Zoho Projects | Projets, tâches, temps | — | — | décl. PD 6 | 3 : MK PD ZP | 783 | moyen | C9 (zoho) |
| 237 | Zoho Analytics | Analytique, BI | — | — | — | 3 : MK PD ZP | 1013 | moyen | C9 (zoho) |
| 238 | Zoho Notebook | Fichiers, documents, GED | — | — | décl. PD 3 | 3 : MK PD ZP | 2085 | moyen | C9 (zoho) |
| 239 | Zoho Survey | Formulaires, sondages | — | — | décl. PD 1 | 2 : PD ZP | 1021 | moyen | C9 (zoho) |
| 240 | Zoho Meeting | Messagerie, chat, visio | — | — | — | 2 : PD ZP | 1898 | moyen | C9 (zoho) |
| 241 | Zoho Writer | Fichiers, documents, GED | — | — | — | 2 : MK ZP | 2548 | moyen | C9 (zoho) |
| 242 | zoho-bigin | CRM, ventes, prospection | — | — | décl. PD 3 | 2 : NG PD |  | moyen | C9 (zoho) |
| 243 | Zoho SalesIQ | CRM, ventes, prospection | — | — | décl. PD 1 | 2 : MK PD |  | moyen | C9 (zoho) |
| 244 | Zoho Creator | Développement, hébergement, supervision | — | — | décl. PD 2 | 3 : MK PD ZP | 497 | faible | C9 (zoho) |
| 245 | Linear | Projets, tâches, temps | OAuth2 / clé/jeton | [schéma GraphQL](https://github.com/linear/linear) ✓ (MIT, recopié) | Linear-Signature (HMAC-SHA256 hex) | 6 : AP MK N8 NG PD ZP | 144 | fort | lot C10 a livré (linear : 199 opérations) |
| 246 | Intercom | Support client | OAuth2 / clé/jeton / personnalisée | [Intercom-OpenAPI](https://github.com/intercom/Intercom-OpenAPI) ✓ (MIT, recopiée) | X-Hub-Signature (sha1=) ; adresse éprouvée par `HEAD`, refusée aujourd'hui | 6 : AP MK N8 NG PD ZP | 115 | fort | lot C10 a livré (intercom : 213 opérations) |
| 247 | BambooHR | Paie, RH, temps, recrutement | Basic / OAuth2 / clé/jeton / personnalisée | [OpenAPI](https://documentation.bamboohr.com/reference) ✓ (sans licence) | HMAC-SHA256 (corps suivi de l'horodatage), non offert | 6 : AP MK N8 NG PD ZP | 236 | fort | lot C11 b a livré (bamboohr : 81 opérations) |
| 248 | SendGrid | Marketing, e-mailing, SMS | clé/jeton / personnalisée | [sendgrid-oai](https://github.com/twilio/sendgrid-oai) ✓ (MIT, recopiée) | ECDSA P-256 (vérification absente de lyxal_crypto) | 6 : AP MK N8 NG PD ZP | 174 | fort | lot C10 a livré (sendgrid : 187 opérations) |
| 249 | SurveyMonkey | Formulaires, sondages | OAuth2 / clé/jeton | aucune ; écrite depuis la [documentation](https://api.surveymonkey.com/v3/docs) | Sm-Signature (HMAC-SHA1 Base64) ; adresse contrôlée par HEAD, non offert | 6 : AP MK N8 NG PD ZP | 162 | fort | lot C12 a a livré (surveymonkey : 128 opérations) |
| 250 | Harvest | Projets, tâches, temps | OAuth2 / clé/jeton | documentation HTML ([API v2](https://help.getharvest.com/api-v2/)) | aucun webhook documenté | 6 : AP MK N8 NG PD ZP | 312 | fort | C10, évalué (lot C10 a) : description à écrire ; en-tête de compte rempli par la configuration à ajouter |
| 251 | Box | Fichiers, documents, GED | OAuth2 | [box-openapi](https://github.com/box/box-openapi) ✓ (Apache 2.0, recopiée) | deux clés HMAC-SHA256 (primaire, secondaire), corps et horodatage ISO 8601 : non exprimable aujourd'hui | 6 : AP MK N8 NG PD ZP | 245 | fort | lot C10 a livré (box : 198 opérations) |
| 252 | Mailgun | Marketing, e-mailing, SMS | Basic / clé/jeton / personnalisée | [OpenAPI 3.1](https://documentation.mailgun.com/docs/mailgun/api-reference/send/mailgun) ✓ (sans licence) | HMAC-SHA256 (horodatage + jeton dans le corps) | 6 : AP MK N8 NG PD ZP | 261 | fort | lot C10 b livré (mailgun : 118 opérations) |
| 253 | Chargebee | Comptabilité, trésorerie, dépenses | Basic / clé/jeton / personnalisée | [chargebee/openapi](https://github.com/chargebee/openapi) ✓ (MIT, recopiée) | aucune signature (`Basic` dans l'adresse) | 6 : AP MK N8 NG PD ZP | 223 | fort | lot C10 b livré (chargebee : 377 opérations) |
| 254 | Bitly | Réseaux sociaux, publicité | OAuth2 / clé/jeton / personnalisée | [OpenAPI](https://dev.bitly.com/v4/v4.json) ✓ (Apache 2.0, recopiée) | aucune signature | 6 : AP MK N8 NG PD ZP | 234 | fort | lot C12 a a livré (bitly : 135 opérations) |
| 255 | Customer.io | Marketing, e-mailing, SMS | Basic / clé/jeton / personnalisée | — | décl. N8, AP 1 | 6 : AP MK N8 NG PD ZP | 250 | fort | lot P12 livré (customer_io : 230 opérations) |
| 256 | Lemlist | CRM, ventes, prospection | Basic (identifiant vide, clé en mot de passe) | OpenAPI 3.0 (279 opérations, sans licence) | décl. N8, AP 2, PD 2 | 6 : AP MK N8 NG PD ZP | 318 | fort | lot C7 sexies livré (lemlist : 205 opérations ; webhooks, comptes d'envoi, exports et opérations à résultat par élément reportés) |
| 257 | Copper | CRM, ventes, prospection | OAuth2 / clé/jeton / personnalisée | — | décl. N8, AP 11, PD 3 | 6 : AP MK N8 NG PD ZP | 277 | fort | C10 |
| 258 | Mailjet | Marketing, e-mailing, SMS | Basic (clé d'API et clé secrète) | OpenAPI 3.1 (sans licence) | décl. N8, PD 1 | 6 : AP MK N8 NG PD ZP | 276 | fort | lot C7 quinquies livré (mailjet : 101 opérations ; webhooks, Parse API, Content API et SMS reportés) |
| 259 | Databricks | Analytique, BI | OAuth2 / OAuth2 client_credentials / clé/jeton / personnalisée | — | décl. N8 | 6 : AP MK N8 NG PD ZP | 739 | fort | C10 |
| 260 | Freshservice | Support client | Basic / clé/jeton / personnalisée | aucune ; écrite depuis la [documentation](https://api.freshservice.com/) | aucune signature | 6 : AP MK N8 NG PD ZP | 503 | fort | lot C11 b a livré (freshservice : 166 opérations) |
| 261 | PostHog | Analytique, BI | OAuth2 / clé/jeton / personnalisée | [OpenAPI](https://us.posthog.com/api/schema/) ✓ (sans licence déclarée) | destination configurée chez PostHog, non offerte | 6 : AP MK N8 NG PD ZP | 537 | fort | lot C11 a livré (posthog : 144 opérations) |
| 262 | Hunter | CRM, ventes, prospection | clé/jeton | aucune ; écrite depuis la [documentation](https://hunter.io/api-documentation/v2) | aucune signature documentée | 6 : AP MK N8 NG PD ZP | 765 | fort | lot C11 b a livré (hunter : 90 opérations) |
| 263 | Mattermost | Messagerie, chat, visio | clé/jeton / personnalisée | — | décl. PD 1 | 6 : AP MK N8 NG PD ZP | 825 | fort | C11 |
| 264 | Okta | Identité, sécurité | OAuth2 / OAuth2 client_credentials / clé/jeton / personnalisée | — | décl. AP 1, PD 1 ; webhooks (NG) | 6 : AP MK N8 NG PD ZP | 946 | fort | C11 |
| 265 | Baserow | Bureautique, notes, tableurs, bases | clé/jeton / personnalisée | [OpenAPI](https://api.baserow.io/api/schema.json) ✓ (MIT, extrait recopié) | en-têtes libres, aucune signature | 6 : AP MK N8 NG PD ZP | 1023 | fort | lot C11 b a livré (baserow : 11 opérations) |
| 266 | Discourse | Messagerie, chat, visio | clé/jeton / personnalisée | — | décl. AP 5, PD 3 | 6 : AP MK N8 NG PD ZP | 1177 | fort | C11 |
| 267 | Grist | Bureautique, notes, tableurs, bases | OAuth2 / clé/jeton / personnalisée | [OpenAPI](https://support.getgrist.com/api/) ✓ (CC BY-SA 4.0, non recopiée) | aucune signature, corps en tableau | 6 : AP MK N8 NG PD ZP | 1480 | fort | lot C11 a livré (grist : 50 opérations) |
| 268 | Figma | Bureautique, notes, tableurs, bases | OAuth2 / clé/jeton | [figma/rest-api-spec](https://github.com/figma/rest-api-spec) ✓ (MIT, recopiée) | `passcode` recopié dans le corps | 6 : AP MK N8 NG PD ZP | 1643 | fort | lot C11 a livré (figma : 38 opérations) |
| 269 | Pipedrive | CRM, ventes, prospection | OAuth2 / clé/jeton | [openapi](https://developers.pipedrive.com/docs/api/v1) ✓ (sans licence) | `Basic` envoyé dans `Authorization` | 5 : AP N8 NG PD ZP | 47 | fort | lot C11 a livré (pipedrive : 262 opérations) |
| 270 | NocoDB | Bureautique, notes, tableurs, bases | clé/jeton / personnalisée | — | décl. PD 3 | 6 : AP MK N8 NG PD ZP | 2292 | fort | C11 |
| 271 | Tally | Formulaires, sondages | clé/jeton | [OpenAPI](https://developers.tally.so/) ✓ (licence nommée sans texte, non recopiée) | HMAC-SHA256 (Base64) | 5 : AP MK NG PD ZP | 63 | fort | lot C11 b a livré (tally : 29 opérations) |
| 272 | Salesforce | CRM, ventes, prospection | OAuth2 / OAuth2 client_credentials / clé/jeton / deux étapes | — | décl. N8, AP 9 ; webhooks (NG) | 5 : AP MK N8 NG ZP | 30 | fort | lot P2 livré (salesforce : 35 opérations) |
| 273 | Klaviyo | Marketing, e-mailing, SMS | OAuth2 / clé/jeton | [klaviyo/openapi](https://github.com/klaviyo/openapi) ✓ (MIT, recopiée) | HMAC-SHA256 (corps + horodatage en date HTTP) | 5 : AP MK NG PD ZP | 64 | fort | lot C11 a livré (klaviyo : 234 opérations) |
| 274 | Fathom | Messagerie, chat, visio | OAuth2 / clé/jeton | [OpenAPI](https://developers.fathom.ai/) ✓ (sans licence) | Svix | 5 : AP MK NG PD ZP | 76 | fort | lot C11 b a livré (fathom : 8 opérations) |
| 275 | Smartsheet | Bureautique, notes, tableurs, bases | OAuth2 / clé/jeton | — | décl. AP 4, PD 4 | 5 : AP MK NG PD ZP | 129 | fort | lot P5 livré (smartsheet : 169 opérations) |
| 276 | PandaDoc | Fichiers, documents, GED | OAuth2 / clé/jeton | [OpenAPI](https://github.com/PandaDoc/pandadoc-openapi-specification) ✓ (MIT, recopiée) | HMAC-SHA256 dans l'adresse, non offert | 5 : AP MK NG PD ZP | 103 | fort | lot C12 a a livré (pandadoc : 100 opérations) |
| 277 | Xero | Comptabilité, trésorerie, dépenses | OAuth2 / OAuth2 client_credentials | [Xero-OpenAPI](https://github.com/XeroAPI/Xero-OpenAPI) | x-xero-signature + « intent to receive » | 5 : AP MK N8 NG ZP | 78 | fort | lot P4 livré (xero : 256 opérations) |
| 278 | Docusign | Signature électronique | OAuth2 / personnalisée | [OpenAPI-Specifications](https://github.com/docusign/OpenAPI-Specifications) | X-DocuSign-Signature-1 (HMAC-SHA256 Base64) | 5 : AP MK NG PD ZP | 104 | fort | lot P14 livré (docusign : 56 opérations) |
| 279 | Constant Contact | Marketing, e-mailing, SMS | OAuth2 | — | décl. PD 2 | 5 : AP MK NG PD ZP | 98 | fort | C12 |
| 280 | WordPress | Sites web, CMS | OAuth2 / clé/jeton / personnalisée | — | décl. AP 1 | 5 : AP MK N8 NG ZP | 111 | fort | P1 (livré) |
| 281 | Netlify | Sites web, CMS | OAuth2 / clé/jeton | [APIs.guru : netlify.com](https://api.apis.guru/v2/specs/netlify.com/2.15.0/swagger.json) | décl. N8, AP 4, PD 4 | 5 : AP MK N8 PD ZP | 95 | fort | C12 |
| 282 | Eventbrite | Événements, webinaires, billetterie | OAuth2 / clé/jeton | — | décl. N8, PD 7 | 5 : MK N8 NG PD ZP | 113 | fort | C12 |
| 283 | RingCentral | Téléphonie, SMS, centre d'appels | OAuth2 | — | décl. AP 3, PD 10 | 5 : AP MK NG PD ZP | 123 | fort | C12 |
| 284 | PDF.co | Fichiers, documents, GED | clé/jeton | — | — | 5 : AP MK NG PD ZP | 148 | fort | C12 |
| 285 | beehiiv | Marketing, e-mailing, SMS | clé/jeton | — | décl. AP 4 | 5 : AP MK NG PD ZP | 130 | fort | C12 |
| 286 | Cal.com | Agenda, rendez-vous, réservation | OAuth2 / clé/jeton | [OpenAPI](https://cal.com/docs/api-reference/v2/openapi.json) ✓ (dépôt sous AGPL-3.0, non recopiée) | x-cal-signature-256 (HMAC-SHA256) | 5 : AP MK NG PD ZP | 145 | fort | lot C12 a a livré (cal_com : 106 opérations) |
| 287 | TickTick | Projets, tâches, temps | OAuth2 | — | décl. AP 1, PD 2 | 5 : AP MK NG PD ZP | 143 | fort | C12 |
| 288 | Attio | CRM, ventes, prospection | OAuth2 / clé/jeton | [OpenAPI](https://api.attio.com/openapi/api) ✓ (sans licence) | attio-signature (HMAC-SHA256) | 5 : AP MK NG PD ZP | 167 | fort | lot C12 a a livré (attio : 98 opérations) |
| 289 | Wufoo | Formulaires, sondages | clé/jeton / personnalisée | — | décl. N8, AP 2, PD 1 | 5 : AP MK N8 PD ZP | 154 | fort | C12 |
| 290 | Clockify | Projets, tâches, temps | clé/jeton | — | décl. N8, AP 3 | 5 : AP MK N8 PD ZP | 246 | fort | C13 |
| 291 | Apify | Analytique, BI | clé/jeton / personnalisée | — | décl. AP 2, PD 2 | 5 : AP MK NG PD ZP | 270 | fort | C13 |
| 292 | PayPal | Paiement, encaissement | OAuth2 / clé/jeton | — | vérification par l'API ou certificat (à étudier) | 5 : MK N8 NG PD ZP | 169 | fort | lot P3 livré (paypal : 137 opérations) |
| 293 | GetResponse | Marketing, e-mailing, SMS | OAuth2 / clé/jeton / personnalisée | — | décl. N8, PD 4 | 5 : AP MK N8 PD ZP | 217 | fort | C13 |
| 294 | Gumroad | Commerce en ligne, caisse, places de marché | OAuth2 / clé/jeton | — | décl. N8, PD 4 | 5 : MK N8 NG PD ZP | 195 | fort | C13 |
| 295 | Formstack | Formulaires, sondages | OAuth2 / clé/jeton | — | décl. N8, AP 2, PD 2 | 5 : AP MK N8 PD ZP | 214 | fort | C13 |
| 296 | EmailOctopus | Marketing, e-mailing, SMS | clé/jeton | — | décl. AP 5, PD 3 | 5 : AP MK NG PD ZP | 216 | fort | C13 |
| 297 | Help Scout | Support client | OAuth2 | — | décl. N8, AP 4, PD 7 | 5 : AP MK N8 PD ZP | 289 | fort | C13 |
| 298 | Vimeo | Messagerie, chat, visio | Basic / OAuth2 | [APIs.guru : vimeo.com](https://api.apis.guru/v2/specs/vimeo.com/3.4/openapi.json) | décl. AP 4, PD 3 | 5 : AP MK NG PD ZP | 251 | fort | C13 |
| 299 | Streak | CRM, ventes, prospection | Basic / clé/jeton | — | décl. AP 11, PD 11 ; webhooks (NG) | 5 : AP MK NG PD ZP | 271 | fort | C13 |
| 300 | SignNow | Signature électronique | OAuth2 / personnalisée | — | décl. AP 5, PD 2 | 5 : AP MK NG PD ZP | 257 | fort | C13 |
| 301 | CloudConvert | Fichiers, documents, GED | OAuth2 / clé/jeton | — | décl. AP 3, PD 3 | 5 : AP MK NG PD ZP | 309 | fort | C13 |
| 302 | Omnisend | Marketing, e-mailing, SMS | clé/jeton | — | décl. PD 2 | 5 : AP MK NG PD ZP | 319 | fort | C13 |
| 303 | Pinterest | Réseaux sociaux, publicité | OAuth2 | — | décl. AP 3, PD 2 | 5 : AP MK NG PD ZP | 382 | fort | lot P13 livré (pinterest : 96 opérations) |
| 304 | VideoAsk | Formulaires, sondages | OAuth2 | — | décl. AP 4, PD 3 ; webhooks (NG) | 5 : AP MK NG PD ZP | 315 | fort | C13 |
| 305 | Teamwork | Projets, tâches, temps | OAuth2 / personnalisée | — | décl. AP 7, PD 5 | 5 : AP MK NG PD ZP | 359 | fort | C14 |
| 306 | NetSuite | Comptabilité, trésorerie, dépenses | OAuth2 / deux étapes / jeton (TBA) / personnalisée | — | — | 5 : AP MK NG PD ZP | 356 | fort | C14 |
| 307 | BigCommerce | Commerce en ligne, caisse, places de marché | OAuth2 / personnalisée | — | décl. AP 11, PD 3 | 5 : AP MK NG PD ZP | 383 | fort | C14 |
| 308 | YouCanBookMe | CRM, ventes, prospection | Basic / aucune / clé/jeton | — | décl. AP 1, PD 2 | 5 : AP MK NG PD ZP | 334 | fort | C14 |
| 309 | Resend | Marketing, e-mailing, SMS | clé/jeton | — | décl. AP 1 | 5 : AP MK NG PD ZP | 384 | fort | C14 |
| 310 | PDFMonkey | Fichiers, documents, GED | clé/jeton | — | décl. AP 1, PD 1 | 5 : AP MK NG PD ZP | 367 | fort | lot P14 livré (pdfmonkey : 24 opérations) |
| 311 | Demio | Événements, webinaires, billetterie | Basic / clé/jeton | — | décl. PD 1 | 5 : MK N8 NG PD ZP | 375 | fort | C14 |
| 312 | Aircall | Téléphonie, SMS, centre d'appels | Basic / OAuth2 | — | décl. AP 5, PD 5 | 5 : AP MK NG PD ZP | 402 | fort | lot P2 livré (aircall : 131 opérations) |
| 313 | Wrike | Projets, tâches, temps | OAuth2 | — | décl. AP 3, PD 3 | 5 : AP MK NG PD ZP | 453 | fort | C14 |
| 314 | Canva | Fichiers, documents, GED | OAuth2 / clé/jeton | — | — | 5 : AP MK NG PD ZP | 413 | fort | C14 |
| 315 | Ashby | Paie, RH, temps, recrutement | Basic / personnalisée | — | — | 5 : AP MK NG PD ZP | 478 | fort | C14 |
| 316 | ZeroBounce | Marketing, e-mailing, SMS | clé/jeton | — | — | 5 : AP MK NG PD ZP | 467 | fort | C14 |
| 317 | Productboard | Projets, tâches, temps | OAuth2 / clé/jeton | — | décl. AP 3, PD 2 | 5 : AP MK NG PD ZP | 489 | fort | C14 |
| 318 | Cloudinary | Fichiers, documents, GED | Basic / personnalisée | — | décl. AP 2 | 5 : AP MK NG PD ZP | 526 | fort | C14 |
| 319 | Gorgias | Commerce en ligne, caisse, places de marché | Basic / OAuth2 / personnalisée | — | décl. PD 6 | 5 : AP MK NG PD ZP | 744 | fort | C14 |
| 320 | Telnyx | Téléphonie, SMS, centre d'appels | clé/jeton | [APIs.guru : telnyx.com](https://api.apis.guru/v2/specs/telnyx.com/2.0.0/openapi.json) | décl. AP 1, PD 2 | 5 : AP MK NG PD ZP | 593 | fort | C15 |
| 321 | Parseur | Fichiers, documents, GED | clé/jeton | — | décl. AP 5, PD 5 | 5 : AP MK NG PD ZP | 508 | fort | C15 |
| 322 | Zendesk Sell | CRM, ventes, prospection | OAuth2 / personnalisée | — | décl. AP 8, PD 3 | 5 : AP MK NG PD ZP | 566 | fort | C15 |
| 323 | Gong | Messagerie, chat, visio | Basic / OAuth2 / clé/jeton | — | décl. PD 1 ; webhooks (NG) | 5 : MK N8 NG PD ZP | 622 | fort | C15 |
| 324 | Affinity | CRM, ventes, prospection | Basic / clé/jeton | — | décl. N8 ; webhooks (NG) | 5 : MK N8 NG PD ZP | 558 | fort | C15 |
| 325 | Sendy | Marketing, e-mailing, SMS | clé/jeton / personnalisée | — | — | 5 : AP MK N8 PD ZP | 623 | fort | C15 |
| 326 | Missive | CRM, ventes, prospection | clé/jeton | — | décl. AP 5, PD 2 | 5 : AP MK NG PD ZP | 662 | fort | C15 |
| 327 | Crisp | Support client | Basic / personnalisée | — | décl. AP 2, PD 3 | 5 : AP MK NG PD ZP | 647 | fort | lot P2 livré (crisp : 117 opérations) |
| 328 | Agile CRM | CRM, ventes, prospection | Basic / clé/jeton | — | décl. PD 3 | 5 : MK N8 NG PD ZP | 799 | fort | C15 |
| 329 | NeverBounce | CRM, ventes, prospection | clé/jeton | — | — | 5 : AP MK NG PD ZP | 609 | fort | C15 |
| 330 | FreeAgent | Comptabilité, trésorerie, dépenses | OAuth2 | — | décl. AP 4, PD 3 | 5 : AP MK NG PD ZP | 645 | fort | C15 |
| 331 | Invoice Ninja | Comptabilité, trésorerie, dépenses | clé/jeton / personnalisée | — | décl. N8 | 5 : AP MK N8 PD ZP | 611 | fort | C15 |
| 332 | Beamer | Projets, tâches, temps | clé/jeton | — | décl. AP 1 | 5 : AP MK NG PD ZP | 665 | fort | C15 |
| 333 | Wistia | Messagerie, chat, visio | clé/jeton | — | décl. AP 2, PD 4 | 5 : AP MK NG PD ZP | 688 | fort | C15 |
| 334 | Mollie | Paiement, encaissement | OAuth2 / clé/jeton | — | sans signature (relire l'objet) | 5 : AP MK NG PD ZP | 693 | fort | lot P3 livré (mollie : 155 opérations) |
| 335 | Mautic | Marketing, e-mailing, SMS | OAuth2 / clé/jeton / personnalisée | — | décl. N8, AP 4, PD 3 | 5 : AP MK N8 PD ZP | 886 | fort | C16 |
| 336 | Workable | Paie, RH, temps, recrutement | OAuth2 / clé/jeton | — | décl. N8, AP 2 | 5 : AP MK N8 NG ZP | 837 | fort | lot P8 livré (workable : 101 opérations) |
| 337 | Canny | Support client | clé/jeton | — | décl. AP 4, PD 3 | 5 : AP MK NG PD ZP | 1001 | fort | C16 |
| 338 | Tapfiliate | Commerce en ligne, caisse, places de marché | clé/jeton | — | décl. PD 3 | 5 : AP MK N8 PD ZP | 1082 | fort | C16 |
| 339 | Readwise | Bureautique, notes, tableurs, bases | clé/jeton | — | décl. AP 1, PD 2 | 5 : AP MK NG PD ZP | 1076 | fort | C16 |
| 340 | Kustomer | Support client | clé/jeton | — | décl. PD 5 | 5 : AP MK NG PD ZP | 1315 | fort | C16 |
| 341 | Mixpanel | Réseaux sociaux, publicité | Basic / clé/jeton | — | — | 5 : AP MK NG PD ZP | 1135 | fort | C16 |
| 342 | PhantomBuster | Marketing, e-mailing, SMS | clé/jeton | — | décl. AP 1, PD 1 | 5 : AP MK N8 PD ZP | 1170 | fort | C16 |
| 343 | ServiceNow | Projets, tâches, temps | OAuth2 / OAuth2 client_credentials / clé/jeton / deux étapes / personnalisée | — | décl. AP 3 | 5 : AP MK N8 NG ZP | 1141 | fort | C16 |
| 344 | Onfleet | Projets, tâches, temps | clé/jeton | — | décl. N8, AP 18, PD 14 | 5 : AP MK N8 PD ZP | 1222 | fort | C16 |
| 345 | Datadog | Analytique, BI | OAuth2 / clé/jeton / personnalisée | — | décl. PD 1 | 5 : AP MK NG PD ZP | 1467 | fort | C16 |
| 346 | Tableau | Analytique, BI | deux étapes / personnalisée | — | décl. AP 9, PD 2 | 5 : AP MK NG PD ZP | 1298 | fort | C16 |
| 347 | Salesloft | CRM, ventes, prospection | OAuth2 / clé/jeton | [APIs.guru : salesloft.com](https://api.apis.guru/v2/specs/salesloft.com/v2/openapi.json) | décl. PD 3 | 5 : AP MK NG PD ZP | 1424 | fort | C16 |
| 348 | Elastic Email | Messagerie, chat, visio | clé/jeton | — | décl. PD 4 | 5 : AP MK NG PD ZP | 1873 | fort | C16 |
| 349 | Everhour | Projets, tâches, temps | clé/jeton | — | décl. PD 3 | 5 : AP MK NG PD ZP | 1709 | fort | C16 |
| 350 | Clearout | CRM, ventes, prospection | clé/jeton / personnalisée | — | — | 5 : AP MK NG PD ZP | 2002 | fort | C17 |
| 351 | Vero | Messagerie, chat, visio | clé/jeton | — | décl. AP 11 | 5 : AP MK N8 PD ZP | 2067 | fort | C17 |
| 352 | Sage Intacct | Comptabilité, trésorerie, dépenses | OAuth2 / deux étapes | — | décl. AP 5 | 5 : AP MK NG PD ZP | 2544 | fort | C17 |
| 353 | Gravity Forms | Formulaires, sondages | personnalisée | — | décl. AP 1, PD 1 | 4 : AP MK PD ZP | 33 | fort | C17 |
| 354 | Square | Paiement, encaissement | OAuth2 | [APIs.guru : squareup.com](https://api.apis.guru/v2/specs/squareup.com/2.0/openapi.json) | HMAC-SHA256 (adresse + corps) | 4 : AP MK PD ZP | 74 | fort | lot P3 livré (square : 294 opérations) |
| 355 | Manychat | Messagerie, chat, visio | clé/jeton | — | décl. PD 1 | 4 : AP MK PD ZP | 94 | fort | C17 |
| 356 | Circle | CRM, ventes, prospection | clé/jeton | — | décl. AP 2, PD 2 | 4 : AP MK PD ZP | 97 | fort | C17 |
| 357 | Supabase | Fichiers, documents, GED | OAuth2 / clé/jeton / personnalisée | — | décl. AP 1, PD 2 | 5 : AP MK N8 NG PD |  | fort | C17 |
| 358 | Close | CRM, ventes, prospection | OAuth2 / clé/jeton | — | décl. AP 3, PD 4 | 4 : AP NG PD ZP | 105 | fort | lot P2 livré (close : 259 opérations) |
| 359 | Postmark | Marketing, e-mailing, SMS | clé/jeton | [APIs.guru : postmarkapp.com:account](https://api.apis.guru/v2/specs/postmarkapp.com/account/0.9.0/swagger.json) | décl. N8, PD 4 | 5 : AP MK N8 NG PD |  | fort | C17 |
| 360 | CallRail | Téléphonie, SMS, centre d'appels | clé/jeton | — | décl. PD 3 | 4 : MK NG PD ZP | 118 | fort | C17 |
| 361 | Confluence | Fichiers, documents, GED | Basic / OAuth2 / personnalisée | [swagger-v3](https://developer.atlassian.com/cloud/confluence/swagger.v3.json) | décl. AP 5, PD 3 | 5 : AP MK N8 NG PD |  | fort | lot P5 livré (confluence : 204 opérations) |
| 362 | Metabase | Analytique, BI | clé/jeton / personnalisée | — | — | 5 : AP MK N8 NG PD |  | fort | C17 (meta) |
| 363 | Facebook Pages | Réseaux sociaux, publicité | OAuth2 | — | — | 4 : AP MK PD ZP | 60 | moyen | C17 (meta) |
| 364 | Facebook Lead Ads | Réseaux sociaux, publicité | OAuth2 | — | X-Hub-Signature-256 + défi GET | 3 : MK N8 ZP | 14 | moyen | C17 (meta) |
| 365 | Instagram for Business | Réseaux sociaux, publicité | OAuth2 | [APIs.guru : instagram.com](https://api.apis.guru/v2/specs/instagram.com/1.0.0/swagger.json) | — | 3 : AP MK ZP | 80 | moyen | C17 (meta) |
| 366 | Facebook Conversions | Réseaux sociaux, publicité | — | — | — | 2 : MK ZP | 41 | moyen | C17 (meta) |
| 367 | Jira | Projets, tâches, temps | Basic / OAuth2 / clé/jeton | [swagger-v3](https://developer.atlassian.com/cloud/jira/platform/swagger-v3.v3.json) | décl. N8, PD 4 ; webhooks (NG) | 3 : N8 NG PD |  | moyen | lot P5 livré (jira : 271 opérations) |
| 368 | Jira Data Center | Projets, tâches, temps | Basic / OAuth2 / clé/jeton / personnalisée | — | décl. AP 3 | 3 : AP NG PD |  | moyen | C17 (atlassian) |
| 369 | Facebook | Réseaux sociaux, publicité | OAuth2 / clé/jeton | — | décl. N8 | 3 : MK N8 NG |  | moyen | C17 (meta) |
| 370 | Facebook Messenger | Messagerie, chat, visio | — | — | — | 2 : MK ZP | 150 | moyen | C17 (meta) |
| 371 | Facebook Custom Audiences | Réseaux sociaux, publicité | — | — | — | 2 : MK ZP | 164 | moyen | C17 (meta) |
| 372 | Jira Service Management | Support client | Basic / personnalisée | [APIs.guru : atlassian.com:jira](https://api.apis.guru/v2/specs/atlassian.com/jira/1001.0.0-SNAPSHOT/openapi.json) | décl. AP 1 | 2 : AP ZP | 282 | moyen | C17 (atlassian) |
| 373 | Metaview | Paie, RH, temps, recrutement | OAuth2 | — | — | 2 : NG ZP | 878 | moyen | C17 (meta) |
| 374 | confluence-data-center | Projets, tâches, temps | — | — | décl. PD 4 | 2 : NG PD |  | moyen | C17 (atlassian) |
| 375 | Bitbucket | Développement, hébergement, supervision | OAuth2 / clé/jeton | [APIs.guru : bitbucket.org](https://api.apis.guru/v2/specs/bitbucket.org/2.0/openapi.json) | décl. N8, PD 11 | 4 : MK N8 NG PD |  | faible | lot P5 livré (bitbucket : 190 opérations) |
| 376 | OpsGenie | Développement, hébergement, supervision | — | — | — | 3 : MK PD ZP | 971 | faible | C17 (atlassian) |
| 377 | Statuspage | Développement, hébergement, supervision | — | — | décl. PD 2 | 2 : MK PD |  | faible | C17 (atlassian) |
| 378 | Facebook Graph Api | Autre | OAuth2 / clé/jeton | — | — | 2 : N8 PD |  | faible | C17 (meta) |
| 379 | Segment | Analytique, BI | OAuth2 / clé/jeton | — | décl. PD 1 | 5 : AP MK N8 NG PD |  | fort | C18 |
| 380 | Paddle | Paiement, encaissement | clé/jeton | — | décl. AP 5 | 5 : AP MK N8 NG PD |  | fort | C18 |
| 381 | TidyCal | Agenda, rendez-vous, réservation | clé/jeton | — | décl. AP 3, PD 2 | 4 : AP MK PD ZP | 151 | fort | C18 |
| 382 | ShipStation | Commerce en ligne, caisse, places de marché | Basic / clé/jeton | [APIs.guru : shipstation.com](https://api.apis.guru/v2/specs/shipstation.com/1.0.0/openapi.json) | décl. PD 2 ; webhooks (NG) | 4 : MK NG PD ZP | 187 | fort | C18 |
| 383 | Connecteam | Paie, RH, temps, recrutement | clé/jeton | — | décl. PD 3 | 4 : MK NG PD ZP | 201 | fort | C18 |
| 384 | Campaign Monitor | Marketing, e-mailing, SMS | clé/jeton | — | décl. AP 4, PD 3 | 4 : AP MK PD ZP | 206 | fort | C18 |
| 385 | OnceHub | CRM, ventes, prospection | clé/jeton | — | décl. AP 9, PD 13 | 4 : AP MK PD ZP | 194 | fort | C18 |
| 386 | Instantly | Messagerie, chat, visio | clé/jeton | — | décl. PD 3 | 4 : MK NG PD ZP | 208 | fort | C18 |
| 387 | Kommo | CRM, ventes, prospection | personnalisée | — | décl. AP 4 | 4 : AP MK PD ZP | 198 | fort | C18 |
| 388 | Paperform | Formulaires, sondages | clé/jeton | — | décl. AP 2, PD 3 | 4 : AP MK PD ZP | 232 | fort | C18 |
| 389 | eBay | Commerce en ligne, caisse, places de marché | OAuth2 | [APIs.guru : api.ebay.com:sell-account](https://api.apis.guru/v2/specs/api.ebay.com/sell-account/v1.9.0/openapi.json) | — | 4 : MK NG PD ZP | 233 | fort | lot P11 livré (ebay : 151 opérations) |
| 390 | Trustpilot | Formulaires, sondages | OAuth2 / OAuth2 client_credentials | — | décl. PD 8 | 4 : MK NG PD ZP | 287 | fort | lot P13 livré (trustpilot : 77 opérations) |
| 391 | Dialpad | Téléphonie, SMS, centre d'appels | OAuth2 | — | décl. PD 4 | 4 : MK NG PD ZP | 247 | fort | C18 |
| 392 | Amazon S3 | Fichiers, documents, GED | OIDC / clé/jeton / personnalisée | Smithy (aws/api-models-aws) | décl. AP 1 | 4 : AP MK N8 ZP | 262 | fort | C18 (aws) |
| 393 | Amazon SES | Messagerie, chat, visio | personnalisée | Smithy (aws/api-models-aws) | — | 4 : AP MK PD ZP | 830 | fort | C18 (aws) |
| 394 | Amazon SNS | Messagerie, chat, visio | personnalisée | Smithy (aws/api-models-aws) | — | 3 : AP MK ZP | 931 | moyen | C18 (aws) |
| 395 | Amazon Redshift | Analytique, BI | OIDC / personnalisée | Smithy (aws/api-models-aws) | décl. AP 2 | 3 : AP MK ZP | 1272 | moyen | C18 (aws) |
| 396 | Amazon Seller Central | Commerce en ligne, caisse, places de marché | — | Smithy (aws/api-models-aws) | — | 2 : MK ZP | 553 | moyen | C18 (aws) |
| 397 | aws | Commerce en ligne, caisse, places de marché | OAuth2 / clé/jeton | Smithy (aws/api-models-aws) | décl. PD 11 | 2 : NG PD |  | moyen | C18 (aws) |
| 398 | amazon-selling-partner | Commerce en ligne, caisse, places de marché | OAuth2 | Smithy (aws/api-models-aws) | décl. PD 2 | 2 : NG PD |  | moyen | C18 (aws) |
| 399 | amazon | Commerce en ligne, caisse, places de marché | OAuth2 | Smithy (aws/api-models-aws) | — | 2 : NG PD |  | moyen | C18 (aws) |
| 400 | Aws Iam | Identité, sécurité | Basic | Smithy (aws/api-models-aws) | — | 2 : N8 NG |  | moyen | C18 (aws) |
| 401 | AWS Lambda | Autre | OIDC / personnalisée | Smithy (aws/api-models-aws) | décl. AP 1 | 3 : AP N8 ZP | 546 | faible | C18 (aws) |
| 402 | Amazon SQS | Développement, hébergement, supervision | personnalisée | Smithy (aws/api-models-aws) | décl. AP 1 | 3 : AP MK ZP | 1194 | faible | C18 (aws) |
| 403 | Amazon Bedrock | IA | — | Smithy (aws/api-models-aws) | — | 2 : MK ZP | 2237 | faible | C18 (aws) |
| 404 | Aws Textract | Autre | OIDC / personnalisée | Smithy (aws/api-models-aws) | — | 2 : AP N8 |  | faible | C18 (aws) |
| 405 | Clay | CRM, ventes, prospection | OAuth2 / clé/jeton | — | décl. AP 1 | 4 : AP MK NG ZP | 267 | fort | C19 |
| 406 | JustCall | Téléphonie, SMS, centre d'appels | Basic | — | décl. PD 2 | 4 : MK NG PD ZP | 286 | fort | C19 |
| 407 | Drip | Marketing, e-mailing, SMS | clé/jeton | — | décl. AP 10, PD 4 | 4 : AP MK PD ZP | 322 | fort | C19 |
| 408 | Holded | Comptabilité, trésorerie, dépenses | clé/jeton | — | décl. PD 2 | 4 : MK NG PD ZP | 305 | fort | C19 |
| 409 | Front | Support client | OAuth2 / jeton | OpenAPI 3.0 (dépôt public sans licence) | décl. AP 5 | 4 : AP MK NG ZP | 278 | fort | lot C7 quinquies livré (front : 227 opérations ; pièces jointes, canaux d'application et webhooks reportés) |
| 410 | Respond.io | CRM, ventes, prospection | personnalisée | — | décl. AP 7 | 4 : AP MK PD ZP | 279 | fort | C19 |
| 411 | Mandrill | Marketing, e-mailing, SMS | clé/jeton | [APIs.guru : mandrillapp.com](https://api.apis.guru/v2/specs/mandrillapp.com/1.0/swagger.json) | — | 4 : N8 NG PD ZP | 350 | fort | C19 |
| 412 | Booqable | Commerce en ligne, caisse, places de marché | clé/jeton | — | décl. PD 2 | 4 : MK NG PD ZP | 360 | fort | C19 |
| 413 | SimplyBook.me | Agenda, rendez-vous, réservation | personnalisée | — | décl. AP 6, PD 3 | 4 : AP MK PD ZP | 358 | fort | C19 |
| 414 | SignRequest | Signature électronique | clé/jeton | — | — | 4 : AP MK PD ZP | 373 | fort | C19 |
| 415 | Knack | Fichiers, documents, GED | personnalisée | — | décl. PD 1 | 4 : AP MK PD ZP | 397 | fort | C19 |
| 416 | Salesmsg | Téléphonie, SMS, centre d'appels | OAuth2 / deux étapes | — | décl. PD 2 | 4 : MK NG PD ZP | 411 | fort | C19 |
| 417 | Moneybird | Comptabilité, trésorerie, dépenses | OAuth2 | — | décl. PD 1 | 4 : MK NG PD ZP | 429 | fort | C19 |
| 418 | Insightly | CRM, ventes, prospection | Basic / clé/jeton | — | décl. AP 3, PD 3 | 4 : AP NG PD ZP | 409 | fort | C19 |
| 419 | Formsite | CRM, ventes, prospection | — | — | décl. AP 1 | 4 : AP MK PD ZP | 390 | fort | C19 |
| 420 | Uscreen | Commerce en ligne, caisse, places de marché | clé/jeton | — | décl. AP 5 | 4 : AP MK PD ZP | 423 | fort | C20 |
| 421 | Heartbeat | Messagerie, chat, visio | clé/jeton | — | décl. AP 5, PD 3 | 4 : AP MK PD ZP | 451 | fort | C20 |
| 422 | Shippo | Commerce en ligne, caisse, places de marché | clé/jeton | — | décl. AP 2 | 4 : AP MK NG ZP | 406 | fort | lot P11 livré (shippo : 58 opérations) |
| 423 | Better Proposals | Facturation, devis, facturation électronique | clé/jeton | — | — | 4 : MK NG PD ZP | 416 | fort | C20 |
| 424 | Judge.me | Commerce en ligne, caisse, places de marché | OAuth2 / clé/jeton | — | décl. PD 1 | 4 : MK NG PD ZP | 437 | fort | C20 |
| 425 | SendFox | Marketing, e-mailing, SMS | clé/jeton | — | — | 4 : AP MK PD ZP | 443 | fort | C20 |
| 426 | Qwilr | Facturation, devis, facturation électronique | clé/jeton | — | décl. AP 7 | 4 : AP MK PD ZP | 445 | fort | C20 |
| 427 | bexio | Comptabilité, trésorerie, dépenses | OAuth2 | — | décl. AP 7 | 4 : AP MK PD ZP | 459 | fort | C20 |
| 428 | Softr | Fichiers, documents, GED | clé/jeton | — | décl. AP 1 | 4 : AP MK PD ZP | 570 | fort | C20 |
| 429 | Short.io | Marketing, e-mailing, SMS | clé/jeton / personnalisée | — | décl. AP 1 | 4 : AP MK NG ZP | 463 | fort | C20 |
| 430 | Recharge | Commerce en ligne, caisse, places de marché | clé/jeton | — | décl. PD 3 | 4 : MK NG PD ZP | 557 | fort | C20 |
| 431 | HeyReach | Marketing, e-mailing, SMS | clé/jeton | — | — | 4 : MK NG PD ZP | 480 | fort | C20 |
| 432 | 2Chat | Commerce en ligne, caisse, places de marché | clé/jeton | — | décl. PD 3 | 4 : MK NG PD ZP | 529 | fort | C20 |
| 433 | Formstack Documents | Fichiers, documents, GED | Basic | — | décl. PD 1 | 4 : MK NG PD ZP | 535 | fort | C20 |
| 434 | Personio | Paie, RH, temps, recrutement | OAuth2 client_credentials | [APIs.guru : personio.de:authentication](https://api.apis.guru/v2/specs/personio.de/authentication/1.0/openapi.json) | décl. PD 1 | 4 : MK NG PD ZP | 552 | fort | lot P8 livré (personio : 69 opérations) |
| 435 | Basin | Formulaires, sondages | clé/jeton | — | décl. PD 1 | 4 : MK NG PD ZP | 528 | fort | C21 |
| 436 | Bluesky | Messagerie, chat, visio | personnalisée | — | décl. AP 6, PD 3 | 4 : AP MK PD ZP | 633 | fort | C21 |
| 437 | Lemon Squeezy | Commerce en ligne, caisse, places de marché | clé/jeton | — | décl. AP 16, PD 3 | 4 : AP MK PD ZP | 569 | fort | C21 |
| 438 | Moxie | CRM, ventes, prospection | personnalisée | — | décl. AP 32, PD 2 | 4 : AP MK PD ZP | 592 | fort | C21 |
| 439 | Cloudbeds | CRM, ventes, prospection | OAuth2 | — | décl. PD 4 | 4 : MK NG PD ZP | 547 | fort | lot P9 livré (cloudbeds : 277 opérations) |
| 440 | HTML/CSS to Image | Fichiers, documents, GED | Basic | — | — | 4 : MK NG PD ZP | 585 | fort | C21 |
| 441 | Docparser | Fichiers, documents, GED | Basic | — | décl. PD 1 | 4 : MK NG PD ZP | 606 | fort | C21 |
| 442 | Finmo | CRM, ventes, prospection | Basic | — | — | 4 : MK NG PD ZP | 571 | fort | C21 |
| 443 | Folk | CRM, ventes, prospection | clé/jeton | — | décl. AP 8 ; webhooks (NG) | 4 : AP MK NG ZP | 590 | fort | lot P2 livré (folk : 90 opérations) |
| 444 | CleverReach | Marketing, e-mailing, SMS | OAuth2 | — | décl. PD 2 | 4 : MK NG PD ZP | 642 | fort | C21 |
| 445 | Tremendous | Paiement, encaissement | OAuth2 | — | — | 4 : MK NG PD ZP | 660 | fort | C21 |
| 446 | Salesmate | CRM, ventes, prospection | clé/jeton | — | décl. PD 2 | 4 : MK N8 PD ZP | 648 | fort | C21 |
| 447 | SendPulse | Marketing, e-mailing, SMS | personnalisée | — | décl. AP 3 | 4 : AP MK PD ZP | 641 | fort | C21 |
| 448 | Deputy | Paie, RH, temps, recrutement | OAuth2 | — | décl. PD 3 | 4 : MK NG PD ZP | 696 | fort | C21 |
| 449 | BoldSign | Signature électronique | OAuth2 | — | décl. PD 3 | 4 : MK NG PD ZP | 698 | fort | C21 |
| 450 | Recruit CRM | Paie, RH, temps, recrutement | clé/jeton | — | décl. PD 2 | 4 : MK NG PD ZP | 678 | fort | C22 |
| 451 | Dropbox Sign | Signature électronique | OAuth2 | — | — | 4 : MK NG PD ZP | 691 | fort | lot P14 livré (dropbox_sign : 46 opérations) |
| 452 | Splitwise | Comptabilité, trésorerie, dépenses | OAuth2 / clé/jeton | — | décl. AP 1 | 4 : AP MK NG ZP | 670 | fort | C22 |
| 453 | Fortnox | Comptabilité, trésorerie, dépenses | OAuth2 | — | — | 4 : MK NG PD ZP | 996 | fort | C22 |
| 454 | Attentive | Messagerie, chat, visio | OAuth2 / clé/jeton | — | — | 4 : MK NG PD ZP | 697 | fort | C22 |
| 455 | Greenhouse | Paie, RH, temps, recrutement | Basic / OAuth2 | — | décl. AP 6, PD 3 | 4 : AP NG PD ZP | 822 | fort | C22 |
| 456 | Float | Agenda, rendez-vous, réservation | clé/jeton | — | décl. PD 3 | 4 : MK NG PD ZP | 873 | fort | C22 |
| 457 | Quentn | Marketing, e-mailing, SMS | clé/jeton | — | décl. PD 1 | 4 : MK NG PD ZP | 798 | fort | C22 |
| 458 | Recurly | Paiement, encaissement | clé/jeton | — | décl. PD 4 | 4 : AP MK PD ZP | 748 | fort | C22 |
| 459 | Docupilot | Fichiers, documents, GED | Basic | — | — | 4 : MK NG PD ZP | 772 | fort | C22 |
| 460 | DocuSeal | Signature électronique | clé/jeton | — | — | 4 : MK NG PD ZP | 756 | fort | lot P14 livré (docuseal : 23 opérations) |
| 461 | Moosend | Marketing, e-mailing, SMS | clé/jeton | — | — | 4 : MK NG PD ZP | 803 | fort | C22 |
| 462 | Quaderno | Comptabilité, trésorerie, dépenses | personnalisée | — | décl. PD 2 | 4 : AP MK PD ZP | 845 | fort | C22 |
| 463 | PDF4me | Fichiers, documents, GED | clé/jeton | — | — | 4 : AP MK PD ZP | 846 | fort | C22 |
| 464 | Mem | Messagerie, chat, visio | clé/jeton | — | décl. AP 2 | 4 : AP MK PD ZP | 833 | fort | C22 |
| 465 | RocketReach | CRM, ventes, prospection | clé/jeton | — | — | 4 : MK NG PD ZP | 829 | fort | C23 |
| 466 | Upsales | CRM, ventes, prospection | clé/jeton | — | — | 4 : MK NG PD ZP | 1697 | fort | C23 |
| 467 | Smoove | Marketing, e-mailing, SMS | clé/jeton | — | décl. AP 4, PD 3 | 4 : AP MK PD ZP | 900 | fort | C23 |
| 468 | SavvyCal | CRM, ventes, prospection | OAuth2 / personnalisée | — | décl. AP 3, PD 1 | 4 : AP MK PD ZP | 821 | fort | C23 |
| 469 | CloudTalk | Téléphonie, SMS, centre d'appels | Basic | — | — | 4 : MK NG PD ZP | 857 | fort | C23 |
| 470 | MailerSend | Messagerie, chat, visio | clé/jeton | — | décl. PD 8 | 4 : MK NG PD ZP | 890 | fort | C23 |
| 471 | Acumbamail | Marketing, e-mailing, SMS | clé/jeton | — | décl. PD 3 | 4 : AP MK PD ZP | 974 | fort | C23 |
| 472 | VBOUT | Marketing, e-mailing, SMS | clé/jeton | — | décl. PD 4 | 4 : AP MK PD ZP | 1041 | fort | C23 |
| 473 | Outseta | CRM, ventes, prospection | personnalisée | — | décl. AP 6, PD 3 | 4 : AP MK PD ZP | 942 | fort | C23 |
| 474 | La Growth Machine | Marketing, e-mailing, SMS | clé/jeton | — | — | 4 : MK NG PD ZP | 926 | fort | lot P12 livré (la_growth_machine : 63 opérations) |
| 475 | Pylon | Support client | clé/jeton | — | — | 4 : AP MK NG ZP | 933 | fort | C23 |
| 476 | Zulip | Messagerie, chat, visio | clé/jeton | — | — | 4 : MK N8 PD ZP | 976 | fort | C23 |
| 477 | Egnyte | Fichiers, documents, GED | OAuth2 | — | décl. PD 2 | 4 : MK NG PD ZP | 1025 | fort | C23 |
| 478 | Placid | Fichiers, documents, GED | clé/jeton | — | — | 4 : AP MK PD ZP | 989 | fort | C23 |
| 479 | Waitwhile | Paie, RH, temps, recrutement | clé/jeton | — | décl. AP 2 | 4 : AP MK PD ZP | 1233 | fort | C23 |
| 480 | Brilliant Directories | CRM, ventes, prospection | clé/jeton / personnalisée | — | — | 4 : AP NG PD ZP | 1026 | fort | C24 |
| 481 | Leadfeeder | CRM, ventes, prospection | clé/jeton | — | décl. PD 2 | 4 : MK NG PD ZP | 1009 | fort | C24 |
| 482 | Breezy HR | Paie, RH, temps, recrutement | deux étapes | — | — | 4 : MK NG PD ZP | 1035 | fort | C24 |
| 483 | Hubstaff | Paie, RH, temps, recrutement | OAuth2 | — | décl. PD 2 | 4 : MK NG PD ZP | 1071 | fort | C24 |
| 484 | APITemplate.io | Fichiers, documents, GED | personnalisée | — | — | 4 : AP MK PD ZP | 1102 | fort | C24 |
| 485 | Lob | Marketing, e-mailing, SMS | Basic | — | — | 4 : MK NG PD ZP | 1119 | fort | C24 |
| 486 | Pushcut | Messagerie, chat, visio | clé/jeton | — | décl. N8, PD 1 | 4 : MK N8 PD ZP | 1139 | fort | C24 |
| 487 | Typefully | Messagerie, chat, visio | clé/jeton | — | décl. AP 1, PD 2 | 4 : AP NG PD ZP | 1127 | fort | C24 |
| 488 | ActiveTrail | Marketing, e-mailing, SMS | clé/jeton | — | — | 4 : MK NG PD ZP | 1050 | fort | C24 |
| 489 | SuperSaaS | Agenda, rendez-vous, réservation | Basic | — | décl. PD 3 | 4 : MK NG PD ZP | 1054 | fort | C24 |
| 490 | Deel | Paie, RH, temps, recrutement | OAuth2 | — | — | 4 : MK NG PD ZP | 1562 | fort | C24 |
| 491 | Outreach | CRM, ventes, prospection | OAuth2 | — | décl. PD 3 | 4 : MK NG PD ZP | 1132 | fort | C24 |
| 492 | Clearbit | CRM, ventes, prospection | clé/jeton | — | — | 4 : MK N8 PD ZP | 1202 | fort | C24 |
| 493 | Nifty | Paie, RH, temps, recrutement | OAuth2 | — | décl. AP 3, PD 2 | 4 : AP MK PD ZP | 1273 | fort | C24 |
| 494 | Braintree | Paiement, encaissement | OAuth2 | — | décl. PD 2 | 4 : MK NG PD ZP | 1152 | fort | C24 |
| 495 | Documint | Fichiers, documents, GED | clé/jeton | — | — | 4 : MK NG PD ZP | 1184 | fort | C25 |
| 496 | ClickMeeting | Messagerie, chat, visio | clé/jeton | — | — | 4 : MK NG PD ZP | 1147 | fort | C25 |
| 497 | Ecologi | Paiement, encaissement | clé/jeton | — | — | 4 : MK NG PD ZP | 1187 | fort | C25 |
| 498 | Twist | Messagerie, chat, visio | OAuth2 | — | décl. PD 7 | 4 : MK N8 PD ZP | 1293 | fort | C25 |
| 499 | Hive | Marketing, e-mailing, SMS | OAuth2 | — | décl. PD 2 | 4 : MK NG PD ZP | 1242 | fort | C25 |
| 500 | Accelo | Facturation, devis, facturation électronique | OAuth2 | — | décl. PD 2 | 4 : MK NG PD ZP | 1415 | fort | C25 |
| 501 | Bland AI | Support client | clé/jeton | — | — | 4 : AP NG PD ZP | 1309 | fort | C25 |
| 502 | Brex | Comptabilité, trésorerie, dépenses | OAuth2 / clé/jeton | — | décl. PD 1 | 4 : MK NG PD ZP | 1776 | fort | C25 |
| 503 | MessageBird | Téléphonie, SMS, centre d'appels | clé/jeton | — | décl. PD 1 | 4 : MK N8 PD ZP | 1380 | fort | C25 |
| 504 | FullEnrich | CRM, ventes, prospection | clé/jeton | — | — | 4 : MK NG PD ZP | 1402 | fort | C25 |
| 505 | Callingly | CRM, ventes, prospection | clé/jeton | — | décl. PD 4 | 4 : MK NG PD ZP | 1427 | fort | C25 |
| 506 | Kickbox | Messagerie, chat, visio | clé/jeton | — | — | 4 : MK NG PD ZP | 1423 | fort | C25 |
| 507 | CommCare | Formulaires, sondages | Basic | — | — | 4 : MK NG PD ZP | 1395 | fort | C25 |
| 508 | Shipday | Commerce en ligne, caisse, places de marché | clé/jeton | — | — | 4 : MK NG PD ZP | 1435 | fort | C25 |
| 509 | Files.com | Fichiers, documents, GED | clé/jeton | [APIs.guru : files.com](https://api.apis.guru/v2/specs/files.com/0.0.1/openapi.json) | — | 4 : MK NG PD ZP | 1434 | fort | C25 |
| 510 | Descript | Messagerie, chat, visio | clé/jeton | — | décl. AP 1 | 4 : AP MK PD ZP | 1510 | fort | C26 |
| 511 | Documentero | Fichiers, documents, GED | clé/jeton | — | — | 4 : MK NG PD ZP | 1569 | fort | C26 |
| 512 | Kizeo Forms | Formulaires, sondages | clé/jeton | — | décl. AP 6, PD 2 | 4 : AP MK PD ZP | 1722 | fort | lot P6 livré (kizeo_forms : 50 opérations) |
| 513 | Flexmail | Marketing, e-mailing, SMS | Basic | — | décl. PD 3 | 4 : MK NG PD ZP | 1842 | fort | C26 |
| 514 | Drift | Support client | OAuth2 / clé/jeton | — | décl. PD 2 | 4 : MK N8 PD ZP | 1810 | fort | C26 |
| 515 | Refiner | Formulaires, sondages | clé/jeton | — | décl. PD 2 | 4 : MK NG PD ZP | 1823 | fort | C26 |
| 516 | Feathery | Formulaires, sondages | OAuth2 client_credentials / clé/jeton | — | décl. AP 3 | 4 : AP NG PD ZP | 1733 | fort | C26 |
| 517 | Klenty | CRM, ventes, prospection | personnalisée | — | décl. PD 2 | 4 : AP MK PD ZP | 1849 | fort | C26 |
| 518 | Expensify | Comptabilité, trésorerie, dépenses | Basic | — | — | 4 : MK NG PD ZP | 1957 | fort | C26 |
| 519 | Emailable | Marketing, e-mailing, SMS | clé/jeton | — | — | 4 : MK NG PD ZP | 1825 | fort | C26 |
| 520 | numverify | Messagerie, chat, visio | clé/jeton | — | — | 4 : MK NG PD ZP | 1775 | fort | C26 |
| 521 | Mailercloud | Marketing, e-mailing, SMS | clé/jeton | — | — | 4 : MK NG PD ZP | 1875 | fort | C26 |
| 522 | remove.bg | Fichiers, documents, GED | clé/jeton | [APIs.guru : remove.bg](https://api.apis.guru/v2/specs/remove.bg/1.0.0/openapi.json) | — | 4 : MK NG PD ZP | 1819 | fort | C26 |
| 523 | DocuGenerate | Fichiers, documents, GED | clé/jeton | — | décl. PD 2 | 4 : MK NG PD ZP | 2031 | fort | C26 |
| 524 | LiveSwitch | Messagerie, chat, visio | OAuth2 | — | — | 4 : MK NG PD ZP | 1914 | fort | C26 |
| 525 | Thankster | Fichiers, documents, GED | clé/jeton | — | — | 4 : AP MK PD ZP | 1803 | fort | C27 |
| 526 | People Data Labs | CRM, ventes, prospection | clé/jeton | — | — | 4 : MK NG PD ZP | 1910 | fort | C27 |
| 527 | Uploadcare | Fichiers, documents, GED | clé/jeton | — | décl. PD 1 | 4 : MK NG PD ZP | 1907 | fort | C27 |
| 528 | QuickChart | Fichiers, documents, GED | — | [APIs.guru : quickchart.io](https://api.apis.guru/v2/specs/quickchart.io/1.0.0/openapi.json) | — | 4 : MK N8 PD ZP | 1905 | fort | C27 |
| 529 | Detrack | Agenda, rendez-vous, réservation | clé/jeton | — | — | 4 : MK NG PD ZP | 1918 | fort | C27 |
| 530 | Linkly | Marketing, e-mailing, SMS | clé/jeton | — | décl. PD 2 | 4 : MK NG PD ZP | 2171 | fort | C27 |
| 531 | E-goi | Marketing, e-mailing, SMS | clé/jeton | — | — | 4 : MK N8 PD ZP | 1992 | fort | C27 |
| 532 | MillionVerifier | Messagerie, chat, visio | clé/jeton | — | — | 4 : AP MK NG ZP | 1995 | fort | C27 |
| 533 | Bouncer | Marketing, e-mailing, SMS | clé/jeton | — | — | 4 : MK NG PD ZP | 2078 | fort | C27 |
| 534 | KrispCall | Téléphonie, SMS, centre d'appels | personnalisée | — | décl. AP 5, PD 4 | 4 : AP MK PD ZP | 2196 | fort | C27 |
| 535 | Templated | Fichiers, documents, GED | clé/jeton | — | — | 4 : MK NG PD ZP | 2182 | fort | C27 |
| 536 | Plivo | Téléphonie, SMS, centre d'appels | clé/jeton | — | décl. PD 2 | 4 : MK N8 PD ZP | 2233 | fort | C27 |
| 537 | Dub | Marketing, e-mailing, SMS | clé/jeton | — | décl. AP 2 | 4 : AP MK PD ZP | 2201 | fort | C27 |
| 538 | DocsAutomator | Fichiers, documents, GED | clé/jeton | — | — | 4 : MK NG PD ZP | 2253 | fort | C27 |
| 539 | Endorsal | Marketing, e-mailing, SMS | clé/jeton | — | décl. PD 1 | 4 : MK NG PD ZP | 2301 | fort | C27 |
| 540 | Sellercloud | Commerce en ligne, caisse, places de marché | deux étapes | — | décl. PD 2 | 4 : MK NG PD ZP | 2535 | fort | C28 |
| 541 | Drupal | Commerce en ligne, caisse, places de marché | deux étapes / personnalisée | — | décl. AP 3 | 4 : AP MK NG ZP | 2252 | fort | C28 |
| 542 | BigMailer | Marketing, e-mailing, SMS | clé/jeton | — | décl. PD 1 | 4 : MK NG PD ZP | 2408 | fort | C28 |
| 543 | CoinGecko | Commerce en ligne, caisse, places de marché | — | — | — | 4 : MK N8 PD ZP | 2771 | fort | C28 |
| 544 | EspoCRM | CRM, ventes, prospection | clé/jeton | — | décl. PD 1 | 4 : MK NG PD ZP | 2594 | fort | C28 |
| 545 | OpnForm | Formulaires, sondages | personnalisée | — | décl. AP 1, PD 1 | 4 : AP MK PD ZP | 2516 | fort | C28 |
| 546 | Prospeo | CRM, ventes, prospection | clé/jeton | — | — | 4 : MK NG PD ZP | 2790 | fort | C28 |
| 547 | Document360 | Support client | clé/jeton | — | décl. PD 1 | 4 : MK NG PD ZP | 2821 | fort | C28 |
| 548 | Abyssale | Fichiers, documents, GED | clé/jeton | — | — | 4 : MK NG PD ZP | 2781 | fort | C28 |
| 549 | Documenso | Signature électronique | clé/jeton | — | décl. PD 3 | 4 : MK NG PD ZP | 2816 | fort | C28 |
| 550 | BoloForms | Signature électronique | clé/jeton | — | décl. PD 3 | 4 : MK NG PD ZP | 2877 | fort | C28 |
| 551 | Enginemailer | Marketing, e-mailing, SMS | clé/jeton | — | — | 4 : MK NG PD ZP | 2748 | fort | C28 |
| 552 | Pushinator | Messagerie, chat, visio | clé/jeton | — | — | 4 : MK NG PD ZP | 2789 | fort | C28 |
| 553 | Smaily | Marketing, e-mailing, SMS | personnalisée | — | — | 4 : AP MK PD ZP | 2895 | fort | C28 |
| 554 | UpLead | CRM, ventes, prospection | clé/jeton | — | — | 4 : MK N8 PD ZP | 2873 | fort | C28 |
| 555 | Lever | Paie, RH, temps, recrutement | Basic / OAuth2 / personnalisée | — | — | 4 : AP MK NG PD |  | fort | C29 |
| 556 | Wealthbox | CRM, ventes, prospection | OAuth2 / clé/jeton | — | décl. AP 4, PD 9 | 4 : AP MK NG PD |  | fort | C29 |
| 557 | Raindrop | Fichiers, documents, GED | OAuth2 | — | décl. PD 2 | 4 : AP N8 NG PD |  | fort | C29 |
| 558 | Wise | Banque, agrégation bancaire | clé/jeton | — | décl. N8, PD 3 | 4 : MK N8 NG PD |  | fort | C29 |
| 559 | Reply.io | CRM, ventes, prospection | clé/jeton | — | décl. PD 8 | 4 : AP MK NG PD |  | fort | C29 |
| 560 | Freshsales | CRM, ventes, prospection | Basic / clé/jeton | — | décl. AP 5 | 4 : AP MK NG PD |  | fort | C29 |
| 561 | Lokalise | Fichiers, documents, GED | OAuth2 / clé/jeton | — | décl. AP 3, PD 3 | 4 : AP MK NG PD |  | fort | C29 |
| 562 | PredictLeads | CRM, ventes, prospection | Basic / personnalisée | — | décl. PD 4 | 4 : AP MK NG PD |  | fort | C29 |
| 563 | ConvertAPI | Fichiers, documents, GED | clé/jeton | — | — | 4 : AP MK NG PD |  | fort | C29 |
| 564 | Formbricks | Formulaires, sondages | clé/jeton / personnalisée | — | décl. AP 3, PD 1 | 4 : AP MK NG PD |  | fort | C29 |
| 565 | Carbone | Fichiers, documents, GED | clé/jeton | — | — | 4 : AP MK NG PD |  | fort | C29 |
| 566 | Emelia | CRM, ventes, prospection | clé/jeton | — | décl. N8 | 4 : MK N8 NG PD |  | fort | C29 |
| 567 | Matrix | Messagerie, chat, visio | clé/jeton / personnalisée | — | — | 4 : AP MK N8 PD |  | fort | C29 |
| 568 | Zuora | Paiement, encaissement | OAuth2 client_credentials / personnalisée | — | — | 4 : AP MK NG PD |  | fort | C29 |
| 569 | GoCardless | Paiement, encaissement | — | — | Webhook-Signature (HMAC-SHA256 hex) | 2 : MK ZP | 302 | fort | lot P3 livré (gocardless : 119 opérations) |
| 570 | PagerDuty | Développement, hébergement, supervision | OAuth2 / clé/jeton | [api-schema](https://github.com/PagerDuty/api-schema) | décl. AP 3, PD 2 ; webhooks (NG) | 6 : AP MK N8 NG PD ZP | 275 | moyen | C30 |
| 571 | Pushover | Messagerie, chat, visio | clé/jeton / personnalisée | — | — | 6 : AP MK N8 NG PD ZP | 176 | moyen | C30 |
| 572 | GitLab | Développement, hébergement, supervision | OAuth2 / clé/jeton | [APIs.guru : gitlab.com](https://api.apis.guru/v2/specs/gitlab.com/v3/swagger.json) | décl. N8, AP 1, PD 10 ; webhooks (NG) | 6 : AP MK N8 NG PD ZP | 485 | moyen | lot P5 livré (gitlab : 373 opérations) |
| 573 | Quickbase | Développement, hébergement, supervision | clé/jeton / personnalisée | — | décl. AP 2, PD 1 | 6 : AP MK N8 NG PD ZP | 422 | moyen | C30 |
| 574 | Bubble | Développement, hébergement, supervision | clé/jeton | — | — | 6 : AP MK N8 NG PD ZP | 479 | moyen | C30 |
| 575 | Bannerbear | Fichiers, documents, GED | clé/jeton | — | décl. AP 1 | 6 : AP MK N8 NG PD ZP | 777 | moyen | C30 |
| 576 | OpenAI | Développement, hébergement, supervision | clé/jeton | [APIs.guru : openai.com](https://api.apis.guru/v2/specs/openai.com/1.2.0/openapi.json) | décl. PD 4 | 5 : AP MK NG PD ZP | 48 | moyen | C30 |
| 577 | Contentful | Développement, hébergement, supervision | OAuth2 / clé/jeton / personnalisée | — | — | 6 : AP MK N8 NG PD ZP | 1828 | moyen | C30 |
| 578 | Mistral AI | IA | clé/jeton / personnalisée | — | décl. PD 3 | 6 : AP MK N8 NG PD ZP | 2023 | moyen | C30 |
| 579 | DeepL | IA | clé/jeton / personnalisée | — | — | 6 : AP MK N8 NG PD ZP | 2918 | moyen | C30 |
| 580 | Anthropic Claude | IA | clé/jeton | — | — | 5 : AP MK NG PD ZP | 89 | moyen | C30 |
| 581 | Razorpay | Paiement, encaissement | Basic / personnalisée | — | — | 5 : AP MK NG PD ZP | 368 | moyen | C30 |
| 582 | Retell AI | Messagerie, chat, visio | clé/jeton / personnalisée | — | décl. AP 3, PD 1 | 5 : AP MK NG PD ZP | 378 | moyen | C30 |
| 583 | OpenRouter | IA | clé/jeton | — | — | 5 : AP MK NG PD ZP | 712 | moyen | C30 |
| 584 | Pushbullet | Messagerie, chat, visio | OAuth2 / clé/jeton | — | décl. AP 1 | 5 : AP MK N8 PD ZP | 473 | moyen | C30 |
| 585 | ElevenLabs | IA | clé/jeton / personnalisée | [APIs.guru : elevenlabs.io](https://api.apis.guru/v2/specs/elevenlabs.io/1.0/openapi.json) | décl. PD 1 | 5 : AP MK NG PD ZP | 689 | moyen | C31 |
| 586 | Browse AI | Développement, hébergement, supervision | clé/jeton | — | décl. AP 2, PD 2 | 5 : AP MK NG PD ZP | 502 | moyen | C31 |
| 587 | AssemblyAI | IA | clé/jeton | — | décl. PD 1 | 5 : AP MK NG PD ZP | 701 | moyen | C31 |
| 588 | Firecrawl | Développement, hébergement, supervision | clé/jeton | — | — | 5 : AP MK NG PD ZP | 870 | moyen | C31 |
| 589 | Vapi | Messagerie, chat, visio | clé/jeton | — | décl. PD 1 | 5 : AP MK NG PD ZP | 936 | moyen | C31 |
| 590 | HeyGen | IA | OAuth2 / clé/jeton | — | décl. AP 2, PD 3 | 5 : AP MK NG PD ZP | 1047 | moyen | C31 |
| 591 | Airparser | Développement, hébergement, supervision | clé/jeton | — | décl. AP 1, PD 1 | 5 : AP MK NG PD ZP | 1205 | moyen | C31 |
| 592 | Gamma | Fichiers, documents, GED | clé/jeton / personnalisée | — | — | 5 : AP MK NG PD ZP | 1204 | moyen | C31 |
| 593 | Deepgram | Fichiers, documents, GED | clé/jeton | — | — | 5 : AP MK NG PD ZP | 1493 | moyen | C31 |
| 594 | DeepSeek | IA | clé/jeton | — | — | 5 : AP MK NG PD ZP | 1413 | moyen | C31 |
| 595 | Supadata | Fichiers, documents, GED | clé/jeton | — | — | 5 : AP MK NG PD ZP | 1630 | moyen | C31 |
| 596 | Fireberry | CRM, ventes, prospection | clé/jeton | — | décl. AP 1 | 5 : AP MK NG PD ZP | 1831 | moyen | C31 |
| 597 | Tavily | IA | clé/jeton | — | — | 5 : AP MK NG PD ZP | 1765 | moyen | C31 |
| 598 | Exa | IA | clé/jeton | — | décl. AP 1 | 5 : AP MK NG PD ZP | 2069 | moyen | C31 |
| 599 | 0CodeKit | ERP, gestion commerciale | clé/jeton | — | — | 5 : AP MK NG PD ZP | 2593 | moyen | C31 |
| 600 | Gladia | IA | clé/jeton | — | — | 5 : AP MK NG PD ZP | 2792 | moyen | C32 |
| 601 | Follow Up Boss | CRM, ventes, prospection | OAuth2 | — | — | 4 : MK NG PD ZP | 73 | moyen | C32 |
| 602 | ServiceM8 | Paie, RH, temps, recrutement | OAuth2 | — | décl. PD 5 | 4 : MK NG PD ZP | 182 | moyen | C32 |
| 603 | Strava | Réseaux sociaux, publicité | OAuth2 | — | décl. N8 | 4 : MK N8 NG ZP | 86 | moyen | C32 |
| 604 | Buffer | Réseaux sociaux, publicité | OAuth2 / clé/jeton | — | décl. AP 3 | 4 : AP MK NG ZP | 88 | moyen | lot P13 livré (buffer : 74 opérations) |
| 605 | ThriveCart | Paiement, encaissement | OAuth2 / clé/jeton | — | — | 4 : MK NG PD ZP | 93 | moyen | C32 |
| 606 | Systeme.io | Sites web, CMS | clé/jeton | — | décl. AP 6 | 4 : AP MK PD ZP | 124 | moyen | lot P12 livré (systeme_io : 172 opérations) |
| 607 | Granola | Bureautique, notes, tableurs, bases | OAuth2 / clé/jeton | — | décl. AP 2 ; webhooks (NG) | 4 : AP NG PD ZP | 131 | moyen | C32 |
| 608 | Airtop | Développement, hébergement, supervision | clé/jeton | — | décl. PD 1 | 5 : AP MK N8 NG PD |  | moyen | C32 |
| 609 | Housecall Pro | CRM, ventes, prospection | clé/jeton | — | — | 4 : AP MK PD ZP | 134 | moyen | C32 |
| 610 | Keap | CRM, ventes, prospection | OAuth2 | — | décl. N8 | 4 : MK N8 NG ZP | 149 | moyen | C32 |
| 611 | Motion | Projets, tâches, temps | clé/jeton | — | décl. AP 1, PD 1 | 4 : AP MK PD ZP | 180 | moyen | C32 |
| 612 | Podio | Projets, tâches, temps | OAuth2 | — | décl. AP 6, PD 7 | 4 : AP MK PD ZP | 211 | moyen | C32 |
| 613 | JobNimbus | CRM, ventes, prospection | clé/jeton | — | décl. PD 7 | 4 : MK NG PD ZP | 200 | moyen | C32 |
| 614 | Apollo | Analytique, BI | OAuth2 / clé/jeton | — | — | 4 : AP MK NG ZP | 184 | moyen | C32 |
| 615 | Bloomerang | Paiement, encaissement | clé/jeton | — | décl. PD 3 | 4 : AP MK PD ZP | 215 | moyen | C33 |
| 616 | CompanyCam | Bureautique, notes, tableurs, bases | clé/jeton | — | décl. PD 6 | 4 : MK NG PD ZP | 199 | moyen | C33 |
| 617 | WhatConverts | CRM, ventes, prospection | personnalisée | — | décl. AP 2, PD 2 | 4 : AP MK PD ZP | 207 | moyen | C33 |
| 618 | Luma | Projets, tâches, temps | clé/jeton | — | — | 4 : MK NG PD ZP | 240 | moyen | C33 |
| 619 | Ghost | Sites web, CMS | JWT / clé/jeton | — | — | 4 : MK N8 NG ZP | 225 | moyen | C33 |
| 620 | FreshBooks | Comptabilité, trésorerie, dépenses | OAuth2 | — | décl. PD 1 | 4 : MK NG PD ZP | 324 | moyen | C33 |
| 621 | Tumblr | Réseaux sociaux, publicité | OAuth2 | — | — | 4 : MK NG PD ZP | 335 | moyen | C33 |
| 622 | MeisterTask | Projets, tâches, temps | OAuth2 | — | décl. AP 9, PD 4 | 4 : AP MK PD ZP | 493 | moyen | C33 |
| 623 | GIPHY | Réseaux sociaux, publicité | clé/jeton | [APIs.guru : giphy.com](https://api.apis.guru/v2/specs/giphy.com/1.0/openapi.json) | — | 4 : MK NG PD ZP | 439 | moyen | C33 |
| 624 | SEMrush | Analytique, BI | clé/jeton | — | — | 4 : MK NG PD ZP | 450 | moyen | C33 |
| 625 | Pendo | Analytique, BI | OAuth2 client_credentials / clé/jeton | [APIs.guru : pendo.io](https://api.apis.guru/v2/specs/pendo.io/1.0.0/swagger.json) | — | 4 : AP NG PD ZP | 650 | moyen | C33 |
| 626 | SmartSuite | Bureautique, notes, tableurs, bases | personnalisée | — | décl. AP 2, PD 2 | 4 : AP MK PD ZP | 709 | moyen | C33 |
| 627 | Shortcut | Projets, tâches, temps | clé/jeton | — | décl. PD 1 | 4 : MK NG PD ZP | 831 | moyen | C33 |
| 628 | Ninox | Bureautique, notes, tableurs, bases | clé/jeton | — | décl. AP 1, PD 2 | 4 : AP MK PD ZP | 849 | moyen | C33 |
| 629 | Guru | Bureautique, notes, tableurs, bases | Basic | — | décl. PD 3 | 4 : MK NG PD ZP | 985 | moyen | C33 |
| 630 | ChartMogul | Réseaux sociaux, publicité | Basic | — | — | 4 : MK NG PD ZP | 1369 | moyen | C34 |
| 631 | Dovetail | Projets, tâches, temps | clé/jeton | — | — | 4 : MK NG PD ZP | 982 | moyen | C34 |
| 632 | Databox | Analytique, BI | clé/jeton | — | — | 4 : MK NG PD ZP | 1069 | moyen | C34 |
| 633 | Amazing Marvin | Projets, tâches, temps | clé/jeton | — | — | 4 : MK NG PD ZP | 1257 | moyen | C34 |
| 634 | Beeminder | Projets, tâches, temps | OAuth2 / clé/jeton | — | — | 4 : MK N8 PD ZP | 1319 | moyen | C34 |
| 635 | Hootsuite | Réseaux sociaux, publicité | OAuth2 | — | décl. AP 2, PD 1 | 4 : AP MK PD ZP | 1465 | moyen | C34 |
| 636 | Sea Table | Bureautique, notes, tableurs, bases | clé/jeton | — | décl. N8, PD 2 | 4 : MK N8 PD ZP | 1481 | moyen | C34 |
| 637 | BugHerd | Projets, tâches, temps | Basic | — | décl. PD 3 | 4 : MK NG PD ZP | 1565 | moyen | C34 |
| 638 | Taskade | Projets, tâches, temps | clé/jeton | — | décl. AP 6, PD 1 | 4 : AP MK PD ZP | 1623 | moyen | C34 |
| 639 | Eventzilla | Événements, webinaires, billetterie | clé/jeton | — | décl. PD 3 | 4 : MK NG PD ZP | 2076 | moyen | C34 |
| 640 | Stackby | Bureautique, notes, tableurs, bases | clé/jeton | — | — | 4 : MK N8 PD ZP | 2492 | moyen | C34 |
| 641 | DigitalOcean | Sites web, CMS | OAuth2 / clé/jeton | [APIs.guru : digitalocean.com](https://api.apis.guru/v2/specs/digitalocean.com/2.0/openapi.json) | — | 4 : AP NG PD ZP | 2762 | moyen | C34 |
| 642 | Aha! | Projets, tâches, temps | OAuth2 | — | — | 4 : MK NG PD ZP | 2618 | moyen | C34 |
| 643 | Favro | Projets, tâches, temps | Basic | — | — | 4 : MK NG PD ZP | 2772 | moyen | C34 |
| 644 | Flodesk | Marketing, e-mailing, SMS | — | — | décl. PD 3 | 3 : MK PD ZP | 51 | moyen | C34 |
| 645 | Kit | Marketing, e-mailing, SMS | clé/jeton | — | — | 3 : MK NG ZP | 58 | moyen | C35 |
| 646 | Wix | Commerce en ligne, caisse, places de marché | deux étapes | — | — | 3 : MK NG ZP | 67 | moyen | C35 |
| 647 | Jobber | CRM, ventes, prospection | OAuth2 | — | — ; webhooks (NG) | 3 : MK NG ZP | 91 | moyen | C35 |
| 648 | WPForms | Formulaires, sondages | — | — | — | 3 : MK PD ZP | 106 | moyen | C35 |
| 649 | Coda | Bureautique, notes, tableurs, bases | clé/jeton | — | décl. AP 1, PD 1 | 4 : AP N8 NG PD |  | moyen | C35 |
| 650 | Cognito Forms | Formulaires, sondages | clé/jeton | — | décl. AP 2 | 3 : AP MK ZP | 117 | moyen | C35 |
| 651 | Unbounce | Formulaires, sondages | — | — | décl. PD 1 | 3 : MK PD ZP | 138 | moyen | C35 |
| 652 | Wave | Comptabilité, trésorerie, dépenses | — | — | décl. PD 2 | 3 : MK PD ZP | 139 | moyen | C35 |
| 653 | ClickSend SMS | Téléphonie, SMS, centre d'appels | Basic | [APIs.guru : clicksend.com](https://api.apis.guru/v2/specs/clicksend.com/1.0.0/openapi.json) | décl. AP 1 | 3 : AP MK ZP | 133 | moyen | C35 |
| 654 | Whop | Commerce en ligne, caisse, places de marché | — | — | décl. PD 4 | 3 : MK PD ZP | 158 | moyen | C35 |
| 655 | Fillout Forms | Formulaires, sondages | clé/jeton | — | décl. AP 1 | 3 : AP MK ZP | 137 | moyen | C35 |
| 656 | UptimeRobot | Analytique, BI | clé/jeton | — | — | 4 : AP N8 NG PD |  | moyen | C35 |
| 657 | Lofty | CRM, ventes, prospection | clé/jeton | — | — | 3 : AP MK ZP | 141 | moyen | C35 |
| 658 | SerpApi | Analytique, BI | clé/jeton | — | — | 4 : AP MK NG PD |  | moyen | C35 |
| 659 | Clio | CRM, ventes, prospection | OAuth2 | — | décl. PD 3 | 3 : NG PD ZP | 157 | moyen | C35 |
| 660 | NASA | Analytique, BI | clé/jeton | [APIs.guru : nasa.gov:apod](https://api.apis.guru/v2/specs/nasa.gov/apod/1.0.0/openapi.json) | — | 4 : MK N8 NG PD |  | moyen | C36 |
| 661 | Basecamp | Projets, tâches, temps | OAuth2 | — | décl. PD 6 | 3 : NG PD ZP | 179 | moyen | C36 |
| 662 | Chatwork | Messagerie, chat, visio | — | — | décl. PD 2 | 3 : MK PD ZP | 170 | moyen | C36 |
| 663 | Evernote | Fichiers, documents, GED | — | — | décl. PD 3 | 3 : MK PD ZP | 202 | moyen | C36 |
| 664 | ServiceTitan | CRM, ventes, prospection | — | — | — | 3 : MK PD ZP | 171 | moyen | C36 |
| 665 | Givebutter | Paiement, encaissement | — | — | — | 3 : MK PD ZP | 191 | moyen | C36 |
| 666 | AWeber | Marketing, e-mailing, SMS | — | — | décl. PD 2 | 3 : MK PD ZP | 203 | moyen | C36 |
| 667 | Formidable Forms | Formulaires, sondages | — | — | — | 3 : MK PD ZP | 185 | moyen | C36 |
| 668 | ClickFunnels | Messagerie, chat, visio | personnalisée | — | décl. AP 8, PD 3 | 3 : AP PD ZP | 196 | moyen | C36 |
| 669 | AgencyZoom | CRM, ventes, prospection | deux étapes | — | — | 3 : MK NG ZP | 190 | moyen | C36 |
| 670 | LearnWorlds | Commerce en ligne, caisse, places de marché | — | — | — | 3 : MK PD ZP | 205 | moyen | C36 |
| 671 | Ecwid | Commerce en ligne, caisse, places de marché | — | — | décl. PD 1 | 3 : MK PD ZP | 220 | moyen | C36 |
| 672 | Pipefy | Projets, tâches, temps | — | — | décl. PD 7 | 3 : MK PD ZP | 304 | moyen | C36 |
| 673 | Instapaper | Marketing, e-mailing, SMS | — | — | — | 3 : MK PD ZP | 222 | moyen | C36 |
| 674 | Ticket Tailor | CRM, ventes, prospection | — | — | décl. PD 1 | 3 : MK PD ZP | 230 | moyen | C36 |
| 675 | Teamleader Focus | Facturation, devis, facturation électronique | OAuth2 | — | décl. PD 7 | 3 : NG PD ZP | 337 | moyen | C37 |
| 676 | SamCart | Commerce en ligne, caisse, places de marché | — | — | — | 3 : MK PD ZP | 235 | moyen | C37 |
| 677 | Toggl Track | Projets, tâches, temps | Basic / clé/jeton / personnalisée | — | décl. AP 7 | 3 : AP NG ZP | 242 | moyen | C37 |
| 678 | Bigin by Zoho CRM | CRM, ventes, prospection | OAuth2 | — | décl. AP 9 | 3 : AP MK ZP | 248 | moyen | C37 |
| 679 | Digistore24 | Marketing, e-mailing, SMS | — | — | décl. PD 3 | 3 : MK PD ZP | 260 | moyen | C37 |
| 680 | SimpleTexting | Téléphonie, SMS, centre d'appels | — | — | — | 3 : MK PD ZP | 255 | moyen | C37 |
| 681 | Hyros | Réseaux sociaux, publicité | — | — | — | 3 : MK PD ZP | 268 | moyen | C37 |
| 682 | Kartra | Marketing, e-mailing, SMS | — | — | — | 3 : MK PD ZP | 264 | moyen | C37 |
| 683 | Ontraport | Marketing, e-mailing, SMS | — | — | décl. PD 5 | 3 : MK PD ZP | 284 | moyen | C37 |
| 684 | Lawmatics | CRM, ventes, prospection | — | — | décl. PD 1 | 3 : MK PD ZP | 291 | moyen | C37 |
| 685 | Sender | Marketing, e-mailing, SMS | clé/jeton | — | décl. AP 7, PD 3 | 3 : AP PD ZP | 321 | moyen | C37 |
| 686 | Textmagic | Messagerie, chat, visio | — | — | — | 3 : MK PD ZP | 288 | moyen | C37 |
| 687 | Payhip | Commerce en ligne, caisse, places de marché | — | — | décl. PD 4 | 3 : MK PD ZP | 317 | moyen | C37 |
| 688 | tawk.to | Support client | — | — | décl. PD 3 | 3 : MK PD ZP | 300 | moyen | C37 |
| 689 | Salla | Commerce en ligne, caisse, places de marché | OAuth2 | — | décl. AP 14 | 3 : AP MK ZP | 313 | moyen | C37 |
| 690 | Capsule CRM | CRM, ventes, prospection | OAuth2 | — | décl. AP 4 | 3 : AP MK ZP | 314 | moyen | C38 |
| 691 | Marketo | Marketing, e-mailing, SMS | OAuth2 client_credentials | — | — | 3 : NG PD ZP | 316 | moyen | C38 |
| 692 | Paystack | Paiement, encaissement | — | — | — | 3 : MK PD ZP | 560 | moyen | C38 |
| 693 | WebinarGeek | Messagerie, chat, visio | — | — | décl. PD 5 | 3 : MK PD ZP | 323 | moyen | C38 |
| 694 | MyCase | CRM, ventes, prospection | OAuth2 | — | décl. AP 5 | 3 : AP MK ZP | 329 | moyen | C38 |
| 695 | Nutshell | CRM, ventes, prospection | — | — | décl. PD 3 | 3 : MK PD ZP | 484 | moyen | C38 |
| 696 | Read AI | Messagerie, chat, visio | OAuth2 | — | — | 3 : NG PD ZP | 343 | moyen | C38 |
| 697 | Jibble | Projets, tâches, temps | — | — | — | 3 : MK PD ZP | 391 | moyen | C38 |
| 698 | Hostaway | CRM, ventes, prospection | — | — | décl. PD 3 | 3 : MK PD ZP | 370 | moyen | lot P9 livré (hostaway : 108 opérations) |
| 699 | KlickTipp | Marketing, e-mailing, SMS | clé/jeton | — | — | 3 : MK NG ZP | 338 | moyen | C38 |
| 700 | SureCart | Commerce en ligne, caisse, places de marché | — | — | décl. PD 53 | 3 : MK PD ZP | 893 | moyen | C38 |
| 701 | Lodgify | Agenda, rendez-vous, réservation | — | — | décl. PD 3 | 3 : MK PD ZP | 340 | moyen | C38 |
| 702 | Memberstack | Commerce en ligne, caisse, places de marché | — | — | décl. PD 2 | 3 : MK PD ZP | 365 | moyen | C38 |
| 703 | MOCO | CRM, ventes, prospection | — | — | décl. PD 3 | 3 : MK PD ZP | 362 | moyen | C38 |
| 704 | Donorbox | Paiement, encaissement | — | — | — | 3 : MK PD ZP | 347 | moyen | C38 |
| 705 | Streamtime | Projets, tâches, temps | — | — | décl. PD 2 | 3 : MK PD ZP | 386 | moyen | C39 |
| 706 | TeamUp | Bureautique, notes, tableurs, bases | — | — | décl. PD 3 | 3 : MK PD ZP | 371 | moyen | C39 |
| 707 | SignWell | Signature électronique | — | — | — | 3 : MK PD ZP | 361 | moyen | C39 |
| 708 | Humanitix | Événements, webinaires, billetterie | — | — | décl. PD 3 | 3 : MK PD ZP | 385 | moyen | C39 |
| 709 | Less Annoying CRM | CRM, ventes, prospection | — | — | décl. PD 4 | 3 : MK PD ZP | 468 | moyen | C39 |
| 710 | Livestorm | Événements, webinaires, billetterie | clé/jeton / OAuth2 | OpenAPI par page de la référence (sans licence, JSON:API) | webhooks sans signature ; décl. PD 4 | 3 : MK PD ZP | 433 | moyen | lot C7 septies livré (livestorm : 41 opérations ; création de webhook reportée) |
| 711 | Simpro | Projets, tâches, temps | OAuth2 | — | — | 3 : MK NG ZP | 372 | moyen | C39 |
| 712 | Grain | Messagerie, chat, visio | OAuth2 / clé/jeton | — | décl. PD 9 | 3 : NG PD ZP | 454 | moyen | C39 |
| 713 | Process Street | Bureautique, notes, tableurs, bases | — | — | décl. PD 3 | 3 : MK PD ZP | 403 | moyen | C39 |
| 714 | Recruitee | Paie, RH, temps, recrutement | clé/jeton | — | décl. PD 1 | 3 : NG PD ZP | 426 | moyen | lot P8 livré (recruitee : 227 opérations) |
| 715 | Loops | Marketing, e-mailing, SMS | clé/jeton | — | — | 3 : AP MK ZP | 395 | moyen | C39 |
| 716 | Workiz | Agenda, rendez-vous, réservation | — | — | décl. PD 2 | 3 : MK PD ZP | 418 | moyen | C39 |
| 717 | Bonjoro | Support client | personnalisée | — | — | 3 : AP MK ZP | 404 | moyen | C39 |
| 718 | Go To Webinar | Messagerie, chat, visio | OAuth2 | — | — | 3 : MK N8 ZP | 407 | moyen | C39 |
| 719 | LiveChat | Support client | — | — | — | 3 : MK PD ZP | 412 | moyen | C39 |
| 720 | Revolut Business | Banque, agrégation bancaire | OAuth2 | — | — | 3 : MK NG ZP | 417 | moyen | C40 |
| 721 | Metricool | Réseaux sociaux, publicité | — | — | — | 3 : MK PD ZP | 448 | moyen | C40 |
| 722 | Podium | Messagerie, chat, visio | OAuth2 | — | — | 3 : MK NG ZP | 452 | moyen | C40 |
| 723 | pdfFiller | Fichiers, documents, GED | — | — | décl. PD 2 | 3 : MK PD ZP | 519 | moyen | C40 |
| 724 | GoCanvas | Formulaires, sondages | — | — | décl. PD 1 | 3 : MK PD ZP | 498 | moyen | C40 |
| 725 | Hospitable | CRM, ventes, prospection | — | — | — | 3 : MK PD ZP | 461 | moyen | C40 |
| 726 | Patreon | Paiement, encaissement | — | — | décl. PD 4 | 3 : MK PD ZP | 464 | moyen | C40 |
| 727 | NationBuilder | CRM, ventes, prospection | OAuth2 | — | — | 3 : NG PD ZP | 564 | moyen | C40 |
| 728 | Loyverse | Commerce en ligne, caisse, places de marché | — | — | décl. PD 3 | 3 : MK PD ZP | 505 | moyen | C40 |
| 729 | SharpSpring | Marketing, e-mailing, SMS | — | — | — | 3 : MK PD ZP | 481 | moyen | C40 |
| 730 | Cloze | CRM, ventes, prospection | — | — | décl. PD 3 | 3 : MK PD ZP | 514 | moyen | C40 |
| 731 | Outgrow | CRM, ventes, prospection | — | — | décl. PD 1 | 3 : MK PD ZP | 494 | moyen | C40 |
| 732 | Better Stack | Analytique, BI | clé/jeton | — | — | 3 : NG PD ZP | 517 | moyen | C40 |
| 733 | thanks.io | Marketing, e-mailing, SMS | — | — | décl. PD 3 | 3 : MK PD ZP | 620 | moyen | C40 |
| 734 | Hibob | Paie, RH, temps, recrutement | OAuth2 | — | — | 3 : MK NG ZP | 496 | moyen | lot P8 livré (hibob : 202 opérations) |
| 735 | SMSAPI | Téléphonie, SMS, centre d'appels | — | — | — | 3 : MK PD ZP | 551 | moyen | C41 |
| 736 | Vitally | CRM, ventes, prospection | — | — | décl. PD 1 | 3 : MK PD ZP | 533 | moyen | C41 |
| 737 | OnePageCRM | CRM, ventes, prospection | — | — | décl. PD 2 | 3 : MK PD ZP | 604 | moyen | C41 |
| 738 | Clientify | CRM, ventes, prospection | — | — | décl. PD 2 | 3 : MK PD ZP | 559 | moyen | C41 |
| 739 | Dext | Comptabilité, trésorerie, dépenses | — | — | décl. PD 1 | 3 : MK PD ZP | 534 | moyen | C41 |
| 740 | Qualtrics | Support client | OAuth2 | [APIs.guru : qualtrics.com](https://api.apis.guru/v2/specs/qualtrics.com/0.2/openapi.json) | — | 3 : MK NG ZP | 522 | moyen | C41 |
| 741 | Alegra | Comptabilité, trésorerie, dépenses | — | — | décl. PD 3 | 3 : MK PD ZP | 652 | moyen | C41 |
| 742 | Iterable | Marketing, e-mailing, SMS | clé/jeton | — | — | 3 : MK N8 ZP | 524 | moyen | C41 |
| 743 | AddEvent | Événements, webinaires, billetterie | clé/jeton | — | décl. AP 2, PD 2 | 3 : AP PD ZP | 578 | moyen | C41 |
| 744 | Crunchbase | CRM, ventes, prospection | clé/jeton | — | — | 3 : NG PD ZP | 562 | moyen | C41 |
| 745 | Landbot | Marketing, e-mailing, SMS | — | — | décl. PD 1 | 3 : MK PD ZP | 595 | moyen | C41 |
| 746 | Printavo | Commerce en ligne, caisse, places de marché | — | — | — | 3 : MK PD ZP | 624 | moyen | C41 |
| 747 | MaintainX | Projets, tâches, temps | — | — | décl. PD 1 | 3 : MK PD ZP | 615 | moyen | C41 |
| 748 | SlickText | Téléphonie, SMS, centre d'appels | — | — | — | 3 : MK PD ZP | 653 | moyen | C41 |
| 749 | JobAdder | Paie, RH, temps, recrutement | OAuth2 | — | — | 3 : MK NG ZP | 580 | moyen | C41 |
| 750 | Hotjar | Analytique, BI | — | — | — | 3 : MK PD ZP | 591 | moyen | C42 |
| 751 | Fatture in Cloud | Comptabilité, trésorerie, dépenses | — | — | — | 3 : MK PD ZP | 600 | moyen | C42 |
| 752 | Ko-fi | Paiement, encaissement | clé/jeton | — | décl. AP 4 | 3 : AP MK ZP | 613 | moyen | C42 |
| 753 | RegFox | Événements, webinaires, billetterie | — | — | décl. PD 3 | 3 : MK PD ZP | 630 | moyen | C42 |
| 754 | Timely | Bureautique, notes, tableurs, bases | OAuth2 | — | — | 3 : MK NG ZP | 631 | moyen | C42 |
| 755 | FunnelCockpit | CRM, ventes, prospection | — | — | — | 3 : MK PD ZP | 643 | moyen | C42 |
| 756 | Kudosity | Téléphonie, SMS, centre d'appels | clé/jeton | — | décl. AP 3 | 3 : AP PD ZP | 644 | moyen | C42 |
| 757 | Sakari SMS | Téléphonie, SMS, centre d'appels | — | [APIs.guru : sakari.io](https://api.apis.guru/v2/specs/sakari.io/1.0.1/openapi.json) | — | 3 : MK PD ZP | 646 | moyen | C42 |
| 758 | Pumble | Messagerie, chat, visio | — | — | décl. PD 2 | 3 : MK PD ZP | 703 | moyen | C42 |
| 759 | Laposta | Marketing, e-mailing, SMS | Basic | — | décl. PD 3 | 3 : NG PD ZP | 722 | moyen | C42 |
| 760 | Rentman | Projets, tâches, temps | — | — | décl. PD 2 | 3 : MK PD ZP | 720 | moyen | C42 |
| 761 | Miro | Bureautique, notes, tableurs, bases | OAuth2 / clé/jeton | — | — | 3 : MK NG ZP | 686 | moyen | lot P5 livré (miro : 80 opérations) |
| 762 | Encharge | Marketing, e-mailing, SMS | — | — | décl. PD 3 | 3 : MK PD ZP | 750 | moyen | C42 |
| 763 | Action Network | Marketing, e-mailing, SMS | — | — | — | 3 : MK PD ZP | 690 | moyen | C42 |
| 764 | RepairShopr | Commerce en ligne, caisse, places de marché | — | — | décl. PD 3 | 3 : MK PD ZP | 775 | moyen | C42 |
| 765 | Inoreader | Sites web, CMS | — | — | décl. PD 4 | 3 : MK PD ZP | 725 | moyen | C43 |
| 766 | Recruiterflow | Paie, RH, temps, recrutement | clé/jeton | — | — | 3 : NG PD ZP | 927 | moyen | C43 |
| 767 | Handwrytten | Marketing, e-mailing, SMS | — | [APIs.guru : handwrytten.com](https://api.apis.guru/v2/specs/handwrytten.com/1.0.0/swagger.json) | — | 3 : MK PD ZP | 705 | moyen | C43 |
| 768 | Slybroadcast | Téléphonie, SMS, centre d'appels | — | — | — | 3 : MK PD ZP | 754 | moyen | C43 |
| 769 | Salesflare | CRM, ventes, prospection | — | — | décl. PD 5 | 3 : MK PD ZP | 1040 | moyen | C43 |
| 770 | Content Snare | Formulaires, sondages | — | — | décl. PD 3 | 3 : MK PD ZP | 764 | moyen | C43 |
| 771 | Syncro | Commerce en ligne, caisse, places de marché | — | — | — | 3 : MK PD ZP | 742 | moyen | C43 |
| 772 | Rebrandly | Marketing, e-mailing, SMS | — | — | décl. PD 2 | 3 : MK PD ZP | 779 | moyen | C43 |
| 773 | Appcues | Projets, tâches, temps | — | — | — | 3 : MK PD ZP | 747 | moyen | C43 |
| 774 | RescueTime | Projets, tâches, temps | — | — | décl. PD 1 | 3 : MK PD ZP | 753 | moyen | C43 |
| 775 | Arlo | Événements, webinaires, billetterie | — | — | — | 3 : MK PD ZP | 915 | moyen | C43 |
| 776 | Teamwork Desk | Support client | — | — | décl. PD 3 | 3 : MK PD ZP | 997 | moyen | C43 |
| 777 | FacturaDirecta | Comptabilité, trésorerie, dépenses | clé/jeton | — | — | 3 : NG PD ZP | 787 | moyen | C43 |
| 778 | Donately | Paiement, encaissement | Basic | — | décl. PD 3 | 3 : NG PD ZP | 937 | moyen | C43 |
| 779 | Contacts+ | CRM, ventes, prospection | — | — | — | 3 : MK PD ZP | 795 | moyen | C43 |
| 780 | GetAccept | Signature électronique | — | — | décl. PD 2 | 3 : MK PD ZP | 880 | moyen | C44 |
| 781 | WildApricot | CRM, ventes, prospection | — | — | décl. PD 3 | 3 : MK PD ZP | 864 | moyen | C44 |
| 782 | SuiteDash | Projets, tâches, temps | — | — | décl. PD 2 | 3 : MK PD ZP | 871 | moyen | C44 |
| 783 | StealthSeminar | Marketing, e-mailing, SMS | — | — | — | 3 : MK PD ZP | 852 | moyen | C44 |
| 784 | Transistor.fm | Messagerie, chat, visio | — | — | décl. PD 1 | 3 : MK PD ZP | 872 | moyen | C44 |
| 785 | Textline | Support client | — | — | — | 3 : MK PD ZP | 903 | moyen | C44 |
| 786 | Survicate | Support client | — | — | — | 3 : MK PD ZP | 986 | moyen | C44 |
| 787 | EasyCSV | Fichiers, documents, GED | — | — | — | 3 : MK PD ZP | 862 | moyen | C44 |
| 788 | SurveySparrow | Formulaires, sondages | — | — | décl. PD 4 | 3 : MK PD ZP | 957 | moyen | C44 |
| 789 | Wachete | Fichiers, documents, GED | — | — | décl. PD 1 | 3 : MK PD ZP | 917 | moyen | C44 |
| 790 | BaseLinker | Commerce en ligne, caisse, places de marché | clé/jeton | — | décl. PD 2 | 3 : NG PD ZP | 977 | moyen | C44 |
| 791 | Teamtailor | Paie, RH, temps, recrutement | clé/jeton | — | — | 3 : MK NG ZP | 895 | moyen | lot P8 livré (teamtailor : 197 opérations) |
| 792 | Creatomate | Messagerie, chat, visio | clé/jeton | — | — | 3 : MK NG ZP | 907 | moyen | C44 |
| 793 | Moonclerk | Paiement, encaissement | clé/jeton | — | décl. AP 5 | 3 : AP PD ZP | 909 | moyen | C44 |
| 794 | Big Cartel | Commerce en ligne, caisse, places de marché | — | — | décl. PD 2 | 3 : MK PD ZP | 924 | moyen | C44 |
| 795 | Cliengo | CRM, ventes, prospection | — | — | — | 3 : MK PD ZP | 929 | moyen | C45 |
| 796 | Userflow | Support client | — | — | décl. PD 3 | 3 : MK PD ZP | 948 | moyen | C45 |
| 797 | PreciseFP | CRM, ventes, prospection | OAuth2 | — | décl. PD 3 | 3 : NG PD ZP | 944 | moyen | C45 |
| 798 | Memberful | Commerce en ligne, caisse, places de marché | — | — | décl. PD 1 | 3 : MK PD ZP | 951 | moyen | C45 |
| 799 | ZoomInfo | CRM, ventes, prospection | OAuth2 client_credentials | — | — | 3 : MK NG ZP | 961 | moyen | C45 |
| 800 | Jumpseller | Commerce en ligne, caisse, places de marché | — | [APIs.guru : jumpseller.com](https://api.apis.guru/v2/specs/jumpseller.com/1.0.0/openapi.json) | décl. PD 2 | 3 : MK PD ZP | 1032 | moyen | C45 |
| 801 | Exact Online | Comptabilité, trésorerie, dépenses | OAuth2 | — | — | 3 : MK NG ZP | 978 | moyen | C45 |
| 802 | Ironclad | Fichiers, documents, GED | OAuth2 / OAuth2 client_credentials | — | décl. PD 3 | 3 : NG PD ZP | 1267 | moyen | C45 |
| 803 | Mailbox Power | Marketing, e-mailing, SMS | — | — | — | 3 : MK PD ZP | 994 | moyen | C45 |
| 804 | Swoogo | Événements, webinaires, billetterie | OAuth2 client_credentials | — | — | 3 : MK NG ZP | 993 | moyen | C45 |
| 805 | AidaForm | Formulaires, sondages | — | — | décl. PD 2 | 3 : MK PD ZP | 1028 | moyen | C45 |
| 806 | Manatal | Paie, RH, temps, recrutement | clé/jeton | — | — | 3 : MK NG ZP | 1017 | moyen | C45 |
| 807 | Infinity | Projets, tâches, temps | — | — | décl. PD 3 | 3 : MK PD ZP | 1062 | moyen | C45 |
| 808 | Vtiger CRM | CRM, ventes, prospection | — | — | décl. PD 1 | 3 : MK PD ZP | 1024 | moyen | C45 |
| 809 | Pointerpro | Formulaires, sondages | — | — | — | 3 : MK PD ZP | 1031 | moyen | C45 |
| 810 | PhoneBurner | Téléphonie, SMS, centre d'appels | — | — | — | 3 : MK PD ZP | 1094 | moyen | C46 |
| 811 | Zenkit | Projets, tâches, temps | — | — | décl. PD 4 | 3 : MK PD ZP | 1159 | moyen | C46 |
| 812 | Looker | Analytique, BI | OAuth2 / deux étapes | [APIs.guru : google.com](https://api.apis.guru/v2/specs/google.com/v3/openapi.json) | — | 3 : NG PD ZP | 1042 | moyen | C46 |
| 813 | Contactout | CRM, ventes, prospection | clé/jeton | — | — | 3 : NG PD ZP | 1201 | moyen | C46 |
| 814 | QuickEmailVerification | Messagerie, chat, visio | — | — | — | 3 : MK PD ZP | 1072 | moyen | C46 |
| 815 | Agendor | CRM, ventes, prospection | — | — | — | 3 : MK PD ZP | 1195 | moyen | C46 |
| 816 | Order Desk | Commerce en ligne, caisse, places de marché | — | — | décl. PD 2 | 3 : MK PD ZP | 1160 | moyen | C46 |
| 817 | Trafft | Agenda, rendez-vous, réservation | OAuth2 client_credentials | — | — | 3 : MK NG ZP | 1078 | moyen | C46 |
| 818 | SatisMeter | Support client | — | — | décl. PD 1 | 3 : MK PD ZP | 1123 | moyen | C46 |
| 819 | Freedcamp | Projets, tâches, temps | — | — | décl. PD 1 | 3 : MK PD ZP | 1189 | moyen | C46 |
| 820 | Simplesat | Support client | — | — | décl. PD 1 | 3 : MK PD ZP | 1108 | moyen | C46 |
| 821 | Corsizio | Commerce en ligne, caisse, places de marché | — | — | — | 3 : MK PD ZP | 1128 | moyen | C46 |
| 822 | Flock | Messagerie, chat, visio | — | — | — | 3 : MK PD ZP | 1200 | moyen | C46 |
| 823 | ClassMarker | Formulaires, sondages | Basic | — | — | 3 : NG PD ZP | 1148 | moyen | C46 |
| 824 | Cyberimpact | Marketing, e-mailing, SMS | clé/jeton | — | — | 3 : NG PD ZP | 1155 | moyen | C46 |
| 825 | SolarWinds Service Desk | Support client | — | — | — | 3 : MK PD ZP | 1151 | moyen | C47 |
| 826 | Sage Accounting | Comptabilité, trésorerie, dépenses | OAuth2 | — | décl. AP 8 | 3 : AP PD ZP | 1165 | moyen | lot P4 livré (sage_accounting : 286 opérations) |
| 827 | Nimble | CRM, ventes, prospection | — | — | décl. PD 1 | 3 : MK PD ZP | 1232 | moyen | C47 |
| 828 | Parsio | Fichiers, documents, GED | clé/jeton | — | — | 3 : MK NG ZP | 1173 | moyen | C47 |
| 829 | Bettermode | Réseaux sociaux, publicité | personnalisée | — | décl. AP 3 | 3 : AP MK ZP | 1192 | moyen | C47 |
| 830 | Postscript | Téléphonie, SMS, centre d'appels | clé/jeton | — | — | 3 : MK NG ZP | 1182 | moyen | C47 |
| 831 | Formcarry | Formulaires, sondages | clé/jeton | — | décl. PD 1 | 3 : NG PD ZP | 1197 | moyen | C47 |
| 832 | Easyship | Commerce en ligne, caisse, places de marché | — | — | décl. PD 3 | 3 : MK PD ZP | 1253 | moyen | C47 |
| 833 | Formaloo | Formulaires, sondages | — | — | décl. PD 4 | 3 : MK PD ZP | 1252 | moyen | C47 |
| 834 | AroFlo | Projets, tâches, temps | — | — | — | 3 : MK PD ZP | 1212 | moyen | C47 |
| 835 | T2M URL Shortener | Marketing, e-mailing, SMS | — | — | — | 3 : MK PD ZP | 1223 | moyen | C47 |
| 836 | Fomo | Marketing, e-mailing, SMS | — | — | décl. PD 1 | 3 : MK PD ZP | 1241 | moyen | C47 |
| 837 | ArcSite | Facturation, devis, facturation électronique | clé/jeton | — | — | 3 : MK NG ZP | 1231 | moyen | C47 |
| 838 | Invision Community | Sites web, CMS | — | — | décl. PD 3 | 3 : MK PD ZP | 1394 | moyen | C47 |
| 839 | Invoiced | Comptabilité, trésorerie, dépenses | — | — | décl. PD 3 | 3 : MK PD ZP | 1421 | moyen | C47 |
| 840 | Ascora | ERP, gestion commerciale | clé/jeton | — | décl. PD 3 | 3 : NG PD ZP | 1332 | moyen | C48 |
| 841 | Referral Factory | Marketing, e-mailing, SMS | — | — | — | 3 : MK PD ZP | 1246 | moyen | C48 |
| 842 | Paymo | Commerce en ligne, caisse, places de marché | — | — | décl. PD 5 | 3 : MK PD ZP | 1420 | moyen | C48 |
| 843 | Twenty | CRM, ventes, prospection | personnalisée | — | décl. AP 2, PD 1 | 3 : AP PD ZP | 1316 | moyen | C48 |
| 844 | Fibery | Projets, tâches, temps | — | — | décl. PD 2 | 3 : MK PD ZP | 1438 | moyen | C48 |
| 845 | seven | Téléphonie, SMS, centre d'appels | clé/jeton | — | décl. AP 1, PD 2 | 3 : AP PD ZP | 1452 | moyen | C48 |
| 846 | Orderspace | Commerce en ligne, caisse, places de marché | — | — | décl. PD 8 | 3 : MK PD ZP | 1522 | moyen | C48 |
| 847 | Phaxio | Téléphonie, SMS, centre d'appels | — | — | — | 3 : MK PD ZP | 1307 | moyen | C48 |
| 848 | Placetel | Téléphonie, SMS, centre d'appels | — | — | — | 3 : MK PD ZP | 1289 | moyen | C48 |
| 849 | Vision6 | Marketing, e-mailing, SMS | — | — | décl. PD 6 | 3 : MK PD ZP | 1494 | moyen | C48 |
| 850 | awork | Bureautique, notes, tableurs, bases | — | — | décl. PD 3 | 3 : MK PD ZP | 1363 | moyen | C48 |
| 851 | WaiverFile | Formulaires, sondages | — | — | décl. PD 3 | 3 : MK PD ZP | 1473 | moyen | C48 |
| 852 | Clerk | Identité, sécurité | clé/jeton | — | — | 3 : NG PD ZP | 1498 | moyen | C48 |
| 853 | FlippingBook | Fichiers, documents, GED | clé/jeton | — | décl. PD 2 | 3 : NG PD ZP | 1428 | moyen | C48 |
| 854 | eTermin | Agenda, rendez-vous, réservation | Basic | — | — | 3 : NG PD ZP | 1377 | moyen | C48 |
| 855 | Retently | Support client | — | — | décl. PD 2 | 3 : MK PD ZP | 1412 | moyen | C49 |
| 856 | Signaturit | Signature électronique | — | — | décl. PD 1 | 3 : MK PD ZP | 1501 | moyen | C49 |
| 857 | ChargeOver | Paiement, encaissement | — | — | — | 3 : MK PD ZP | 1338 | moyen | C49 |
| 858 | Reamaze | Support client | — | — | — | 3 : MK PD ZP | 1334 | moyen | C49 |
| 859 | Stannp | Marketing, e-mailing, SMS | — | — | décl. PD 2 | 3 : MK PD ZP | 1443 | moyen | C49 |
| 860 | Signable | Signature électronique | — | — | — | 3 : MK PD ZP | 1346 | moyen | C49 |
| 861 | Robly | Marketing, e-mailing, SMS | — | — | décl. PD 2 | 3 : MK PD ZP | 1458 | moyen | C49 |
| 862 | Dixa | Support client | clé/jeton | — | décl. PD 5 | 3 : NG PD ZP | 1827 | moyen | C49 |
| 863 | Clarify | CRM, ventes, prospection | clé/jeton | — | — | 3 : NG PD ZP | 1378 | moyen | C49 |
| 864 | Chatra | Messagerie, chat, visio | — | — | — | 3 : MK PD ZP | 1397 | moyen | C49 |
| 865 | Typebot | Formulaires, sondages | — | — | décl. PD 1 | 3 : MK PD ZP | 1416 | moyen | C49 |
| 866 | SMS Alert | Téléphonie, SMS, centre d'appels | — | — | — | 3 : MK PD ZP | 1489 | moyen | C49 |
| 867 | Hiver | Support client | — | — | — | 3 : MK PD ZP | 1544 | moyen | C49 |
| 868 | Mailmodo | Marketing, e-mailing, SMS | — | — | décl. PD 1 | 3 : MK PD ZP | 1547 | moyen | C49 |
| 869 | SendOwl | Commerce en ligne, caisse, places de marché | — | — | décl. PD 4 | 3 : MK PD ZP | 1446 | moyen | C49 |
| 870 | Trainual | Paie, RH, temps, recrutement | — | — | — | 3 : MK PD ZP | 1450 | moyen | C50 |
| 871 | iLovePDF | Fichiers, documents, GED | — | — | décl. PD 1 | 3 : MK PD ZP | 1484 | moyen | C50 |
| 872 | Resource Guru | Agenda, rendez-vous, réservation | — | — | décl. PD 3 | 3 : MK PD ZP | 1656 | moyen | C50 |
| 873 | DataForSEO | Analytique, BI | — | — | — | 3 : MK PD ZP | 2970 | moyen | C50 |
| 874 | Kanban Tool | Projets, tâches, temps | — | — | décl. PD 12 | 3 : MK PD ZP | 1839 | moyen | C50 |
| 875 | eSputnik | Marketing, e-mailing, SMS | Basic | — | décl. PD 2 | 3 : NG PD ZP | 1589 | moyen | C50 |
| 876 | Gist | Support client | — | — | décl. PD 1 | 3 : MK PD ZP | 1700 | moyen | C50 |
| 877 | Airmeet | Messagerie, chat, visio | — | — | — | 3 : MK PD ZP | 1577 | moyen | C50 |
| 878 | Avaza | Projets, tâches, temps | — | [APIs.guru : avaza.com](https://api.apis.guru/v2/specs/avaza.com/v1/swagger.json) | — | 3 : MK PD ZP | 1511 | moyen | C50 |
| 879 | Avochato | Téléphonie, SMS, centre d'appels | — | — | — | 3 : MK PD ZP | 1505 | moyen | C50 |
| 880 | Updown.io | Analytique, BI | clé/jeton | — | décl. PD 3 | 3 : NG PD ZP | 1512 | moyen | C50 |
| 881 | Timing | Projets, tâches, temps | — | — | décl. PD 3 | 3 : MK PD ZP | 1639 | moyen | C50 |
| 882 | Clicksign | Facturation, devis, facturation électronique | — | — | — | 3 : MK PD ZP | 1542 | moyen | C50 |
| 883 | Sendlane | Marketing, e-mailing, SMS | — | — | — | 3 : MK PD ZP | 1567 | moyen | C50 |
| 884 | Buttondown | Marketing, e-mailing, SMS | clé/jeton | — | décl. AP 3 | 3 : AP MK ZP | 1571 | moyen | C50 |
| 885 | Dux-Soup | Marketing, e-mailing, SMS | — | — | — | 3 : MK PD ZP | 1675 | moyen | C51 |
| 886 | SegMetrics | Analytique, BI | — | — | — | 3 : MK PD ZP | 1652 | moyen | C51 |
| 887 | Quipu | Comptabilité, trésorerie, dépenses | — | — | — | 3 : MK PD ZP | 1738 | moyen | C51 |
| 888 | ProdPad | Projets, tâches, temps | — | — | décl. PD 11 | 3 : MK PD ZP | 2295 | moyen | C51 |
| 889 | CallPage | Messagerie, chat, visio | clé/jeton | — | décl. PD 1 | 3 : NG PD ZP | 1669 | moyen | C51 |
| 890 | DialMyCalls | Téléphonie, SMS, centre d'appels | Basic | — | — | 3 : NG PD ZP | 1632 | moyen | C51 |
| 891 | Infobip | Téléphonie, SMS, centre d'appels | — | — | décl. PD 2 | 3 : MK PD ZP | 1785 | moyen | C51 |
| 892 | Loop Returns | Commerce en ligne, caisse, places de marché | clé/jeton | — | décl. PD 3 | 3 : NG PD ZP | 1742 | moyen | C51 |
| 893 | Billit | Comptabilité, trésorerie, dépenses | clé/jeton | — | — | 3 : MK NG ZP | 1658 | moyen | C51 |
| 894 | Cardly | Marketing, e-mailing, SMS | clé/jeton | — | — | 3 : NG PD ZP | 1832 | moyen | C51 |
| 895 | HTML to Image | Fichiers, documents, GED | — | — | — | 3 : MK PD ZP | 1790 | moyen | C51 |
| 896 | Amplemarket | CRM, ventes, prospection | clé/jeton | — | — | 3 : MK NG ZP | 1711 | moyen | C51 |
| 897 | HeySummit | Événements, webinaires, billetterie | — | — | décl. PD 2 | 3 : MK PD ZP | 1731 | moyen | C51 |
| 898 | Ryver | Messagerie, chat, visio | — | — | — | 3 : MK PD ZP | 1712 | moyen | C51 |
| 899 | Tookan | Agenda, rendez-vous, réservation | — | — | — | 3 : MK PD ZP | 1854 | moyen | C51 |
| 900 | Hubflo | CRM, ventes, prospection | — | — | — | 3 : MK PD ZP | 1737 | moyen | C52 |
| 901 | Aimfox | Marketing, e-mailing, SMS | OAuth2 / clé/jeton | — | — | 3 : MK NG ZP | 1762 | moyen | C52 |
| 902 | Blink | Messagerie, chat, visio | — | — | — | 3 : MK PD ZP | 1876 | moyen | C52 |
| 903 | CodeREADr | Événements, webinaires, billetterie | — | — | décl. PD 1 | 3 : MK PD ZP | 1884 | moyen | C52 |
| 904 | timetonic | Bureautique, notes, tableurs, bases | — | — | décl. PD 4 | 3 : MK PD ZP | 1953 | moyen | C52 |
| 905 | Pinboard | Bureautique, notes, tableurs, bases | — | — | — | 3 : MK PD ZP | 1856 | moyen | C52 |
| 906 | KanbanFlow | Projets, tâches, temps | — | — | décl. PD 2 | 3 : MK PD ZP | 1888 | moyen | C52 |
| 907 | EmailListVerify | Marketing, e-mailing, SMS | — | — | — | 3 : MK PD ZP | 1892 | moyen | C52 |
| 908 | Viral Loops | Marketing, e-mailing, SMS | — | — | — | 3 : MK PD ZP | 1929 | moyen | C52 |
| 909 | Webling | CRM, ventes, prospection | personnalisée | — | décl. AP 2 | 3 : AP PD ZP | 1865 | moyen | C52 |
| 910 | SignalWire | Téléphonie, SMS, centre d'appels | — | — | décl. PD 2 | 3 : MK PD ZP | 1933 | moyen | C52 |
| 911 | User.com | Marketing, e-mailing, SMS | — | — | — | 3 : MK PD ZP | 1902 | moyen | C52 |
| 912 | Userlist | Marketing, e-mailing, SMS | — | — | — | 3 : MK PD ZP | 1999 | moyen | C52 |
| 913 | Geckoboard | Analytique, BI | — | — | — | 3 : MK PD ZP | 2050 | moyen | C52 |
| 914 | intelliHR | Paie, RH, temps, recrutement | — | — | décl. PD 3 | 3 : MK PD ZP | 2060 | moyen | C52 |
| 915 | Disqus | Support client | clé/jeton | — | — | 3 : MK N8 ZP | 1952 | moyen | C53 |
| 916 | JOIN | Paie, RH, temps, recrutement | — | — | — | 3 : MK PD ZP | 1972 | moyen | C53 |
| 917 | LiveAgent | Support client | — | — | décl. PD 1 | 3 : MK PD ZP | 2293 | moyen | C53 |
| 918 | CentralStationCRM | CRM, ventes, prospection | clé/jeton | — | décl. PD 2 | 3 : NG PD ZP | 2065 | moyen | C53 |
| 919 | ReferralHero | Marketing, e-mailing, SMS | — | — | décl. PD 1 | 3 : MK PD ZP | 2064 | moyen | C53 |
| 920 | Wiza | CRM, ventes, prospection | clé/jeton | — | — | 3 : NG PD ZP | 2053 | moyen | C53 |
| 921 | Billsby | Paiement, encaissement | — | — | décl. PD 3 | 3 : MK PD ZP | 2113 | moyen | C53 |
| 922 | TrackingTime | Projets, tâches, temps | — | — | — | 3 : MK PD ZP | 2128 | moyen | C53 |
| 923 | Instamojo | Paiement, encaissement | — | — | — | 3 : MK PD ZP | 2006 | moyen | C53 |
| 924 | TextIt | Téléphonie, SMS, centre d'appels | — | — | décl. PD 1 | 3 : MK PD ZP | 2018 | moyen | C53 |
| 925 | Slite | Fichiers, documents, GED | clé/jeton | — | — | 3 : AP PD ZP | 2103 | moyen | C53 |
| 926 | HitPay | Paiement, encaissement | OAuth2 | — | — | 3 : MK NG ZP | 2040 | moyen | C53 |
| 927 | MailerCheck | CRM, ventes, prospection | clé/jeton | — | — | 3 : AP MK ZP | 2092 | moyen | C53 |
| 928 | Postalytics | Marketing, e-mailing, SMS | — | — | décl. PD 1 | 3 : MK PD ZP | 2187 | moyen | C53 |
| 929 | Focuster | Projets, tâches, temps | — | — | — | 3 : MK PD ZP | 2115 | moyen | C53 |
| 930 | Frill | Paie, RH, temps, recrutement | clé/jeton | — | décl. AP 2 | 3 : AP MK ZP | 2125 | moyen | C54 |
| 931 | RenderForm | Marketing, e-mailing, SMS | — | — | décl. PD 1 | 3 : MK PD ZP | 2245 | moyen | C54 |
| 932 | ClearoutPhone | Téléphonie, SMS, centre d'appels | clé/jeton | — | — | 3 : AP MK ZP | 2141 | moyen | C54 |
| 933 | SMS Partner | Téléphonie, SMS, centre d'appels | — | — | — | 3 : MK PD ZP | 2138 | moyen | C54 |
| 934 | CalendarHero | Agenda, rendez-vous, réservation | clé/jeton | — | décl. PD 1 | 3 : NG PD ZP | 2203 | moyen | C54 |
| 935 | SparkPost | Marketing, e-mailing, SMS | — | — | — | 3 : MK PD ZP | 2238 | moyen | C54 |
| 936 | Lnk.Bio | Réseaux sociaux, publicité | — | — | — | 3 : MK PD ZP | 2257 | moyen | C54 |
| 937 | Air | Fichiers, documents, GED | — | — | — | 3 : MK PD ZP | 2200 | moyen | C54 |
| 938 | Common Ninja | Sites web, CMS | — | — | — | 3 : MK PD ZP | 2247 | moyen | C54 |
| 939 | Transcript Downloader | Bureautique, notes, tableurs, bases | — | — | — | 3 : MK PD ZP | 2283 | moyen | C54 |
| 940 | BulkGate | Téléphonie, SMS, centre d'appels | — | — | — | 3 : MK PD ZP | 2319 | moyen | C54 |
| 941 | change.photos | Fichiers, documents, GED | — | — | — | 3 : MK PD ZP | 2297 | moyen | C54 |
| 942 | PDF-API.io | Bureautique, notes, tableurs, bases | clé/jeton | — | — | 3 : NG PD ZP | 2447 | moyen | C54 |
| 943 | CloudCart | Commerce en ligne, caisse, places de marché | clé/jeton | — | décl. PD 3 | 3 : NG PD ZP | 2307 | moyen | C54 |
| 944 | Siteglide | Sites web, CMS | — | — | — | 3 : MK PD ZP | 2331 | moyen | C54 |
| 945 | ChMeetings | CRM, ventes, prospection | clé/jeton | — | — | 3 : NG PD ZP | 2420 | moyen | C55 |
| 946 | TaxJar | Commerce en ligne, caisse, places de marché | — | — | — | 3 : MK PD ZP | 2425 | moyen | C55 |
| 947 | timeBuzzer | Projets, tâches, temps | — | — | décl. PD 1 | 3 : MK PD ZP | 2584 | moyen | C55 |
| 948 | Appointo | Agenda, rendez-vous, réservation | clé/jeton | — | décl. PD 1 | 3 : NG PD ZP | 2371 | moyen | C55 |
| 949 | FeedBlitz | Marketing, e-mailing, SMS | clé/jeton | — | — | 3 : NG PD ZP | 2358 | moyen | C55 |
| 950 | Salesforge | CRM, ventes, prospection | — | — | — | 3 : MK PD ZP | 2376 | moyen | C55 |
| 951 | Wishpond | Sites web, CMS | — | — | — | 3 : MK PD ZP | 2369 | moyen | C55 |
| 952 | AnnounceKit | Projets, tâches, temps | — | — | décl. PD 3 | 3 : MK PD ZP | 2484 | moyen | C55 |
| 953 | SendX | Marketing, e-mailing, SMS | — | — | — | 3 : MK PD ZP | 2539 | moyen | C55 |
| 954 | UpViral | Réseaux sociaux, publicité | — | — | — | 3 : MK PD ZP | 2464 | moyen | C55 |
| 955 | TalentHR | Paie, RH, temps, recrutement | — | — | décl. PD 2 | 3 : MK PD ZP | 2887 | moyen | C55 |
| 956 | TimeCamp | Projets, tâches, temps | — | — | décl. PD 2 | 3 : MK PD ZP | 2554 | moyen | C55 |
| 957 | Taiga | Projets, tâches, temps | clé/jeton | — | décl. N8, PD 8 | 3 : N8 PD ZP | 2905 | moyen | C55 |
| 958 | LeadConnector | Marketing, e-mailing, SMS | OAuth2 | — | décl. AP 4 | 2 : AP ZP | 22 | moyen | C55 |
| 959 | Octopush SMS | Téléphonie, SMS, centre d'appels | personnalisée | — | — | 3 : AP PD ZP | 2563 | moyen | lot P12 livré (octopush : 47 opérations) |
| 960 | SMS Everyone | Téléphonie, SMS, centre d'appels | — | — | — | 3 : MK PD ZP | 2588 | moyen | C56 |
| 961 | Celoxis | Projets, tâches, temps | — | — | — | 3 : MK PD ZP | 2494 | moyen | C56 |
| 962 | Myphoner | Téléphonie, SMS, centre d'appels | — | — | — | 3 : MK PD ZP | 2510 | moyen | C56 |
| 963 | Zonka Feedback | Support client | — | — | décl. PD 1 | 3 : MK PD ZP | 2636 | moyen | C56 |
| 964 | GetScreenshot | Messagerie, chat, visio | — | — | — | 3 : MK PD ZP | 2644 | moyen | C56 |
| 965 | Veriphone | Commerce en ligne, caisse, places de marché | — | — | — | 3 : MK PD ZP | 2608 | moyen | C56 |
| 966 | Edusign | Signature électronique | — | — | décl. PD 3 | 3 : MK PD ZP | 2881 | moyen | lot P7 livré (edusign : 240 opérations) |
| 967 | Helpwise | Bureautique, notes, tableurs, bases | — | — | décl. PD 1 | 3 : MK PD ZP | 2793 | moyen | C56 |
| 968 | Transloadit | Fichiers, documents, GED | — | — | décl. PD 2 | 3 : MK PD ZP | 2765 | moyen | C56 |
| 969 | PhotoRoom | Fichiers, documents, GED | personnalisée | — | — | 3 : AP MK ZP | 2609 | moyen | C56 |
| 970 | DocsBot AI | Support client | clé/jeton | — | — | 3 : NG PD ZP | 2744 | moyen | C56 |
| 971 | FinalScout | CRM, ventes, prospection | clé/jeton | — | — | 3 : NG PD ZP | 2743 | moyen | C56 |
| 972 | Runn | Agenda, rendez-vous, réservation | — | — | — | 3 : MK PD ZP | 2703 | moyen | C56 |
| 973 | Tidely | Commerce en ligne, caisse, places de marché | clé/jeton | — | — | 3 : AP MK ZP | 2723 | moyen | C56 |
| 974 | ProAbono | Paiement, encaissement | — | — | décl. PD 3 | 3 : MK PD ZP | 2863 | moyen | C56 |
| 975 | Unisender | Marketing, e-mailing, SMS | — | — | décl. PD 4 | 3 : MK PD ZP | 2777 | moyen | C57 |
| 976 | Selzy | Marketing, e-mailing, SMS | — | — | décl. PD 3 | 3 : MK PD ZP | 2946 | moyen | C57 |
| 977 | Blue | Projets, tâches, temps | — | — | — | 3 : MK PD ZP | 2785 | moyen | C57 |
| 978 | BoxHero | Commerce en ligne, caisse, places de marché | clé/jeton | — | décl. PD 1 | 3 : NG PD ZP | 2807 | moyen | C57 |
| 979 | Reachinbox | Marketing, e-mailing, SMS | clé/jeton | — | décl. AP 7 | 3 : AP MK ZP | 2724 | moyen | C57 |
| 980 | Tolstoy | Fichiers, documents, GED | — | — | décl. PD 2 | 3 : MK PD ZP | 2803 | moyen | C57 |
| 981 | Uspacy | CRM, ventes, prospection | — | — | — | 3 : MK PD ZP | 2727 | moyen | C57 |
| 982 | AcyMailing | Marketing, e-mailing, SMS | — | — | décl. PD 3 | 3 : MK PD ZP | 2971 | moyen | C57 |
| 983 | GupShup | Messagerie, chat, visio | — | — | — | 3 : MK PD ZP | 2908 | moyen | C57 |
| 984 | Autopilot | Agenda, rendez-vous, réservation | clé/jeton | — | décl. N8 | 3 : MK N8 ZP | 2825 | moyen | C57 |
| 985 | Curated | Marketing, e-mailing, SMS | clé/jeton | — | décl. PD 4 | 3 : NG PD ZP | 2979 | moyen | C57 |
| 986 | Workast | Projets, tâches, temps | — | — | décl. PD 1 | 3 : MK PD ZP | 2990 | moyen | C57 |
| 987 | People HR | Paie, RH, temps, recrutement | — | — | — | 3 : MK PD ZP | 2999 | moyen | C57 |
| 988 | Zigpoll | Formulaires, sondages | clé/jeton | — | — | 3 : MK NG ZP | 2952 | moyen | C57 |
| 989 | Kajabi | Commerce en ligne, caisse, places de marché | — | — | — | 2 : MK ZP | 65 | moyen | C57 |
| 990 | Quo | Téléphonie, SMS, centre d'appels | — | — | — | 2 : MK ZP | 83 | moyen | C58 |
| 991 | LinkedIn Ads | Réseaux sociaux, publicité | — | — | décl. PD 2 | 2 : PD ZP | 99 | moyen | C58 |
| 992 | Enrich Layer | CRM, ventes, prospection | clé/jeton | — | — | 3 : AP NG PD |  | moyen | C58 |
| 993 | Lusha | Analytique, BI | clé/jeton | — | — | 3 : AP MK PD |  | moyen | C58 |
| 994 | Mastodon | Messagerie, chat, visio | personnalisée | — | décl. AP 4, PD 4 | 3 : AP MK PD |  | moyen | C58 |
| 995 | Form Io | Formulaires, sondages | clé/jeton / personnalisée | — | décl. N8, AP 2 | 3 : AP N8 PD |  | moyen | C58 |
| 996 | OpenPhone | Commerce en ligne, caisse, places de marché | clé/jeton | — | décl. AP 5, PD 4 | 3 : AP MK PD |  | moyen | C58 |
| 997 | e-conomic | Comptabilité, trésorerie, dépenses | Basic | — | — | 3 : MK NG PD |  | moyen | C58 |
| 998 | Returnless | Commerce en ligne, caisse, places de marché | clé/jeton | — | décl. PD 4 | 3 : MK NG PD |  | moyen | C58 |
| 999 | Toggl | Bureautique, notes, tableurs, bases | clé/jeton | — | décl. N8, PD 4 | 3 : MK N8 PD |  | moyen | C58 |
| 1000 | Unleashed Software | ERP, gestion commerciale | clé/jeton | — | — | 3 : MK N8 PD |  | moyen | C58 |
| 1001 | LinkedIn Conversions | Réseaux sociaux, publicité | — | — | — | 2 : MK ZP | 120 | moyen | C58 |
| 1002 | Mindbody | CRM, ventes, prospection | clé/jeton | — | — | 3 : MK NG PD |  | moyen | C58 |
| 1003 | Mural | Bureautique, notes, tableurs, bases | OAuth2 | — | décl. PD 3 | 3 : MK NG PD |  | moyen | C58 |
| 1004 | Amplitude | Analytique, BI | Basic / OAuth2 | — | — | 3 : MK NG PD |  | moyen | C58 |
| 1005 | OneNote | Fichiers, documents, GED | — | — | — | 3 : MK NG PD |  | moyen | C59 |
| 1006 | Workday | Paie, RH, temps, recrutement | Basic / OAuth2 / deux étapes / personnalisée | — | décl. AP 14, PD 1 | 3 : AP NG PD |  | moyen | C59 |
| 1007 | SendIt | Messagerie, chat, visio | clé/jeton | — | décl. AP 3, PD 3 | 3 : AP MK PD |  | moyen | C59 |
| 1008 | Aidbase | Support client | clé/jeton | — | décl. AP 8, PD 3 | 3 : AP MK PD |  | moyen | C59 |
| 1009 | Sentry | Analytique, BI | OAuth2 / clé/jeton | — | décl. PD 1 ; webhooks (NG) | 3 : MK NG PD |  | moyen | C59 |
| 1010 | Sperse | Paiement, encaissement | personnalisée | — | décl. AP 3, PD 2 | 3 : AP MK PD |  | moyen | C59 |
| 1011 | ChargeKeep | Paiement, encaissement | personnalisée | — | décl. AP 3, PD 2 | 3 : AP MK PD |  | moyen | C59 |
| 1012 | Convert Kit | Marketing, e-mailing, SMS | clé/jeton | — | décl. N8, AP 12, PD 3 | 3 : AP N8 PD |  | moyen | C59 |
| 1013 | Dappier | Analytique, BI | clé/jeton | — | — | 3 : AP MK PD |  | moyen | C59 |
| 1014 | Findymail | CRM, ventes, prospection | clé/jeton | — | décl. PD 1 | 3 : MK NG PD |  | moyen | C59 |
| 1015 | High Level | CRM, ventes, prospection | OAuth2 / clé/jeton | — | décl. PD 2 ; webhooks (NG) | 3 : N8 NG PD |  | moyen | C59 |
| 1016 | Mixmax | Messagerie, chat, visio | clé/jeton | — | décl. PD 2 | 3 : AP MK PD |  | moyen | C59 |
| 1017 | Navan | ERP, gestion commerciale | OAuth2 client_credentials | — | — | 3 : MK NG PD |  | moyen | C59 |
| 1018 | Splunk | Analytique, BI | clé/jeton | — | décl. PD 3 | 3 : N8 NG PD |  | moyen | C59 |
| 1019 | Upgrade.chat | CRM, ventes, prospection | personnalisée | — | décl. AP 3, PD 4 | 3 : AP MK PD |  | moyen | C59 |
| 1020 | Adyen | Paiement, encaissement | OAuth2 | — | — | 3 : MK NG PD |  | moyen | C60 |
| 1021 | All-Images.ai | Fichiers, documents, GED | clé/jeton | — | décl. PD 1 | 3 : MK NG PD |  | moyen | C60 |
| 1022 | Altoviz | Comptabilité, trésorerie, dépenses | clé/jeton | — | décl. PD 3 | 3 : MK NG PD |  | moyen | C60 |
| 1023 | Clientary | Facturation, devis, facturation électronique | Basic | — | décl. PD 9 | 3 : MK NG PD |  | moyen | C60 |
| 1024 | Dify | Analytique, BI | clé/jeton | — | — | 3 : MK NG PD |  | moyen | C60 |
| 1025 | Rocketchat | Messagerie, chat, visio | clé/jeton | — | décl. PD 3 | 3 : MK N8 PD |  | moyen | C60 |
| 1026 | Trust | Marketing, e-mailing, SMS | personnalisée | — | décl. AP 1, PD 1 | 3 : AP MK PD |  | moyen | C60 |
| 1027 | Twitter | Messagerie, chat, visio | OAuth1 / OAuth2 / OAuth2 client_credentials / personnalisée | [APIs.guru : twitter.com:current](https://api.apis.guru/v2/specs/twitter.com/current/2.61/openapi.json) | — | 3 : AP N8 NG |  | moyen | C60 |
| 1028 | kvCORE | CRM, ventes, prospection | — | — | — | 2 : MK ZP | 135 | moyen | C60 |
| 1029 | BotPenguin | Messagerie, chat, visio | clé/jeton | — | décl. PD 2 | 3 : MK NG PD |  | moyen | C60 |
| 1030 | Breeze | Bureautique, notes, tableurs, bases | Basic | — | décl. PD 3 | 3 : MK NG PD |  | moyen | C60 |
| 1031 | Bright Data | Analytique, BI | clé/jeton | — | — | 3 : MK NG PD |  | moyen | C60 |
| 1032 | Checkvist | Bureautique, notes, tableurs, bases | Basic | — | décl. PD 2 | 3 : MK NG PD |  | moyen | C60 |
| 1033 | Cloudpress | Sites web, CMS | clé/jeton | — | décl. PD 2 | 3 : MK NG PD |  | moyen | C60 |
| 1034 | Cody | Bureautique, notes, tableurs, bases | clé/jeton | — | — | 3 : AP NG PD |  | moyen | C60 |
| 1035 | CoinMarketCap | Commerce en ligne, caisse, places de marché | clé/jeton | — | — | 3 : MK NG PD |  | moyen | C61 |
| 1036 | Filestack | Fichiers, documents, GED | clé/jeton | — | — | 3 : MK NG PD |  | moyen | C61 |
| 1037 | GettyImages | Fichiers, documents, GED | OAuth2 | [APIs.guru : gettyimages.com](https://api.apis.guru/v2/specs/gettyimages.com/3/openapi.json) | décl. PD 3 | 3 : MK NG PD |  | moyen | C61 |
| 1038 | Printful | Commerce en ligne, caisse, places de marché | OAuth2 | — | décl. PD 3 | 3 : MK NG PD |  | moyen | C61 |
| 1039 | Profit Well | Commerce en ligne, caisse, places de marché | clé/jeton | — | — | 3 : MK N8 PD |  | moyen | C61 |
| 1040 | Rippling | Paie, RH, temps, recrutement | clé/jeton | — | décl. PD 1 | 3 : MK NG PD |  | moyen | C61 |
| 1041 | Squarespace | Sites web, CMS | OAuth2 | — | décl. PD 5 | 3 : MK NG PD |  | moyen | C61 |
| 1042 | Ahrefs | Analytique, BI | OAuth2 | — | — | 3 : MK NG PD |  | moyen | C61 |
| 1043 | BigML | Analytique, BI | clé/jeton | — | décl. PD 2 | 3 : MK NG PD |  | moyen | C61 |
| 1044 | Chat Data | Messagerie, chat, visio | clé/jeton | — | — | 3 : AP MK PD |  | moyen | C61 |
| 1045 | Cuttly | Marketing, e-mailing, SMS | clé/jeton | — | décl. PD 1 | 3 : MK NG PD |  | moyen | C61 |
| 1046 | Gem | Paie, RH, temps, recrutement | clé/jeton | — | décl. PD 1 | 3 : MK NG PD |  | moyen | C61 |
| 1047 | Icypeas | CRM, ventes, prospection | clé/jeton | — | décl. PD 1 | 3 : MK NG PD |  | moyen | C61 |
| 1048 | LastPass | Bureautique, notes, tableurs, bases | Basic | — | décl. PD 1 | 3 : MK NG PD |  | moyen | C61 |
| 1049 | Next Cloud | Marketing, e-mailing, SMS | OAuth2 / clé/jeton | — | décl. PD 1 | 3 : MK N8 PD |  | moyen | C61 |
| 1050 | Pivotal Tracker | Bureautique, notes, tableurs, bases | clé/jeton | — | décl. PD 3 | 3 : MK NG PD |  | moyen | C62 |
| 1051 | Retable | Bureautique, notes, tableurs, bases | clé/jeton | — | — | 3 : AP MK PD |  | moyen | C62 |
| 1052 | Shotstack | Messagerie, chat, visio | clé/jeton | [APIs.guru : shotstack.io](https://api.apis.guru/v2/specs/shotstack.io/v1/openapi.json) | décl. PD 1 | 3 : MK NG PD |  | moyen | C62 |
| 1053 | UniOne | Messagerie, chat, visio | clé/jeton | — | — | 3 : MK NG PD |  | moyen | C62 |
| 1054 | Affinda | Paie, RH, temps, recrutement | clé/jeton | — | décl. PD 2 | 3 : MK NG PD |  | moyen | C62 |
| 1055 | Anymail Finder | CRM, ventes, prospection | clé/jeton | — | — | 3 : MK NG PD |  | moyen | C62 |
| 1056 | BotStar | Messagerie, chat, visio | clé/jeton | — | décl. PD 3 | 3 : MK NG PD |  | moyen | C62 |
| 1057 | Campaign Cleaner | Marketing, e-mailing, SMS | clé/jeton | — | — | 3 : MK NG PD |  | moyen | C62 |
| 1058 | Diffbot | Analytique, BI | clé/jeton | — | — | 3 : MK NG PD |  | moyen | C62 |
| 1059 | eSignatures.io | Fichiers, documents, GED | Basic | — | — | 3 : MK NG PD |  | moyen | C62 |
| 1060 | FraudLabs Pro | Commerce en ligne, caisse, places de marché | clé/jeton | [APIs.guru : fraudlabspro.com:fraud-detection](https://api.apis.guru/v2/specs/fraudlabspro.com/fraud-detection/1.1/openapi.json) | décl. PD 1 | 3 : MK NG PD |  | moyen | C62 |
| 1061 | Mocean | Messagerie, chat, visio | clé/jeton | — | décl. PD 1 | 3 : MK N8 PD |  | moyen | C62 |
| 1062 | New Relic | Analytique, BI | clé/jeton | — | décl. PD 2 | 3 : MK NG PD |  | moyen | C62 |
| 1063 | Shorten.Rest | Marketing, e-mailing, SMS | clé/jeton | [APIs.guru : shorten.rest](https://api.apis.guru/v2/specs/shorten.rest/1.0.0/openapi.json) | — | 3 : MK NG PD |  | moyen | C62 |
| 1064 | SMTP2GO | Messagerie, chat, visio | clé/jeton | — | — | 3 : MK NG PD |  | moyen | C62 |
| 1065 | ClickFunnels Classic | Marketing, e-mailing, SMS | — | — | — | 2 : MK ZP | 142 | moyen | C63 |
| 1066 | Bandwidth | Messagerie, chat, visio | OAuth2 client_credentials | — | décl. PD 2 | 3 : MK NG PD |  | moyen | C63 |
| 1067 | Dhl | ERP, gestion commerciale | clé/jeton | — | — | 3 : MK N8 PD |  | moyen | C63 |
| 1068 | ntfy | Messagerie, chat, visio | clé/jeton / personnalisée | — | décl. AP 1 | 3 : AP NG PD |  | moyen | C63 |
| 1069 | Poper | Sites web, CMS | — | — | décl. AP 1, PD 1 | 3 : AP MK PD |  | moyen | C63 |
| 1070 | Short Menu | Marketing, e-mailing, SMS | clé/jeton | — | — | 3 : MK NG PD |  | moyen | C63 |
| 1071 | Wappalyzer | Analytique, BI | clé/jeton | — | — | 3 : MK NG PD |  | moyen | C63 |
| 1072 | apaleo | ERP, gestion commerciale | OAuth2 | — | — | 3 : MK NG PD |  | moyen | C63 |
| 1073 | Benchmark Email | Marketing, e-mailing, SMS | clé/jeton | — | — | 3 : MK NG PD |  | moyen | C63 |
| 1074 | BetterContact | CRM, ventes, prospection | clé/jeton | — | — | 3 : MK NG PD |  | moyen | C63 |
| 1075 | Bidsketch | CRM, ventes, prospection | clé/jeton | — | — | 3 : MK NG PD |  | moyen | C63 |
| 1076 | Bika.ai | Bureautique, notes, tableurs, bases | clé/jeton / personnalisée | — | — | 3 : AP NG PD |  | moyen | C63 |
| 1077 | Bill | Paiement, encaissement | personnalisée | — | — | 3 : MK NG PD |  | moyen | C63 |
| 1078 | Billplz | Commerce en ligne, caisse, places de marché | clé/jeton | — | décl. AP 1 | 3 : AP MK PD |  | moyen | C63 |
| 1079 | Bird | Messagerie, chat, visio | clé/jeton / personnalisée | — | — | 3 : AP MK NG |  | moyen | C63 |
| 1080 | bitwarden | Bureautique, notes, tableurs, bases | clé/jeton | — | — | 3 : MK N8 PD |  | moyen | C64 |
| 1081 | Braze | Messagerie, chat, visio | OAuth2 / clé/jeton | — | — | 3 : MK NG PD |  | moyen | C64 |
| 1082 | Chartly | Fichiers, documents, GED | clé/jeton | — | — | 3 : AP NG PD |  | moyen | C64 |
| 1083 | Chatwoot | Support client | personnalisée | — | décl. AP 1 | 3 : AP MK PD |  | moyen | C64 |
| 1084 | Checkout.com | Paiement, encaissement | OAuth2 client_credentials / clé/jeton | — | décl. AP 2 | 3 : AP NG PD |  | moyen | C64 |
| 1085 | Clockodo | Bureautique, notes, tableurs, bases | personnalisée | — | décl. AP 2 | 3 : AP MK PD |  | moyen | C64 |
| 1086 | Cloudflare | Sites web, CMS | OAuth2 / clé/jeton | — | — | 3 : MK N8 NG |  | moyen | C64 |
| 1087 | Datagma | Analytique, BI | clé/jeton | — | — | 3 : MK NG PD |  | moyen | C64 |
| 1088 | DataRobot | Analytique, BI | clé/jeton | — | — | 3 : MK NG PD |  | moyen | C64 |
| 1089 | EasyPost | Commerce en ligne, caisse, places de marché | Basic | — | — | 3 : MK NG PD |  | moyen | C64 |
| 1090 | ERPNext | ERP, gestion commerciale | Basic / clé/jeton | — | — | 3 : N8 NG PD |  | moyen | C64 |
| 1091 | FaceUp | Paie, RH, temps, recrutement | clé/jeton | — | décl. PD 3 | 3 : MK NG PD |  | moyen | C64 |
| 1092 | Feedier | Support client | clé/jeton | — | — | 3 : MK NG PD |  | moyen | C64 |
| 1093 | Fiserv | Banque, agrégation bancaire | OAuth2 client_credentials / clé/jeton | — | — | 3 : MK NG PD |  | moyen | C64 |
| 1094 | Gusto | Paie, RH, temps, recrutement | OAuth2 | — | — | 3 : MK NG PD |  | moyen | C64 |
| 1095 | Instasent | Messagerie, chat, visio | personnalisée | — | — | 3 : AP MK PD |  | moyen | C65 |
| 1096 | JumpCloud | Identité, sécurité | clé/jeton / personnalisée | — | décl. AP 1 | 3 : AP NG PD |  | moyen | C65 |
| 1097 | JustInvoice | Commerce en ligne, caisse, places de marché | clé/jeton | — | — | 3 : AP MK PD |  | moyen | C65 |
| 1098 | KnowBe4 | Support client | clé/jeton | — | — | 3 : MK NG PD |  | moyen | C65 |
| 1099 | Lattice | Paie, RH, temps, recrutement | clé/jeton | — | — | 3 : MK NG PD |  | moyen | C65 |
| 1100 | Maileroo | Messagerie, chat, visio | personnalisée | — | — | 3 : AP MK PD |  | moyen | C65 |
| 1101 | Mailtrap | Messagerie, chat, visio | clé/jeton | — | — | 3 : MK NG PD |  | moyen | C65 |
| 1102 | Outline | Fichiers, documents, GED | OAuth2 | — | — | 3 : MK NG PD |  | moyen | C65 |
| 1103 | Paylocity | Paie, RH, temps, recrutement | OAuth2 client_credentials | — | — | 3 : MK NG PD |  | moyen | C65 |
| 1104 | PDF Vector | Fichiers, documents, GED | clé/jeton | — | — | 3 : MK NG PD |  | moyen | C65 |
| 1105 | Postiz | Marketing, e-mailing, SMS | personnalisée | — | décl. AP 1 | 3 : AP MK PD |  | moyen | C65 |
| 1106 | ProvenExpert | Formulaires, sondages | Basic / personnalisée | — | — | 3 : AP MK NG |  | moyen | C65 |
| 1107 | Runway | Fichiers, documents, GED | clé/jeton | — | — | 3 : AP MK PD |  | moyen | C65 |
| 1108 | Socialkit | Fichiers, documents, GED | clé/jeton | — | — | 3 : AP MK PD |  | moyen | C65 |
| 1109 | StackExchange | Support client | OAuth2 | [APIs.guru : stackexchange.com](https://api.apis.guru/v2/specs/stackexchange.com/2.0/openapi.json) | décl. PD 3 | 3 : MK NG PD |  | moyen | C65 |
| 1110 | UProc | Analytique, BI | clé/jeton | — | — | 3 : MK N8 PD |  | moyen | C66 |
| 1111 | VLM Run | Fichiers, documents, GED | clé/jeton | — | — | 3 : AP MK PD |  | moyen | C66 |
| 1112 | Vonage | Messagerie, chat, visio | clé/jeton | — | — | 3 : MK N8 PD |  | moyen | C66 |
| 1113 | VTEX | Commerce en ligne, caisse, places de marché | clé/jeton / personnalisée | — | — | 3 : AP MK NG |  | moyen | C66 |
| 1114 | WebinarJam | Marketing, e-mailing, SMS | clé/jeton | — | — | 3 : MK NG PD |  | moyen | C66 |
| 1115 | Yourls | Marketing, e-mailing, SMS | clé/jeton | — | — | 3 : MK N8 PD |  | moyen | C66 |
| 1116 | Zammad | Support client | clé/jeton | — | — | 3 : MK N8 PD |  | moyen | C66 |
| 1117 | Perspective | Marketing, e-mailing, SMS | — | — | — | 2 : MK ZP | 173 | moyen | C66 |
| 1118 | Ninja Forms | Formulaires, sondages | — | — | — | 2 : MK ZP | 183 | moyen | C66 |
| 1119 | PostgreSQL | Bureautique, notes, tableurs, bases | — | — | décl. PD 5 | 2 : PD ZP | 227 | moyen | C66 |
| 1120 | JobTread | Projets, tâches, temps | — | — | — | 2 : MK ZP | 197 | moyen | C66 |
| 1121 | Setmore Appointments | Agenda, rendez-vous, réservation | — | — | décl. PD 1 | 2 : PD ZP | 219 | moyen | C66 |
| 1122 | Luxury Presence | CRM, ventes, prospection | clé/jeton | — | décl. AP 1 | 2 : AP ZP | 209 | moyen | C66 |
| 1123 | iClosed | Agenda, rendez-vous, réservation | — | — | — | 2 : MK ZP | 210 | moyen | C66 |
| 1124 | MailerLite Classic | Marketing, e-mailing, SMS | — | — | — | 2 : MK ZP | 218 | moyen | C66 |
| 1125 | Plug & Pay | Commerce en ligne, caisse, places de marché | — | — | — | 2 : MK ZP | 226 | moyen | C67 |
| 1126 | Planning Center | Paiement, encaissement | — | — | décl. PD 3 | 2 : PD ZP | 243 | moyen | C67 |
| 1127 | BookingKoala | Agenda, rendez-vous, réservation | — | — | — | 2 : MK ZP | 239 | moyen | C67 |
| 1128 | Little Green Light | CRM, ventes, prospection | — | — | décl. PD 2 | 2 : PD ZP | 310 | moyen | C67 |
| 1129 | Boulevard | Agenda, rendez-vous, réservation | — | — | — | 2 : MK ZP | 280 | moyen | C67 |
| 1130 | Acculynx | CRM, ventes, prospection | — | — | — | 2 : MK ZP | 281 | moyen | C67 |
| 1131 | MemberPress | Sites web, CMS | — | — | — | 2 : MK ZP | 283 | moyen | C67 |
| 1132 | OneSignal | Messagerie, chat, visio | — | — | — | 2 : MK ZP | 290 | moyen | C67 |
| 1133 | Redtail CRM | CRM, ventes, prospection | deux étapes | — | — | 2 : NG ZP | 292 | moyen | C67 |
| 1134 | ablefy | Commerce en ligne, caisse, places de marché | — | — | — | 2 : MK ZP | 294 | moyen | C67 |
| 1135 | Lexware Office | Comptabilité, trésorerie, dépenses | — | — | — | 2 : MK ZP | 295 | moyen | C67 |
| 1136 | Superchat | CRM, ventes, prospection | — | — | — | 2 : MK ZP | 308 | moyen | C67 |
| 1137 | Duda | Sites web, CMS | — | — | — | 2 : MK ZP | 311 | moyen | C67 |
| 1138 | Quotient | Facturation, devis, facturation électronique | — | — | — | 2 : MK ZP | 325 | moyen | C67 |
| 1139 | Feedly | Réseaux sociaux, publicité | — | — | — | 2 : MK ZP | 328 | moyen | C67 |
| 1140 | Interact | Formulaires, sondages | — | — | — | 2 : MK ZP | 330 | moyen | C68 |
| 1141 | FareHarbor | Agenda, rendez-vous, réservation | — | — | — | 2 : MK ZP | 331 | moyen | C68 |
| 1142 | Tidio | Support client | — | — | — | 2 : MK ZP | 352 | moyen | C68 |
| 1143 | SOLAPI | Téléphonie, SMS, centre d'appels | — | — | — | 2 : MK ZP | 355 | moyen | C68 |
| 1144 | TikTok Conversions | Réseaux sociaux, publicité | — | — | — | 2 : MK ZP | 363 | moyen | C68 |
| 1145 | Mews | Projets, tâches, temps | — | — | décl. PD 9 | 2 : PD ZP | 579 | moyen | lot P9 livré (mews : 204 opérations) |
| 1146 | Popl | CRM, ventes, prospection | — | — | — | 2 : MK ZP | 387 | moyen | C68 |
| 1147 | Raindrop.io | Bureautique, notes, tableurs, bases | — | — | — | 2 : MK ZP | 392 | moyen | C68 |
| 1148 | EZ Texting | Téléphonie, SMS, centre d'appels | — | — | — | 2 : PD ZP | 396 | moyen | C68 |
| 1149 | Credit Repair Cloud | CRM, ventes, prospection | — | — | — | 2 : PD ZP | 432 | moyen | C68 |
| 1150 | Sierra Interactive | CRM, ventes, prospection | — | — | — | 2 : PD ZP | 405 | moyen | C68 |
| 1151 | Smith.ai | Téléphonie, SMS, centre d'appels | — | — | — | 2 : MK ZP | 415 | moyen | C68 |
| 1152 | CINC | CRM, ventes, prospection | — | — | décl. PD 2 | 2 : PD ZP | 460 | moyen | C68 |
| 1153 | Formspark | Formulaires, sondages | — | — | décl. AP 1 | 2 : AP ZP | 425 | moyen | C68 |
| 1154 | Instapage | Formulaires, sondages | — | — | — | 2 : MK ZP | 427 | moyen | C68 |
| 1155 | TimelinesAI | Marketing, e-mailing, SMS | clé/jeton | — | décl. AP 7 | 2 : AP ZP | 428 | moyen | C69 |
| 1156 | Toodledo | Projets, tâches, temps | — | — | — | 2 : MK ZP | 434 | moyen | C69 |
| 1157 | Membership.io | Messagerie, chat, visio | — | — | — | 2 : PD ZP | 435 | moyen | C69 |
| 1158 | Autotask | CRM, ventes, prospection | clé/jeton | — | — ; webhooks (NG) | 2 : NG ZP | 438 | moyen | C69 |
| 1159 | 123FormBuilder | Formulaires, sondages | — | — | — | 2 : MK ZP | 442 | moyen | C69 |
| 1160 | Workflowy | Bureautique, notes, tableurs, bases | — | — | — | 2 : PD ZP | 486 | moyen | C69 |
| 1161 | Real Geeks | CRM, ventes, prospection | — | — | — | 2 : PD ZP | 470 | moyen | C69 |
| 1162 | Guesty | CRM, ventes, prospection | — | — | — | 2 : MK ZP | 471 | moyen | lot P9 livré (guesty : 335 opérations) |
| 1163 | CallTrackingMetrics | Téléphonie, SMS, centre d'appels | — | — | — | 2 : MK ZP | 475 | moyen | C69 |
| 1164 | Book Like A Boss | Agenda, rendez-vous, réservation | — | — | — | 2 : MK ZP | 482 | moyen | C69 |
| 1165 | Zenoti | Marketing, e-mailing, SMS | — | [APIs.guru : zenoti.com](https://api.apis.guru/v2/specs/zenoti.com/1.0.0/openapi.json) | — | 2 : MK ZP | 491 | moyen | C69 |
| 1166 | Youform | Formulaires, sondages | clé/jeton | — | décl. AP 1 | 2 : AP ZP | 495 | moyen | C69 |
| 1167 | Aryeo | CRM, ventes, prospection | — | — | — | 2 : MK ZP | 506 | moyen | C69 |
| 1168 | Frame.io V4 | Fichiers, documents, GED | — | [APIs.guru : adobe.com:aem](https://api.apis.guru/v2/specs/adobe.com/aem/3.7.1-pre.0/openapi.json) | — | 2 : MK ZP | 512 | moyen | C69 |
| 1169 | OrbisX | CRM, ventes, prospection | — | — | — | 2 : PD ZP | 525 | moyen | C69 |
| 1170 | Daylite | CRM, ventes, prospection | — | — | — | 2 : MK ZP | 527 | moyen | C70 |
| 1171 | Mercury | Comptabilité, trésorerie, dépenses | OAuth2 | — | — | 2 : NG ZP | 536 | moyen | C70 |
| 1172 | Birdeye | Marketing, e-mailing, SMS | — | — | — | 2 : MK ZP | 538 | moyen | C70 |
| 1173 | involve.me | Formulaires, sondages | — | — | — | 2 : MK ZP | 539 | moyen | C70 |
| 1174 | Karbon | Projets, tâches, temps | — | — | — | 2 : PD ZP | 540 | moyen | C70 |
| 1175 | Raisely | Paiement, encaissement | — | — | décl. PD 3 | 2 : PD ZP | 577 | moyen | C70 |
| 1176 | Leadinfo | Analytique, BI | — | — | — | 2 : MK ZP | 561 | moyen | C70 |
| 1177 | Launch27 | Agenda, rendez-vous, réservation | — | — | — | 2 : PD ZP | 638 | moyen | C70 |
| 1178 | Ninety | Bureautique, notes, tableurs, bases | clé/jeton | — | décl. AP 3 | 2 : AP ZP | 567 | moyen | C70 |
| 1179 | Trengo | Support client | — | — | décl. PD 10 | 2 : PD ZP | 1122 | moyen | C70 |
| 1180 | Uplisting | Agenda, rendez-vous, réservation | — | — | décl. PD 3 | 2 : PD ZP | 599 | moyen | C70 |
| 1181 | Dotdigital | Marketing, e-mailing, SMS | — | — | — | 2 : MK ZP | 572 | moyen | C70 |
| 1182 | CraftMyPDF.com | Fichiers, documents, GED | — | — | — | 2 : MK ZP | 583 | moyen | C70 |
| 1183 | Canopy | Comptabilité, trésorerie, dépenses | — | — | — | 2 : MK ZP | 589 | moyen | C70 |
| 1184 | vCita | CRM, ventes, prospection | — | — | — | 2 : MK ZP | 597 | moyen | C70 |
| 1185 | iHomefinder | CRM, ventes, prospection | — | — | — | 2 : PD ZP | 608 | moyen | C71 |
| 1186 | Landingi | Sites web, CMS | — | — | — | 2 : MK ZP | 618 | moyen | C71 |
| 1187 | Anchor | Facturation, devis, facturation électronique | — | — | — | 2 : MK ZP | 626 | moyen | C71 |
| 1188 | Woodpecker.co | Marketing, e-mailing, SMS | — | — | décl. PD 12 | 2 : PD ZP | 704 | moyen | C71 |
| 1189 | Poptin | Réseaux sociaux, publicité | — | — | — | 2 : MK ZP | 659 | moyen | C71 |
| 1190 | Rex | CRM, ventes, prospection | — | — | décl. PD 2 | 2 : PD ZP | 805 | moyen | C71 |
| 1191 | BotConversa | Marketing, e-mailing, SMS | — | — | — | 2 : PD ZP | 729 | moyen | C71 |
| 1192 | Beacon | CRM, ventes, prospection | — | — | — | 2 : MK ZP | 692 | moyen | C71 |
| 1193 | LassoCRM | CRM, ventes, prospection | — | — | — | 2 : MK ZP | 695 | moyen | C71 |
| 1194 | Productive.io | Projets, tâches, temps | — | — | décl. PD 3 | 2 : PD ZP | 838 | moyen | C71 |
| 1195 | NetHunt CRM | CRM, ventes, prospection | — | — | décl. PD 3 | 2 : PD ZP | 824 | moyen | C71 |
| 1196 | FastField Mobile Forms | Formulaires, sondages | — | — | — | 2 : PD ZP | 730 | moyen | C71 |
| 1197 | Chili Piper | CRM, ventes, prospection | OAuth2 / clé/jeton | — | — | 2 : NG ZP | 735 | moyen | C71 |
| 1198 | LeadSquared | CRM, ventes, prospection | — | — | — | 2 : MK ZP | 736 | moyen | C71 |
| 1199 | Scoro | Projets, tâches, temps | — | — | — | 2 : PD ZP | 749 | moyen | C71 |
| 1200 | Customer Fields | Commerce en ligne, caisse, places de marché | — | — | décl. PD 2 | 2 : PD ZP | 820 | moyen | C72 |
| 1201 | Checkfront | CRM, ventes, prospection | — | — | — | 2 : MK ZP | 758 | moyen | C72 |
| 1202 | FieldPulse | CRM, ventes, prospection | — | — | — | 2 : MK ZP | 755 | moyen | C72 |
| 1203 | Homeworks | CRM, ventes, prospection | OAuth2 | — | — | 2 : NG ZP | 760 | moyen | C72 |
| 1204 | Heymarket SMS | Commerce en ligne, caisse, places de marché | clé/jeton | — | décl. AP 2 | 2 : AP ZP | 770 | moyen | C72 |
| 1205 | Senja | Marketing, e-mailing, SMS | clé/jeton | — | décl. AP 1 | 2 : AP ZP | 768 | moyen | C72 |
| 1206 | Arbox | CRM, ventes, prospection | — | — | — | 2 : MK ZP | 771 | moyen | C72 |
| 1207 | YNAB | Comptabilité, trésorerie, dépenses | — | — | — | 2 : MK ZP | 774 | moyen | C72 |
| 1208 | Pipeline CRM | CRM, ventes, prospection | clé/jeton | — | — | 2 : NG ZP | 793 | moyen | C72 |
| 1209 | BookFunnel | Sites web, CMS | — | — | — | 2 : MK ZP | 797 | moyen | C72 |
| 1210 | iContact | Marketing, e-mailing, SMS | — | — | décl. PD 3 | 2 : PD ZP | 875 | moyen | C72 |
| 1211 | Reply | Marketing, e-mailing, SMS | — | — | — | 2 : PD ZP | 809 | moyen | C72 |
| 1212 | ShareFile | Fichiers, documents, GED | OAuth2 | — | — | 2 : NG ZP | 808 | moyen | C72 |
| 1213 | Project Broadcast | Téléphonie, SMS, centre d'appels | — | — | — | 2 : PD ZP | 887 | moyen | C72 |
| 1214 | eWebinar | Événements, webinaires, billetterie | — | — | décl. PD 2 | 2 : PD ZP | 812 | moyen | C72 |
| 1215 | Rocketlane | Projets, tâches, temps | clé/jeton | — | — | 2 : NG ZP | 810 | moyen | C73 |
| 1216 | Sortlist | Marketing, e-mailing, SMS | — | — | — | 2 : MK ZP | 813 | moyen | C73 |
| 1217 | Appointlet | Agenda, rendez-vous, réservation | — | — | — | 2 : MK ZP | 817 | moyen | C73 |
| 1218 | Bokun | Agenda, rendez-vous, réservation | — | — | — | 2 : PD ZP | 826 | moyen | C73 |
| 1219 | Buy Me a Coffee | Sites web, CMS | — | — | décl. PD 3 | 2 : PD ZP | 836 | moyen | C73 |
| 1220 | Alchemer | Formulaires, sondages | — | — | — | 2 : PD ZP | 842 | moyen | C73 |
| 1221 | WaiverForever | Fichiers, documents, GED | — | — | décl. PD 1 | 2 : PD ZP | 881 | moyen | C73 |
| 1222 | Reflect | Bureautique, notes, tableurs, bases | — | — | décl. PD 1 | 2 : PD ZP | 935 | moyen | C73 |
| 1223 | Bluedot | Messagerie, chat, visio | — | — | — | 2 : MK ZP | 860 | moyen | C73 |
| 1224 | PartnerStack | Marketing, e-mailing, SMS | — | — | — | 2 : PD ZP | 865 | moyen | C73 |
| 1225 | Emma | Marketing, e-mailing, SMS | — | — | — | 2 : MK ZP | 867 | moyen | C73 |
| 1226 | Beekeeper | Bureautique, notes, tableurs, bases | — | — | décl. PD 3 | 2 : PD ZP | 962 | moyen | C73 |
| 1227 | Chargify | Paiement, encaissement | — | — | décl. PD 3 | 2 : PD ZP | 980 | moyen | C73 |
| 1228 | Event Tickets | Événements, webinaires, billetterie | — | — | — | 2 : PD ZP | 879 | moyen | C73 |
| 1229 | WebinarFuel | Événements, webinaires, billetterie | — | — | — | 2 : PD ZP | 930 | moyen | C73 |
| 1230 | Nextdoor | Réseaux sociaux, publicité | — | — | — | 2 : PD ZP | 1006 | moyen | C74 |
| 1231 | Xodo Sign | Signature électronique | — | — | — | 2 : MK ZP | 911 | moyen | C74 |
| 1232 | Mobile Text Alerts | Téléphonie, SMS, centre d'appels | — | — | — | 2 : PD ZP | 921 | moyen | C74 |
| 1233 | Livespace | CRM, ventes, prospection | — | — | — | 2 : PD ZP | 923 | moyen | C74 |
| 1234 | BigMarker | Événements, webinaires, billetterie | — | — | — | 2 : MK ZP | 940 | moyen | C74 |
| 1235 | Opinion Stage | Formulaires, sondages | — | — | décl. PD 1 | 2 : PD ZP | 963 | moyen | C74 |
| 1236 | WS Form | Formulaires, sondages | — | — | — | 2 : MK ZP | 953 | moyen | C74 |
| 1237 | Wayfront | Projets, tâches, temps | personnalisée | — | — | 2 : AP ZP | 964 | moyen | C74 |
| 1238 | AppSheet | Bureautique, notes, tableurs, bases | — | — | — | 2 : MK ZP | 969 | moyen | C74 |
| 1239 | Steady | Facturation, devis, facturation électronique | — | — | — | 2 : MK ZP | 968 | moyen | C74 |
| 1240 | SOS Inventory | ERP, gestion commerciale | — | — | — | 2 : MK ZP | 975 | moyen | C74 |
| 1241 | Kixie | Téléphonie, SMS, centre d'appels | — | — | — | 2 : MK ZP | 983 | moyen | C74 |
| 1242 | Referral Rock | CRM, ventes, prospection | — | — | — | 2 : PD ZP | 979 | moyen | C74 |
| 1243 | LEAP (Legal) | CRM, ventes, prospection | — | — | décl. PD 3 | 2 : PD ZP | 1061 | moyen | C74 |
| 1244 | Adobe Acrobat Sign | Signature électronique | — | [APIs.guru : adobe.com:aem](https://api.apis.guru/v2/specs/adobe.com/aem/3.7.1-pre.0/openapi.json) | — | 2 : MK ZP | 1004 | moyen | C74 |
| 1245 | RunSignup | Événements, webinaires, billetterie | — | — | — | 2 : PD ZP | 1019 | moyen | C75 |
| 1246 | AskNicely | Formulaires, sondages | — | — | décl. PD 1 | 2 : PD ZP | 1080 | moyen | C75 |
| 1247 | GatherUp | Formulaires, sondages | — | — | décl. PD 3 | 2 : PD ZP | 1051 | moyen | C75 |
| 1248 | Payfunnels | Paiement, encaissement | — | — | — | 2 : MK ZP | 1027 | moyen | C75 |
| 1249 | Enormail | Marketing, e-mailing, SMS | — | — | — | 2 : PD ZP | 1034 | moyen | C75 |
| 1250 | Simpletix | Événements, webinaires, billetterie | — | — | — | 2 : MK ZP | 1039 | moyen | C75 |
| 1251 | BatchDialer | CRM, ventes, prospection | — | — | — | 2 : MK ZP | 1043 | moyen | C75 |
| 1252 | The Events Calendar | Événements, webinaires, billetterie | — | — | — | 2 : PD ZP | 1045 | moyen | C75 |
| 1253 | Referrizer | Marketing, e-mailing, SMS | — | — | décl. PD 2 | 2 : PD ZP | 1131 | moyen | C75 |
| 1254 | EasyBroker | CRM, ventes, prospection | — | — | décl. PD 2 | 2 : PD ZP | 1193 | moyen | C75 |
| 1255 | Wootric | Formulaires, sondages | OAuth2 | — | — | 2 : AP ZP | 1049 | moyen | C75 |
| 1256 | Zadarma | Téléphonie, SMS, centre d'appels | — | — | — | 2 : MK ZP | 1055 | moyen | C75 |
| 1257 | Cometly | Réseaux sociaux, publicité | — | — | — | 2 : PD ZP | 1074 | moyen | C75 |
| 1258 | Simplicate | Paie, RH, temps, recrutement | — | — | — | 2 : MK ZP | 1066 | moyen | C75 |
| 1259 | Wisepops | Formulaires, sondages | — | — | décl. PD 3 | 2 : PD ZP | 1085 | moyen | C75 |
| 1260 | UpKeep | Projets, tâches, temps | — | — | décl. PD 7 | 2 : PD ZP | 1407 | moyen | C76 |
| 1261 | RepairDesk | CRM, ventes, prospection | — | — | — | 2 : MK ZP | 1079 | moyen | C76 |
| 1262 | Starshipit | Commerce en ligne, caisse, places de marché | — | — | — | 2 : PD ZP | 1171 | moyen | C76 |
| 1263 | Giftbit | Commerce en ligne, caisse, places de marché | clé/jeton | — | — | 2 : AP ZP | 1096 | moyen | C76 |
| 1264 | Spotio | CRM, ventes, prospection | — | — | — | 2 : MK ZP | 1098 | moyen | C76 |
| 1265 | Responder Live (רב מסר) | Sites web, CMS | — | — | — | 2 : MK ZP | 1105 | moyen | C76 |
| 1266 | Shift4Shop | Commerce en ligne, caisse, places de marché | — | — | — | 2 : MK ZP | 1103 | moyen | C76 |
| 1267 | Glean | Bureautique, notes, tableurs, bases | OAuth2 / clé/jeton | [APIs.guru : zapier.com:nla](https://api.apis.guru/v2/specs/zapier.com/nla/1.0.0/openapi.json) | — | 2 : NG ZP | 1112 | moyen | C76 |
| 1268 | PagePixels Screenshots | Paie, RH, temps, recrutement | — | — | — | 2 : MK ZP | 1110 | moyen | C76 |
| 1269 | Element451 | CRM, ventes, prospection | — | — | — | 2 : MK ZP | 1116 | moyen | C76 |
| 1270 | FireText | Téléphonie, SMS, centre d'appels | — | — | — | 2 : MK ZP | 1120 | moyen | C76 |
| 1271 | Forminit | Formulaires, sondages | — | — | — | 2 : MK ZP | 1125 | moyen | C76 |
| 1272 | Oneflow | Signature électronique | — | — | — | 2 : PD ZP | 1129 | moyen | C76 |
| 1273 | Xola | Commerce en ligne, caisse, places de marché | — | — | décl. PD 9 | 2 : PD ZP | 1270 | moyen | C76 |
| 1274 | SmartEmailing | Marketing, e-mailing, SMS | — | — | — | 2 : MK ZP | 1133 | moyen | C76 |
| 1275 | GivingFuel | Paiement, encaissement | — | — | — | 2 : PD ZP | 1137 | moyen | C77 |
| 1276 | Vybit Notifications | Messagerie, chat, visio | — | — | — | 2 : MK ZP | 1150 | moyen | C77 |
| 1277 | incident.io | Projets, tâches, temps | clé/jeton | — | — | 2 : NG ZP | 1167 | moyen | C77 |
| 1278 | Timely Time Tracking | Projets, tâches, temps | — | — | — | 2 : PD ZP | 1166 | moyen | C77 |
| 1279 | VoiceDrop | Marketing, e-mailing, SMS | — | — | — | 2 : MK ZP | 1169 | moyen | C77 |
| 1280 | ArtiBot.ai | Support client | — | — | — | 2 : MK ZP | 1180 | moyen | C77 |
| 1281 | WorkflowMax | Projets, tâches, temps | — | — | — | 2 : PD ZP | 1245 | moyen | C77 |
| 1282 | Amilia | Commerce en ligne, caisse, places de marché | — | — | décl. PD 4 | 2 : PD ZP | 1227 | moyen | C77 |
| 1283 | Phone.com | Téléphonie, SMS, centre d'appels | — | — | — | 2 : PD ZP | 1185 | moyen | C77 |
| 1284 | Product Fruits | Projets, tâches, temps | — | — | — | 2 : PD ZP | 1203 | moyen | C77 |
| 1285 | SleekFlow | CRM, ventes, prospection | — | — | — | 2 : MK ZP | 1207 | moyen | C77 |
| 1286 | Roam Research | Bureautique, notes, tableurs, bases | — | — | décl. PD 1 | 2 : PD ZP | 1418 | moyen | C77 |
| 1287 | Snov.io | CRM, ventes, prospection | — | — | — | 2 : MK ZP | 1219 | moyen | C77 |
| 1288 | Vincere | Paie, RH, temps, recrutement | OAuth2 | — | — | 2 : NG ZP | 1221 | moyen | C77 |
| 1289 | MRPeasy | Projets, tâches, temps | — | — | — | 2 : MK ZP | 1230 | moyen | C77 |
| 1290 | Formcrafts | Formulaires, sondages | — | — | — | 2 : MK ZP | 1235 | moyen | C78 |
| 1291 | Fattura24 | Comptabilité, trésorerie, dépenses | — | — | — | 2 : MK ZP | 1248 | moyen | C78 |
| 1292 | Plumsail Documents | Fichiers, documents, GED | — | — | — | 2 : MK ZP | 1256 | moyen | C78 |
| 1293 | Push by Techulus | Messagerie, chat, visio | clé/jeton | — | — | 2 : NG ZP | 1251 | moyen | C78 |
| 1294 | Bookeo | CRM, ventes, prospection | — | — | — | 2 : MK ZP | 1268 | moyen | C78 |
| 1295 | Gift Up! | Commerce en ligne, caisse, places de marché | — | — | — | 2 : PD ZP | 1266 | moyen | C78 |
| 1296 | Halo Service Solutions | Projets, tâches, temps | — | — | — | 2 : PD ZP | 1264 | moyen | C78 |
| 1297 | Trustmary | Réseaux sociaux, publicité | — | — | — | 2 : MK ZP | 1276 | moyen | C78 |
| 1298 | ISN | CRM, ventes, prospection | — | — | — | 2 : PD ZP | 1287 | moyen | C78 |
| 1299 | PDF Export | Fichiers, documents, GED | — | — | — | 2 : MK ZP | 1285 | moyen | C78 |
| 1300 | Convenia | Paie, RH, temps, recrutement | — | — | décl. PD 2 | 2 : PD ZP | 1396 | moyen | C78 |
| 1301 | Veeqo | Commerce en ligne, caisse, places de marché | — | — | — | 2 : MK ZP | 1297 | moyen | C78 |
| 1302 | Sympla | Événements, webinaires, billetterie | — | — | décl. PD 3 | 2 : PD ZP | 1320 | moyen | C78 |
| 1303 | PeopleForce | Paie, RH, temps, recrutement | — | — | — | 2 : MK ZP | 1310 | moyen | C78 |
| 1304 | SMSFactor | Téléphonie, SMS, centre d'appels | — | — | — | 2 : MK ZP | 1324 | moyen | C78 |
| 1305 | Vidalytics | Messagerie, chat, visio | — | — | — | 2 : MK ZP | 1328 | moyen | C79 |
| 1306 | Dispatch | Agenda, rendez-vous, réservation | — | — | — | 2 : PD ZP | 1405 | moyen | C79 |
| 1307 | Groove | Support client | — | — | — | 2 : MK ZP | 1337 | moyen | C79 |
| 1308 | mallabe Currencies | Comptabilité, trésorerie, dépenses | — | — | — | 2 : MK ZP | 1341 | moyen | C79 |
| 1309 | DNSFilter | Identité, sécurité | — | — | décl. PD 2 | 2 : PD ZP | 1387 | moyen | C79 |
| 1310 | Bind ERP | Comptabilité, trésorerie, dépenses | — | — | — | 2 : MK ZP | 1349 | moyen | C79 |
| 1311 | Any.do Workspace | Projets, tâches, temps | — | — | — | 2 : MK ZP | 1357 | moyen | C79 |
| 1312 | InforUMobile | Marketing, e-mailing, SMS | — | — | — | 2 : MK ZP | 1360 | moyen | C79 |
| 1313 | Morgen | Agenda, rendez-vous, réservation | — | — | — | 2 : PD ZP | 1372 | moyen | C79 |
| 1314 | SocialBee | Réseaux sociaux, publicité | — | — | — | 2 : MK ZP | 1356 | moyen | C79 |
| 1315 | Senta | Comptabilité, trésorerie, dépenses | — | — | décl. PD 2 | 2 : PD ZP | 1422 | moyen | C79 |
| 1316 | RentCast | Analytique, BI | — | — | — | 2 : PD ZP | 1459 | moyen | C79 |
| 1317 | Small Improvements | Paie, RH, temps, recrutement | — | — | — | 2 : PD ZP | 1464 | moyen | C79 |
| 1318 | Chorus by ZoomInfo | Analytique, BI | clé/jeton | — | — | 2 : NG ZP | 1382 | moyen | C79 |
| 1319 | Loopy Loyalty | Marketing, e-mailing, SMS | — | — | — | 2 : MK ZP | 1375 | moyen | C79 |
| 1320 | Roam | Bureautique, notes, tableurs, bases | clé/jeton | — | — | 2 : NG ZP | 1373 | moyen | C80 |
| 1321 | shopVOX | Comptabilité, trésorerie, dépenses | deux étapes | — | — | 2 : NG ZP | 1381 | moyen | C80 |
| 1322 | Hireflix | Paie, RH, temps, recrutement | — | — | — | 2 : MK ZP | 1385 | moyen | C80 |
| 1323 | Userback | Support client | — | — | — | 2 : MK ZP | 1393 | moyen | C80 |
| 1324 | Visma eAccounting | Comptabilité, trésorerie, dépenses | — | — | — | 2 : MK ZP | 1388 | moyen | C80 |
| 1325 | Badger Maps | CRM, ventes, prospection | — | — | décl. PD 1 | 2 : PD ZP | 1581 | moyen | C80 |
| 1326 | BenchmarkONE | CRM, ventes, prospection | — | — | décl. PD 1 | 2 : PD ZP | 1557 | moyen | C80 |
| 1327 | PayKickstart | Commerce en ligne, caisse, places de marché | — | — | — | 2 : PD ZP | 1399 | moyen | C80 |
| 1328 | Pike13 | CRM, ventes, prospection | — | — | — | 2 : MK ZP | 1410 | moyen | C80 |
| 1329 | Dreamdata | Marketing, e-mailing, SMS | — | — | — | 2 : PD ZP | 1582 | moyen | C80 |
| 1330 | HappyForms | Formulaires, sondages | — | — | — | 2 : MK ZP | 1425 | moyen | C80 |
| 1331 | IPQualityScore | Identité, sécurité | — | [APIs.guru : ipqualityscore.com](https://api.apis.guru/v2/specs/ipqualityscore.com/1.0.0/openapi.json) | — | 2 : MK ZP | 1430 | moyen | C80 |
| 1332 | VaultRE | CRM, ventes, prospection | — | — | — | 2 : MK ZP | 1419 | moyen | C80 |
| 1333 | BirdSend | Marketing, e-mailing, SMS | — | — | — | 2 : MK ZP | 1442 | moyen | C80 |
| 1334 | Force24 | Marketing, e-mailing, SMS | — | — | — | 2 : MK ZP | 1451 | moyen | C80 |
| 1335 | JVZoo | Marketing, e-mailing, SMS | — | — | décl. PD 1 | 2 : PD ZP | 1457 | moyen | C81 |
| 1336 | PayPro | Paiement, encaissement | — | — | — | 2 : PD ZP | 1466 | moyen | C81 |
| 1337 | YoPrint | Transport, expédition, flotte | — | — | — | 2 : PD ZP | 1456 | moyen | C81 |
| 1338 | WorkRamp | Paie, RH, temps, recrutement | clé/jeton | — | — | 2 : NG ZP | 1482 | moyen | C81 |
| 1339 | FastBill | Comptabilité, trésorerie, dépenses | — | — | — | 2 : MK ZP | 1503 | moyen | C81 |
| 1340 | Gripp | Projets, tâches, temps | — | — | — | 2 : MK ZP | 1504 | moyen | C81 |
| 1341 | Onoff Business | Messagerie, chat, visio | — | — | — | 2 : MK ZP | 1496 | moyen | C81 |
| 1342 | Refersion | Commerce en ligne, caisse, places de marché | — | — | — | 2 : PD ZP | 1596 | moyen | C81 |
| 1343 | Award Force | Commerce en ligne, caisse, places de marché | — | — | — | 2 : MK ZP | 1520 | moyen | C81 |
| 1344 | Flickr | Fichiers, documents, GED | — | [APIs.guru : flickr.com](https://api.apis.guru/v2/specs/flickr.com/1.0.0/openapi.json) | — | 2 : MK ZP | 1527 | moyen | C81 |
| 1345 | Funnelforms Legacy | CRM, ventes, prospection | — | — | — | 2 : MK ZP | 1538 | moyen | C81 |
| 1346 | Real Phone Validation | Téléphonie, SMS, centre d'appels | — | — | — | 2 : PD ZP | 1536 | moyen | C81 |
| 1347 | Riddle Quiz Maker | Formulaires, sondages | — | — | — | 2 : PD ZP | 1519 | moyen | C81 |
| 1348 | Chatfuel | Messagerie, chat, visio | — | — | — | 2 : MK ZP | 1554 | moyen | C81 |
| 1349 | Vista Social | Réseaux sociaux, publicité | — | — | — | 2 : MK ZP | 1551 | moyen | C81 |
| 1350 | AttractWell | CRM, ventes, prospection | — | — | décl. PD 3 | 2 : PD ZP | 1814 | moyen | C82 |
| 1351 | Perfex CRM | CRM, ventes, prospection | — | — | — | 2 : MK ZP | 1563 | moyen | C82 |
| 1352 | Stibee | Marketing, e-mailing, SMS | — | — | — | 2 : MK ZP | 1558 | moyen | C82 |
| 1353 | HigherGov | CRM, ventes, prospection | — | — | décl. PD 1 | 2 : PD ZP | 1572 | moyen | C82 |
| 1354 | Device Magic | Formulaires, sondages | — | — | — | 2 : PD ZP | 1588 | moyen | C82 |
| 1355 | Nusii Proposals | Facturation, devis, facturation électronique | — | — | — | 2 : PD ZP | 1602 | moyen | C82 |
| 1356 | RoundPie | Bureautique, notes, tableurs, bases | — | — | — | 2 : MK ZP | 1595 | moyen | C82 |
| 1357 | Polar | Commerce en ligne, caisse, places de marché | — | — | décl. PD 5 | 2 : PD ZP | 1761 | moyen | C82 |
| 1358 | EARLY | Bureautique, notes, tableurs, bases | — | — | — | 2 : MK ZP | 1606 | moyen | C82 |
| 1359 | Easy2 | Commerce en ligne, caisse, places de marché | — | — | — | 2 : MK ZP | 1619 | moyen | C82 |
| 1360 | Snapchat Conversions | Réseaux sociaux, publicité | — | — | — | 2 : MK ZP | 1607 | moyen | C82 |
| 1361 | SproutVideo | Messagerie, chat, visio | — | — | — | 2 : MK ZP | 1616 | moyen | C82 |
| 1362 | ClubPlanner | CRM, ventes, prospection | — | — | — | 2 : MK ZP | 1628 | moyen | C82 |
| 1363 | SetSmart | Messagerie, chat, visio | — | — | — | 2 : MK ZP | 1646 | moyen | C82 |
| 1364 | Planyo Online Booking | Agenda, rendez-vous, réservation | — | — | — | 2 : PD ZP | 1787 | moyen | C82 |
| 1365 | Dex | CRM, ventes, prospection | — | — | — | 2 : PD ZP | 1768 | moyen | C83 |
| 1366 | AdRoll | Réseaux sociaux, publicité | — | — | — | 2 : PD ZP | 1713 | moyen | C83 |
| 1367 | Callbell | CRM, ventes, prospection | — | — | — | 2 : MK ZP | 1653 | moyen | C83 |
| 1368 | Moskit | CRM, ventes, prospection | — | — | — | 2 : PD ZP | 1678 | moyen | C83 |
| 1369 | Plutio | Projets, tâches, temps | — | — | — | 2 : MK ZP | 1649 | moyen | C83 |
| 1370 | Social Snowball | Marketing, e-mailing, SMS | — | — | — | 2 : MK ZP | 1671 | moyen | C83 |
| 1371 | Wisernotify | Messagerie, chat, visio | — | — | — | 2 : MK ZP | 1660 | moyen | C83 |
| 1372 | Plecto | Analytique, BI | — | — | — | 2 : PD ZP | 1753 | moyen | C83 |
| 1373 | Habitify | Projets, tâches, temps | — | — | décl. PD 3 | 2 : PD ZP | 1720 | moyen | C83 |
| 1374 | CallFire | Téléphonie, SMS, centre d'appels | — | [APIs.guru : callfire.com](https://api.apis.guru/v2/specs/callfire.com/V2/openapi.json) | — | 2 : PD ZP | 1699 | moyen | C83 |
| 1375 | Custify | Analytique, BI | — | — | — | 2 : MK ZP | 1690 | moyen | C83 |
| 1376 | Doppler | Marketing, e-mailing, SMS | clé/jeton | — | — | 2 : NG ZP | 1701 | moyen | C83 |
| 1377 | Socket | Comptabilité, trésorerie, dépenses | — | — | — | 2 : PD ZP | 1688 | moyen | C83 |
| 1378 | Zernio | Réseaux sociaux, publicité | — | — | — | 2 : MK ZP | 1695 | moyen | C83 |
| 1379 | Goody | Commerce en ligne, caisse, places de marché | — | — | décl. PD 2 | 2 : PD ZP | 1843 | moyen | C83 |
| 1380 | Workbooks CRM | CRM, ventes, prospection | — | — | décl. PD 4 | 2 : PD ZP | 1846 | moyen | C84 |
| 1381 | LeadDyno | Marketing, e-mailing, SMS | — | — | décl. PD 3 | 2 : PD ZP | 1893 | moyen | C84 |
| 1382 | cituro | Agenda, rendez-vous, réservation | — | — | — | 2 : MK ZP | 1706 | moyen | C84 |
| 1383 | Mailshake | Marketing, e-mailing, SMS | — | — | — | 2 : MK ZP | 1705 | moyen | C84 |
| 1384 | TestGorilla | Paie, RH, temps, recrutement | — | — | — | 2 : MK ZP | 1727 | moyen | C84 |
| 1385 | TrackVia | Bureautique, notes, tableurs, bases | — | — | — | 2 : PD ZP | 1717 | moyen | C84 |
| 1386 | Umso | Sites web, CMS | — | — | — | 2 : MK ZP | 1718 | moyen | C84 |
| 1387 | Niceboard | Sites web, CMS | — | — | décl. PD 3 | 2 : PD ZP | 1797 | moyen | C84 |
| 1388 | Hover | Projets, tâches, temps | OAuth2 | — | — | 2 : NG ZP | 1750 | moyen | C84 |
| 1389 | Phone Validator | Téléphonie, SMS, centre d'appels | clé/jeton | — | — | 2 : AP ZP | 1749 | moyen | C84 |
| 1390 | Roll | Projets, tâches, temps | — | — | décl. PD 4 | 2 : PD ZP | 2111 | moyen | C84 |
| 1391 | TicketSource | Événements, webinaires, billetterie | — | — | — | 2 : PD ZP | 1940 | moyen | C84 |
| 1392 | Katana | Commerce en ligne, caisse, places de marché | clé/jeton | — | — | 2 : AP ZP | 1763 | moyen | C84 |
| 1393 | MEETOVO | Marketing, e-mailing, SMS | — | — | — | 2 : MK ZP | 1771 | moyen | C84 |
| 1394 | Popupsmart | Commerce en ligne, caisse, places de marché | — | — | décl. PD 1 | 2 : PD ZP | 1769 | moyen | C84 |
| 1395 | When I Work | Paie, RH, temps, recrutement | — | — | — | 2 : MK ZP | 1754 | moyen | C85 |
| 1396 | Wicked Reports | Marketing, e-mailing, SMS | — | — | — | 2 : PD ZP | 1757 | moyen | C85 |
| 1397 | Fulcrum | Formulaires, sondages | — | — | — | 2 : MK ZP | 1780 | moyen | C85 |
| 1398 | NeetoCal | Agenda, rendez-vous, réservation | — | — | — | 2 : PD ZP | 1788 | moyen | C85 |
| 1399 | Padlet | Messagerie, chat, visio | — | — | — | 2 : MK ZP | 1774 | moyen | C85 |
| 1400 | CATS | CRM, ventes, prospection | — | — | décl. PD 3 | 2 : PD ZP | 2026 | moyen | C85 |
| 1401 | Businessmap | Projets, tâches, temps | — | — | — | 2 : MK ZP | 1808 | moyen | C85 |
| 1402 | mfr - field service management | Agenda, rendez-vous, réservation | — | — | — | 2 : MK ZP | 1820 | moyen | C85 |
| 1403 | HelloLeads | CRM, ventes, prospection | — | — | décl. PD 1 | 2 : PD ZP | 1880 | moyen | C85 |
| 1404 | SMSGlobal | Téléphonie, SMS, centre d'appels | — | — | — | 2 : MK ZP | 1840 | moyen | C85 |
| 1405 | TIMIFY | Agenda, rendez-vous, réservation | deux étapes | — | — | 2 : NG ZP | 1829 | moyen | C85 |
| 1406 | Totango | CRM, ventes, prospection | — | — | décl. PD 3 | 2 : PD ZP | 1830 | moyen | C85 |
| 1407 | VoIPstudio | Téléphonie, SMS, centre d'appels | clé/jeton | — | décl. AP 7 | 2 : AP ZP | 1838 | moyen | C85 |
| 1408 | Memento Database | Bureautique, notes, tableurs, bases | — | — | décl. PD 2 | 2 : PD ZP | 1939 | moyen | C85 |
| 1409 | Allo | Messagerie, chat, visio | — | — | — | 2 : MK ZP | 1857 | moyen | C85 |
| 1410 | inMobile - SMS gateway | Téléphonie, SMS, centre d'appels | — | — | — | 2 : MK ZP | 1850 | moyen | C86 |
| 1411 | Solve CRM | CRM, ventes, prospection | — | — | décl. PD 4 | 2 : PD ZP | 1901 | moyen | C86 |
| 1412 | Boomerangme | Marketing, e-mailing, SMS | — | — | — | 2 : MK ZP | 1871 | moyen | C86 |
| 1413 | 46elks | Téléphonie, SMS, centre d'appels | — | — | décl. PD 2 | 2 : PD ZP | 1942 | moyen | C86 |
| 1414 | Storeganise | CRM, ventes, prospection | — | — | décl. PD 3 | 2 : PD ZP | 1974 | moyen | C86 |
| 1415 | GoFormz | Formulaires, sondages | — | — | décl. PD 1 | 2 : PD ZP | 1984 | moyen | C86 |
| 1416 | Brillium | Paie, RH, temps, recrutement | — | — | décl. PD 5 | 2 : PD ZP | 2062 | moyen | C86 |
| 1417 | mallabe Images | Fichiers, documents, GED | — | — | — | 2 : MK ZP | 1894 | moyen | C86 |
| 1418 | Voodoo SMS | Téléphonie, SMS, centre d'appels | — | — | — | 2 : PD ZP | 1895 | moyen | C86 |
| 1419 | CS-Cart | Commerce en ligne, caisse, places de marché | — | — | — | 2 : MK ZP | 1949 | moyen | C86 |
| 1420 | Humanity | Paie, RH, temps, recrutement | — | — | — | 2 : MK ZP | 1931 | moyen | C86 |
| 1421 | JivoChat | CRM, ventes, prospection | — | — | — | 2 : MK ZP | 1951 | moyen | C86 |
| 1422 | QuickFile | Comptabilité, trésorerie, dépenses | — | — | — | 2 : MK ZP | 1944 | moyen | C86 |
| 1423 | Relatel | Messagerie, chat, visio | — | — | — | 2 : MK ZP | 1928 | moyen | C86 |
| 1424 | Sage Sales Management | CRM, ventes, prospection | — | — | — | 2 : MK ZP | 1947 | moyen | C86 |
| 1425 | Schedule It | Agenda, rendez-vous, réservation | — | — | — | 2 : PD ZP | 1948 | moyen | C87 |
| 1426 | Street.co.uk | CRM, ventes, prospection | — | — | — | 2 : MK ZP | 1921 | moyen | C87 |
| 1427 | GoSquared | Marketing, e-mailing, SMS | — | — | décl. PD 3 | 2 : PD ZP | 2020 | moyen | C87 |
| 1428 | TeamGantt | Projets, tâches, temps | — | — | décl. PD 1 | 2 : PD ZP | 2063 | moyen | C87 |
| 1429 | ActiveDEMAND | Marketing, e-mailing, SMS | — | — | — | 2 : MK ZP | 1967 | moyen | C87 |
| 1430 | Social Intents | Support client | — | — | décl. PD 2 | 2 : PD ZP | 1962 | moyen | C87 |
| 1431 | Woobox | Formulaires, sondages | — | — | — | 2 : MK ZP | 1966 | moyen | C87 |
| 1432 | SwagUp | Commerce en ligne, caisse, places de marché | — | — | — | 2 : PD ZP | 1983 | moyen | C87 |
| 1433 | Proposify | Facturation, devis, facturation électronique | — | — | — | 2 : PD ZP | 1994 | moyen | C87 |
| 1434 | Rize | Projets, tâches, temps | — | — | — | 2 : PD ZP | 1997 | moyen | C87 |
| 1435 | Veriff | Identité, sécurité | — | — | — | 2 : PD ZP | 1985 | moyen | C87 |
| 1436 | AITable.ai | Bureautique, notes, tableurs, bases | — | — | — | 2 : PD ZP | 2146 | moyen | C87 |
| 1437 | NiftyImages | Marketing, e-mailing, SMS | — | — | — | 2 : PD ZP | 2068 | moyen | C87 |
| 1438 | DropInBlog | Sites web, CMS | — | — | décl. PD 1 | 2 : PD ZP | 2106 | moyen | C87 |
| 1439 | BoldDesk | Support client | — | — | — | 2 : MK ZP | 2027 | moyen | C87 |
| 1440 | GatewayAPI SMS | Téléphonie, SMS, centre d'appels | — | — | — | 2 : MK ZP | 2041 | moyen | C88 |
| 1441 | Instabot: Chatbot Platform | Marketing, e-mailing, SMS | — | — | — | 2 : PD ZP | 2038 | moyen | C88 |
| 1442 | inwink | Événements, webinaires, billetterie | — | — | — | 2 : MK ZP | 2030 | moyen | C88 |
| 1443 | Meetime | CRM, ventes, prospection | — | — | — | 2 : MK ZP | 2047 | moyen | C88 |
| 1444 | PlatoForms | Formulaires, sondages | — | — | — | 2 : MK ZP | 2024 | moyen | C88 |
| 1445 | Anvil | Signature électronique | Basic | — | — | 2 : NG ZP | 2091 | moyen | C88 |
| 1446 | Appointedd | Agenda, rendez-vous, réservation | — | — | décl. PD 3 | 2 : PD ZP | 2084 | moyen | C88 |
| 1447 | LeadMetrics | Réseaux sociaux, publicité | — | — | — | 2 : MK ZP | 2086 | moyen | C88 |
| 1448 | Nozbe | Projets, tâches, temps | — | — | — | 2 : MK ZP | 2070 | moyen | C88 |
| 1449 | SerwerSMS | Téléphonie, SMS, centre d'appels | — | — | — | 2 : MK ZP | 2073 | moyen | C88 |
| 1450 | Toky | Téléphonie, SMS, centre d'appels | — | — | — | 2 : MK ZP | 2066 | moyen | C88 |
| 1451 | Uniqode | Commerce en ligne, caisse, places de marché | — | — | — | 2 : MK ZP | 2094 | moyen | C88 |
| 1452 | DeBounce | Marketing, e-mailing, SMS | — | — | — | 2 : MK ZP | 2107 | moyen | C88 |
| 1453 | FileInvite | Fichiers, documents, GED | — | — | — | 2 : MK ZP | 2129 | moyen | C88 |
| 1454 | FluidForms | Formulaires, sondages | — | — | — | 2 : PD ZP | 2098 | moyen | C88 |
| 1455 | Gmelius | Bureautique, notes, tableurs, bases | — | — | — | 2 : MK ZP | 2124 | moyen | C89 |
| 1456 | Maileon | Marketing, e-mailing, SMS | — | — | — | 2 : MK ZP | 2127 | moyen | C89 |
| 1457 | Olark | Support client | — | — | — | 2 : MK ZP | 2101 | moyen | C89 |
| 1458 | VideoGen | Messagerie, chat, visio | — | — | — | 2 : MK ZP | 2118 | moyen | C89 |
| 1459 | Overloop | CRM, ventes, prospection | — | — | décl. PD 13 | 2 : PD ZP | 2830 | moyen | C89 |
| 1460 | RiskAdvisor | CRM, ventes, prospection | — | — | décl. PD 2 | 2 : PD ZP | 2225 | moyen | C89 |
| 1461 | Chaport | Support client | — | — | — | 2 : PD ZP | 2143 | moyen | C89 |
| 1462 | WhatChimp | Marketing, e-mailing, SMS | — | — | — | 2 : MK ZP | 2147 | moyen | C89 |
| 1463 | SuperPhone | Téléphonie, SMS, centre d'appels | — | — | décl. PD 2 | 2 : PD ZP | 2258 | moyen | C89 |
| 1464 | Clientjoy | CRM, ventes, prospection | — | — | — | 2 : MK ZP | 2174 | moyen | C89 |
| 1465 | Flashyapp | Marketing, e-mailing, SMS | — | — | — | 2 : MK ZP | 2164 | moyen | C89 |
| 1466 | ikas | Commerce en ligne, caisse, places de marché | — | — | décl. PD 3 | 2 : PD ZP | 2173 | moyen | C89 |
| 1467 | Nicereply | Formulaires, sondages | — | — | décl. PD 7 | 2 : PD ZP | 2157 | moyen | C89 |
| 1468 | Pinpoint | Paie, RH, temps, recrutement | — | — | — | 2 : PD ZP | 2185 | moyen | C89 |
| 1469 | vPlan | Projets, tâches, temps | — | — | — | 2 : MK ZP | 2176 | moyen | C89 |
| 1470 | WANotifier | Marketing, e-mailing, SMS | — | — | — | 2 : MK ZP | 2178 | moyen | C90 |
| 1471 | MailWizz | Marketing, e-mailing, SMS | — | — | décl. PD 2 | 2 : PD ZP | 2380 | moyen | C90 |
| 1472 | HelpCrunch | Support client | — | — | décl. PD 3 | 2 : PD ZP | 2270 | moyen | C90 |
| 1473 | 7shifts | Paie, RH, temps, recrutement | — | — | — | 2 : MK ZP | 2246 | moyen | C90 |
| 1474 | Contractbook | Signature électronique | — | — | — | 2 : MK ZP | 2239 | moyen | C90 |
| 1475 | Crmble | CRM, ventes, prospection | — | — | — | 2 : MK ZP | 2229 | moyen | C90 |
| 1476 | Dubb | CRM, ventes, prospection | — | — | — | 2 : MK ZP | 2249 | moyen | C90 |
| 1477 | Gallabox | Marketing, e-mailing, SMS | — | — | — | 2 : MK ZP | 2202 | moyen | C90 |
| 1478 | Membrain | CRM, ventes, prospection | — | — | — | 2 : MK ZP | 2213 | moyen | C90 |
| 1479 | SimplyMeet.me | Agenda, rendez-vous, réservation | — | — | — | 2 : MK ZP | 2204 | moyen | C90 |
| 1480 | Yay! Forms | Formulaires, sondages | — | — | — | 2 : MK ZP | 2254 | moyen | C90 |
| 1481 | Outscraper | Bureautique, notes, tableurs, bases | — | — | décl. PD 1 | 2 : PD ZP | 2324 | moyen | C90 |
| 1482 | Iterate | Formulaires, sondages | — | — | décl. PD 2 | 2 : PD ZP | 2288 | moyen | C90 |
| 1483 | Mamo Business | Paiement, encaissement | — | — | décl. PD 2 | 2 : PD ZP | 2272 | moyen | C90 |
| 1484 | 800.com | Téléphonie, SMS, centre d'appels | — | — | — | 2 : MK ZP | 2287 | moyen | C90 |
| 1485 | Digital Influencers | Messagerie, chat, visio | — | — | — | 2 : MK ZP | 2286 | moyen | C91 |
| 1486 | Jiminny | Messagerie, chat, visio | clé/jeton | — | — | 2 : NG ZP | 2274 | moyen | C91 |
| 1487 | LiveWebinar | Messagerie, chat, visio | — | — | — | 2 : MK ZP | 2263 | moyen | C91 |
| 1488 | Partnero | Marketing, e-mailing, SMS | — | — | — | 2 : MK ZP | 2271 | moyen | C91 |
| 1489 | TRAFFIT | Paie, RH, temps, recrutement | — | — | — | 2 : PD ZP | 2268 | moyen | C91 |
| 1490 | Esendex | Téléphonie, SMS, centre d'appels | — | — | décl. PD 1 | 2 : PD ZP | 2375 | moyen | C91 |
| 1491 | CleverTap | Marketing, e-mailing, SMS | — | — | — | 2 : PD ZP | 2501 | moyen | C91 |
| 1492 | Quill Forms | Formulaires, sondages | — | — | — | 2 : MK ZP | 2323 | moyen | C91 |
| 1493 | Swipe One | CRM, ventes, prospection | — | — | — | 2 : MK ZP | 2322 | moyen | C91 |
| 1494 | Noticeable | Projets, tâches, temps | — | — | décl. PD 5 | 2 : PD ZP | 2526 | moyen | C91 |
| 1495 | HelpSpot | Support client | — | — | décl. PD 2 | 2 : PD ZP | 2705 | moyen | C91 |
| 1496 | Workamajig | Projets, tâches, temps | — | — | décl. PD 3 | 2 : PD ZP | 2495 | moyen | C91 |
| 1497 | Verifalia | Marketing, e-mailing, SMS | — | — | — | 2 : PD ZP | 2463 | moyen | C91 |
| 1498 | Byteplant Phone Validator | CRM, ventes, prospection | — | — | — | 2 : MK ZP | 2383 | moyen | C91 |
| 1499 | Fliki | Messagerie, chat, visio | — | — | — | 2 : MK ZP | 2364 | moyen | C91 |
| 1500 | Manifestly Checklists | Projets, tâches, temps | — | — | — | 2 : PD ZP | 2363 | moyen | C92 |
| 1501 | ManyContacts | CRM, ventes, prospection | — | — | — | 2 : MK ZP | 2389 | moyen | C92 |
| 1502 | Qobrix | CRM, ventes, prospection | — | — | — | 2 : MK ZP | 2374 | moyen | C92 |
| 1503 | TidyHQ | CRM, ventes, prospection | — | — | — | 2 : PD ZP | 2393 | moyen | C92 |
| 1504 | Ziflow | Fichiers, documents, GED | — | — | — | 2 : MK ZP | 2398 | moyen | C92 |
| 1505 | airfocus | Projets, tâches, temps | — | — | décl. PD 3 | 2 : PD ZP | 2570 | moyen | C92 |
| 1506 | Swell | CRM, ventes, prospection | — | — | — | 2 : PD ZP | 2589 | moyen | C92 |
| 1507 | Auphonic | Messagerie, chat, visio | — | — | — | 2 : MK ZP | 2424 | moyen | C92 |
| 1508 | Builderall Mailingboss | Marketing, e-mailing, SMS | — | — | — | 2 : PD ZP | 2422 | moyen | C92 |
| 1509 | Clickatell | Téléphonie, SMS, centre d'appels | — | — | — | 2 : MK ZP | 2416 | moyen | C92 |
| 1510 | Clust | Fichiers, documents, GED | — | — | — | 2 : MK ZP | 2432 | moyen | C92 |
| 1511 | WHMCS | CRM, ventes, prospection | — | — | — | 2 : MK ZP | 2451 | moyen | C92 |
| 1512 | Trestle | Téléphonie, SMS, centre d'appels | — | — | — | 2 : PD ZP | 2597 | moyen | C92 |
| 1513 | Moaform | Formulaires, sondages | — | — | décl. PD 1 | 2 : PD ZP | 2465 | moyen | C92 |
| 1514 | Smstools | Téléphonie, SMS, centre d'appels | — | — | décl. PD 1 | 2 : PD ZP | 2721 | moyen | C92 |
| 1515 | Reform | Formulaires, sondages | — | — | — | 2 : PD ZP | 2581 | moyen | C93 |
| 1516 | Apex27 | CRM, ventes, prospection | — | — | — | 2 : PD ZP | 2528 | moyen | C93 |
| 1517 | Byteplant Address Validator | Commerce en ligne, caisse, places de marché | — | — | — | 2 : MK ZP | 2468 | moyen | C93 |
| 1518 | Convo | Bureautique, notes, tableurs, bases | — | — | — | 2 : MK ZP | 2524 | moyen | C93 |
| 1519 | EnforcedFlow | Marketing, e-mailing, SMS | — | — | — | 2 : MK ZP | 2537 | moyen | C93 |
| 1520 | Fax Plus | Téléphonie, SMS, centre d'appels | — | — | — | 2 : MK ZP | 2498 | moyen | C93 |
| 1521 | Filestage | ERP, gestion commerciale | — | — | — | 2 : MK ZP | 2504 | moyen | C93 |
| 1522 | FreeScout | Support client | — | — | — | 2 : MK ZP | 2482 | moyen | C93 |
| 1523 | Gather | Messagerie, chat, visio | — | — | — | 2 : PD ZP | 2536 | moyen | C93 |
| 1524 | HireTrack NX | CRM, ventes, prospection | — | — | — | 2 : MK ZP | 2478 | moyen | C93 |
| 1525 | Notifications for Mercado Pago | Messagerie, chat, visio | — | — | — | 2 : MK ZP | 2477 | moyen | C93 |
| 1526 | SHOPLINE | Commerce en ligne, caisse, places de marché | OAuth2 / clé/jeton | — | — | 2 : NG ZP | 2506 | moyen | C93 |
| 1527 | Firmao | CRM, ventes, prospection | — | — | décl. PD 3 | 2 : PD ZP | 2678 | moyen | C93 |
| 1528 | KickoffLabs | Formulaires, sondages | — | — | — | 2 : PD ZP | 2658 | moyen | C93 |
| 1529 | Cloud BOT | ERP, gestion commerciale | — | — | — | 2 : MK ZP | 2601 | moyen | C93 |
| 1530 | e-Boekhouden.nl | Comptabilité, trésorerie, dépenses | — | — | — | 2 : MK ZP | 2542 | moyen | C94 |
| 1531 | Formlets | Formulaires, sondages | — | — | — | 2 : MK ZP | 2575 | moyen | C94 |
| 1532 | Listrak | CRM, ventes, prospection | OAuth2 client_credentials | — | — | 2 : NG ZP | 2567 | moyen | C94 |
| 1533 | Mindee OCR | Comptabilité, trésorerie, dépenses | — | — | — | 2 : MK ZP | 2566 | moyen | C94 |
| 1534 | MyTime | CRM, ventes, prospection | — | — | — | 2 : MK ZP | 2545 | moyen | C94 |
| 1535 | Occasion | Agenda, rendez-vous, réservation | — | — | — | 2 : PD ZP | 2578 | moyen | C94 |
| 1536 | SUMIT | Projets, tâches, temps | — | — | — | 2 : MK ZP | 2579 | moyen | C94 |
| 1537 | Mojo Helpdesk | Support client | — | — | décl. PD 4 | 2 : PD ZP | 2673 | moyen | C94 |
| 1538 | ProcessPlan | Projets, tâches, temps | — | — | décl. PD 1 | 2 : PD ZP | 2706 | moyen | C94 |
| 1539 | EditionGuard | Commerce en ligne, caisse, places de marché | clé/jeton | — | — | 2 : AP ZP | 2651 | moyen | C94 |
| 1540 | GetMyInvoices | Comptabilité, trésorerie, dépenses | — | — | — | 2 : MK ZP | 2615 | moyen | C94 |
| 1541 | Inbox | Messagerie, chat, visio | Basic | — | décl. AP 6 | 2 : AP ZP | 2629 | moyen | C94 |
| 1542 | Ometria | Marketing, e-mailing, SMS | — | — | — | 2 : PD ZP | 2660 | moyen | C94 |
| 1543 | Pleo | Comptabilité, trésorerie, dépenses | OAuth2 / clé/jeton | — | — | 2 : NG ZP | 2634 | moyen | C94 |
| 1544 | Valuecase | Bureautique, notes, tableurs, bases | — | — | — | 2 : MK ZP | 2640 | moyen | C94 |
| 1545 | Print Autopilot | Transport, expédition, flotte | — | — | — | 2 : PD ZP | 2686 | moyen | C95 |
| 1546 | SurveyCTO | Formulaires, sondages | — | — | décl. PD 1 | 2 : PD ZP | 2694 | moyen | C95 |
| 1547 | Chargeblast | Paiement, encaissement | — | — | décl. PD 1 | 2 : PD ZP | 2669 | moyen | C95 |
| 1548 | Dash | Fichiers, documents, GED | OAuth2 | — | — | 2 : NG ZP | 2696 | moyen | C95 |
| 1549 | Joblogic | CRM, ventes, prospection | — | — | — | 2 : MK ZP | 2675 | moyen | C95 |
| 1550 | Kayako | Support client | — | — | — | 2 : MK ZP | 2691 | moyen | C95 |
| 1551 | Quizell | Commerce en ligne, caisse, places de marché | clé/jeton | — | — | 2 : AP ZP | 2716 | moyen | C95 |
| 1552 | Papersign | Signature électronique | — | — | décl. PD 3 | 2 : PD ZP | 2922 | moyen | C95 |
| 1553 | allmysms | Téléphonie, SMS, centre d'appels | — | — | — | 2 : MK ZP | 2755 | moyen | C95 |
| 1554 | Amplifier | Commerce en ligne, caisse, places de marché | — | — | — | 2 : PD ZP | 2798 | moyen | C95 |
| 1555 | CalendarLink | Agenda, rendez-vous, réservation | — | — | — | 2 : MK ZP | 2726 | moyen | C95 |
| 1556 | CallHub | Téléphonie, SMS, centre d'appels | — | — | décl. PD 1 | 2 : PD ZP | 2778 | moyen | C95 |
| 1557 | EventSquare | Commerce en ligne, caisse, places de marché | — | — | — | 2 : MK ZP | 2742 | moyen | C95 |
| 1558 | Let's Calendar | Messagerie, chat, visio | personnalisée | — | décl. AP 1 | 2 : AP ZP | 2737 | moyen | C95 |
| 1559 | Magentrix | CRM, ventes, prospection | — | — | — | 2 : MK ZP | 2799 | moyen | C95 |
| 1560 | PlanOK GCI | CRM, ventes, prospection | — | — | — | 2 : MK ZP | 2782 | moyen | C96 |
| 1561 | Spoke Phone | Téléphonie, SMS, centre d'appels | — | — | — | 2 : PD ZP | 2740 | moyen | C96 |
| 1562 | Cliento | Agenda, rendez-vous, réservation | — | — | — | 2 : PD ZP | 2987 | moyen | C96 |
| 1563 | Craftboxx | Bureautique, notes, tableurs, bases | — | — | décl. PD 3 | 2 : PD ZP | 2934 | moyen | C96 |
| 1564 | DropFunnels | Sites web, CMS | — | — | — | 2 : MK ZP | 2842 | moyen | C96 |
| 1565 | Formdesk | Formulaires, sondages | — | — | — | 2 : PD ZP | 2861 | moyen | C96 |
| 1566 | Netgsm | Téléphonie, SMS, centre d'appels | — | — | — | 2 : MK ZP | 2867 | moyen | C96 |
| 1567 | Notify | Messagerie, chat, visio | — | — | — | 2 : MK ZP | 2833 | moyen | C96 |
| 1568 | Prospero | Facturation, devis, facturation électronique | — | — | — | 2 : MK ZP | 2838 | moyen | C96 |
| 1569 | Pulseem | Marketing, e-mailing, SMS | — | — | — | 2 : MK ZP | 2822 | moyen | C96 |
| 1570 | SMS.dk | Téléphonie, SMS, centre d'appels | — | — | — | 2 : MK ZP | 2890 | moyen | C96 |
| 1571 | smsmode | Téléphonie, SMS, centre d'appels | clé/jeton | — | — | 2 : AP ZP | 2884 | moyen | lot P12 livré (smsmode : 29 opérations) |
| 1572 | Truss | Fichiers, documents, GED | — | — | — | 2 : PD ZP | 2901 | moyen | C96 |
| 1573 | Fullstory | Analytique, BI | — | — | décl. PD 5 | 2 : PD ZP | 2919 | moyen | C96 |
| 1574 | Vida | Téléphonie, SMS, centre d'appels | — | — | décl. PD 2 | 2 : PD ZP | 2932 | moyen | C96 |
| 1575 | BrandMentions | Marketing, e-mailing, SMS | — | — | — | 2 : PD ZP | 2912 | moyen | C97 |
| 1576 | Formitable | CRM, ventes, prospection | clé/jeton | — | décl. AP 16 | 2 : AP ZP | 2924 | moyen | C97 |
| 1577 | Parallel | Formulaires, sondages | clé/jeton | — | — | 2 : AP ZP | 2925 | moyen | C97 |
| 1578 | Pembee | Agenda, rendez-vous, réservation | — | — | — | 2 : PD ZP | 2930 | moyen | C97 |
| 1579 | Salescaptain | CRM, ventes, prospection | clé/jeton | — | — | 2 : NG ZP | 2994 | moyen | C97 |
| 1580 | SmartReach | Marketing, e-mailing, SMS | — | — | — | 2 : PD ZP | 2928 | moyen | C97 |
| 1581 | Stylish Cost Calculator | Sites web, CMS | — | — | — | 2 : MK ZP | 2947 | moyen | C97 |
| 1582 | Tanda | Paie, RH, temps, recrutement | — | — | — | 2 : MK ZP | 2966 | moyen | C97 |
| 1583 | Picqer (debesis) | Commerce en ligne, caisse, places de marché | — | — | décl. PD 1 | 2 : MK PD |  | moyen | C97 |
| 1584 | connectwise-psa | Support client | Basic | — | décl. PD 3 ; webhooks (NG) | 2 : NG PD |  | moyen | C97 |
| 1585 | ramp | Banque, agrégation bancaire | OAuth2 | — | décl. PD 3 | 2 : NG PD |  | moyen | C97 |
| 1586 | rydoo | Comptabilité, trésorerie, dépenses | OAuth2 client_credentials | — | — | 2 : NG PD |  | moyen | C97 |
| 1587 | snipe-it | Bureautique, notes, tableurs, bases | clé/jeton | — | — | 2 : NG PD |  | moyen | C97 |
| 1588 | amara | Messagerie, chat, visio | clé/jeton | — | décl. PD 6 | 2 : NG PD |  | moyen | C97 |
| 1589 | fireflies | Messagerie, chat, visio | clé/jeton | — | décl. PD 1 | 2 : NG PD |  | moyen | C97 |
| 1590 | LinkupAPI | CRM, ventes, prospection | clé/jeton | — | décl. AP 2 | 2 : AP PD |  | moyen | C98 |
| 1591 | bol-com | Commerce en ligne, caisse, places de marché | OAuth2 client_credentials | — | — | 2 : NG PD |  | moyen | C98 |
| 1592 | Rendex | Fichiers, documents, GED | clé/jeton | — | décl. AP 1, PD 1 | 2 : AP PD |  | moyen | C98 |
| 1593 | WhoisFreaks | Analytique, BI | — | — | — | 2 : MK PD |  | moyen | C98 |
| 1594 | Freshchat | Messagerie, chat, visio | — | — | décl. PD 2 | 2 : MK PD |  | moyen | C98 |
| 1595 | hex | Analytique, BI | OAuth2 / clé/jeton | — | — | 2 : NG PD |  | moyen | C98 |
| 1596 | sevDesk | Commerce en ligne, caisse, places de marché | — | — | décl. PD 3 | 2 : MK PD |  | moyen | C98 |
| 1597 | shopware | Commerce en ligne, caisse, places de marché | OAuth2 client_credentials | — | — | 2 : NG PD |  | moyen | C98 |
| 1598 | AmeriCommerce | Commerce en ligne, caisse, places de marché | — | — | décl. PD 3 | 2 : MK PD |  | moyen | C98 |
| 1599 | OnlineCheckWriter | Commerce en ligne, caisse, places de marché | — | — | — | 2 : MK PD |  | moyen | C98 |
| 1600 | slab | Bureautique, notes, tableurs, bases | clé/jeton | — | — | 2 : NG PD |  | moyen | C98 |
| 1601 | Bonusly | Paie, RH, temps, recrutement | — | — | — | 2 : MK PD |  | moyen | C98 |
| 1602 | smugmug | Fichiers, documents, GED | OAuth1 | — | — | 2 : NG PD |  | moyen | C98 |
| 1603 | loops-so | Messagerie, chat, visio | clé/jeton | — | — | 2 : NG PD |  | moyen | C98 |
| 1604 | QR Api | Marketing, e-mailing, SMS | — | — | — | 2 : MK PD |  | moyen | C98 |
| 1605 | Redmine | Bureautique, notes, tableurs, bases | — | — | décl. PD 2 | 2 : MK PD |  | moyen | C99 |
| 1606 | Xquik | Analytique, BI | clé/jeton | — | — | 2 : AP PD |  | moyen | C99 |
| 1607 | agiled | Facturation, devis, facturation électronique | clé/jeton | — | décl. PD 3 | 2 : NG PD |  | moyen | C99 |
| 1608 | contentstack | Sites web, CMS | OAuth2 | — | décl. PD 3 | 2 : NG PD |  | moyen | C99 |
| 1609 | DataForB2B | CRM, ventes, prospection | clé/jeton | — | — | 2 : AP PD |  | moyen | C99 |
| 1610 | Freshmarketer | Marketing, e-mailing, SMS | — | — | décl. PD 2 | 2 : MK PD |  | moyen | C99 |
| 1611 | Fynk | Fichiers, documents, GED | — | — | — | 2 : MK PD |  | moyen | C99 |
| 1612 | klazify | Analytique, BI | clé/jeton | — | — | 2 : NG PD |  | moyen | C99 |
| 1613 | langfuse | Analytique, BI | Basic | — | décl. PD 2 | 2 : NG PD |  | moyen | C99 |
| 1614 | Payrexx | Commerce en ligne, caisse, places de marché | — | — | — | 2 : MK PD |  | moyen | C99 |
| 1615 | Ultramsg | Messagerie, chat, visio | — | — | — | 2 : MK PD |  | moyen | C99 |
| 1616 | WICS | ERP, gestion commerciale | — | — | — | 2 : MK PD |  | moyen | C99 |
| 1617 | Zixflow | CRM, ventes, prospection | — | — | — | 2 : MK PD |  | moyen | C99 |
| 1618 | Blogger | Sites web, CMS | — | — | — | 2 : MK PD |  | moyen | C99 |
| 1619 | commerce-tools | Commerce en ligne, caisse, places de marché | OAuth2 client_credentials | — | — | 2 : NG PD |  | moyen | C99 |
| 1620 | Insighto.ai | Messagerie, chat, visio | clé/jeton | — | décl. AP 3, PD 1 | 2 : AP PD |  | moyen | C100 |
| 1621 | Klipy | Fichiers, documents, GED | clé/jeton | — | — | 2 : AP PD |  | moyen | C100 |
| 1622 | Merge | CRM, ventes, prospection | — | — | — | 2 : MK PD |  | moyen | C100 |
| 1623 | Nexweave | Marketing, e-mailing, SMS | — | — | — | 2 : MK PD |  | moyen | C100 |
| 1624 | PicDefense | Analytique, BI | — | — | — | 2 : MK PD |  | moyen | C100 |
| 1625 | The Official Board | Analytique, BI | — | — | — | 2 : MK PD |  | moyen | C100 |
| 1626 | Barcode Lookup | Commerce en ligne, caisse, places de marché | clé/jeton | — | — | 2 : AP PD |  | moyen | C100 |
| 1627 | Baremetrics | Commerce en ligne, caisse, places de marché | OAuth2 / clé/jeton | — | — | 2 : AP PD |  | moyen | C100 |
| 1628 | Blotato | Marketing, e-mailing, SMS | — | — | — | 2 : MK PD |  | moyen | C100 |
| 1629 | Botcake | Messagerie, chat, visio | — | — | — | 2 : MK PD |  | moyen | C100 |
| 1630 | chattermill | Support client | clé/jeton | — | décl. PD 1 | 2 : NG PD |  | moyen | C100 |
| 1631 | clicksend | Messagerie, chat, visio | Basic | [APIs.guru : clicksend.com](https://api.apis.guru/v2/specs/clicksend.com/1.0.0/openapi.json) | décl. PD 3 | 2 : NG PD |  | moyen | C100 |
| 1632 | ClickTime | Bureautique, notes, tableurs, bases | — | — | — | 2 : MK PD |  | moyen | C100 |
| 1633 | CompanyHub | CRM, ventes, prospection | — | — | décl. PD 3 | 2 : MK PD |  | moyen | C100 |
| 1634 | craftmypdf | Bureautique, notes, tableurs, bases | clé/jeton | — | — | 2 : NG PD |  | moyen | C100 |
| 1635 | doppler-marketing-automation | Marketing, e-mailing, SMS | clé/jeton | — | — | 2 : NG PD |  | moyen | C101 |
| 1636 | DotSimple | Marketing, e-mailing, SMS | — | — | décl. PD 3 | 2 : MK PD |  | moyen | C101 |
| 1637 | elevio | Support client | clé/jeton | — | décl. PD 2 | 2 : NG PD |  | moyen | C101 |
| 1638 | elorus | Comptabilité, trésorerie, dépenses | clé/jeton | — | — | 2 : NG PD |  | moyen | C101 |
| 1639 | Engage | Marketing, e-mailing, SMS | — | — | — | 2 : MK PD |  | moyen | C101 |
| 1640 | filepost | Fichiers, documents, GED | clé/jeton | — | — | 2 : NG PD |  | moyen | C101 |
| 1641 | Frame | Marketing, e-mailing, SMS | clé/jeton | — | décl. AP 3, PD 4 | 2 : AP PD |  | moyen | C101 |
| 1642 | gtmetrix | Analytique, BI | Basic | — | décl. PD 1 | 2 : NG PD |  | moyen | C101 |
| 1643 | Heyy | Messagerie, chat, visio | — | — | décl. PD 1 | 2 : MK PD |  | moyen | C101 |
| 1644 | Letmepost | Marketing, e-mailing, SMS | personnalisée | — | décl. AP 2, PD 1 | 2 : AP PD |  | moyen | C101 |
| 1645 | listmonk | Marketing, e-mailing, SMS | Basic | — | décl. PD 1 | 2 : NG PD |  | moyen | C101 |
| 1646 | MailBluster | Marketing, e-mailing, SMS | — | — | décl. PD 2 | 2 : MK PD |  | moyen | C101 |
| 1647 | Mumble | Messagerie, chat, visio | — | — | — | 2 : MK PD |  | moyen | C101 |
| 1648 | onelogin | Identité, sécurité | OAuth2 client_credentials | — | décl. PD 3 | 2 : NG PD |  | moyen | C101 |
| 1649 | Orbit | Marketing, e-mailing, SMS | — | — | — | 2 : MK PD |  | moyen | C101 |
| 1650 | Orshot | Fichiers, documents, GED | — | — | — | 2 : MK PD |  | moyen | C102 |
| 1651 | Papyrs | Bureautique, notes, tableurs, bases | — | — | — | 2 : MK PD |  | moyen | C102 |
| 1652 | Post Grid | Messagerie, chat, visio | — | — | — | 2 : MK PD |  | moyen | C102 |
| 1653 | Printify | ERP, gestion commerciale | — | — | décl. PD 1 | 2 : MK PD |  | moyen | C102 |
| 1654 | Remote Retrieval | ERP, gestion commerciale | — | — | — | 2 : MK PD |  | moyen | C102 |
| 1655 | RichPanel | Support client | — | — | décl. PD 2 | 2 : MK PD |  | moyen | C102 |
| 1656 | sendSMS | Marketing, e-mailing, SMS | — | — | — | 2 : MK PD |  | moyen | C102 |
| 1657 | TemplateDocs | Fichiers, documents, GED | — | — | — | 2 : MK PD |  | moyen | C102 |
| 1658 | wakatime | Analytique, BI | OAuth2 | — | décl. PD 3 | 2 : NG PD |  | moyen | C102 |
| 1659 | adrapid | Marketing, e-mailing, SMS | clé/jeton | — | décl. PD 1 | 2 : NG PD |  | moyen | C102 |
| 1660 | AfterShip | ERP, gestion commerciale | — | — | décl. PD 1 | 2 : MK PD |  | moyen | C102 |
| 1661 | algodocs | Bureautique, notes, tableurs, bases | clé/jeton | — | décl. PD 2 | 2 : NG PD |  | moyen | C102 |
| 1662 | asin-data-api | Commerce en ligne, caisse, places de marché | clé/jeton | — | — | 2 : NG PD |  | moyen | C102 |
| 1663 | ayrshare | Réseaux sociaux, publicité | clé/jeton | — | — | 2 : NG PD |  | moyen | C102 |
| 1664 | beaconchain | Analytique, BI | clé/jeton | — | — | 2 : NG PD |  | moyen | C102 |
| 1665 | campayn | Marketing, e-mailing, SMS | clé/jeton | — | décl. PD 2 | 2 : NG PD |  | moyen | C103 |
| 1666 | cincopa | Messagerie, chat, visio | clé/jeton | — | décl. PD 2 | 2 : NG PD |  | moyen | C103 |
| 1667 | CommPeak | Messagerie, chat, visio | — | — | — | 2 : MK PD |  | moyen | C103 |
| 1668 | dailybot | Messagerie, chat, visio | clé/jeton | — | décl. PD 3 | 2 : NG PD |  | moyen | C103 |
| 1669 | Decision Journal | Bureautique, notes, tableurs, bases | — | — | décl. PD 1 | 2 : MK PD |  | moyen | C103 |
| 1670 | DocuMerge | Fichiers, documents, GED | clé/jeton | — | décl. AP 2, PD 2 | 2 : AP PD |  | moyen | C103 |
| 1671 | Fakturoid | Commerce en ligne, caisse, places de marché | — | — | décl. PD 3 | 2 : MK PD |  | moyen | C103 |
| 1672 | finnhub | Analytique, BI | clé/jeton | — | — | 2 : NG PD |  | moyen | C103 |
| 1673 | Flutterwave | Commerce en ligne, caisse, places de marché | — | — | décl. PD 3 | 2 : MK PD |  | moyen | C103 |
| 1674 | GPT-trainer | Messagerie, chat, visio | — | — | — | 2 : MK PD |  | moyen | C103 |
| 1675 | Habitica | Bureautique, notes, tableurs, bases | — | — | — | 2 : MK PD |  | moyen | C103 |
| 1676 | KiyOh | Support client | — | — | — | 2 : MK PD |  | moyen | C103 |
| 1677 | NewsMAN | Marketing, e-mailing, SMS | — | — | — | 2 : MK PD |  | moyen | C103 |
| 1678 | Néctar CRM | CRM, ventes, prospection | — | — | — | 2 : MK PD |  | moyen | C103 |
| 1679 | Omise | Commerce en ligne, caisse, places de marché | — | — | décl. PD 2 | 2 : MK PD |  | moyen | C103 |
| 1680 | PDF Munk | Fichiers, documents, GED | — | — | — | 2 : MK PD |  | moyen | C104 |
| 1681 | PHP Point of Sale | CRM, ventes, prospection | — | — | — | 2 : MK PD |  | moyen | C104 |
| 1682 | plain | Support client | clé/jeton | — | décl. PD 11 | 2 : NG PD |  | moyen | C104 |
| 1683 | Pointagram | Marketing, e-mailing, SMS | — | — | — | 2 : MK PD |  | moyen | C104 |
| 1684 | PolyDoc | Fichiers, documents, GED | personnalisée | — | — | 2 : AP PD |  | moyen | C104 |
| 1685 | Snipcart | Commerce en ligne, caisse, places de marché | — | — | — | 2 : MK PD |  | moyen | C104 |
| 1686 | Surveybot | Formulaires, sondages | — | — | décl. PD 1 | 2 : MK PD |  | moyen | C104 |
| 1687 | TMetric | Bureautique, notes, tableurs, bases | — | — | décl. PD 1 | 2 : MK PD |  | moyen | C104 |
| 1688 | Trint | Fichiers, documents, GED | — | — | décl. PD 3 | 2 : MK PD |  | moyen | C104 |
| 1689 | V7 Go | Fichiers, documents, GED | — | — | décl. PD 3 | 2 : MK PD |  | moyen | C104 |
| 1690 | wordpress-com | Sites web, CMS | OAuth2 | — | décl. PD 3 | 2 : NG PD |  | moyen | C104 |
| 1691 | Yelp | Marketing, e-mailing, SMS | — | — | — | 2 : MK PD |  | moyen | C104 |
| 1692 | adyntel | Marketing, e-mailing, SMS | clé/jeton | — | — | 2 : NG PD |  | moyen | C104 |
| 1693 | agility-cms | Sites web, CMS | clé/jeton | — | — | 2 : NG PD |  | moyen | C104 |
| 1694 | Beebole | Paie, RH, temps, recrutement | clé/jeton | — | — | 2 : AP PD |  | moyen | C104 |
| 1695 | builtwith | CRM, ventes, prospection | clé/jeton | — | — | 2 : NG PD |  | moyen | C105 |
| 1696 | chaser | Comptabilité, trésorerie, dépenses | Basic | — | — | 2 : NG PD |  | moyen | C105 |
| 1697 | Chatforma | Messagerie, chat, visio | — | — | décl. PD 1 | 2 : MK PD |  | moyen | C105 |
| 1698 | ChatPDF | Fichiers, documents, GED | — | — | — | 2 : MK PD |  | moyen | C105 |
| 1699 | countdown-api | Commerce en ligne, caisse, places de marché | clé/jeton | — | — | 2 : NG PD |  | moyen | C105 |
| 1700 | CrowdPower | Marketing, e-mailing, SMS | — | — | — | 2 : MK PD |  | moyen | C105 |
| 1701 | currencyscoop | Paiement, encaissement | clé/jeton | — | décl. PD 1 | 2 : NG PD |  | moyen | C105 |
| 1702 | desktime | Paie, RH, temps, recrutement | clé/jeton | — | — | 2 : NG PD |  | moyen | C105 |
| 1703 | discogs | Commerce en ligne, caisse, places de marché | OAuth1 / clé/jeton | — | décl. PD 2 | 2 : NG PD |  | moyen | C105 |
| 1704 | dock-certs | Identité, sécurité | clé/jeton | — | décl. PD 1 | 2 : NG PD |  | moyen | C105 |
| 1705 | Dynalist | Bureautique, notes, tableurs, bases | — | — | — | 2 : MK PD |  | moyen | C105 |
| 1706 | envoy | Bureautique, notes, tableurs, bases | OAuth2 | — | décl. PD 2 | 2 : NG PD |  | moyen | C105 |
| 1707 | fidel-api | Paiement, encaissement | clé/jeton | — | décl. PD 2 | 2 : NG PD |  | moyen | C105 |
| 1708 | GetProspect | CRM, ventes, prospection | — | — | décl. PD 2 | 2 : MK PD |  | moyen | C105 |
| 1709 | Interseller | Paie, RH, temps, recrutement | — | — | décl. PD 2 | 2 : MK PD |  | moyen | C105 |
| 1710 | Letterdrop | Marketing, e-mailing, SMS | — | — | décl. PD 2 | 2 : MK PD |  | moyen | C106 |
| 1711 | Loopify | Marketing, e-mailing, SMS | — | — | — | 2 : MK PD |  | moyen | C106 |
| 1712 | MonkeyLearn | Analytique, BI | — | — | — | 2 : MK PD |  | moyen | C106 |
| 1713 | namely | Paie, RH, temps, recrutement | OAuth2 / clé/jeton | — | décl. PD 2 | 2 : NG PD |  | moyen | C106 |
| 1714 | PDF-app.net | Fichiers, documents, GED | — | — | — | 2 : MK PD |  | moyen | C106 |
| 1715 | PersistIQ | Marketing, e-mailing, SMS | — | — | décl. PD 1 | 2 : MK PD |  | moyen | C106 |
| 1716 | polygon | Banque, agrégation bancaire | clé/jeton | — | décl. PD 3 | 2 : NG PD |  | moyen | C106 |
| 1717 | Poof | Commerce en ligne, caisse, places de marché | — | — | décl. PD 1 | 2 : MK PD |  | moyen | C106 |
| 1718 | Proofly | Marketing, e-mailing, SMS | — | — | décl. PD 1 | 2 : MK PD |  | moyen | C106 |
| 1719 | Proxycurl | CRM, ventes, prospection | clé/jeton | — | — | 2 : AP PD |  | moyen | C106 |
| 1720 | RepliQ | Marketing, e-mailing, SMS | — | — | — | 2 : MK PD |  | moyen | C106 |
| 1721 | sanity | Sites web, CMS | OAuth2 | — | décl. PD 1 | 2 : NG PD |  | moyen | C106 |
| 1722 | Shipcloud | ERP, gestion commerciale | — | — | décl. PD 1 | 2 : MK PD |  | moyen | C106 |
| 1723 | Shiphero | ERP, gestion commerciale | — | — | décl. PD 3 | 2 : MK PD |  | moyen | C106 |
| 1724 | spotlightr | Messagerie, chat, visio | clé/jeton | — | décl. PD 1 | 2 : NG PD |  | moyen | C106 |
| 1725 | Status Hero | Bureautique, notes, tableurs, bases | — | — | décl. PD 3 | 2 : MK PD |  | moyen | C107 |
| 1726 | TinyPNG | Marketing, e-mailing, SMS | — | — | — | 2 : MK PD |  | moyen | C107 |
| 1727 | tinyurl | Marketing, e-mailing, SMS | clé/jeton | — | décl. PD 1 | 2 : NG PD |  | moyen | C107 |
| 1728 | Unsplash | Fichiers, documents, GED | — | — | — | 2 : MK PD |  | moyen | C107 |
| 1729 | VivoMeetings | Messagerie, chat, visio | — | — | décl. PD 1 | 2 : MK PD |  | moyen | C107 |
| 1730 | Voluum | Marketing, e-mailing, SMS | — | — | décl. PD 2 | 2 : MK PD |  | moyen | C107 |
| 1731 | Workiom | Bureautique, notes, tableurs, bases | — | — | décl. PD 2 | 2 : MK PD |  | moyen | C107 |
| 1732 | xendit | Paiement, encaissement | Basic | — | décl. PD 1 | 2 : NG PD |  | moyen | C107 |
| 1733 | Z-API | Messagerie, chat, visio | — | — | — | 2 : MK PD |  | moyen | C107 |
| 1734 | Zamzar | Fichiers, documents, GED | — | — | décl. PD 3 | 2 : MK PD |  | moyen | C107 |
| 1735 | Zenventory | ERP, gestion commerciale | — | — | décl. PD 3 | 2 : MK PD |  | moyen | C107 |
| 1736 | Flowlu | CRM, ventes, prospection | personnalisée | — | décl. AP 4 | 2 : AP MK |  | moyen | C107 |
| 1737 | Reoon Email Verifier | Messagerie, chat, visio | clé/jeton | — | — | 2 : AP MK |  | moyen | C107 |
| 1738 | btcpay-server | Paiement, encaissement | clé/jeton | — | — | 2 : NG PD |  | moyen | C107 |
| 1739 | callerapi | Messagerie, chat, visio | clé/jeton | — | — | 2 : NG PD |  | moyen | C107 |
| 1740 | ChatBot | Messagerie, chat, visio | — | — | décl. PD 1 | 2 : MK PD |  | moyen | C108 |
| 1741 | Coinbase | Commerce en ligne, caisse, places de marché | — | — | décl. PD 1 | 2 : MK PD |  | moyen | C108 |
| 1742 | daffy | Paiement, encaissement | OAuth2 | — | décl. PD 1 | 2 : NG PD |  | moyen | C108 |
| 1743 | docmosis | Bureautique, notes, tableurs, bases | clé/jeton | — | — | 2 : NG PD |  | moyen | C108 |
| 1744 | docsumo | Bureautique, notes, tableurs, bases | clé/jeton | — | décl. PD 1 | 2 : NG PD |  | moyen | C108 |
| 1745 | docupost | Messagerie, chat, visio | clé/jeton | — | — | 2 : NG PD |  | moyen | C108 |
| 1746 | dynapictures | Marketing, e-mailing, SMS | clé/jeton | — | décl. PD 1 | 2 : NG PD |  | moyen | C108 |
| 1747 | Expedy | Fichiers, documents, GED | — | — | — | 2 : MK PD |  | moyen | C108 |
| 1748 | faktoora | Facturation, devis, facturation électronique | clé/jeton | — | — | 2 : NG PD |  | moyen | C108 |
| 1749 | feedbin | Bureautique, notes, tableurs, bases | Basic | — | décl. PD 3 | 2 : NG PD |  | moyen | C108 |
| 1750 | flexisign | Juridique | clé/jeton | — | — | 2 : NG PD |  | moyen | C108 |
| 1751 | Foursquare | Voyage, mobilité | — | — | décl. PD 2 | 2 : MK PD |  | moyen | C108 |
| 1752 | IFTTT | ERP, gestion commerciale | — | — | — | 2 : MK PD |  | moyen | C108 |
| 1753 | Joomla | Sites web, CMS | — | — | — | 2 : MK PD |  | moyen | C108 |
| 1754 | JW Player | Marketing, e-mailing, SMS | — | — | décl. PD 1 | 2 : MK PD |  | moyen | C108 |
| 1755 | kwtSMS | Messagerie, chat, visio | — | — | — | 2 : MK PD |  | moyen | C109 |
| 1756 | Pdfless | Fichiers, documents, GED | — | — | — | 2 : MK PD |  | moyen | C109 |
| 1757 | Pdforge | Fichiers, documents, GED | — | — | — | 2 : MK PD |  | moyen | C109 |
| 1758 | PingBell | Analytique, BI | — | — | — | 2 : MK PD |  | moyen | C109 |
| 1759 | QuestionPro | Formulaires, sondages | — | — | décl. PD 1 | 2 : MK PD |  | moyen | C109 |
| 1760 | sendspark | Messagerie, chat, visio | Basic | — | — | 2 : NG PD |  | moyen | C109 |
| 1761 | siteleaf | Sites web, CMS | Basic | — | décl. PD 4 | 2 : NG PD |  | moyen | C109 |
| 1762 | Snappy | Marketing, e-mailing, SMS | — | — | décl. PD 4 | 2 : MK PD |  | moyen | C109 |
| 1763 | SnatchBot | Messagerie, chat, visio | — | — | décl. PD 1 | 2 : MK PD |  | moyen | C109 |
| 1764 | SupportBee | Support client | — | — | décl. PD 4 | 2 : MK PD |  | moyen | C109 |
| 1765 | TemplateFox | Fichiers, documents, GED | — | — | — | 2 : MK PD |  | moyen | C109 |
| 1766 | theMarketer | Marketing, e-mailing, SMS | — | — | — | 2 : MK PD |  | moyen | C109 |
| 1767 | autobound | Marketing, e-mailing, SMS | clé/jeton | — | — | 2 : NG PD |  | moyen | C109 |
| 1768 | Brosix | Messagerie, chat, visio | — | — | — | 2 : MK PD |  | moyen | C109 |
| 1769 | byteforms | Formulaires, sondages | clé/jeton | — | décl. PD 1 | 2 : NG PD |  | moyen | C109 |
| 1770 | Cliniko | CRM, ventes, prospection | — | — | décl. PD 3 | 2 : MK PD |  | moyen | C110 |
| 1771 | Cyfe | Analytique, BI | — | — | — | 2 : MK PD |  | moyen | C110 |
| 1772 | Delighted | Support client | — | — | — | 2 : MK PD |  | moyen | C110 |
| 1773 | DitLead | Marketing, e-mailing, SMS | — | — | décl. PD 1 | 2 : MK PD |  | moyen | C110 |
| 1774 | Drimify | Marketing, e-mailing, SMS | — | — | décl. PD 1 | 2 : MK PD |  | moyen | C110 |
| 1775 | eventee | Bureautique, notes, tableurs, bases | clé/jeton | — | décl. PD 2 | 2 : NG PD |  | moyen | C110 |
| 1776 | fillout | Formulaires, sondages | OAuth2 / clé/jeton | — | décl. PD 1 ; webhooks (NG) | 2 : NG PD |  | moyen | C110 |
| 1777 | finmei | Facturation, devis, facturation électronique | clé/jeton | — | — | 2 : NG PD |  | moyen | C110 |
| 1778 | firefish | CRM, ventes, prospection | OAuth2 client_credentials | — | décl. PD 2 | 2 : NG PD |  | moyen | C110 |
| 1779 | GrowSurf | Marketing, e-mailing, SMS | — | — | décl. PD 3 | 2 : MK PD |  | moyen | C110 |
| 1780 | HTML 2 PDF | Fichiers, documents, GED | — | — | — | 2 : MK PD |  | moyen | C110 |
| 1781 | ImgBB | Fichiers, documents, GED | — | — | — | 2 : MK PD |  | moyen | C110 |
| 1782 | IP2WHOIS | Analytique, BI | — | — | — | 2 : MK PD |  | moyen | C110 |
| 1783 | listclean | Marketing, e-mailing, SMS | clé/jeton | — | — | 2 : NG PD |  | moyen | C110 |
| 1784 | Melo | Analytique, BI | — | — | décl. PD 1 | 2 : MK PD |  | moyen | C110 |
| 1785 | Notiff | Messagerie, chat, visio | — | — | — | 2 : MK PD |  | moyen | C111 |
| 1786 | Pdfcrowd | Fichiers, documents, GED | Basic | — | — | 2 : AP PD |  | moyen | C111 |
| 1787 | Product Hunt | Marketing, e-mailing, SMS | — | — | décl. PD 3 | 2 : MK PD |  | moyen | C111 |
| 1788 | Screenshotbase | Fichiers, documents, GED | — | — | — | 2 : MK PD |  | moyen | C111 |
| 1789 | Sessions | Bureautique, notes, tableurs, bases | — | — | décl. PD 2 | 2 : MK PD |  | moyen | C111 |
| 1790 | Shoprocket | Commerce en ligne, caisse, places de marché | — | — | décl. PD 3 | 2 : MK PD |  | moyen | C111 |
| 1791 | statuscake | Analytique, BI | clé/jeton | — | décl. PD 2 | 2 : NG PD |  | moyen | C111 |
| 1792 | TopMessage | Messagerie, chat, visio | — | — | — | 2 : MK PD |  | moyen | C111 |
| 1793 | VIES API | Analytique, BI | — | — | — | 2 : MK PD |  | moyen | C111 |
| 1794 | WeSupply | ERP, gestion commerciale | — | — | — | 2 : MK PD |  | moyen | C111 |
| 1795 | 8x8 | Messagerie, chat, visio | OAuth2 client_credentials | — | — | 2 : MK NG |  | moyen | C111 |
| 1796 | Adobe Commerce | Commerce en ligne, caisse, places de marché | clé/jeton | — | — | 2 : MK NG |  | moyen | C111 |
| 1797 | adp | Paie, RH, temps, recrutement | OAuth2 client_credentials | — | — | 2 : NG PD |  | moyen | C111 |
| 1798 | ADP Workforce Now | Paie, RH, temps, recrutement | — | — | — | 2 : MK NG |  | moyen | C111 |
| 1799 | adtraction | Marketing, e-mailing, SMS | clé/jeton | — | — | 2 : NG PD |  | moyen | C111 |
| 1800 | aeroleads | CRM, ventes, prospection | clé/jeton | — | — | 2 : NG PD |  | moyen | C112 |
| 1801 | AI Chatbot Hub | Messagerie, chat, visio | — | — | — | 2 : MK PD |  | moyen | C112 |
| 1802 | aimtell | Messagerie, chat, visio | clé/jeton | — | — | 2 : NG PD |  | moyen | C112 |
| 1803 | AITable | Bureautique, notes, tableurs, bases | personnalisée | — | décl. AP 1 | 2 : AP MK |  | moyen | C112 |
| 1804 | Alai | Fichiers, documents, GED | personnalisée | — | — | 2 : AP MK |  | moyen | C112 |
| 1805 | ambee | Analytique, BI | clé/jeton | — | — | 2 : NG PD |  | moyen | C112 |
| 1806 | api2pdf | Bureautique, notes, tableurs, bases | clé/jeton | [APIs.guru : api2pdf.com](https://api.apis.guru/v2/specs/api2pdf.com/1.0.0/openapi.json) | — | 2 : NG PD |  | moyen | C112 |
| 1807 | Arpoone | Messagerie, chat, visio | — | — | — | 2 : MK PD |  | moyen | C112 |
| 1808 | Aspire | CRM, ventes, prospection | deux étapes | — | — | 2 : MK NG |  | moyen | C112 |
| 1809 | ASPSMS | Messagerie, chat, visio | — | — | — | 2 : MK PD |  | moyen | C112 |
| 1810 | Auth0 | Identité, sécurité | OAuth2 / OAuth2 client_credentials | — | — | 2 : MK NG |  | moyen | C112 |
| 1811 | Automizy | Marketing, e-mailing, SMS | — | — | — | 2 : MK PD |  | moyen | C112 |
| 1812 | Axiom | Analytique, BI | clé/jeton | — | — | 2 : MK NG |  | moyen | C112 |
| 1813 | benzinga | Analytique, BI | clé/jeton | — | — | 2 : NG PD |  | moyen | C112 |
| 1814 | Binance | Commerce en ligne, caisse, places de marché | — | — | — | 2 : AP MK |  | moyen | C112 |
| 1815 | Blackbaud | CRM, ventes, prospection | Basic / OAuth2 | — | — | 2 : AP NG |  | moyen | C113 |
| 1816 | Bling | CRM, ventes, prospection | OAuth2 | — | — | 2 : MK NG |  | moyen | C113 |
| 1817 | BoondManager | ERP, gestion commerciale | OAuth2 | — | — | 2 : MK NG |  | moyen | C113 |
| 1818 | Breathe HR | Paie, RH, temps, recrutement | clé/jeton | — | — | 2 : MK NG |  | moyen | C113 |
| 1819 | builder-io | Sites web, CMS | clé/jeton | — | — | 2 : NG PD |  | moyen | C113 |
| 1820 | Bullhorn API | Paie, RH, temps, recrutement | OAuth2 | — | — | 2 : MK NG |  | moyen | C113 |
| 1821 | cabinpanda | Formulaires, sondages | clé/jeton | — | — | 2 : NG PD |  | moyen | C113 |
| 1822 | CallHippo | Messagerie, chat, visio | — | — | — | 2 : MK PD |  | moyen | C113 |
| 1823 | castingwords | Bureautique, notes, tableurs, bases | clé/jeton | — | — | 2 : NG PD |  | moyen | C113 |
| 1824 | Charlie HR | Paie, RH, temps, recrutement | Basic | — | — | 2 : MK NG |  | moyen | C113 |
| 1825 | ChatNode | Messagerie, chat, visio | clé/jeton | — | — | 2 : AP MK |  | moyen | C113 |
| 1826 | Cin7 Core | Commerce en ligne, caisse, places de marché | clé/jeton | — | — | 2 : MK NG |  | moyen | C113 |
| 1827 | CommerceHQ | Commerce en ligne, caisse, places de marché | — | — | — | 2 : MK PD |  | moyen | C113 |
| 1828 | contentdrips | Marketing, e-mailing, SMS | clé/jeton | — | — | 2 : NG PD |  | moyen | C113 |
| 1829 | conversion-tools | Bureautique, notes, tableurs, bases | clé/jeton | — | — | 2 : NG PD |  | moyen | C113 |
| 1830 | Copicake | Fichiers, documents, GED | — | — | — | 2 : MK PD |  | moyen | C114 |
| 1831 | Coupa | Comptabilité, trésorerie, dépenses | personnalisée | — | décl. AP 1 | 2 : AP MK |  | moyen | C114 |
| 1832 | crustdata | CRM, ventes, prospection | OAuth2 / clé/jeton | — | — | 2 : NG PD |  | moyen | C114 |
| 1833 | D4Sign | Fichiers, documents, GED | — | — | — | 2 : MK PD |  | moyen | C114 |
| 1834 | daily | Messagerie, chat, visio | clé/jeton | — | — | 2 : NG PD |  | moyen | C114 |
| 1835 | Daktela | Messagerie, chat, visio | — | — | — | 2 : MK PD |  | moyen | C114 |
| 1836 | datascope | Bureautique, notes, tableurs, bases | clé/jeton | — | — | 2 : NG PD |  | moyen | C114 |
| 1837 | Dayforce | Paie, RH, temps, recrutement | deux étapes | — | — | 2 : MK NG |  | moyen | C114 |
| 1838 | Deftform | Formulaires, sondages | clé/jeton | — | décl. AP 1 | 2 : AP MK |  | moyen | C114 |
| 1839 | Demodesk | Messagerie, chat, visio | clé/jeton | — | — | 2 : MK NG |  | moyen | C114 |
| 1840 | DigitalPilot | Marketing, e-mailing, SMS | clé/jeton | — | décl. AP 2 | 2 : AP MK |  | moyen | C114 |
| 1841 | docraptor | Bureautique, notes, tableurs, bases | Basic | — | — | 2 : NG PD |  | moyen | C114 |
| 1842 | DocsGenFlow | Fichiers, documents, GED | — | — | — | 2 : MK PD |  | moyen | C114 |
| 1843 | DocuWare | Fichiers, documents, GED | deux étapes | — | — | 2 : MK NG |  | moyen | C114 |
| 1844 | Dokan | Sites web, CMS | — | — | — | 2 : MK PD |  | moyen | C114 |
| 1845 | domo | Bureautique, notes, tableurs, bases | OAuth2 client_credentials | — | — | 2 : NG PD |  | moyen | C115 |
| 1846 | draftable | Bureautique, notes, tableurs, bases | clé/jeton | — | — | 2 : NG PD |  | moyen | C115 |
| 1847 | Dribbble | Marketing, e-mailing, SMS | — | — | décl. PD 1 | 2 : MK PD |  | moyen | C115 |
| 1848 | dripcel | Messagerie, chat, visio | clé/jeton | — | — | 2 : NG PD |  | moyen | C115 |
| 1849 | Dynamic Mockups | Marketing, e-mailing, SMS | clé/jeton | — | — | 2 : MK NG |  | moyen | C115 |
| 1850 | dynatrace-api | Analytique, BI | OAuth2 client_credentials / clé/jeton | — | — | 2 : NG PD |  | moyen | C115 |
| 1851 | eagle-doc | Bureautique, notes, tableurs, bases | clé/jeton | — | — | 2 : NG PD |  | moyen | C115 |
| 1852 | Emailchaser | Marketing, e-mailing, SMS | — | — | — | 2 : MK PD |  | moyen | C115 |
| 1853 | Emarsys | Analytique, BI | OAuth2 client_credentials | — | — | 2 : MK NG |  | moyen | C115 |
| 1854 | Employment Hero | Paie, RH, temps, recrutement | OAuth2 | — | — | 2 : MK NG |  | moyen | C115 |
| 1855 | EngageBay | CRM, ventes, prospection | — | — | — | 2 : MK PD |  | moyen | C115 |
| 1856 | Etsy | Commerce en ligne, caisse, places de marché | OAuth2 | — | — | 2 : MK NG |  | moyen | C115 |
| 1857 | EverWebinar | Marketing, e-mailing, SMS | — | — | — | 2 : MK PD |  | moyen | C115 |
| 1858 | eWay-CRM | CRM, ventes, prospection | OAuth2 | — | — | 2 : MK NG |  | moyen | C115 |
| 1859 | Extensiv | Commerce en ligne, caisse, places de marché | Basic | — | — | 2 : MK NG |  | moyen | C115 |
| 1860 | fashn | Bureautique, notes, tableurs, bases | clé/jeton | — | — | 2 : NG PD |  | moyen | C116 |
| 1861 | FeedHive | Marketing, e-mailing, SMS | clé/jeton | — | décl. AP 2 | 2 : AP MK |  | moyen | C116 |
| 1862 | financial-modeling-prep | Analytique, BI | clé/jeton | — | — | 2 : NG PD |  | moyen | C116 |
| 1863 | finlight | Analytique, BI | clé/jeton | — | — | 2 : MK NG |  | moyen | C116 |
| 1864 | fivetran | Analytique, BI | Basic | — | — | 2 : NG PD |  | moyen | C116 |
| 1865 | flotiq | Sites web, CMS | clé/jeton | — | — | 2 : NG PD |  | moyen | C116 |
| 1866 | FLOWii | ERP, gestion commerciale | — | — | — | 2 : MK PD |  | moyen | C116 |
| 1867 | fluxguard | Analytique, BI | clé/jeton | — | décl. PD 1 | 2 : NG PD |  | moyen | C116 |
| 1868 | Form.taxi | Formulaires, sondages | — | — | décl. PD 1 | 2 : MK PD |  | moyen | C116 |
| 1869 | FormCan | Formulaires, sondages | — | — | — | 2 : MK PD |  | moyen | C116 |
| 1870 | Formspree | Formulaires, sondages | — | — | — | 2 : MK PD |  | moyen | C116 |
| 1871 | Freepik | Fichiers, documents, GED | clé/jeton | — | — | 2 : MK NG |  | moyen | C116 |
| 1872 | Freshteam | Paie, RH, temps, recrutement | clé/jeton | — | — | 2 : MK NG |  | moyen | C116 |
| 1873 | Global Exchange Rates | Commerce en ligne, caisse, places de marché | — | — | — | 2 : MK PD |  | moyen | C116 |
| 1874 | hailey-hr | Paie, RH, temps, recrutement | clé/jeton | — | — | 2 : NG PD |  | moyen | C116 |
| 1875 | Halo PSA | Support client | OAuth2 client_credentials / clé/jeton | — | — ; webhooks (NG) | 2 : N8 NG |  | moyen | C117 |
| 1876 | Happyfox Chat | Messagerie, chat, visio | — | — | — | 2 : MK PD |  | moyen | C117 |
| 1877 | Hiveage | CRM, ventes, prospection | — | — | — | 2 : MK PD |  | moyen | C117 |
| 1878 | honeyhive | Analytique, BI | clé/jeton | — | — | 2 : NG PD |  | moyen | C117 |
| 1879 | imgix | Fichiers, documents, GED | clé/jeton | — | — | 2 : NG PD |  | moyen | C117 |
| 1880 | Imgur | Fichiers, documents, GED | — | — | — | 2 : MK PD |  | moyen | C117 |
| 1881 | Invoicing.plus | Commerce en ligne, caisse, places de marché | — | — | — | 2 : MK PD |  | moyen | C117 |
| 1882 | iplocate | Analytique, BI | clé/jeton | — | — | 2 : NG PD |  | moyen | C117 |
| 1883 | JobVite | Paie, RH, temps, recrutement | clé/jeton | — | — | 2 : MK NG |  | moyen | C117 |
| 1884 | Kissflow | Bureautique, notes, tableurs, bases | personnalisée | — | — | 2 : AP MK |  | moyen | C117 |
| 1885 | knocommerce | Commerce en ligne, caisse, places de marché | OAuth2 client_credentials | — | décl. PD 1 | 2 : NG PD |  | moyen | C117 |
| 1886 | Kraken.io | Fichiers, documents, GED | — | — | — | 2 : MK PD |  | moyen | C117 |
| 1887 | Line | Messagerie, chat, visio | OAuth2 / clé/jeton | — | — | 2 : MK N8 |  | moyen | C117 |
| 1888 | LionDesk | CRM, ventes, prospection | — | — | — | 2 : MK PD |  | moyen | C117 |
| 1889 | loyaltylion | Commerce en ligne, caisse, places de marché | OAuth2 | — | — | 2 : NG PD |  | moyen | C117 |
| 1890 | lucid | Bureautique, notes, tableurs, bases | clé/jeton | — | — | 2 : NG PD |  | moyen | C118 |
| 1891 | Magileads | Marketing, e-mailing, SMS | — | — | — | 2 : MK PD |  | moyen | C118 |
| 1892 | Mailrelay | Marketing, e-mailing, SMS | — | — | — | 2 : MK PD |  | moyen | C118 |
| 1893 | Maxio | Paiement, encaissement | Basic | — | — | 2 : MK NG |  | moyen | C118 |
| 1894 | Medium | Sites web, CMS | OAuth2 / clé/jeton | — | — | 2 : MK N8 |  | moyen | C118 |
| 1895 | Meetgeek | Messagerie, chat, visio | clé/jeton | — | décl. AP 1 | 2 : AP PD |  | moyen | C118 |
| 1896 | mezmo | Analytique, BI | clé/jeton | — | — | 2 : NG PD |  | moyen | C118 |
| 1897 | minerstat | Analytique, BI | clé/jeton | — | — | 2 : NG PD |  | moyen | C118 |
| 1898 | Moon Invoice | Commerce en ligne, caisse, places de marché | personnalisée | — | — | 2 : AP MK |  | moyen | C118 |
| 1899 | Mumara | Marketing, e-mailing, SMS | — | — | — | 2 : MK PD |  | moyen | C118 |
| 1900 | Nuelink | Fichiers, documents, GED | clé/jeton / personnalisée | — | décl. AP 1 | 2 : AP MK |  | moyen | C118 |
| 1901 | Nvoip | Messagerie, chat, visio | — | — | — | 2 : MK PD |  | moyen | C118 |
| 1902 | Ocean.io | CRM, ventes, prospection | clé/jeton | — | — | 2 : MK NG |  | moyen | C118 |
| 1903 | Open Weather Map | Voyage, mobilité | clé/jeton | — | — | 2 : MK N8 |  | moyen | C118 |
| 1904 | Oracle Fusion Cloud ERP | Comptabilité, trésorerie, dépenses | personnalisée | — | — | 2 : AP MK |  | moyen | C118 |
| 1905 | ory | Identité, sécurité | OAuth2 client_credentials | — | — | 2 : NG PD |  | moyen | C119 |
| 1906 | Oyster | Paie, RH, temps, recrutement | — | — | décl. PD 3 | 2 : MK PD |  | moyen | C119 |
| 1907 | Parser Expert | Fichiers, documents, GED | clé/jeton | — | — | 2 : AP PD |  | moyen | C119 |
| 1908 | Pastebin | Fichiers, documents, GED | personnalisée | — | — | 2 : AP MK |  | moyen | C119 |
| 1909 | Paychex | Paie, RH, temps, recrutement | OAuth2 client_credentials | — | — | 2 : MK NG |  | moyen | C119 |
| 1910 | Paycor | Paie, RH, temps, recrutement | OAuth2 | — | — | 2 : MK NG |  | moyen | C119 |
| 1911 | perigon | Analytique, BI | clé/jeton | — | — | 2 : NG PD |  | moyen | C119 |
| 1912 | Pigment | Analytique, BI | clé/jeton | — | — | 2 : MK NG |  | moyen | C119 |
| 1913 | pinata | Fichiers, documents, GED | clé/jeton | — | — | 2 : NG PD |  | moyen | C119 |
| 1914 | pingone | Identité, sécurité | OAuth2 / OAuth2 client_credentials | — | — | 2 : NG PD |  | moyen | C119 |
| 1915 | Pipeliner CRM | CRM, ventes, prospection | — | — | — | 2 : MK PD |  | moyen | C119 |
| 1916 | Planday | Paie, RH, temps, recrutement | — | — | — | 2 : MK PD |  | moyen | C119 |
| 1917 | Platformly | Marketing, e-mailing, SMS | — | — | — | 2 : MK PD |  | moyen | C119 |
| 1918 | Pocket | Bureautique, notes, tableurs, bases | clé/jeton | — | — | 2 : MK NG |  | moyen | C119 |
| 1919 | ProxiedMail | Messagerie, chat, visio | — | — | — | 2 : MK PD |  | moyen | C119 |
| 1920 | PushEngage | Messagerie, chat, visio | — | — | — | 2 : MK PD |  | moyen | C120 |
| 1921 | RD Station CRM | Marketing, e-mailing, SMS | — | — | — | 2 : MK PD |  | moyen | C120 |
| 1922 | RelationCity | Marketing, e-mailing, SMS | — | — | — | 2 : MK PD |  | moyen | C120 |
| 1923 | Reportei | Analytique, BI | — | — | — | 2 : MK PD |  | moyen | C120 |
| 1924 | Ringg AI | Messagerie, chat, visio | — | — | — | 2 : MK PD |  | moyen | C120 |
| 1925 | Robocorp | ERP, gestion commerciale | — | — | — | 2 : MK PD |  | moyen | C120 |
| 1926 | Roller | Commerce en ligne, caisse, places de marché | OAuth2 client_credentials | — | — | 2 : MK NG |  | moyen | C120 |
| 1927 | SalesBlink | Marketing, e-mailing, SMS | — | — | — | 2 : MK PD |  | moyen | C120 |
| 1928 | SAP Ariba | Commerce en ligne, caisse, places de marché | OAuth2 client_credentials / personnalisée | — | — | 2 : AP NG |  | moyen | C120 |
| 1929 | sap-s-4hana-cloud | ERP, gestion commerciale | Basic / OAuth2 client_credentials | — | — | 2 : NG PD |  | moyen | C120 |
| 1930 | Savvy Folders | Formulaires, sondages | — | — | — | 2 : MK PD |  | moyen | C120 |
| 1931 | Seamless AI | CRM, ventes, prospection | clé/jeton | — | — | 2 : MK NG |  | moyen | C120 |
| 1932 | SeekTable | Analytique, BI | clé/jeton | — | décl. AP 2 | 2 : AP MK |  | moyen | C120 |
| 1933 | SEEN | Fichiers, documents, GED | — | — | — | 2 : MK PD |  | moyen | C120 |
| 1934 | Sendle | Voyage, mobilité | — | — | — | 2 : MK PD |  | moyen | C120 |
| 1935 | Sendr | Marketing, e-mailing, SMS | clé/jeton | — | décl. AP 4 | 2 : AP MK |  | moyen | C121 |
| 1936 | ShipBob | Commerce en ligne, caisse, places de marché | clé/jeton | — | — | 2 : MK NG |  | moyen | C121 |
| 1937 | ShortPen | Marketing, e-mailing, SMS | — | — | — | 2 : MK PD |  | moyen | C121 |
| 1938 | Simvoly | Sites web, CMS | — | — | — | 2 : MK PD |  | moyen | C121 |
| 1939 | SlideSpeak | Fichiers, documents, GED | clé/jeton | — | décl. AP 1 | 2 : AP MK |  | moyen | C121 |
| 1940 | Smart Lead AI | Messagerie, chat, visio | clé/jeton | — | — | 2 : MK NG |  | moyen | C121 |
| 1941 | SmartLead | CRM, ventes, prospection | clé/jeton | — | décl. AP 1 | 2 : AP PD |  | moyen | C121 |
| 1942 | SmartRecruiters | Paie, RH, temps, recrutement | clé/jeton | — | — | 2 : MK NG |  | moyen | C121 |
| 1943 | Sonar | Support client | — | — | — | 2 : MK PD |  | moyen | C121 |
| 1944 | Stay AI | Commerce en ligne, caisse, places de marché | clé/jeton | — | — | 2 : MK NG |  | moyen | C121 |
| 1945 | StealthGPT | Fichiers, documents, GED | — | — | — | 2 : MK PD |  | moyen | C121 |
| 1946 | StoreLeads | Commerce en ligne, caisse, places de marché | clé/jeton | — | — | 2 : MK NG |  | moyen | C121 |
| 1947 | SugarCRM | CRM, ventes, prospection | — | — | — | 2 : MK PD |  | moyen | C121 |
| 1948 | Superhuman | Messagerie, chat, visio | OAuth2 | — | — | 2 : MK NG |  | moyen | C121 |
| 1949 | SurveyTale | Formulaires, sondages | clé/jeton | — | décl. AP 3 | 2 : AP MK |  | moyen | C121 |
| 1950 | swiDOC | Fichiers, documents, GED | — | — | — | 2 : MK PD |  | moyen | C122 |
| 1951 | Tarvent | Formulaires, sondages | personnalisée | — | décl. AP 17 | 2 : AP MK |  | moyen | C122 |
| 1952 | Teamleader | CRM, ventes, prospection | OAuth2 | — | décl. AP 5 | 2 : AP MK |  | moyen | C122 |
| 1953 | TeamViewer | Support client | OAuth2 | — | — | 2 : MK NG |  | moyen | C122 |
| 1954 | TeamWave | CRM, ventes, prospection | — | — | — | 2 : MK PD |  | moyen | C122 |
| 1955 | textrazor | Analytique, BI | clé/jeton | — | — | 2 : NG PD |  | moyen | C122 |
| 1956 | Tilda | Sites web, CMS | — | — | — | 2 : MK PD |  | moyen | C122 |
| 1957 | Time Doctor | Bureautique, notes, tableurs, bases | — | — | — | 2 : MK PD |  | moyen | C122 |
| 1958 | Toast | Commerce en ligne, caisse, places de marché | deux étapes | — | — | 2 : MK NG |  | moyen | C122 |
| 1959 | Trackabi | Paie, RH, temps, recrutement | — | — | — | 2 : MK PD |  | moyen | C122 |
| 1960 | Trakstar Hire | Paie, RH, temps, recrutement | Basic | — | — | 2 : MK NG |  | moyen | C122 |
| 1961 | Tripletex | Comptabilité, trésorerie, dépenses | deux étapes | — | — | 2 : MK NG |  | moyen | C122 |
| 1962 | TSheets | Paie, RH, temps, recrutement | OAuth2 | — | — | 2 : MK NG |  | moyen | C122 |
| 1963 | Tuesday | Paie, RH, temps, recrutement | — | — | — | 2 : MK PD |  | moyen | C122 |
| 1964 | Turtlink | Marketing, e-mailing, SMS | — | — | — | 2 : MK PD |  | moyen | C122 |
| 1965 | Twin Web Agent | Messagerie, chat, visio | clé/jeton | — | — | 2 : AP MK |  | moyen | C123 |
| 1966 | UiPath | ERP, gestion commerciale | — | — | — | 2 : MK PD |  | moyen | C123 |
| 1967 | Unipile | CRM, ventes, prospection | clé/jeton | — | — | 2 : MK NG |  | moyen | C123 |
| 1968 | Vend | ERP, gestion commerciale | — | — | décl. PD 1 | 2 : MK PD |  | moyen | C123 |
| 1969 | Webex | Messagerie, chat, visio | OAuth2 | — | — | 2 : MK NG |  | moyen | C123 |
| 1970 | Weekdone | Paie, RH, temps, recrutement | OAuth2 | — | décl. AP 2 | 2 : AP MK |  | moyen | C123 |
| 1971 | Woodpecker | CRM, ventes, prospection | clé/jeton | — | décl. AP 20 | 2 : AP MK |  | moyen | C123 |
| 1972 | Workstack | Bureautique, notes, tableurs, bases | — | — | — | 2 : MK PD |  | moyen | C123 |
| 1973 | Writesonic | Fichiers, documents, GED | clé/jeton | — | — | 2 : AP PD |  | moyen | C123 |
| 1974 | Yodiz | Bureautique, notes, tableurs, bases | — | — | — | 2 : MK PD |  | moyen | C123 |
| 1975 | yotpo | Commerce en ligne, caisse, places de marché | deux étapes | — | — | 2 : NG PD |  | moyen | C123 |
| 1976 | Zagomail | Marketing, e-mailing, SMS | — | — | — | 2 : MK PD |  | moyen | C123 |
| 1977 | Zapier | ERP, gestion commerciale | OAuth2 / clé/jeton | [APIs.guru : zapier.com:nla](https://api.apis.guru/v2/specs/zapier.com/nla/1.0.0/openapi.json) | — | 2 : MK NG |  | moyen | C123 |
| 1978 | Spotify | Autre | OAuth2 / OAuth2 client_credentials | [APIs.guru : spotify.com](https://api.apis.guru/v2/specs/spotify.com/1.0.0/openapi.json) | décl. AP 4, PD 4 | 6 : AP MK N8 NG PD ZP | 333 | faible | C123 |
| 1979 | Reddit | Réseaux sociaux, publicité | OAuth2 | — | décl. PD 7 | 6 : AP MK N8 NG PD ZP | 1853 | faible | C123 |
| 1980 | Twitch | Réseaux sociaux, publicité | OAuth2 | — | décl. AP 1, PD 8 | 5 : AP MK NG PD ZP | 348 | faible | C124 |
| 1981 | tl;dv | IA | clé/jeton | — | décl. AP 2 | 4 : AP MK NG ZP | 160 | faible | C124 |
| 1982 | Kintone | Développement, hébergement, supervision | OAuth2 / clé/jeton | — | décl. PD 1 | 4 : MK NG PD ZP | 364 | faible | C124 |
| 1983 | Adalo | Développement, hébergement, supervision | clé/jeton | — | décl. PD 1 | 4 : MK N8 PD ZP | 401 | faible | C124 |
| 1984 | Perplexity | Développement, hébergement, supervision | clé/jeton | — | — | 4 : N8 NG PD ZP | 449 | faible | C124 |
| 1985 | Certifier | Formation, éducation | clé/jeton | — | — | 4 : MK NG PD ZP | 466 | faible | C124 |
| 1986 | TalentLMS | Formation, éducation | clé/jeton | — | — | 4 : MK NG PD ZP | 474 | faible | C124 |
| 1987 | Fellow | IA | clé/jeton | — | — | 4 : MK NG PD ZP | 500 | faible | C124 |
| 1988 | Glide | Développement, hébergement, supervision | clé/jeton | — | — | 4 : AP MK PD ZP | 603 | faible | C124 |
| 1989 | PrintNode | Objets connectés | Basic | — | décl. PD 1 | 4 : MK NG PD ZP | 684 | faible | C124 |
| 1990 | Chatbase | IA | clé/jeton | — | — | 4 : AP MK PD ZP | 850 | faible | C124 |
| 1991 | Avoma | IA | clé/jeton | — | décl. AP 4 | 4 : AP MK NG ZP | 1077 | faible | C124 |
| 1992 | Dust | IA | personnalisée | — | — | 4 : AP MK PD ZP | 1281 | faible | C124 |
| 1993 | ScreenshotOne | Développement, hébergement, supervision | clé/jeton | — | — | 4 : MK NG PD ZP | 1366 | faible | C124 |
| 1994 | Browserless | Développement, hébergement, supervision | clé/jeton / personnalisée | — | — | 4 : AP NG PD ZP | 1879 | faible | C124 |
| 1995 | Cursor | Développement, hébergement, supervision | clé/jeton | — | décl. AP 5 | 4 : AP NG PD ZP | 2377 | faible | C125 |
| 1996 | Jenkins | Développement, hébergement, supervision | clé/jeton | — | décl. PD 1 | 4 : MK N8 PD ZP | 2165 | faible | C125 |
| 1997 | ZenRows | Développement, hébergement, supervision | clé/jeton | — | — | 4 : MK NG PD ZP | 2266 | faible | C125 |
| 1998 | AirOps | IA | clé/jeton | — | — | 4 : AP MK PD ZP | 2396 | faible | C125 |
| 1999 | Pinecone | IA | personnalisée | [APIs.guru : pinecone.io](https://api.apis.guru/v2/specs/pinecone.io/20230401.1/openapi.json) | — | 4 : AP MK PD ZP | 2617 | faible | C125 |
| 2000 | MindStudio | Développement, hébergement, supervision | clé/jeton | — | — | 4 : AP MK PD ZP | 2670 | faible | C125 |
| 2001 | WebScraping.AI | IA | clé/jeton | [APIs.guru : webscraping.ai](https://api.apis.guru/v2/specs/webscraping.ai/2.0.7/openapi.json) | — | 4 : AP NG PD ZP | 2993 | faible | C125 |
| 2002 | Thinkific | Formation, éducation | — | — | décl. PD 4 | 3 : MK PD ZP | 112 | faible | C125 |
| 2003 | Algolia | Développement, hébergement, supervision | clé composée (identifiant de l'application et clé d'API en deux en-têtes) | OpenAPI 3.0 (dépôt public, licence MIT) | — | 4 : AP MK NG PD |  | faible | lot C7 sexies livré (algolia : 44 opérations des API Search et Recommend ; clés d'API et autres API reportées) |
| 2004 | Eden AI | Développement, hébergement, supervision | clé/jeton | — | — | 4 : AP MK NG PD |  | faible | C125 |
| 2005 | AltText.ai | IA | clé/jeton | — | — | 4 : AP MK NG PD |  | faible | C125 |
| 2006 | Linkup | IA | clé/jeton | — | — | 4 : AP MK NG PD |  | faible | C125 |
| 2007 | Brandfetch | Développement, hébergement, supervision | clé/jeton | — | — | 4 : MK N8 NG PD |  | faible | C125 |
| 2008 | CometAPI | Développement, hébergement, supervision | clé/jeton | — | — | 4 : AP MK NG PD |  | faible | C125 |
| 2009 | Extracta.ai | IA | clé/jeton | — | décl. AP 2 | 4 : AP MK NG PD |  | faible | C125 |
| 2010 | Gender API | Développement, hébergement, supervision | clé/jeton | — | — | 4 : AP MK NG PD |  | faible | C126 |
| 2011 | Jina Ai | IA | clé/jeton | — | — | 4 : AP MK N8 PD |  | faible | C126 |
| 2012 | Mindee | IA | clé/jeton | — | — | 4 : AP MK N8 PD |  | faible | C126 |
| 2013 | Teachable | Formation, éducation | — | — | — | 3 : MK PD ZP | 163 | faible | C126 |
| 2014 | Fireflies.ai | IA | clé/jeton | — | décl. AP 2 | 3 : AP MK ZP | 155 | faible | C126 |
| 2015 | Hotmart | Formation, éducation | — | — | — | 3 : MK PD ZP | 273 | faible | C126 |
| 2016 | LearnDash | Formation, éducation | — | — | — | 3 : MK PD ZP | 266 | faible | C126 |
| 2017 | Groq | IA | clé/jeton | — | — | 3 : AP MK ZP | 663 | faible | C126 |
| 2018 | Memberspot | Formation, éducation | — | — | — | 3 : MK PD ZP | 414 | faible | C126 |
| 2019 | Simplero | Formation, éducation | — | — | décl. PD 3 | 3 : MK PD ZP | 543 | faible | C126 |
| 2020 | Circleback | IA | OAuth2 / clé/jeton | — | — | 3 : MK NG ZP | 594 | faible | C126 |
| 2021 | Zenler | Formation, éducation | — | — | décl. PD 6 | 3 : MK PD ZP | 700 | faible | C126 |
| 2022 | MemberVault | Formation, éducation | — | — | — | 3 : MK PD ZP | 675 | faible | C126 |
| 2023 | Hedy | IA | personnalisée | — | décl. AP 5 | 3 : AP PD ZP | 1005 | faible | C126 |
| 2024 | Adafruit IO | Objets connectés | clé/jeton | [APIs.guru : adafruit.com](https://api.apis.guru/v2/specs/adafruit.com/2.0.0/swagger.json) | — | 3 : NG PD ZP | 906 | faible | C126 |
| 2025 | Caspio | Développement, hébergement, supervision | — | — | décl. PD 3 | 3 : MK PD ZP | 966 | faible | C127 |
| 2026 | Ragic | Développement, hébergement, supervision | — | — | décl. PD 2 | 3 : MK PD ZP | 998 | faible | C127 |
| 2027 | Moodle | Formation, éducation | — | — | — | 3 : MK PD ZP | 2001 | faible | lot P7 livré (moodle : 55 opérations) |
| 2028 | Castmagic | IA | — | — | — | 3 : MK PD ZP | 1461 | faible | C127 |
| 2029 | HappyScribe | IA | — | — | décl. PD 1 | 3 : MK PD ZP | 1535 | faible | C127 |
| 2030 | Samsara | Objets connectés | OAuth2 | — | décl. PD 3 | 3 : NG PD ZP | 1679 | faible | lot P6 livré (samsara : 268 opérations) |
| 2031 | Whatsable | Autre | clé/jeton | — | — | 3 : AP PD ZP | 1514 | faible | C127 |
| 2032 | IP2Location IO | Autre | clé/jeton | [APIs.guru : ip2location.io](https://api.apis.guru/v2/specs/ip2location.io/1.0/openapi.json) | — | 3 : NG PD ZP | 1723 | faible | C127 |
| 2033 | CustomGPT.ai | IA | clé/jeton | — | — | 3 : MK NG ZP | 1721 | faible | C127 |
| 2034 | Pingdom | Développement, hébergement, supervision | — | — | décl. PD 2 | 3 : MK PD ZP | 2265 | faible | C127 |
| 2035 | TRIGGERcmd | Développement, hébergement, supervision | — | — | — | 3 : MK PD ZP | 2194 | faible | C127 |
| 2036 | Leexi | IA | Basic | — | décl. AP 1, PD 1 | 3 : AP PD ZP | 2356 | faible | C127 |
| 2037 | Skyvern | IA | clé/jeton | — | décl. PD 1 | 3 : AP PD ZP | 2458 | faible | C127 |
| 2038 | currencyapi | Autre | clé/jeton | — | — | 3 : NG PD ZP | 2338 | faible | C127 |
| 2039 | Synthesia | IA | clé/jeton | — | décl. AP 1 | 3 : AP MK ZP | 2532 | faible | C127 |
| 2040 | Botsonic | IA | — | — | — | 3 : MK PD ZP | 2668 | faible | C128 |
| 2041 | Scraptio | Développement, hébergement, supervision | — | — | — | 3 : MK PD ZP | 2758 | faible | C128 |
| 2042 | HasData | Développement, hébergement, supervision | — | — | — | 3 : MK PD ZP | 2747 | faible | C128 |
| 2043 | Wonderchat | IA | clé/jeton | — | décl. AP 1 | 3 : AP PD ZP | 2852 | faible | C128 |
| 2044 | Msg91 | Autre | clé/jeton | — | — | 3 : N8 PD ZP | 2949 | faible | C128 |
| 2045 | Copy.ai | IA | clé/jeton | — | décl. AP 1 | 3 : AP MK ZP | 2886 | faible | C128 |
| 2046 | Rootly | Développement, hébergement, supervision | clé/jeton | — | — | 3 : NG PD ZP | 2975 | faible | C128 |
| 2047 | Skool | Formation, éducation | — | — | — | 2 : MK ZP | 81 | faible | C128 |
| 2048 | APIVerve | Développement, hébergement, supervision | clé/jeton | — | — | 3 : MK NG PD |  | faible | C128 |
| 2049 | Grafana | Développement, hébergement, supervision | clé/jeton | — | — | 3 : N8 NG PD |  | faible | C128 |
| 2050 | Hugging Face | IA | clé/jeton | — | — | 3 : AP MK PD |  | faible | C128 |
| 2051 | ParseHub | Développement, hébergement, supervision | clé/jeton | — | — | 3 : MK NG PD |  | faible | C128 |
| 2052 | JoggAI | IA | clé/jeton | — | décl. AP 2, PD 1 | 3 : AP MK PD |  | faible | C128 |
| 2053 | Qdrant | Développement, hébergement, supervision | personnalisée | — | — | 3 : AP MK PD |  | faible | C128 |
| 2054 | xAI | Développement, hébergement, supervision | clé/jeton | — | — | 3 : MK NG PD |  | faible | C128 |
| 2055 | AltTextify | IA | clé/jeton | — | décl. PD 1 | 3 : AP MK PD |  | faible | C129 |
| 2056 | Mailcheck | Développement, hébergement, supervision | clé/jeton | — | — | 3 : MK N8 PD |  | faible | C129 |
| 2057 | Replicate | Développement, hébergement, supervision | clé/jeton | — | — | 3 : MK NG PD |  | faible | C129 |
| 2058 | Scrapeless | Développement, hébergement, supervision | clé/jeton | — | — | 3 : AP MK PD |  | faible | C129 |
| 2059 | Circle Ci | Développement, hébergement, supervision | clé/jeton | [APIs.guru : circleci.com](https://api.apis.guru/v2/specs/circleci.com/v1/openapi.json) | décl. PD 2 | 3 : N8 NG PD |  | faible | C129 |
| 2060 | Claid.AI | IA | clé/jeton | — | — | 3 : MK NG PD |  | faible | C129 |
| 2061 | Coassemble | Formation, éducation | clé/jeton | — | décl. PD 2 | 3 : MK NG PD |  | faible | C129 |
| 2062 | Easy-Peasy.AI | IA | clé/jeton | — | — | 3 : AP MK PD |  | faible | C129 |
| 2063 | Fal.ai | Développement, hébergement, supervision | clé/jeton | — | — | 3 : MK NG PD |  | faible | C129 |
| 2064 | OpenGraph.io | Développement, hébergement, supervision | clé/jeton | — | — | 3 : MK NG PD |  | faible | C129 |
| 2065 | ScrapeGraphAI | Développement, hébergement, supervision | clé/jeton | — | — | 3 : AP MK PD |  | faible | C129 |
| 2066 | ScrapFly | Développement, hébergement, supervision | clé/jeton | — | — | 3 : MK NG PD |  | faible | C129 |
| 2067 | Botpress | Développement, hébergement, supervision | clé/jeton | — | décl. PD 1 | 3 : MK NG PD |  | faible | C129 |
| 2068 | Rev AI | IA | clé/jeton | — | — | 3 : MK NG PD |  | faible | C129 |
| 2069 | AltTextLab | IA | clé/jeton | — | — | 3 : MK NG PD |  | faible | C129 |
| 2070 | BurstyAI | IA | clé/jeton | — | — | 3 : AP MK PD |  | faible | C130 |
| 2071 | MailboxValidator | Développement, hébergement, supervision | clé/jeton | [APIs.guru : mailboxvalidator.com:checker](https://api.apis.guru/v2/specs/mailboxvalidator.com/checker/1.0.0/openapi.json) | — | 3 : MK NG PD |  | faible | C130 |
| 2072 | AgentX | IA | clé/jeton | — | décl. AP 2 | 3 : AP MK PD |  | faible | C130 |
| 2073 | AI/ML API | Développement, hébergement, supervision | clé/jeton | — | — | 3 : MK NG PD |  | faible | C130 |
| 2074 | AnyDB | Développement, hébergement, supervision | clé/jeton | — | — | 3 : MK NG PD |  | faible | C130 |
| 2075 | Apiframe | Développement, hébergement, supervision | clé/jeton | — | — | 3 : MK NG PD |  | faible | C130 |
| 2076 | Bolt IoT | Objets connectés | clé/jeton | — | — | 3 : MK NG PD |  | faible | C130 |
| 2077 | BrowserAct | IA | clé/jeton | — | — | 3 : MK NG PD |  | faible | C130 |
| 2078 | Captain-data | Développement, hébergement, supervision | personnalisée | — | — | 3 : AP MK PD |  | faible | C130 |
| 2079 | Chatsistant | IA | clé/jeton | — | décl. AP 1 | 3 : AP MK PD |  | faible | C130 |
| 2080 | Clarifai | Développement, hébergement, supervision | clé/jeton | — | — | 3 : AP MK PD |  | faible | C130 |
| 2081 | Cohere | Développement, hébergement, supervision | clé/jeton | — | — | 3 : AP MK NG |  | faible | C130 |
| 2082 | Currents | Autre | clé/jeton | — | décl. N8 | 3 : N8 NG PD |  | faible | C130 |
| 2083 | Data24-7 | Développement, hébergement, supervision | clé/jeton | — | — | 3 : MK NG PD |  | faible | C130 |
| 2084 | Dumpling AI | IA | clé/jeton | — | — | 3 : AP MK PD |  | faible | C130 |
| 2085 | Gotify | Autre | clé/jeton / personnalisée | — | — | 3 : AP N8 PD |  | faible | C131 |
| 2086 | Hacker News | Autre | — | — | décl. PD 2 | 3 : AP N8 PD |  | faible | C131 |
| 2087 | Home Assistant | Objets connectés | clé/jeton | — | — | 3 : MK N8 PD |  | faible | C131 |
| 2088 | Marketstack | Autre | clé/jeton | — | — | 3 : N8 NG PD |  | faible | C131 |
| 2089 | Nanonets | Développement, hébergement, supervision | Basic | — | — | 3 : MK NG PD |  | faible | C131 |
| 2090 | Olostep | Développement, hébergement, supervision | clé/jeton | — | — | 3 : MK NG PD |  | faible | C131 |
| 2091 | ScrapingBee | Développement, hébergement, supervision | clé/jeton | — | — | 3 : MK NG PD |  | faible | C131 |
| 2092 | Signl4 | Développement, hébergement, supervision | clé/jeton | — | — | 3 : MK N8 PD |  | faible | C131 |
| 2093 | SwarmNode | IA | clé/jeton | — | — | 3 : AP MK PD |  | faible | C131 |
| 2094 | Human in the Loop | IA | — | [APIs.guru : zapier.com:nla](https://api.apis.guru/v2/specs/zapier.com/nla/1.0.0/openapi.json) | — | 2 : MK ZP | 177 | faible | C131 |
| 2095 | Wati | Autre | — | — | décl. PD 2 | 2 : PD ZP | 336 | faible | C131 |
| 2096 | Runkeeper | Autre | — | — | — | 2 : MK ZP | 408 | faible | C131 |
| 2097 | Sendblue | IA | — | — | décl. PD 2 | 2 : PD ZP | 446 | faible | C131 |
| 2098 | Base44 | IA | personnalisée | — | décl. AP 1 | 2 : AP ZP | 441 | faible | C131 |
| 2099 | LearningSuite | Formation, éducation | — | — | — | 2 : MK ZP | 504 | faible | C131 |
| 2100 | Opus Clip | IA | — | — | — | 2 : MK ZP | 610 | faible | C132 |
| 2101 | Ortto | Autre | — | — | décl. PD 1 | 2 : PD ZP | 682 | faible | C132 |
| 2102 | Atera | Développement, hébergement, supervision | — | — | — | 2 : MK ZP | 635 | faible | C132 |
| 2103 | ProveSource | Autre | — | — | — | 2 : PD ZP | 658 | faible | C132 |
| 2104 | Zip Archive API | Autre | — | — | — | 2 : PD ZP | 706 | faible | C132 |
| 2105 | WebinarKit | Autre | — | — | décl. PD 1 | 2 : PD ZP | 840 | faible | C132 |
| 2106 | Grok by xAI | IA | clé/jeton | — | — | 2 : AP ZP | 884 | faible | C132 |
| 2107 | Bloom Growth | Autre | — | — | décl. PD 3 | 2 : PD ZP | 874 | faible | C132 |
| 2108 | Luxafor | Objets connectés | — | — | — | 2 : MK ZP | 847 | faible | C132 |
| 2109 | Smiirl | Autre | — | — | — | 2 : PD ZP | 901 | faible | C132 |
| 2110 | MCP Client by Zapier | IA | — | [APIs.guru : zapier.com:nla](https://api.apis.guru/v2/specs/zapier.com/nla/1.0.0/openapi.json) | — | 2 : MK ZP | 854 | faible | C132 |
| 2111 | Teachery | Formation, éducation | — | — | — | 2 : MK ZP | 856 | faible | C132 |
| 2112 | Xperiencify | Formation, éducation | — | — | décl. PD 1 | 2 : PD ZP | 943 | faible | C132 |
| 2113 | Transkriptor | IA | — | — | — | 2 : MK ZP | 882 | faible | C132 |
| 2114 | Teachworks | Formation, éducation | — | — | — | 2 : MK ZP | 897 | faible | C132 |
| 2115 | leadPops | Autre | — | — | — | 2 : PD ZP | 990 | faible | C133 |
| 2116 | Reclaim AI | IA | — | — | — | 2 : MK ZP | 1010 | faible | C133 |
| 2117 | Relevance AI | IA | — | — | — | 2 : PD ZP | 1158 | faible | C133 |
| 2118 | GoodBarber | Développement, hébergement, supervision | — | — | — | 2 : MK ZP | 1181 | faible | C133 |
| 2119 | SchoolMaker | Formation, éducation | — | — | — | 2 : MK ZP | 1191 | faible | C133 |
| 2120 | Keygen | Autre | — | — | — | 2 : PD ZP | 1198 | faible | C133 |
| 2121 | Manus | IA | clé/jeton | — | décl. AP 2 | 2 : AP ZP | 1313 | faible | C133 |
| 2122 | Rev | Autre | — | — | décl. PD 1 | 2 : PD ZP | 1283 | faible | C133 |
| 2123 | magicplan | IA | — | — | — | 2 : MK ZP | 1218 | faible | C133 |
| 2124 | Visualping | IA | — | — | décl. PD 3 | 2 : PD ZP | 1358 | faible | C133 |
| 2125 | Sonix | Autre | — | — | décl. PD 1 | 2 : PD ZP | 1353 | faible | C133 |
| 2126 | FreshLearn | Formation, éducation | — | — | — | 2 : PD ZP | 1321 | faible | C133 |
| 2127 | Vestaboard | Autre | — | — | décl. PD 1 | 2 : PD ZP | 1370 | faible | C133 |
| 2128 | TOPdesk | Autre | — | — | décl. PD 7 | 2 : PD ZP | 1861 | faible | C133 |
| 2129 | DealMachine | Autre | — | — | décl. PD 1 | 2 : PD ZP | 1448 | faible | C133 |
| 2130 | LightSpeed VT | Formation, éducation | — | — | décl. PD 1 | 2 : PD ZP | 1432 | faible | C134 |
| 2131 | Mentortools | Formation, éducation | — | — | — | 2 : MK ZP | 1318 | faible | C134 |
| 2132 | LaunchDarkly | Autre | — | [APIs.guru : launchdarkly.com](https://api.apis.guru/v2/specs/launchdarkly.com/5.3.0/swagger.json) | décl. PD 3 | 2 : PD ZP | 1642 | faible | C134 |
| 2133 | Noloco | Développement, hébergement, supervision | — | — | — | 2 : MK ZP | 1532 | faible | C134 |
| 2134 | Heyzine | Autre | — | — | — | 2 : PD ZP | 1573 | faible | C134 |
| 2135 | KingSumo | Autre | — | — | — | 2 : PD ZP | 1681 | faible | C134 |
| 2136 | Nudgify | Autre | — | — | — | 2 : PD ZP | 1674 | faible | C134 |
| 2137 | Chatling | IA | clé/jeton | — | décl. AP 2 | 2 : AP ZP | 1617 | faible | C134 |
| 2138 | Meetgeek.ai | IA | — | — | — | 2 : MK ZP | 1636 | faible | C134 |
| 2139 | Wbiztool | Autre | — | — | — | 2 : PD ZP | 1637 | faible | C134 |
| 2140 | Gleap | Autre | — | — | décl. PD 2 | 2 : PD ZP | 1759 | faible | C134 |
| 2141 | Site24x7 | Développement, hébergement, supervision | — | — | — | 2 : MK ZP | 1863 | faible | C134 |
| 2142 | IP2Location | Autre | — | [APIs.guru : ip2location.com:geolocation](https://api.apis.guru/v2/specs/ip2location.com/geolocation/1.0/openapi.json) | — | 2 : PD ZP | 1896 | faible | C134 |
| 2143 | Sendoso | Autre | — | — | décl. PD 2 | 2 : PD ZP | 2379 | faible | C134 |
| 2144 | Rise | Formation, éducation | — | — | — | 2 : PD ZP | 2010 | faible | C134 |
| 2145 | Pickaxe | IA | — | — | — | 2 : MK ZP | 1979 | faible | C135 |
| 2146 | Passcreator | Autre | — | — | décl. PD 3 | 2 : PD ZP | 2007 | faible | C135 |
| 2147 | LIME Go | Autre | — | — | — | 2 : PD ZP | 2056 | faible | C135 |
| 2148 | Orca Scan | Autre | — | — | décl. PD 2 | 2 : PD ZP | 2180 | faible | C135 |
| 2149 | OCR Web Service | Autre | — | — | — | 2 : PD ZP | 2097 | faible | C135 |
| 2150 | Motive | Objets connectés | — | — | décl. PD 2 | 2 : PD ZP | 2214 | faible | C135 |
| 2151 | Urlbox | Développement, hébergement, supervision | — | — | — | 2 : MK ZP | 2159 | faible | C135 |
| 2152 | Remote | Autre | — | — | décl. PD 3 | 2 : PD ZP | 2330 | faible | C135 |
| 2153 | AEvent | Autre | — | — | décl. PD 1 | 2 : PD ZP | 2221 | faible | C135 |
| 2154 | SalesHandy | IA | — | — | — | 2 : MK ZP | 2260 | faible | C135 |
| 2155 | Pitchlane | Autre | — | — | décl. PD 3 | 2 : PD ZP | 2399 | faible | C135 |
| 2156 | Alpaca | Autre | — | — | — | 2 : PD ZP | 2622 | faible | C135 |
| 2157 | Grade.us | Autre | — | — | — | 2 : PD ZP | 2390 | faible | C135 |
| 2158 | Switchy.io | IA | — | — | — | 2 : MK ZP | 2402 | faible | C135 |
| 2159 | Teach 'n Go | Formation, éducation | — | — | décl. PD 2 | 2 : PD ZP | 2496 | faible | C135 |
| 2160 | LifterLMS | Formation, éducation | — | — | — | 2 : PD ZP | 2418 | faible | C136 |
| 2161 | Tadabase | Développement, hébergement, supervision | — | — | — | 2 : MK ZP | 2404 | faible | C136 |
| 2162 | Abstract | Autre | — | [APIs.guru : abstractapi.com:geolocation](https://api.apis.guru/v2/specs/abstractapi.com/geolocation/1.0.0/openapi.json) | — | 2 : PD ZP | 2475 | faible | C136 |
| 2163 | Planpoint | Autre | — | — | — | 2 : PD ZP | 2515 | faible | C136 |
| 2164 | Screenshot API | Autre | — | — | — | 2 : PD ZP | 2513 | faible | C136 |
| 2165 | TellScale | Développement, hébergement, supervision | — | — | — | 2 : MK ZP | 2474 | faible | C136 |
| 2166 | SourceForge | Autre | — | — | décl. PD 1 | 2 : PD ZP | 2604 | faible | C136 |
| 2167 | Hippo Video | Autre | — | — | décl. PD 1 | 2 : PD ZP | 2692 | faible | C136 |
| 2168 | Flenski | Développement, hébergement, supervision | — | — | — | 2 : MK ZP | 2595 | faible | C136 |
| 2169 | Flixcheck | Développement, hébergement, supervision | — | — | — | 2 : MK ZP | 2557 | faible | C136 |
| 2170 | Action1 | Autre | — | — | — | 2 : PD ZP | 2648 | faible | C136 |
| 2171 | Leverly | Autre | — | — | — | 2 : PD ZP | 2620 | faible | C136 |
| 2172 | SpamCheck.ai | Autre | — | — | — | 2 : PD ZP | 2764 | faible | C136 |
| 2173 | AISA - AI Sales Assistant | IA | — | — | — | 2 : MK ZP | 2757 | faible | C136 |
| 2174 | Devolens | Autre | — | — | — | 2 : PD ZP | 2783 | faible | C136 |
| 2175 | Mini Course Generator | Formation, éducation | — | — | — | 2 : MK ZP | 2811 | faible | C137 |
| 2176 | Retriever | Autre | — | — | décl. PD 1 | 2 : PD ZP | 2846 | faible | C137 |
| 2177 | HR Partner | Autre | — | — | — | 2 : PD ZP | 2856 | faible | C137 |
| 2178 | Orsay | Développement, hébergement, supervision | — | — | — | 2 : MK ZP | 2834 | faible | C137 |
| 2179 | Uteach | Formation, éducation | — | — | — | 2 : MK ZP | 2964 | faible | C137 |
| 2180 | Pubrio | Autre | clé/jeton | — | décl. AP 1, PD 1 | 2 : AP PD |  | faible | C137 |
| 2181 | browser-use | Développement, hébergement, supervision | clé/jeton | — | — | 2 : NG PD |  | faible | C137 |
| 2182 | buildkite | Développement, hébergement, supervision | clé/jeton / deux étapes | — | — | 2 : NG PD |  | faible | C137 |
| 2183 | drata | Développement, hébergement, supervision | clé/jeton | — | décl. PD 8 | 2 : NG PD |  | faible | C137 |
| 2184 | devin | Développement, hébergement, supervision | clé/jeton | — | — | 2 : NG PD |  | faible | C137 |
| 2185 | pCloud | Développement, hébergement, supervision | — | — | décl. PD 1 | 2 : MK PD |  | faible | C137 |
| 2186 | Rhombus | Objets connectés | — | — | décl. PD 7 | 2 : MK PD |  | faible | C137 |
| 2187 | Elastic Security | Autre | clé/jeton | — | — | 2 : N8 PD |  | faible | C137 |
| 2188 | FogBugz | Développement, hébergement, supervision | — | — | décl. PD 3 | 2 : MK PD |  | faible | C137 |
| 2189 | ollama | Autre | clé/jeton | — | — | 2 : NG PD |  | faible | C137 |
| 2190 | Zep | IA | — | — | décl. PD 3 | 2 : MK PD |  | faible | C138 |
| 2191 | chatbotkit | Autre | clé/jeton | — | — | 2 : NG PD |  | faible | C138 |
| 2192 | Crowdin | Développement, hébergement, supervision | — | — | décl. PD 3 | 2 : MK PD |  | faible | C138 |
| 2193 | expofp | Autre | clé/jeton | — | — | 2 : NG PD |  | faible | C138 |
| 2194 | anchor-browser | Développement, hébergement, supervision | clé/jeton | — | — | 2 : NG PD |  | faible | C138 |
| 2195 | control-d | Autre | clé/jeton | — | — | 2 : NG PD |  | faible | C138 |
| 2196 | DigitalOcean Spaces | Développement, hébergement, supervision | — | — | décl. PD 2 | 2 : MK PD |  | faible | C138 |
| 2197 | Keboola | Développement, hébergement, supervision | — | — | — | 2 : MK PD |  | faible | C138 |
| 2198 | Qualiobee | Formation, éducation | — | — | décl. PD 3 | 2 : MK PD |  | faible | C138 |
| 2199 | Runware | IA | clé/jeton | — | — | 2 : AP PD |  | faible | C138 |
| 2200 | accuweather | Autre | clé/jeton | — | — | 2 : NG PD |  | faible | C138 |
| 2201 | Custom JS | Développement, hébergement, supervision | — | — | — | 2 : MK PD |  | faible | C138 |
| 2202 | GoDaddy | Développement, hébergement, supervision | — | — | décl. PD 1 | 2 : MK PD |  | faible | C138 |
| 2203 | Issue Badge | Développement, hébergement, supervision | — | — | — | 2 : MK PD |  | faible | C138 |
| 2204 | Leonardo.Ai | IA | — | — | — | 2 : MK PD |  | faible | C138 |
| 2205 | Oxylabs | Développement, hébergement, supervision | — | — | décl. PD 1 | 2 : MK PD |  | faible | C139 |
| 2206 | postman | Développement, hébergement, supervision | clé/jeton | — | décl. PD 1 | 2 : NG PD |  | faible | C139 |
| 2207 | svix | Développement, hébergement, supervision | clé/jeton | — | décl. PD 1 | 2 : NG PD |  | faible | C139 |
| 2208 | Xata | Développement, hébergement, supervision | — | — | — | 2 : MK PD |  | faible | C139 |
| 2209 | 1CRM | Formation, éducation | — | — | — | 2 : MK PD |  | faible | C139 |
| 2210 | cloudflare-browser-rendering | Développement, hébergement, supervision | clé/jeton | — | — | 2 : NG PD |  | faible | C139 |
| 2211 | codacy | Développement, hébergement, supervision | clé/jeton | — | — | 2 : NG PD |  | faible | C139 |
| 2212 | CustomGPT | IA | clé/jeton | — | décl. AP 1, PD 2 | 2 : AP PD |  | faible | C139 |
| 2213 | eodhd-apis | Autre | clé/jeton | — | décl. PD 2 | 2 : NG PD |  | faible | C139 |
| 2214 | ESPY | Développement, hébergement, supervision | — | — | — | 2 : MK PD |  | faible | C139 |
| 2215 | FaunaDB | Développement, hébergement, supervision | — | — | décl. PD 1 | 2 : MK PD |  | faible | C139 |
| 2216 | filetopdf-dev | Développement, hébergement, supervision | clé/jeton | — | — | 2 : NG PD |  | faible | C139 |
| 2217 | finage | Autre | clé/jeton | — | — | 2 : NG PD |  | faible | C139 |
| 2218 | hookdeck | Développement, hébergement, supervision | clé/jeton | — | décl. PD 1 | 2 : NG PD |  | faible | C139 |
| 2219 | klipfolio | Développement, hébergement, supervision | clé/jeton | — | — | 2 : NG PD |  | faible | C139 |
| 2220 | Lighthouse | Développement, hébergement, supervision | — | — | décl. PD 4 | 2 : MK PD |  | faible | C140 |
| 2221 | llmwhisperer | Autre | clé/jeton | — | — | 2 : NG PD |  | faible | C140 |
| 2222 | ngrok | Développement, hébergement, supervision | clé/jeton | — | — | 2 : NG PD |  | faible | C140 |
| 2223 | openweather-api | Autre | clé/jeton | — | — | 2 : NG PD |  | faible | C140 |
| 2224 | Overledger | Développement, hébergement, supervision | — | — | décl. PD 2 | 2 : MK PD |  | faible | C140 |
| 2225 | roboflow | Développement, hébergement, supervision | clé/jeton | — | — | 2 : NG PD |  | faible | C140 |
| 2226 | Supabase Management | Développement, hébergement, supervision | — | — | décl. PD 1 | 2 : MK PD |  | faible | C140 |
| 2227 | addressfinder | Autre | clé/jeton | — | — | 2 : NG PD |  | faible | C140 |
| 2228 | addresszen | Autre | clé/jeton | — | — | 2 : NG PD |  | faible | C140 |
| 2229 | api-ninjas | Développement, hébergement, supervision | clé/jeton | — | — | 2 : NG PD |  | faible | C140 |
| 2230 | astica-ai | Développement, hébergement, supervision | clé/jeton | — | — | 2 : NG PD |  | faible | C140 |
| 2231 | autom | Autre | clé/jeton | — | — | 2 : NG PD |  | faible | C140 |
| 2232 | big-data-cloud | Autre | clé/jeton | — | — | 2 : NG PD |  | faible | C140 |
| 2233 | Bot9 | IA | — | — | — | 2 : MK PD |  | faible | C140 |
| 2234 | browserbase | Développement, hébergement, supervision | clé/jeton | — | décl. PD 1 | 2 : NG PD |  | faible | C140 |
| 2235 | bugsnag | Développement, hébergement, supervision | clé/jeton | — | décl. PD 3 | 2 : NG PD |  | faible | C141 |
| 2236 | Chaindesk | IA | clé/jeton | — | décl. PD 1 | 2 : AP PD |  | faible | C141 |
| 2237 | Cisco Webex | Autre | OAuth2 | — | décl. N8, PD 1 | 2 : N8 PD |  | faible | C141 |
| 2238 | Cloudmersive | Développement, hébergement, supervision | — | — | — | 2 : MK PD |  | faible | C141 |
| 2239 | code-climate | Développement, hébergement, supervision | clé/jeton | — | — | 2 : NG PD |  | faible | C141 |
| 2240 | codemagic | Développement, hébergement, supervision | clé/jeton | — | — | 2 : NG PD |  | faible | C141 |
| 2241 | coinmarketcal | Autre | clé/jeton | — | décl. PD 1 | 2 : NG PD |  | faible | C141 |
| 2242 | evenium | Autre | clé/jeton | — | décl. PD 2 | 2 : NG PD |  | faible | C141 |
| 2243 | featherless | Développement, hébergement, supervision | clé/jeton | — | — | 2 : NG PD |  | faible | C141 |
| 2244 | geoapify | Autre | clé/jeton | — | — | 2 : NG PD |  | faible | C141 |
| 2245 | ideal-postcodes | Autre | clé/jeton | [APIs.guru : ideal-postcodes.co.uk](https://api.apis.guru/v2/specs/ideal-postcodes.co.uk/3.7.0/openapi.json) | — | 2 : NG PD |  | faible | C141 |
| 2246 | jigsawstack | Développement, hébergement, supervision | clé/jeton | — | — | 2 : NG PD |  | faible | C141 |
| 2247 | parsera | Développement, hébergement, supervision | clé/jeton | — | — | 2 : NG PD |  | faible | C141 |
| 2248 | Peaka | Développement, hébergement, supervision | — | — | — | 2 : MK PD |  | faible | C141 |
| 2249 | Pexels | IA | — | — | décl. PD 2 | 2 : MK PD |  | faible | C141 |
| 2250 | Philips Hue | Autre | OAuth2 | — | décl. PD 3 | 2 : N8 PD |  | faible | C142 |
| 2251 | piloterr | Autre | clé/jeton | — | — | 2 : NG PD |  | faible | C142 |
| 2252 | rollbar | Développement, hébergement, supervision | clé/jeton | — | — | 2 : NG PD |  | faible | C142 |
| 2253 | serply | Autre | clé/jeton | — | — | 2 : NG PD |  | faible | C142 |
| 2254 | Strale | IA | clé/jeton | — | — | 2 : AP PD |  | faible | C142 |
| 2255 | terraform | Développement, hébergement, supervision | clé/jeton | — | décl. PD 1 | 2 : NG PD |  | faible | C142 |
| 2256 | the-odds-api | Autre | clé/jeton | — | décl. PD 2 | 2 : NG PD |  | faible | C142 |
| 2257 | tomtom | Autre | clé/jeton | [APIs.guru : tomtom.com:maps](https://api.apis.guru/v2/specs/tomtom.com/maps/1.0.0/openapi.json) | — | 2 : NG PD |  | faible | C142 |
| 2258 | Tuya | Objets connectés | — | — | décl. PD 1 | 2 : MK PD |  | faible | C142 |
| 2259 | Undetectable AI | IA | — | — | — | 2 : MK PD |  | faible | C142 |
| 2260 | Perplexity AI | IA | clé/jeton | — | — | 2 : AP MK |  | faible | C142 |
| 2261 | bugbug | Développement, hébergement, supervision | clé/jeton | — | décl. PD 3 | 2 : NG PD |  | faible | C142 |
| 2262 | capturekit | Développement, hébergement, supervision | clé/jeton | — | — | 2 : NG PD |  | faible | C142 |
| 2263 | Chatfly | IA | clé/jeton | — | — | 2 : AP PD |  | faible | C142 |
| 2264 | Confection | Développement, hébergement, supervision | — | — | décl. PD 3 | 2 : MK PD |  | faible | C142 |
| 2265 | csvbox | Développement, hébergement, supervision | Basic | — | décl. PD 2 | 2 : NG PD |  | faible | C143 |
| 2266 | DocumentPro | IA | clé/jeton | — | décl. AP 1, PD 1 | 2 : AP PD |  | faible | C143 |
| 2267 | Genderize | Développement, hébergement, supervision | — | — | — | 2 : MK PD |  | faible | C143 |
| 2268 | geokeo | Autre | clé/jeton | — | — | 2 : NG PD |  | faible | C143 |
| 2269 | groqcloud | Autre | clé/jeton | — | — | 2 : NG PD |  | faible | C143 |
| 2270 | NioLeads | Développement, hébergement, supervision | — | — | décl. PD 1 | 2 : MK PD |  | faible | C143 |
| 2271 | ocrspace | Autre | clé/jeton | — | — | 2 : NG PD |  | faible | C143 |
| 2272 | ScrapeNinja | Développement, hébergement, supervision | — | — | — | 2 : MK PD |  | faible | C143 |
| 2273 | SiteSpeakAI | IA | clé/jeton | — | décl. AP 1, PD 1 | 2 : AP PD |  | faible | C143 |
| 2274 | aivoov | Autre | clé/jeton | — | — | 2 : NG PD |  | faible | C143 |
| 2275 | apexverify | Autre | clé/jeton | — | — | 2 : NG PD |  | faible | C143 |
| 2276 | BippyBox | Objets connectés | — | — | — | 2 : MK PD |  | faible | C143 |
| 2277 | Brave Search | Autre | clé/jeton | — | — | 2 : AP PD |  | faible | C143 |
| 2278 | ChainAware.AI | IA | clé/jeton | — | — | 2 : AP PD |  | faible | C143 |
| 2279 | crawlbase | Développement, hébergement, supervision | clé/jeton | — | — | 2 : NG PD |  | faible | C143 |
| 2280 | e2b | Développement, hébergement, supervision | clé/jeton | — | — | 2 : NG PD |  | faible | C144 |
| 2281 | honeybadger | Développement, hébergement, supervision | Basic | — | — | 2 : NG PD |  | faible | C144 |
| 2282 | IdentityCheck | Développement, hébergement, supervision | — | — | — | 2 : MK PD |  | faible | C144 |
| 2283 | IP2Proxy | Développement, hébergement, supervision | — | — | — | 2 : MK PD |  | faible | C144 |
| 2284 | ipstack | Autre | clé/jeton | — | — | 2 : NG PD |  | faible | C144 |
| 2285 | Llama AI | IA | — | — | — | 2 : MK PD |  | faible | C144 |
| 2286 | mails.so | Développement, hébergement, supervision | — | — | — | 2 : MK PD |  | faible | C144 |
| 2287 | Muna | IA | clé/jeton | — | — | 2 : AP PD |  | faible | C144 |
| 2288 | Needle | IA | — | — | — | 2 : MK PD |  | faible | C144 |
| 2289 | Orimon | Autre | clé/jeton | — | décl. AP 1 | 2 : AP PD |  | faible | C144 |
| 2290 | phrase | Développement, hébergement, supervision | clé/jeton | — | décl. PD 3 | 2 : NG PD |  | faible | C144 |
| 2291 | Reverse Contact | Développement, hébergement, supervision | — | — | — | 2 : MK PD |  | faible | C144 |
| 2292 | scrapingant | Développement, hébergement, supervision | clé/jeton | — | — | 2 : NG PD |  | faible | C144 |
| 2293 | Temi | Autre | — | — | décl. PD 1 | 2 : MK PD |  | faible | C144 |
| 2294 | Verifi.Email | Développement, hébergement, supervision | — | — | — | 2 : MK PD |  | faible | C144 |
| 2295 | Adobe Workfront | Développement, hébergement, supervision | OAuth2 | — | — | 2 : MK NG |  | faible | C145 |
| 2296 | agentql | Développement, hébergement, supervision | clé/jeton | — | — | 2 : NG PD |  | faible | C145 |
| 2297 | agenty | Autre | clé/jeton | — | — | 2 : NG PD |  | faible | C145 |
| 2298 | alchemy | Développement, hébergement, supervision | clé/jeton | — | décl. PD 1 | 2 : NG PD |  | faible | C145 |
| 2299 | alpha-vantage | Autre | clé/jeton | — | — | 2 : NG PD |  | faible | C145 |
| 2300 | ambient-weather | Autre | clé/jeton | — | — | 2 : NG PD |  | faible | C145 |
| 2301 | API Labz | IA | — | — | — | 2 : MK PD |  | faible | C145 |
| 2302 | api-bible | Autre | clé/jeton | — | — | 2 : NG PD |  | faible | C145 |
| 2303 | api-sports | Autre | clé/jeton | — | — | 2 : NG PD |  | faible | C145 |
| 2304 | apiflash | Développement, hébergement, supervision | clé/jeton | — | — | 2 : NG PD |  | faible | C145 |
| 2305 | apilio | Autre | Basic | — | — | 2 : NG PD |  | faible | C145 |
| 2306 | apipie-ai | Développement, hébergement, supervision | clé/jeton | — | — | 2 : NG PD |  | faible | C145 |
| 2307 | appveyor | Développement, hébergement, supervision | clé/jeton | [APIs.guru : appveyor.com](https://api.apis.guru/v2/specs/appveyor.com/1.0.0/swagger.json) | — | 2 : NG PD |  | faible | C145 |
| 2308 | Autocalls | Autre | clé/jeton | — | décl. AP 3 | 2 : AP PD |  | faible | C145 |
| 2309 | Backblaze | Autre | personnalisée | — | décl. AP 1 | 2 : AP PD |  | faible | C145 |
| 2310 | Backendless | Développement, hébergement, supervision | — | — | — | 2 : MK PD |  | faible | C146 |
| 2311 | bart | Autre | clé/jeton | — | — | 2 : NG PD |  | faible | C146 |
| 2312 | battle-net | Autre | OAuth2 | — | — | 2 : NG PD |  | faible | C146 |
| 2313 | bookingmood | Autre | clé/jeton | — | — | 2 : NG PD |  | faible | C146 |
| 2314 | Brand.dev | Développement, hébergement, supervision | — | — | — | 2 : MK PD |  | faible | C146 |
| 2315 | Bumpups | IA | clé/jeton | — | — | 2 : AP MK |  | faible | C146 |
| 2316 | Camb.AI | IA | clé/jeton | — | — | 2 : AP MK |  | faible | C146 |
| 2317 | Canvas LMS | Formation, éducation | OAuth2 | — | — | 2 : MK NG |  | faible | C146 |
| 2318 | census-bureau | Autre | clé/jeton | — | — | 2 : NG PD |  | faible | C146 |
| 2319 | Cflow | Développement, hébergement, supervision | — | — | — | 2 : MK PD |  | faible | C146 |
| 2320 | ChatSonic | Développement, hébergement, supervision | — | — | — | 2 : MK PD |  | faible | C146 |
| 2321 | Chess.com | Autre | — | — | — | 2 : AP MK |  | faible | C146 |
| 2322 | Cockpit | Autre | clé/jeton | — | — | 2 : N8 PD |  | faible | C146 |
| 2323 | coinranking | Autre | clé/jeton | — | — | 2 : NG PD |  | faible | C146 |
| 2324 | college-football-data | Autre | clé/jeton | [APIs.guru : collegefootballdata.com](https://api.apis.guru/v2/specs/collegefootballdata.com/4.4.12/openapi.json) | — | 2 : NG PD |  | faible | C146 |
| 2325 | configcat | Développement, hébergement, supervision | Basic | [APIs.guru : configcat.com](https://api.apis.guru/v2/specs/configcat.com/v1/openapi.json) | — | 2 : NG PD |  | faible | C147 |
| 2326 | conveyor | Autre | clé/jeton | — | — | 2 : NG PD |  | faible | C147 |
| 2327 | corrently | Autre | clé/jeton | [APIs.guru : corrently.io](https://api.apis.guru/v2/specs/corrently.io/2.0.0/openapi.json) | — | 2 : NG PD |  | faible | C147 |
| 2328 | Cortex | Autre | clé/jeton | — | — | 2 : N8 PD |  | faible | C147 |
| 2329 | cronly | Développement, hébergement, supervision | clé/jeton | — | — | 2 : NG PD |  | faible | C147 |
| 2330 | dadata-ru | Autre | Basic | — | — | 2 : NG PD |  | faible | C147 |
| 2331 | Denser.ai | IA | personnalisée | — | — | 2 : AP MK |  | faible | C147 |
| 2332 | DeutschlandGPT | IA | — | — | — | 2 : MK PD |  | faible | C147 |
| 2333 | digicert | Autre | clé/jeton | — | — | 2 : NG PD |  | faible | C147 |
| 2334 | drchrono | Autre | OAuth2 | [APIs.guru : drchrono.com](https://api.apis.guru/v2/specs/drchrono.com/v4 (Hunt Valley)/openapi.json) | — | 2 : NG PD |  | faible | C147 |
| 2335 | dungeon-fighter-online | Autre | clé/jeton | — | — | 2 : NG PD |  | faible | C147 |
| 2336 | Echowin | IA | clé/jeton | — | décl. AP 1 | 2 : AP PD |  | faible | C147 |
| 2337 | enigma | Autre | clé/jeton | — | — | 2 : NG PD |  | faible | C147 |
| 2338 | epic-games | Autre | OAuth2 | — | — | 2 : NG PD |  | faible | C147 |
| 2339 | exist | Autre | OAuth2 | — | — | 2 : NG PD |  | faible | C147 |
| 2340 | felt | Autre | clé/jeton | — | — | 2 : NG PD |  | faible | C148 |
| 2341 | filescan | Développement, hébergement, supervision | clé/jeton | — | — | 2 : NG PD |  | faible | C148 |
| 2342 | financial-data | Autre | clé/jeton | — | — | 2 : NG PD |  | faible | C148 |
| 2343 | Fingertip | Développement, hébergement, supervision | — | — | — | 2 : MK PD |  | faible | C148 |
| 2344 | Fish Audio | IA | clé/jeton | — | — | 2 : MK NG |  | faible | C148 |
| 2345 | fleetbase | Autre | clé/jeton | — | — | 2 : NG PD |  | faible | C148 |
| 2346 | Freshping | Développement, hébergement, supervision | — | — | — | 2 : MK PD |  | faible | C148 |
| 2347 | geocodio | Autre | clé/jeton | — | — | 2 : NG PD |  | faible | C148 |
| 2348 | Gitea | Autre | OAuth2 | — | décl. AP 4 | 2 : AP PD |  | faible | C148 |
| 2349 | globalping | Développement, hébergement, supervision | clé/jeton | — | — | 2 : NG PD |  | faible | C148 |
| 2350 | graphhopper | Autre | clé/jeton | [APIs.guru : graphhopper.com](https://api.apis.guru/v2/specs/graphhopper.com/1.0.0/openapi.json) | — | 2 : NG PD |  | faible | C148 |
| 2351 | Greip | Autre | clé/jeton | — | décl. AP 5 | 2 : AP PD |  | faible | C148 |
| 2352 | heap | Autre | deux étapes | — | — | 2 : NG PD |  | faible | C148 |
| 2353 | here | Autre | clé/jeton | — | décl. PD 1 | 2 : NG PD |  | faible | C148 |
| 2354 | Humantic Ai | Autre | clé/jeton | — | — | 2 : N8 PD |  | faible | C148 |
| 2355 | huntress | Autre | Basic | — | — | 2 : NG PD |  | faible | C149 |
| 2356 | hyperbrowser | Développement, hébergement, supervision | clé/jeton | — | — | 2 : NG PD |  | faible | C149 |
| 2357 | Hystruct | IA | clé/jeton | — | décl. AP 1 | 2 : AP PD |  | faible | C149 |
| 2358 | Instabase | IA | personnalisée | — | décl. AP 1 | 2 : AP MK |  | faible | C149 |
| 2359 | InstaCharts | IA | OAuth2 | — | — | 2 : AP MK |  | faible | C149 |
| 2360 | IPGeolocation.io | Développement, hébergement, supervision | clé/jeton | — | — | 2 : MK NG |  | faible | C149 |
| 2361 | Ko Bo Toolbox | Autre | clé/jeton | — | décl. N8 | 2 : N8 PD |  | faible | C149 |
| 2362 | Levity | Développement, hébergement, supervision | — | — | — | 2 : MK PD |  | faible | C149 |
| 2363 | LIFX | Objets connectés | — | — | — | 2 : MK PD |  | faible | C149 |
| 2364 | LiveSession | IA | clé/jeton | — | décl. AP 1, PD 1 | 2 : AP PD |  | faible | C149 |
| 2365 | logo-dev | Autre | clé/jeton | — | — | 2 : NG PD |  | faible | C149 |
| 2366 | LogSnag | Autre | clé/jeton | — | décl. AP 1 | 2 : AP PD |  | faible | C149 |
| 2367 | Loqate | Développement, hébergement, supervision | — | — | — | 2 : MK PD |  | faible | C149 |
| 2368 | mailboxlayer | Autre | clé/jeton | — | — | 2 : NG PD |  | faible | C149 |
| 2369 | Make | Développement, hébergement, supervision | clé/jeton | — | — | 2 : MK NG |  | faible | C149 |
| 2370 | Minimax | Développement, hébergement, supervision | clé/jeton | — | — | 2 : MK NG |  | faible | C150 |
| 2371 | Misp | Autre | clé/jeton | — | — | 2 : N8 PD |  | faible | C150 |
| 2372 | Monica Crm | Autre | clé/jeton | — | — | 2 : N8 PD |  | faible | C150 |
| 2373 | Murf AI | IA | clé/jeton | — | — | 2 : AP MK |  | faible | C150 |
| 2374 | mx-toolbox | Développement, hébergement, supervision | clé/jeton | — | — | 2 : NG PD |  | faible | C150 |
| 2375 | nele.ai | IA | — | — | — | 2 : MK PD |  | faible | C150 |
| 2376 | nextdns | Autre | clé/jeton | — | — | 2 : NG PD |  | faible | C150 |
| 2377 | Octave | Développement, hébergement, supervision | — | — | — | 2 : MK PD |  | faible | C150 |
| 2378 | OneSimpleApi | Développement, hébergement, supervision | — | — | — | 2 : MK PD |  | faible | C150 |
| 2379 | Open Thesaurus | Autre | — | — | — | 2 : N8 PD |  | faible | C150 |
| 2380 | opencage | Autre | clé/jeton | [APIs.guru : opencagedata.com](https://api.apis.guru/v2/specs/opencagedata.com/1/swagger.json) | — | 2 : NG PD |  | faible | C150 |
| 2381 | osu | Autre | OAuth2 | — | — | 2 : NG PD |  | faible | C150 |
| 2382 | Oura | Autre | OAuth2 / clé/jeton | — | — | 2 : N8 NG |  | faible | C150 |
| 2383 | PDF API Hub | Développement, hébergement, supervision | — | — | — | 2 : MK PD |  | faible | C150 |
| 2384 | Peekalink | Autre | clé/jeton | — | — | 2 : N8 PD |  | faible | C150 |
| 2385 | Peliqan | Développement, hébergement, supervision | — | — | — | 2 : MK PD |  | faible | C151 |
| 2386 | Personal AI | IA | clé/jeton | — | — | 2 : AP MK |  | faible | C151 |
| 2387 | Pod AI | IA | — | — | — | 2 : MK PD |  | faible | C151 |
| 2388 | Post Bin | Autre | — | — | — | 2 : N8 PD |  | faible | C151 |
| 2389 | Predis.ai | Autre | clé/jeton | — | décl. AP 1 | 2 : AP PD |  | faible | C151 |
| 2390 | Productify.ai | IA | — | — | — | 2 : MK PD |  | faible | C151 |
| 2391 | PromptHub | Autre | clé/jeton | — | — | 2 : AP PD |  | faible | C151 |
| 2392 | PromptLayer | IA | — | — | — | 2 : MK PD |  | faible | C151 |
| 2393 | QuintaDB | Développement, hébergement, supervision | — | — | — | 2 : MK PD |  | faible | C151 |
| 2394 | radar | Autre | clé/jeton | — | — | 2 : NG PD |  | faible | C151 |
| 2395 | rapidapi | Développement, hébergement, supervision | clé/jeton | — | — | 2 : NG PD |  | faible | C151 |
| 2396 | rawg-video-games-database | Autre | clé/jeton | [APIs.guru : rawg.io](https://api.apis.guru/v2/specs/rawg.io/v1.0/openapi.json) | — | 2 : NG PD |  | faible | C151 |
| 2397 | Recall.ai | Développement, hébergement, supervision | clé/jeton / personnalisée | — | — | 2 : AP NG |  | faible | C151 |
| 2398 | render | Développement, hébergement, supervision | clé/jeton | — | — | 2 : NG PD |  | faible | C151 |
| 2399 | Roe AI | IA | personnalisée | — | — | 2 : AP MK |  | faible | C151 |
| 2400 | Rudderstack | Développement, hébergement, supervision | — | — | — | 2 : MK PD |  | faible | C152 |
| 2401 | Rundeck | Autre | clé/jeton | — | — | 2 : N8 PD |  | faible | C152 |
| 2402 | Security Scorecard | Autre | clé/jeton | — | — | 2 : N8 PD |  | faible | C152 |
| 2403 | Setmore | IA | deux étapes | — | — | 2 : MK NG |  | faible | C152 |
| 2404 | SmartThings | Objets connectés | — | — | — | 2 : MK PD |  | faible | C152 |
| 2405 | Stability AI | IA | personnalisée | — | — | 2 : AP MK |  | faible | C152 |
| 2406 | Storyblok | Autre | clé/jeton | — | — | 2 : N8 PD |  | faible | C152 |
| 2407 | Strapi | Autre | clé/jeton | — | — | 2 : N8 PD |  | faible | C152 |
| 2408 | tailscale | Développement, hébergement, supervision | clé/jeton / deux étapes | — | — | 2 : NG PD |  | faible | C152 |
| 2409 | TextCortex AI | IA | clé/jeton | — | — | 2 : AP MK |  | faible | C152 |
| 2410 | The Hive | Autre | clé/jeton | — | décl. N8 | 2 : N8 PD |  | faible | C152 |
| 2411 | Travis Ci | Autre | clé/jeton | — | — | 2 : N8 PD |  | faible | C152 |
| 2412 | Twake | Autre | clé/jeton | — | — | 2 : N8 PD |  | faible | C152 |
| 2413 | twelve-data | Autre | clé/jeton | — | — | 2 : NG PD |  | faible | C152 |
| 2414 | Upload to URL | Développement, hébergement, supervision | — | — | — | 2 : MK PD |  | faible | C152 |
| 2415 | Vadoo AI | IA | clé/jeton | — | — | 2 : AP MK |  | faible | C153 |
| 2416 | Vercel | Développement, hébergement, supervision | OAuth2 / clé/jeton / personnalisée | [APIs.guru : vercel.com](https://api.apis.guru/v2/specs/vercel.com/0.0.1/openapi.json) | — | 2 : AP NG |  | faible | C153 |
| 2417 | VirusTotal | Développement, hébergement, supervision | — | — | — | 2 : MK PD |  | faible | C153 |
| 2418 | watsonx.ai | IA | — | — | — | 2 : MK PD |  | faible | C153 |
| 2419 | Wekan | Autre | clé/jeton | — | — | 2 : N8 PD |  | faible | C153 |
| 2420 | YouTrack | Développement, hébergement, supervision | personnalisée | — | décl. AP 2 | 2 : AP MK |  | faible | C153 |
| 2421 | Zeplin | Autre | clé/jeton | — | décl. AP 2 | 2 : AP PD |  | faible | C153 |
| 2422 | Portail public de facturation (annuaire) | Facturation, devis, facturation électronique | OAuth2 client_credentials (PISTE) | OpenAPI 1.11.0 publiée (20 op.) | — | 0 : — |  | très fort | hors cible (plateformes agréées habilitées) |
| 2423 | Indy | Comptabilité, trésorerie, dépenses | — | — | — | 1 : ZP | 2523 | très fort | sans API publique |
| 2424 | API Entreprise | Administration, données publiques, entreprises | jeton (habilitation) | [OpenAPI 3.0.1](https://entreprise.api.gouv.fr/open-api-without-deprecated-paths.yml) ✓ (47 op.) | — | 0 : — |  | très fort | hors cible (administrations et leurs éditeurs) |
| 2425 | API Particulier | Administration, données publiques, entreprises | jeton (habilitation) | [OpenAPI 3.0](https://particulier.api.gouv.fr/open-api-without-deprecated-paths.yml) ✓ (43 op., AGPL-3.0) | — | 0 : — |  | très fort | hors cible (administrations) |
| 2426 | EBICS (banques françaises) | Banque, agrégation bancaire | certificats X.509 (protocole EBICS) | protocole XML, hors HTTP REST | — | 0 : — |  | très fort | hors modèle (signatures EBICS absentes de lyxal_crypto) |
| 2427 | ACD Groupe | Comptabilité, trésorerie, dépenses | — | — | — | 0 : — |  | très fort | sans API publique |
| 2428 | Alan | Paie, RH, temps, recrutement | — | — | — | 0 : — |  | très fort | sans API publique |
| 2429 | Archipad | BTP, chantier, terrain | — | — | — | 0 : — |  | très fort | sans API publique |
| 2430 | Batappli | BTP, chantier, terrain | — | — | — | 0 : — |  | très fort | sans API publique |
| 2431 | Batiprix | BTP, chantier, terrain | — | — | — | 0 : — |  | très fort | sans API publique |
| 2432 | Doctolib | Santé | — | — | — | 0 : — |  | très fort | sans API publique |
| 2433 | Dougs | Comptabilité, trésorerie, dépenses | — | — | — | 0 : — |  | très fort | sans API publique |
| 2434 | Eurecia | Paie, RH, temps, recrutement | — | — | — | 0 : — |  | très fort | sans API publique |
| 2435 | Extrabat | BTP, chantier, terrain | clé (sur demande) | — | — | 0 : — |  | très fort | sans API publique |
| 2436 | Fygr | Comptabilité, trésorerie, dépenses | — | — | — | 0 : — |  | très fort | sans API publique |
| 2437 | Graneet | BTP, chantier, terrain | — | — | — | 0 : — |  | très fort | sans API publique |
| 2438 | HelloWork | Paie, RH, temps, recrutement | — | — | — | 0 : — |  | très fort | sans API publique |
| 2439 | Henrri | Facturation, devis, facturation électronique | — | — | — | 0 : — |  | très fort | sans API publique |
| 2440 | Infogreffe | Administration, données publiques, entreprises | — | — | — | 0 : — |  | très fort | sans API publique |
| 2441 | Legalstart | Juridique | — | — | — | 0 : — |  | très fort | sans API publique |
| 2442 | Maiia | Santé | — | — | — | 0 : — |  | très fort | sans API publique |
| 2443 | Malt | Paie, RH, temps, recrutement | — | — | — | 0 : — |  | très fort | sans API publique |
| 2444 | Mooncard | Comptabilité, trésorerie, dépenses | — | — | — | 0 : — |  | très fort | sans API publique |
| 2445 | Obat | BTP, chantier, terrain | — | — | — | 0 : — |  | très fort | sans API publique |
| 2446 | Onaya | BTP, chantier, terrain | — | — | — | 0 : — |  | très fort | sans API publique |
| 2447 | OpenPaye | Paie, RH, temps, recrutement | — | — | — | 0 : — |  | très fort | sans API publique |
| 2448 | Planity | Agenda, rendez-vous, réservation | — | — | — | 0 : — |  | très fort | sans API publique |
| 2449 | Sage Batigest | BTP, chantier, terrain | — | — | — | 0 : — |  | très fort | sans API publique |
| 2450 | Tolteck | BTP, chantier, terrain | — | — | — | 0 : — |  | très fort | sans API publique |
| 2451 | WaveSoft | ERP, gestion commerciale | — | — | — | 0 : — |  | très fort | sans API publique |
| 2452 | Zervant | Facturation, devis, facturation électronique | — | — | — | 0 : — |  | très fort | sans API publique |
| 2453 | EDI Douane par API (DGDDI) | Administration, données publiques, entreprises | OAuth2 (compte API, certification de la solution) | contrats de service PDF, messages XML | appels de la Douane vers l'opérateur | 0 : — |  | très fort | plan propre (certification de la Douane) |
| 2454 | API DSP2 des banques | Banque, agrégation bancaire | OAuth2 et certificats eIDAS (agrément ACPR) | selon la banque | — | 0 : — |  | très fort | hors cible (agrément AISP ou PISP) |
| 2455 | FranceConnect, ProConnect | Identité, sécurité | OpenID Connect (habilitation DataPass) | découverte OpenID Connect | — | 0 : — |  | très fort | hors cible (fournisseur d'identité de lyxal_auth) |
| 2456 | API réservées aux administrations (Impôt particulier, R2P, FICOBA, SFiP, CNAM, Ingres, API DECP) | Administration, données publiques, entreprises | habilitation DataPass ou convention | Swagger publiés (`betagouv/api_gouv_swaggers`) | — | 0 : — |  | très fort | hors cible (administrations) |

## Annexe : services présents dans une seule plateforme

Longue traîne : connecteurs écrits à la demande (générateur depuis la spécification du service), après les
lots C. Noms tels que publiés par la plateforme.

### Zapier seulement (1533)

17hats · 1FIT · 360dialog · 4aGoodCause · 4Degrees · 97Display · Abby Connect · ABC Glofox · ABC GymSales · ABC Sales AI · ABC Trainerize · Academy by Coassemble · Acadimiat · Accelevents · Access Raise · AccessAlly · Accredible Certificates · Act! · Act-On · Actionstep · Active Knocker · ActiveCampaign Postmark · ActiveCollab · AddCal · Adestra · Admiral · Adversus Dialer · AdvicePay · Advyzon · Aesthetic Record EMR · Aesthetix CRM · Affiliatly · AFrame · Ageless AI · Agency Elephant · AgencyBloc · AgencyIQ Powered by SIAA · Agent 3000 · AgentFire · AgentLocator · Agents · Agillic · Agolix · Agorapulse · ahead · AI Guardrails by Zapier · Airwallex · Aisle Planner · Akiflow · Albacross · Albi · Alert Communications · Aliaddo · Ally Hub · Aloware · AlterEstate · Altos Research · Amazon EC2 · AMcards.com · Analytic Call Tracking · Anedot · AnswerConnect · AnswerFirst · AnswerForce · Answering Service Care · Anthill · Any.do Personal · Apizeal · Apotheo · App Status by Zapier · Appbot · AppointmentCore · Appointy · Approveit · AppSorteos · Apptoto · Appzi · Archie · Arthur Online · Assembly.com · AtClosing · Atlas AI Revenue Engine · ATS Anywhere · Auctria · Audienceful · AudioPen · Aura · Autopilot Journeys · AutoRemote · AVANSER · AvenueHQ · Awin · axiom.ai · AZEOO · B1G1 · B2B Wave · Back At You · Back in Stock · BackNine Insurance · Bakuraku Shinsei/Keihiseisan · Bambelo · Bark · Base64 Encoder/Decoder · BatchLeads · bCast · BDOW (FKA Sumo) · BDX Leads · Beambox · Beetexting · Benchmark Email Classic · Bento · Beside · Better Agency · BetterWorld · Beyonk · BillBjorn · Billdr Pro · Billetto · Billetweb · Bitrix24 CRM · BizConnect · Bizzabo · Bkper · Blaze.ai · Blinq · Bloom · Bloomerang Fundraising · Blueshift · Bmby · BNDL · Boast · BodyGraph · Bold Commerce · BombBomb.com · Bonsai · BONZO · bookingkit · Bookly · BookSpot · BoomTown · Boond · Boostapp · BoothBook Classic · BOSSDesk · Bouncie · Bowimi · BQE CORE · Brandfolder · Breakthrough · BreezeDoc · Bright Sites · Brightcall.ai · BrightHR · BrightManager · Brivity · BrokerEngine · Brokerkit · BTWB · Bubbles · Bucket.io 2.0 · Builder Prime · Building Stack · BulkSMS.com · bunq · Business App · Business Pilot · busybusy · Buying Buddy · Buzz · Cakemail · CalendarApp · Calendesk · Call Loop 2.0 · Call Tools PCC · Calldrip · Campaigner · CampLegal · Campwire · CandidateZip Resume/Job Parser · Canopy Connect · Canto · Captivate · Captivated · CaratIQ · Carbon Voice · Carbone.io · Cardtapp · CartonCloud · CartStack · Case Status · Casebook · CASEpeer · Cash Flow Portal · Cassidy · Castos · CauseVox · Celebrity Agent · Cellcast · Centerpoint Connect · Central AI · Cerca · Certileads · Chameleon · ChangeTower · Channeltivity · Chanty · ChargeAutomation · ChargeDesk · ChatBot.com · ChatDaddy · Chatlio · Chatter · Check Cherry · Checkin.no · Checkout Page · CheckoutJoy · Cheddar Up · Chekkit · Cheqroom · Chiirp · Churn Buster · CIM · Cin7 Core Inventory · CircleLoop · Cirkus · Cirqll · ClaimWizard · Clarity CRM · Clarra · Class Manager · Clearstream · Click to Buy Services · ClickBank · ClickMagick · Client Diary · Client Dispute Manager · ClientSuccess · Clienty · Climbo 2.0 · Cling · Clinicminds · CliqForms · ClockShark · Cloud Attract · CloudSpot · Club OS · Club Systems · Clubworx · Clulo · Coach Catalyst · CoachAccountable · Cobot · Coderbyte · Coevera · Cognism Prospector · Collage HR · Collect.chat · Commas · Common Room · commonsku · Commune · Communi App · Communities CRM · Community · Commusoft · Compass · Comu · Concord CLM · Condens · Cone · Confido Legal · Confluence Cloud · Connectif · ConnectWise Manage · CONSENSUS · Contractor Commerce · Contractor Foreman · Contractor+ · Contrast · Convert Forms · ConvertAPI PDF Tools · ConvertCalculator · ConvertFlow · Convertlabs · Convertri · Convirza · Convoso · Coopel · CoPilot AI · COR · Corpay One · CoSchedule · CosmoLex · Coupon Carrier · Coursebox LMS · CourseStorm · Covve Scan · Coworks · CozyCal · Createsend · Credly · Crelate · CRM in Cloud · CRM PipeRun · Cronfree Time Scheduler · Crowdcast · Curb Hero · CurrentClient · Customers.ai · Cvent · CYPHER Learning · Dakno · Dante Systems · Darwin CX · Dashly · DataScope Forms · Day AI · Day One · Dazos CRM · Deadline Funnel · deal.ai · Dealership Drive · DecisionVault · Deep Lawn · Delenta · Delivra · DeltaNet CRM · Deluxer · DenGro · Deskpro · Destination Motivation · Details Flowers · Dialfire · DialZara · Didit · Digidom · Digify · DigiMember · DigitalChalk · Direct Mail · Disciple · Disco · DisputeFox · Docamatic · DocketManager · Docketwise · DocSend · Documo · DocuPost Postal Mail · DoiT · DonorDock · Doodle · DoorLoop · DOPE360 · dot. cards · Dotloop · Double · Double HQ · Double Nickel · DPD · DragApp · DreamApply · DripJobs · Drive Chat · Drop Cowboy · Dubsado · E-Cinch · E-junkie · Earth Class Mail · Easify · Easybizy · EasyFTP · EasyMe · EasyPractice · EasyRoutes · EasyWebinar · eboov · ebuero · Econodata · EcoSend · EDlumina · edoobox · Edpay · Eduzz · EFC Aquila · EKM · Elective · Elfsight AI Chatbot · Elfsight Forms · Elfsquad CPQ · Ellie · EmbedSocial · Emitrr · EMnify · Employee Advocacy by Sprout Social · Employment Hero Payroll Software · Enalyzer · Encircle · Endear · EnergySage · EngageBay Marketing · Engaz CRM · EnquiryBox · Entegral Base · Envoy for Visitors · Epos Now · Epson Connect · Erply · Esabora · Escala · eSignatures.com · Estimate Rocket · Etrafficers · Evalandgo · Event Intelligence · EventCreate · Eventify · EventTemple · Everfit · Every.org · EveryAction · EveryChat · Evessio · eviivo · eWaiverPro Digital Waivers · Eworks · Exercise.com · Exly · Experience.com · Experiences App · Explee · Explodely · ezeep printing · Ezekia · EZLynx · Ezus · Fabric · Facture.net · Fantastical · Farmbrite · FastBots · FastSocial · Feathr · FeatPaper · Featurebase · Feefo · Fello · Fence Cloud · Fergus · Field Service Management / Powered by GPS Insight · Fieldfolio · Fieldnotes · Files By Zapier · Filevine · Financial Cents · FINOM · Firebase / Firestore · fitbox · FitBudd · fitDEGREE · FITR · Fixflo · Flashquotes · Flex Catering · FLG · Flic · Fliip · Flipsnack · Flokzu · Floorzap · flow.team · Flowdash · FlowSavvy · Fluxx · Flyntlok · Foleon · Followup CRM · Form-Data · FormAfzar · FormBackend · FormDesigner · Formester · Formilla · Formitize · FormKeep · formless · FormRobin · Forms for Slack · forms.app · Fourthwall · Foxit eSign · Foxy.io · FranchiseUNIVERSUM · FreedomSoft · freee · Fresh KDS · Fresh Proposals · Freshcaller · Freshsales Classic · Freshsales Suite · Fundraise Up · Funnelish · Funnelr · FuseBase · FYI · G2 Crowd · GAIL · Gainsight · Gainsight Customer Communities · Gavel · Geekbot · Gender-API.com · Gestioo · Get The Referral · Getsitecontrol · Giddyup · Giftogram · Giggio · Give Lively · Givecloud · GivingTech · Gleam.io · Gleantap · Glibl · Glip · Glue · GMass · Go1 · GoDaddy CRM · GoFundMe Pro · GoHire · GoliathData · Goodcall · GoodDay.work · GoodReviews · Google AI Studio (Gemini) · GoPrep · GoProposal · GoReminders · GorillaDesk · GoSweetSpot · GoTo Connect · GoVisually · GovTribe · Goyzer · Grassrootz · GrazeCart · GreenRope · Greetly · Groove.cm · Groundwork · Grow · Growbots · Growform · GrowPath · Growth99 · Gurucan · Gymdesk · GymFlow · GymMaster · HALDA · Handoff · Handwrite · Hanna CRM · HappyFox · Harness · Harvestr · Hatch · Heights Platform · Hello Audio · Hello Bar · help247.ai · HelpDesk.com · Helpjuice · Hexfit · Hey Rafi · Heyflow · HeyPros · Higher Logic Vanilla · HiHello · Hipsy · HirePOS · Hiro.fm · Hive.co · HL Pro Tools · Hnry · HomeActions · Homebot · Honch · HoneyBook · HoneyCart · Hoops · Horoshop · Hostfully · Hostify · Hostinger · Houzz Pro · HQBeds · HubFit · Hubly · Hudu · HulkApps Form Builder · HumbleFax · Humi · Hvac Quote · iDecide · iDenfy · idloom · IDX Leads · Ignition · iMIS (iAppConnector) · immedio Box · immedio Meetings · Inblog · iNCOM Canada · InflatableOffice · inFlow Inventory · InfluencerSoft · Inmobalia CRM · Instant Roofer · Instiller · InsuranceXDate · Insurgo · Intaker · IntelligenceBank · InventoryBase · Investment Dominator · InvestNext · InvestorBase · InvestorFuse · InvestorLift · InvGate Service Management · Invoco · Invoice2go · InvoiceXpress · Invox · IPInfo · IRIS KashFlow · iSoftpull · iSpeedToLead · iubenda · IXACT Contact CRM · Jackrabbit Class · Jammed · JANDI · JenesisNow · Jetpack Workflow · Jills Office · Jira Service Management Alert · Jira Software Cloud · Jira Software Server · Jitbit Helpdesk · Jobtoolz · Jodie · Join It · Jostle · Jotform Enterprise · Journey · Jumbula · Jump · Juro · Kahunas · Kantata OX · Keela · Keeping · Keller Williams Command · Kenect Text Messaging · Kenko · Kennis.shop · KeyNest · Keystone Academic Solutions · Keystone Lead Flow · Kicksite · Kiflo PRM · Kisi · Kitchen.co · Kiwify · Kiwili · Kizen · Knowify · Koalendar · KonnektiveCRM · Krisp · Kylas CRM · LanderLab · Lantern · Lark · LASSO · LaunchBay · Lawbrokr · Lawcus · LawnPro · LawPay · Laxis · Lead Forensics · Lead Generated · Lead Prosper · Lead Updates · LeadByte · LeadCapture.io Forms · LeadCars · LeadCenter.AI · Leader CRM · LeadExec · Leadfox · Leadpages · LeadQuizzes 3 · LeadsHook · Leadsie · LeadSigma · LeadSimple · LeadWinner.AI · LeagueApps · Leap CRM · LearnUpon · Learnyst · LegalMatch · LegitFit · lemcal · LendingPad · Letterly · LettrLabs · Levitate · LEX Reception · Lexamica · Liaison · Lightspeed Retail POS (X-Series) · Limo Anywhere · LinkedPhone · Linq · Listings To Leads · Livabl · LMN · LoanOfficer.ai · Loanzify · Local Falcon · Local Line · LocalImpact · LocaliQ · LockedOn · Lone Wolf Leads+ · Lone Wolf Relationships · LookBookLink · Loomly · LoopSpark · LoyaltyLoop · Loyalzoo · LSArespond · LumApps · Lumino · Lunacal.ai · Lunatask · Lusha Connect · Luxury Prospect · Lytho · Magento · Magento 2.X · Magnet · MaidCentral · Maidpad · MailingVox · MAILINGWORK · Mailmeteor · Mailmojo · MailMunch · Mailparser · Mailsuite · MailUp · Main Street Sites · Makeswift · ManageEngine ServiceDesk Plus Cloud · ManyRequests · Mapsly · Markate · Marketing 360 · MarketSharp · MarkUp.io · Marlie AI · Maropost Marketing Cloud · Marvelous · Mateo · MATOOL · Maximizer CRM · Mayar · MC Professional · MDirector · ME-QR QR Code · MeasureSquare CRM · Medallia Agile Research · Meera AI · Meet Alfred · meetergo · Meevo · Member Kitchens · MemberSpace · Memoket · Mercury Connect · Mesh · Method CRM · Micole · Microsoft Advertising · Microsoft Exchange · Microsoft Office 365 · Mighty Networks · MightyCall · Mightycause · MightyForms · MiiTel · MindManager · Mindstamp · Minut Smart Home Sensor · Mitti · mloflo · Mobile Message · Mobile Tech RX · Mobilia · Mobilo Card · MOBIT · Modern Events Calendar · MoEngage · Mojo · Moloni · Moneypenny · More Good Reviews · MoreApp · Morningstar AdviserLogic · MoveitPro · Movement · Movepro · Moverbase · Movermate · Moxo · My Hours · My Music Staff · My PT Hub · MyASP · MyCashflow · MyCRM Leads · MyCRM Sync · MyDesk · MyGadgetRepairs · myHomeIQ · myRealPage · mySalesman · Naamly · Nanonets OCR · Nas.com · naturalForms · Nearby Now · NeonCRM · Neos · net2phone · Neto Commerce · Networx · Newie · NextAgency · Nextiva · NGP VAN · NiceJob · Nimbata · Ning · NMI Merchant Central · Nomod · Noota · NoPaperForms · NoteForms · Notifyre SMS · Noto · Notta · Nove · Novi AMS · NoviHome · Novo · NterNow · NUACOM · Objection Proof AI · OBVIO · Octane AI · Octorate · Odoo CRM · Odoo ERP Self Hosted · OfficeRnD · Offorte Proposals · Oktopost · OliverList · Omeda · OmniFocus · ON24 · One Click Contractor · OneCrew · OneLocal LocalContacts · OneLocal LocalReviews · Onepage · OneUp · OnlineAfspraken.nl · OnlineCourseHost.com · onOffice enterprise · onpreo · Ooma Office · OOPSpam · Open Letter Connect · OpenCRM · OpenGov Enterprise Asset Management · OptinMonster · OptiPub · Optix · Otter.ai · Outbound by Enreach · Outfield · Outplay · OVOU · OwnerRez · Packlink PRO · PageProof · Pagewheel · Pagico · Paid Memberships Pro · Paige · Painel do Corretor · PaintScout · Paperbell · Paperless · Paperless Parts · Paperless Pipeline · Paradigm Vendo · Paravo · ParcelPanel · Pardot · Partial.ly · PartySlate Pro · Passion.io · PassKit Coupons · PassKit Membership · Pastel · Pathwright · Pavlok Wearable Device · Payaca · Paythen · PCRecruiter · PDF Blocks · PDF-app · PDFgen · Pensight · PEP Cloud · Perfect Venue · Perfit · Persuite Plus · Pete · PheedLoop · Pic-Time · Pillar · Pingen · Pinterest Lead ads · Pipefile · Piriod · PitBullTax Software · PitchPrfct · Pixie · Pixifi · Pixxi CRM · Placester · Planable · Planning Pod · Planports · PlanSo Forms for WordPress · Planview AgilePlace · Plaud · Pledge · Pledge It for Charities · Pluvo · PocketSuite · Podia · Podpage · Ponto · Pop.store · Poplar · Portal.io · Portals by Helium10 · Posh · PostcardMania · PostGrid Print & Mail · Postpone · Powercall.io · Powered By Text · Powered Now · POWR Form Builder · POWR Popup · Powrbot · Practice Better · PracticePanther Legal Software · PreApp1003 · Precise Petcare · Privyr · ProAgentWebsites.com · ProdataKey · Projul · ProLine · Pronto · Proof · Proofer · PropertyRadar · Prospect CRM · Protiv · Provely · ProWorkflow Classic · Proximity · PT Distinction · PTminder · Publer · pulseM · Pure Chat · PushCallMe · Pushpress · QlickCRM · Qomon · Qooqie Call Tracking · QR Code Maker · QRTIGER QR Code · QShop · QuestionPro Surveys · QuestionScout · QuickCity · QuickMail · Quilgo · Quire · Quiz Maker · Quizify · QuoteMachine · QuoteRUSH · Rabbu · Radio.co · Radius Agent · Radius CRM · RallyUp · Ramsey Pro Portal · rasa.io · RAYNET CRM · RD Station · re:catch · Reach 360 · Real Estate Webmasters · Realaml · Realeflow · RealScout · Realvolve · RealWork · Recras · Recruitly · RecurPost · Red Spot Interactive · Redbooth · Reftab · Regiondo · REI BlackBook · REI Pebble · Relatable · Relate · Releventful · Reloadify · REM-APP · Remember The Milk · REN 360 · RentCheck · Rentometer · RepCard · Replify.ai · Reply.Reviews · Replyrush · Repsly · REsimpli 6.0 · Responder (רב מסר) · Respondi App · Retention.com · RevenueHunt · Review Harvest · Review Rover · ReviewTrackers · Revv · Rezdy · rezora · Richards Building Supply CRM · Ricochet - Speed to Contact · RightSignature · RingCentral Events · RLTRsync · Roezan SMS · Roofr · roomvu · Rosie · Rota.fit Connect · RotaCloud · Rotessa · RouteLogic · Routemize · Routine · RoverPass · RSS Ground · RSVPify · Ruby · Ruler Analytics · Ruly · Runrun.it · Ruzuku · Sailthru · SalesClue · Salesmap · SalesOptima Core · SalesQL · SalesRabbit · SalesScreen · SalesSuite · Salestrekker · SalesViewer · Salsa Engage · SALT · Samdock · Samply · Sansan · SAP Engagement Cloud · Sawyer Tools · SBPay.me · Scarlett Network · Scarlett Network Enhanced · SchoolTracs · Scoop.it · ScoreApp · Scrive · ScuolaSemplice · Seam · Seamless · Seamlss · Searchland · Secureframe · Selar · Sellfy · Sembley · Sembly AI · SendApp · SendJim · Sendmsg (שלח מסר) · SendSafely · SEOHealth · Sequel.io · Sera Systems · Sertifier · ServeManager · Service Fusion · ServiceTrade · servis.ai · Severa · Shade · Shape · Sharetribe · Shipmondo · ShippyPro · Shopkit · Showcase IDX · ShowMojo · SightMill · Sign In Scheduling · SignUpAnywhere · SignUpGenius · Simple Mobile CRM · Simplebooklet · SimpleCert · Simply.Coach · Sinch Engage SMS · SIPcity · SITE123 · SiteCapture · Skedda · SkedPal · Skilljar · Skipio · Slickstream · Slimster · Smart Job Board · Smart Sender · Smarter Contact · SmartMatchApp · SmartOffice · Smily · Smith.ai Chat · Smokeball · Smore · SMS.to · Smshosting · SMSLink · Smsmobileapi · SMSPLANET · Snapchat Lead Generation · Snitcher · Social Post Flow · SocialPilot · Sogolytics · Solidarity Tech · Sophiie · Sortd for Gmail · SortScape · SoTellUs · Soundee · Soundwise · SourceWhale · Spacebring · Spark · Spark Hire · Spark Membership · Speak4 · Spektrix · Sperant · Sphere · Spiky.ai · Spinach AI · Spiro · Splash · Spoki · Sponsy · Spot-Hit · Spotler Mail+ · Sprig · Sprout · Sprout Studio · Spruce · SQL Server · SquadCast · Squarespace Commerce · Squarespace Forms · Stacker Classic · Stampede · Stan · Starbridge · starbuero.de · Startel CMC · Stax · StayFi · Stikkum · StockTwits · Stonly · Stora · Storylane · StoryPrompt · StreamFit · StreamYard · StreetText · Studio Pro · SubcontractorHub · Submittable · Success.co · SugarAI · SumoQuote · Sunsama · Sunwise · Super Dispatch · Super Receptionist · Superhuman Docs · SuperOffice CRM · SuperOps MSP · SuperProfile · Sure Send · Surefire CRM · Surefire Local Platform · SureForms · Survey Booker · SurveyMars · Swapcard Organizer · Sweatpals · SweepBright · SweepWidget · SweetAssist · Swipe Pages · Swit · Switchboard Canvas · Syften · Synap · Synchroteam · SyndicationPro · Synergy · Synthflow AI · SysAid · Tactiq · Talkadot · Talkroute · Tango · Taplio · Tapt · Targetprocess · Tatango · TaxDome · TeamBuildr Strength · Teamup Calendar · Telebroad · Tellephant · Telzio · Tenant Turner · Tentary · Terros · Testimonial · Text In Church · Text Request · Text-Em-All · Textdrip · Textedly · Textellent · Textiful · Textla · TextP2P · TextSpot · Texty Pro · The Customer Factor · The Flybook · The Giving Block · The Receptionist · The Value Builder System™ · TheGenie Marketing Hub · thenty · Things · Thrive Themes · Thryv · ThunderTix · ticket.io · TicketCo · TicketSpice · TikTok Lead Generation · Tilda Publishing · Time To Pet · Timeero · TimeKeeper · TimeRex · Tint Wiz · TinyEmail · TNZ · TOConline · Tokeet · Tokko Broker · Toogo · Toolsey · Top Producer · touchSMS · Tovuti LMS · Track-POD · Trackdesk · Tracker · TradePortal · Trail · TrainerCentral · TrainHeroic · Transax · Transcribe · TravelJoy · Tree-Nation · Treeapp · TrekkSoft · Trevor.io · TripWorks · TrueCoach · TrueReview · trumpet · Trussi · Trustate · TrustedForm · TrustPulse · TrustRadius · TRYTN · Turis · TutorBird · TutorCruncher · Twilio Segment · Twozo CRM · Typedream · Typeform Enterprise (EU) · TypeSafe Jev · Ubeya · Udio · Ulama · Ultimate Member · umsatz.io · Unbiased Pro · Understory · Unicorn Platform · Universe · UpContent · Upfirst · UpGuard · Upnify · Upvoty · Urable · Urlooker · US Global Mail · Usersnap · Usherpa · Vacation Tracker · VanillaSoft · VAUNT · VBO Tickets · Vendasta · Verified Reviews · VerifyPass · Verse · Veryfi OCR · vFairs · viaim · VibeTrack · Vibo · Vidyard · Vinesign by Filevine · Virtualbadge.io · VirtualPostMail · Virtuous CRM · Visme · Visual Visitor · vivenu · Vocal Video · Voiceform · Voicenotes · VoIP.ms · VolunteerHub · Voog · Vplans · VSCO Workspace · WA Notifications and Alerts by SyncMate · WaiverSign · Walcu CRM · Walla · Walla Form · WaniKani · Wave AI · Wave Connect · Wealthbox CRM · WealthCounsel · Web Parser by Zapier · Web Reader by Zapier · Web Search by Zapier · webCRM · WebFX · Webinaris · WebinarJam / EverWebinar · WebinarNinja · Webmecanik Automation · Webpushr · Webtiv · Week Plan · Weeztix · WellnessLiving · WeQuote · WeTravel · WhatsApp Business Messaging · WhatsApp Notifications · WhatsBox · WhatTime · Wheel of Popups · Wheelbase · Wheels Car Rental System · Wherefour · Wherewolf · Whippy · Whova · WhyDonate · WildJar · Willo · Wingmate · Winible · WinSMS · Wisboo · Wise Agent CRM · WishList Member · Wispform · Wizehire · Wodely · Wodify Core · WooSender · Wordsmith AI · Workever · Workona · Worksection · Worksuite · WOZTELL · WP All Export Pro · Wrangle · Writify · Wunderite · Xama Hub · XBuild · XNote · Xoda · Yapla · Yardbook · Yardi Kube · YCloud · Yelp Conversions · Yelp Leads · YouCan · YouLi · Youtrust · Yuccan · Zabun · Zakeke · Zapier Chatbots · Zapier Lead Router · Zapnito · zBuyer.com · zcal · Zeeg · Zeevou · Zeffy · Zengine · Zenlist · ZenMaid · Zenvia Conversion · Zenzap · Zid · Zillow Tech Connect · Zinc · ZipperAgent · Zite · Zivvy · zkipster Events · Zocks · Zoho Backstage · Zoho Billing · Zoho Checkout · Zoho Connect · Zoho CPaaS - formerly ZeptoMail · Zoho FSM · Zoho Webinar · ZOKO · Zomentum · Zoodealio · Zoom Events · Zoom Phone · Zoom Scheduler · Zoom Team Chat · Zuddl · ZyraTalk

### Make seulement (1583)

 MegaConvert · 019 sms · 019 whatsapp · 0CodeUtil · 1001fx · 10to8 · 1net CRM · 1Shot API · 2 Solar · 29 Next · 2all CMS · 2ploon.com - JSON to Ploon Converter · 360Messenger for WhatsApp · 3Scribe Transcription · 4leads · 602 Sofa · 7Loc · 88stacks Image Generator · A&A/FITPASS Calltracking · ABRA FlexiBee · AcademyOcean · Access Charity CRM · Achievers · ActiveMerge · Acuity PPM · Adafruit · AddMe Reviews · AddressVerify · Admanage.ai · ADManager Plus · Adobe CC Libraries · adsfox · Agencyjoy · Agent.AI · Agentalk · AgilePlace · AI Engine · AI Scraper · Ai Studios · AI21 Labs · aico · aiKonnector Human Approvals · Ainoflow · Airiam AI · AirMenu · AiVOOV - Text to Speech · Aladtec · Alexa Internet · AlfaDocs · Algebras · ALITEO · Allthings · AlphaInsider · Alt Text Generator · Altex Marketplace · Alvanda · Amabis data quality · Amazon DynamoDB · Amazon Lambda · Amazon Product Advertising API 5.0 · Amazon Rekognition · Amberscript · Amwork · Anabix CRM · anakin · Anaplan · Anchor Browser Agent · Android · anny · Anysite Web Data · Apifonica · Apify Scraper for LLMs · Apolearn LMS · Apple iOS · Apple Map Links · Apple Push Notifications · Apple Safari · ApptiveGrid · Apptivo · Aragon AI · ArcGIS Field Maps · Arduino · AroundDeal · Asaas · Askara · Aspose · Assembly · Asset Panda · AssistLoop · Astara Connect · Atarim · Atlas · atSpoke · attachmentAV · Attendance GIRITON · Attendu · Atwork · Auchan · Audiense Insights · Aunoa · Autentique · Authvia · Autobound AI · Autocalls AI Phone Calling · AutoContent API · Automate Images - Banner & Ads · Automation Anywhere (Cloud) · Automation Toolbox (ADP Workforce Tools) · Autovit · Autype · Avalara AvaTax · avatartalk-ai · Avex · Avirato · Avisa API · Awaz Ai · AWS KMS/Secrets · AWS Marketplace Entitlements · AWS Marketplace Metering  · AX Semantics · Axelor · Axosoft · Azure AI Foundry · Azure Service Bus · B2cor CRM · B33 · BackgroundErase · Bambuser · Bannerbite · Base.com · Base.vn · Base64.ai · Basecamp 2 · Basecamp 3 · Baseworks · Batch Dailer · Beamery · Beatoven AI · Becon · Beds24 · BeLazy · Bellbird · Benetics AI · Best Buy · beTool · Betterez · Betty Blocks · Bigjpg · BigQuery · Billingo · Billogram · Billomat · Bitcoin API · Bitrix24 · Bitskout · Biyo POS · BizMachine · Bland · Bleez · BlockSurvey · Blooio · Bloomreach · Bluebarry · BlueLink · Bluestone API - PIM · BlueStone API - Public · BlueStone PIM Mediabank · Bol · Boldem · Bolesa App · Bolna · Bolta · Bombbomb · Bookafy · BookedScheduler · bookoly · Boost Note · Boost.space · Borisbot · BotDistrikt · Botsheets · Botsify · Boxflow · Brain Payroll · Brain Pod AI · Braintrust · BranchIS · Brandwatch · Brasil API · Brave · Breakcold · BrideScan · Brightflag · BringData.co · Browserflow for LinkedIn · BSI · BuddyPunch · Buildern · Buk Capacitaciones · BulkPublish · Bullet · Bunny · Burst SMS · Business OS - DATEV · Businesslogic.online · Bybit · Byteplant Email Validator · Caflou · Cal ID · Calamari · Call Fast · Caller Api · calley · Callin.io · CallX.io · Cambrion · Campsite · Candu · Canix · Canvasflare  · Capri · CaptainBook · Captions · Carbon Intensity · Cargoboard Shipping & Tracking · Cargus Romania · Carix · Carrefour · CarsXE API · CartMango · CDP & CRM CareCloud · Ceipal · Cel.ro Marketplace · Celestory · Centiment · Cerebras AI · ChangeCrab · Channels · Channex · Charla · Charlie Lounge · Chart Image · Chat Breezes · Chat ON Desk · ChatGuru · Chatling Ai · ChatMaven.ai · Chatmax · ChatterFox · Chatvolt AI · Chatwize Connection · Checkout · Checkr · CherryIN · Chiavistello · ChytryStart · Cin7 · Citibank · Citrix ShareFile · Clari · Classe365 · Cleanvoice AI · ClearBounce · Clepher · Clicfans · Click and Sign · ClickFunnels 2.0 · clieent® CRM · Clio Manage · Clipdrop · CloneByMe · Close CRM · CloudApper · Cloudonix · Clover POS · Cmercury · CmonSite · CNPJá · cobra Event · codeGPT · CodeQR - Link and QR Analytics · Cody AI · Colete Online · Collector · Colligso TextIn · Colligso WalletIn · Combo HR · Comeet · ComIDP · ComPDFKit PDF Converter · ComPDFKit PDF Editor · Connery · Connverz · Contact Form 7 · Contactship AI Phone Calling · ContentStudio · Convercus Loyalty · Convert · ConvertBox · Convertio · Converts.online · Copilot · coreBos · Cornerstone · Corymbus · Costbucket · Couchdrop · Coveo · Coze · cPanel · CPF.CNPJ · CPV Lab · CraftQL · Creatify AI · Creatio · Crewmeister · CRM Messaging · CRM Whats Pro · Crocoblock · Crossbeam · Cubo CRM · Curator · Customerly · Cuttly Team · CXOne Mpower · D7 Lead Finder · D7 WhatsApp · D7SMS · Daftra · DALIM · Darujme.cz · DataForms.io · DataForSEO App Data API · DataForSEO Backlinks API · DataForSEO Business Data API · DataForSEO Content Analysis API · DataForSEO Domain Analytics API · DataForSEO Keywords Data API · DataForSEO Merchant API · DataForSEO OnPage API · DataForSEO SERP API · DataMerge · Datelist · Daxium Air · DaySmart · Debitura · Decathlon · Deep Infra · Deep-Image.ai · DeepAI · DeepKeep · Deeplogix LLMs · DeepSeek AI · Deezer · Delesign · Deskera · Destinia · detecting-ai · Dettofatto · Digiclose · DigiSign · Diigo · Direct IQ · Disciple Tools · Disparo Pro · Distru · dlvr.it · DNCSolution · DocCrafter · DocsFold · DocsParse · DocuPipe · DocuPotion · DocuProx · Docxster · Doktor365 · Domotron control · Domus · DONNAJAMES Easy · Dooer · Dootax · Doubao AI · DouYin Scraper · DPD Germany · DPD Romania · DQE · Dr. Headshot · Dr.Tracker · DSers · Dubble · Duvo · DynamicPDF API · Dynosend · e2b.dev · Earned Value · easiware · easybill · EasyCargo · easydoc · EasyMailing · Easypay · EasyProject · EasyWeek · Ecofleet.cz · Ecomail.cz · eDesk · eDocBox · eDock · EDRMS Docupile · EenvoudigFactureren · EET · Elai · EleAPIs · Electricity Maps · Eledo PDF · Eledo PDF generator · Elementor · Elements.cloud · Elite Seller · eMAG Marketplace · Emailcampaigns.eu · emailvalidation · Emercury · Empeon · Emplifi · Emply · Emporix Commerce Engine · Emporix Orchestration Engine · Enflow · Engage AI · Enreach DialoX · Enrich CRM · ERPLY Books · eSIM · eSIM NEXT · EverArt · Evolio · Exact Spotter · Expanzo · Expense Management Fidoo · Experian Aperture · Explorium AgentSource · Extra Mobile אקסטרה מובייל · ezeep Blue Printing · EZOfficeInventory · EZRentOut · Facebook Ads Campaign Management · Facebook Catalogs · Facebook Conversions API for CRM · Facebook Insights · FAPI · FAPI Member · FastField · Fastkey · FastSpring · Feishu Base · Feishu Document · Feishu Drive · Feishu Group Robot · FetchFox · FFmpeg Micro · Fidelimax · FileCloud · FillFaster · Finale Inventory · finaX · FindThatLead · FingerCheck · FinImpulse · Finolog · Fintoro · Fio Banka · Firebase Cloud Messaging · FirstPromoter · Fishbowl Inventory · Fiweex · Flaree · Flatfox · Fleep · Flexi Quiz · Flexie CRM · Fliki - Text to Video · Fliki AI · Fliz Video Generator · Flow Blockchain · Flow XO · FlowBeacon · Flowtly Connector · FluentCRM · Fluents AI · FMX · Folderit DMS · Forager · Formify · Forms for Make - The forms for AI · ForSign · FoundationX · Fourth · Fowix - Whatsapp File Collector · Foxentry · FreeFinance · Freelo · freispace · FreJun · Freshmail · Frontstream · Frosty AI · Full Slate · FundraisingBox · Fusioo · Galileo AI · Gamfi · Gammatica · Ganttic · GanttPRO · GatherContent · Geekflare · Gelato · Gemini Enterprise Agent Platform · GenerateBanners.com · geoCapture · Geswork · GetEmail.io · GetTranscribe · Gifda · Gigrove · GIRITON · Glam AI · Glassix · Global Payments WebPay · Global SMS · GlueUp · GMB Club · Go Transcript · Go4Clients · GoAffPro · GoHighLevel · Golemio API · GoMag · Good Grants · GoodBarber eCommerce · Google Ads Campaign Management · Google Ads Conversions · Google Ads Customer Match · Google Ads Lead Forms · Google Ads Reports · Google Cloud Dialogflow ES · Google Cloud Firestore · Google Cloud Pub/Sub · Google Cloud Speech · Google Cloud Storage Transfer Service · Google Cloud Text-to-Speech · Google Gemini AI · Google Natural Language · Google Programmable Search Engine · Google Shopping · Google Team Drive · GoPay · GoShop · GoSMS · GoTeamup · gotoHuman · GPT Chatbot · GPT Maker · Grafea-GO · Gravitec · Great Question · GREEN-API for WhatsApp · Greenhouse Recruiting · Greip - Fraud Prevention · greytHR · Grimp · GroupMe · Growby · Growth-X · Gumlet · H&M Home · H-Web · HacknPlan · Halo · Haloscan · Happierleads · HappSales · HappyFox Help Desk · HappyOrNot · Harmoniq · HARPA AI Web Browser Agent · Hatz Ai · Heartland · Hebcal · Hedra · Hedy AI · Hellobooks.ai · HelloHQ · HERE Tracking · Herefish · Hero Software für Handwerker · HeroBot · HEU · Hexomatic · Hexowatch · HeySpace · Hi Sign · Higgsfield AI · Hilos · Hirely · Hirevire · HITL · Hivelight · Holidu · HomeBase · Homerunner · Hookr · Hopscotch · hotcalls.ai · Houdiny AI · HrFlow.ai · HRnest · HttpStatus · Hubhus · Hulkapps · Human Approval - HITL Platform · Humanforce · Humata AI · Hurma HR · Hyfin · HypeRate · IC Project · iCIMS · iCount · Ideogram · Ideogram AI · Idiligo · iDoklad · IEX Cloud · ilert · Image-Charts · Imagga AI · Img2Go · Immersity AI · Immoflux · IncidentIQ · incwo · inFlow · Infor M3 · InfraNodus AI Knowledge Graph · Inistate · Initiative CRM · InMoment · Innform · innoChat · InOut Personal WhatsApp · Inro - Instagram DM Automation · Insightly CRM · Inspection Support Network (ISN) · InstantDM - Safest Instagram & Tiktok Automation tool · IntakeQ · IntegrityNext · Intellivy.net · Interact.do · Interhyp Gruppe · Interprise Suite · Inventory Planner · Invgate · InvoiceBerry · IP2Location.io IP Geolocation API · IPEX · IPEX Helpdesk · IPLocate IP Geolocation API · IQDial · IQM Reports · Iteration X · IVR Solutions · iÚčto.cz · Jambonz · Jasper AI · Jepto · Jestor · JIRA Cloud Platform · Jitbit · JmpTo · JOBka · Jodoo · Joonto · Jortt · Journalist AI · journy.io · JSON2Video · JsonCut · Jungle Scout · JustClick · Kaleyra · Kanban Zone · Kantata · Kantree · KashFlow · Katana Cloud Inventory · KeaBuilder · Keka · Keymate AI Web Browser Agent · Keywords Everywhere API · Kickserv · Kinderpedia · KIS · KlipLink · Klippa · Klippa DocHorizon · kloud klickers for Microsoft Azure · Kollie · Koncile OCR · Konfipay · Konverzky.cz · Kroolo · Ksaar · kutt · Kwala · KWP · Langdock · Language Weaver · Lark Base · Lark Document · Lark Drive · Lark Group Robot · Lark Suite · Layerise · Layerre · lc.cx · Lead Agent · LeadFlow · LeadFlow Manager · LeadTable · Leady · LearnHub · LearnyBox · LEAV Engine · Ledger Box · Leexi AI · legacy-use · Legito · Legnext.ai-Midjourney (unofficial) · LeonAI Priority ERP · Leroy Merlin · Lettermint · LetterXpress · Levelup Demo · Liftoff · Lightr. · Lightspeed eCom · LimbleCMMS · Lime CRM · Lindo AI · Linkbreakers · Linked API · LinkedIn Ads Campaign Management · LinkedIn Ads Reports · LinkedIn Events · LinkedIn Lead Forms · LinkedIn Matched Audiences · Linkepy · Linkgenie · linkish.io · LinkMyAgency · Linkuma · Linkup API for LinkedIn · LinnWorks · Linx Commerce · LionWheel Delivery · LiquidPlanner · Lista Firme · LiveChatAI · Livespace CRM · LivingMetrics · llama-api.com · Lobbi.io · LOBSTR.IO · LocationIQ · Lodgix · Logbookie · LogMeIn · Looker Studio · Lovo AI · Luma AI · Luma Labs AI · Lumin · Lumnio · Lunch Money · Lyzr AI · Macanta · Maestra AI · Magic Eden · Magic Meal Kits · MagicLine (SportAlliance) · Magnetly · Mail Komplet · mail2many · Mailchimp Transactional Email · Mailfloss · Mailkit · mailparser.io · Mailvio · Make AI Browser Agent · Make AI Content Extractor · Make AI Toolkit · Make AI Web Search · MakeForms · MakePlans · Malcolm! · Mallabe Barcodes · Mallabe Websites · Mamo · ManageEngine · ManagoAI · MantisBT · Manyreach · MapFLow · MapFusion · Mapy.cz · Mariana Tek · Marketo Engage · MarketProvider · Maropost Commerce Cloud · MatrixFlows · MaxOptra · Maybe* Your AI · MDSpin · Meet Hour App · Meetbot · Meetup Pro · Megaapi Start · Mekari Klikpajak · Mekari Qontak · Mekari Talent · Meltwater · Mem0 · Member Kit · MemoMeister · Meraki · Merci Facteur · Merk · MessengerOS · Meta AI (Muse) · Metatask · Method · Micro1 AI · Microsoft 365 Calendar · Microsoft 365 Email (Outlook) · Microsoft 365 Excel · Microsoft Advertising Campaign Management · Microsoft Advertising Conversions · Microsoft Advertising Reports · Microsoft Power Automate · Microsoft SharePoint Online · MightyChat · Mihu AI · Mindspun · Minha Visita · Mintsoft · Mio · mission‹one› dialog+ · Mitto SMS · MobiCRM · Mobivate SMS · Mockingbyrd · Molku · Momence · Monitask · Monite · Moonlit Platform · MoreApp Forms · MoreLogin · Morning · Morningscore · Moskit CRM · Motionlab · Movidesk · MuleSoft · MultiOn AI · Mureka Ai · Muse AI · MusicGPT · mWork365 · MyAgentX · MyAlice · MyCalendarAlerts · MyCarTracks · myCRMSIM · MyGuestList · MyMeet.io · MyPreferences 3.0 · Namsor Onomastics AI · Natif.ai · Neaktor · Nedzo AI · NeoGate · Nero AI · NeroBot AI · Net0 · NetHunt · Netopia · Neuroflash · NeverMiss · NIMBA SMS · nip24.pl - biała lista VAT, VIES, REGON i KRS · NoCodeTable · Nookal · Norns AI · Notificações Inteligentes · NotiLens · NPM Registry · Nusii · NVIDIA · OAD · Oanda Exchange Rates · Oblio.eu Facturare · Obras Online · Octanist · Octoboard · Octopus Energy · Odyssee Field Service · Officely · OfficeRnD Flex · OkaySend · OKX · OLX · Omnichat · Omnivery · onboard · OneClick for Pipedrive · OneDeck · Ongoing WMS · onPay · OnSefy · onsft · OOPSpam Anti-Spam · Openasset · OpenCart · OpenFlex Marketing · Openmic · Openrouteservice · OpenTable · Optimizely Campaign · Optimy · oqdo.bos · Oracle Eloqua · Oracle Fusion Cloud HCM · Oracle Fusion Cloud Sales · Orday · Orderry · Ordoro · Origami · OxaPay Crypto Payment Gateway · Ozy Approvals · Paced Email · Pagar.me · Pagerly - Rotations , Oncalls and Incidents · Paperless.io · PassKit · Payhawk · Payment Rails · Payrexx Platforms · Payworks · PDF Generator API · PDF Maker - Automate Documents · PDF Snake · PDF4me Excel · PDF4me Word · Peedief - Simple, fast, and reliable HTML-to-PDF conversion · PeerBoard · PeopleCheck · peoplefone · PeppoBox PEPPOL connector · PEPPOL e-invoicing · Persat · Phorest · PHOTTR · PiAPI/DiffRhythm · PiAPI/FaceSwap · PiAPI/Flux.1 · PiAPI/Hunyuan · PiAPI/Kling · PiAPI/Luma (unofficial) · PiAPI/Midjourney (unofficial) · PiAPI/MMAudio · PiAPI/NanoBanana · PiAPI/Qwen · PiAPI/Skyreels · PiAPI/Sora · PiAPI/Toolkit · PiAPI/Trellis · PiAPI/Veo · PiAPI/Wanx · Pickaform · Picnie · Picsart · Pictory · pimms · Pingmee · Pingram · Pipedrive CRM · Pipedrive Resellers Portal · Pipl.ai · Pixababy · Pixabay · Pixfizz · pixx.io · Planfix · PLANTA pulse · Planyo · PlayHT · Plentific · PlentyMarkets · Plex · Ploomes · Plotly · Plug&Paid · Plumsail Forms · Plytix · Pneumatic · Pocket Alert · Podscan · PomoDoneApp · Porsline · Post My Link · PostFast - Social Media Scheduling · PostPeer · Postproxy · PostPulse · PowerOffice · ppcassist · PracticePanther · Prapii · PreCallAI · Prefinery · Presentations.AI · Presenton AI · Press Advantage · Price Charting · PriceLabs · Print.one · Priority · Prism HR · Pro Crew Schedule · ProBackup · Procertif · Procountor · Projectworks · Promptitude.io · Pronnel · ProofHub · Proofy · ProSMS.se · Pure Checker · Push Lap Growth · Pushwoosh · Put.io · Pxl · Q7Leader · Qapla' · QGenda · Qontext · Quable PIM · Quanda · Quantum Digital · Quantum Neuron · QuickBooks Time · QuickCapture · Quill Booking · QuizCube · Qvalia · Qwen AI · Raia AI · Raklet · Random.org · RankYak · Rapid Indexer - Link Indexing Service · RapidReg · RapiWha · Rav Messer · Read · Real Mail · RealGreen · Realie AI · Rebill · ReceitaWS · Recognito · Recommand · Recooty · Recooty AI · Recraft · Recraft AI · Recruspace · Refrens · Rejstříky.info · Reka AI · Release0 - Smarter Agents · Relevance · remberg · RenderNet AI · Rendi - FFmpeg API · Replicate AI · Reply Agent · Repurpose LoL · Resemble AI · Reservanto · Reservio · ResponseSuite · REST Countries · Restdb.io · Restream · Restya Core · RetreatGuru · Revid AI · Review Scraper · Reviewly · ReviewStudio · Revox · RevReply · RevSend · Revv Documents · Revver · Rewards Sciences · Ringfree · Ringy · Rise CRM · Risk Cloud · RiverScript · Riverside · RO app · Roam-bot · Robin · Robolytix · RoboQuill · Rocketbot · Roeto · Roezan · Romulus · rooom eventCloud · Rossum · Routio · Rows · RUIAN API · Runa · Runo Call Management CRM · Runware.AI · RWS Language Cloud · Rytr · SabeeApp · Sage 50 Accounts · Sage Business Cloud Accounting · Salesforce Marketing Cloud · Salesforce Pardot · Salesmachine · SalesTrigger · SalesWizard CRM · SambaNova AI · Sameday Curier RO · Samedi · SAP ECC Agent · SAP S/4HANA Public Cloud · SAP SuccessFactors Recruiting · Scalelist · Scan2Lead · Scan2Scan · ScanOrders · Scanova · Scarf Club · Sched · Schogini · Schogini AI Wizard · Schogini Image Wizard · Scopi · Scorly · Scrapi · Scrappa · Scriberr · Scrive eSign · SCRNIFY.com · SE Ranking SEO Data · SE Ranking SEO Project · SeaX · SectorFlow.AI · SecureGive · Segmind · Seliom · Sellbrite · Seller Assistant · SellIntegro CloudPrint · Selly Erp · Sempico Solutions SMS · Send Telegram Message via Jetapi · Send WhatsApp Message via Jetapi · SendApp Cloud · Sendbot · SendMe · Sendmode · Sendrr · Sensibot.io · Sensorpro · Senuto · Service Provider Pro · ServiceMonster · ServiceWorks · Seven Senders · ShareAI · SharePass · SheetRocks · Ship24 - Order Tracking · ShipEdge · ShiPinHao Scraper · ShipMonk · Shippingbo · ShippingEasy · Shop Apotheke · shopix · ShopMonkey · Shortcuts · Showdigs · Shuffll - AI Video Creator · Shufflrr · Shuttle Payment Links · Sign · Signi · Signority · SignPost · SigParser · SilFer Bots · Silvasoft · SimpleCirc · Simpleen Translation · Simpleshop.cz · Simplified Webhooks · Sinch Build · Sinch Engage · SingleCase · Site Search 360 · SiteSeam · Skai · Skloňování Jmen · SkootEco · SkuVault · SkylerAI · Skype · Skyvern AI · Slazzer · SlimCRM · SlimEmail · Sling · Smart Passes · smart.click IoT · SmartBill · Smartcar · Smartcat · Smartlook · SmartMoving · SmartReach.io · SmartTask · SMS Masivos · SMS Niaga · sms77.io · SMS8.io · smsAdvert.ro · SMSC · SMSEdge · SMSINDIAHUB · SMSKUB · SMSVio · SMSzasilam · Směnné kurzy ČNB · Snack Prompt · Snapchat Campaign Management · SnelStart · Social · Solana · SolarMarket · Solscan · Sonix AI · Sorry · Sortly · SoundCloud · SpaceX · spectra.fm · Speech is Cheap · Speechmatics · Spire · splore · Sports Cards Pro · Spotler CRM · SpotOn · SpreadsheetWeb Hub · Sprout Social · SqlBak · Squad · Stable Diffusion · Stamped.io · Steam · STEL Order · Stencil · Stob Ayrshare App · Stood CRM · Storeman · StoryChief · Storydoc · Straddle · Straker AI · Success.ai · SugarCRM 7/8 · SugarSync · SuiteCRM 7 · Suno · Supabase Storage · Super News · Superfaktura · SuperHote (v1) · SuperOffice · supi support · Surense · Surplus Lines Tax API · Survey123 · Swapcard · Swift Missive · SwiftCount · SwiftKanban · Swordfish.ai · Syda · Symplicity CSM · Syncupp · Synthflow AI Phone Calling · System Obsługi Najmu · Systemprompt.io · TAAPI.IO · Tabidoo · TableCheck · Tagbox.io · Taggun Receipt OCR · Tallyfy · Taphome · Tareno · Targetare.ro · Tars · Tavus · Taximail · TaxMetall ERP · Team Password Manager · TeamDynamix · Teamgate CRM · Teamwork CRM · Techulus Push · Tella · Tellent Recruitee · telli · TelTel Calls and SMS text messaging · Tencent EdgeOne Image Render · Termene.RO · Termii · Terraform Cloud · TerraReach · Tess AI · Testlify · Testomato · Textbelt · Texter · Texting Base · Thaibulkmail · Thaibulksms · Thaibulksms OTP · Thatch Ai · The Bot Platform · The Good API · The Keys · The Keys Pro · Thiio · thinkrr Voice AI · Thumbtack · TicketPAY · Tiflux · Tightly · Tiime Expert · Tiiny Host · TikTok Audiences · TikTok Campaign Management · TikTok Lead Forms · TikTok Reports · Tiliter · TimelinesAI for WhatsApp · TimeTap · Tinify · TinyFish · TinyPages · Tipalti · Tisane · Tny · tofu · Together AI · Toggl Hire · Toggl Plan · Tomba Email Finder · Toolhouse AI · Totalum · Tour Agency App · Traction Tools · Trading Automation For Alpaca · Trados · Trakt · Transcript LOL · Tranzila · Trengo AI Journeys · Tripetto · TrueMail · TruGen AI · TurkeySMS · Twilio Verify · TwitterShots · Typecast · TypeFore · Typeframes · TypeSafe · Ubiqod · Ublux Communications · uClassify · UK Postbox · Umbler Talk · UniFi Access · Unifire · Unipiazza · Unshape · Upload Post · UPS Quantum View · Uptics · Upvoted · Upwork · Urban Dictionary · URLToText · UseINBOX · UserApi.AI · UserCheck · Utilize · Uwear AI · Uzeli Salon Software · Vagaro · Vaimero Agent V3 · ValidEmail.co · ValidEmail.net · Vayne.io · VdoCipher · Vectorizer AI · Venmo · Verbatik · Vercel AI Gateway · Vereaze · VeriDoc Sign · Verificare TVA · VeriForms · Verify (Tailr Made) · Vermietet · VersaPay · VERSAT CRM · Vertex · Very Good FFmpeg · Veshort · Vestberry · Videnly · Video To Blog · VIESAC · ViewDNS · Vincario VIN Decoder · Vioma Hotels · Virtuagym · Virtual Buttons · Visma.Net ERP · Visork · Vistaly · VitalPBX · Vivantio · VK.com · Voice Partner · Voiceflow · Voicenter · VoiceSpin · Voiso · Vollna · Voucherify · Voxia · Voxloud · Voyp · Vozee · vsa · Vxt · Vyfakturuj.cz · Vyte · Waalaxy · WAMM APP · Wappi: Whatsapp and Telegram · Wasabi · Watchflow · Watermelon AI · Waze Deep Links · Weather · Weavely · Web Data Forms · Web on Demand · WebcrawlerAPI · Webex Meetings · WEBLUCY™ · Webmetic · WebWork Time Tracker · WeChat Official Account · WeChat Scraper · weclapp · Wello Solutions · Werversichert.es · wflow.com · Whapi.Cloud · WhatsAble Message · WhatsApp Notifications and Alerts · WhatsApp Number Validator · Whereby · Windy · WiseOCR for Invoice/Receipt · Wisewand · Wizup · WizyChat · Wodify · WoopSocial - Social Media Scheduling · Woosmap · Wordbrew · WordsAPI · Workbright · Workday Financial Management · Workday Human Capital Management · Workiva · Workstream · Worktivity · Woztell / Unleash WhatsApp · WP All Import · WP Webhooks · Writer AI · Wunderlist · Xama Onboarding · Xano · Xelians Datahub · Xentral · Xero Projects · XiaoHongShu Scraper · XLSX · XTweetAPI.com · Yandex.Translate · Ycode · Yeastar Contacts · Yeeflow · YepCode Run · Yesh Invoice · Yoast · Yodel.io · Yoobic · Yotpo - Loyalty · Yotpo - Referrals · You  · You.com · YouLead · YourCharlie · YourGPT Chatbot · Yourtext.Guru · YouTestMe · Yunique · Zaia · Zamzar - File Conversion · ZapCap AI · ZapSign · Zapster API · Zee · Zencal · Zendesk Guide · Zendesk Sunshine · ZipRecruiter · ZipZign · Zistemo · Zite DB · Zoho TeamInbox · Zoho ZeptoMail · Zoom Administration · Zyllio · ČVUT Grades · ČVUT KOS

### Pipedream seulement (1421)

-1msg · 10000ft · 1shop-api · 21risk · 2markdown · 302-ai · 360nrs · 3commas · 4dem · 8x8-connect · a123formbuilder · ably · abstract-ip-geo · abuselpdb · accredible · accuranker · acelle-mail · acquire · act-365 · action-builder · actitime · activecalculator · add-to-calendar-pro · adhook · adobe-document-generation-api · adobe-pdf-services · adobe-photoshop · adobe-photoshop-lightroom · adobe-sign · adversus · aerisweather · aero-workflow · afosto · agentos · agentset · agify · agiliron · agrello · ai-textraction · airbrake · airnow · airpinpoint · airplane · airship · airslate · airweave · akeneo · akismet · akkio · albus · alerty · algomo · algorand-developer-portal · algorithmia · alibaba-cloud · alienvault · all-voice-lab · allocadence · alphamoon · alt-text-generator-ai · alteryx-analytics-cloud · altiria · amazon-advertising · amazon-alexa · amazon-polly · ambivo · amcards · amentum-aerospace · amplenote · annature · anonyflow · apex · api-void · api2convert · api4ai · apiary · apideck · apimage · apollo-io · appcircle · appdrag · applicantstack · appsflyer · appwrite · arcgis-online · are-na · arxiv · aryn · ashby-job-postings-api · askyourpdf · assembla · assured-platform · asters · async-interview · auth0-management-api · autoblogger · autoklose · automatic-data-extraction · autotask-psa · avinode · avosms · awardco · axesso-data-service · axis-lms · aylien-news-api · azure-ai-vision · azure-api-for-fhir · azure-devops-microsoft-entra-id-oauth · azure-openai-service · azure-speech-service · azure-sql · babelfy · backlog-api · bannerify · bc-gov-news · beaconstac · beanstalkapp · beeper · belco · bettervoice · beyond-presence · bigbox · bigdatacorp · bilflo · bilig-workpaper · bilionis · billbee · binalyze-air · bingx · bit-io · bitbadges · bitbucket-data-center · bitdefender-gravityzone · bitget · bitmex · bitport · bitquery · bitrated · biztera · blazemeter · blockchain-exchange · blocknative · blogify · bluecart-api · bluesky-by-unshape · bluesnap · booking-experts · boomtrain · botbaba · botmaker · botx · brainbase-labs · brainshop · brandblast · breathe · brex-staging · bridge-interactive-platform · browserflow · browserhub · browserstack · bruzu · buddee · buddy · buildchatbot · bump-sh · bunnycdn · bunnydoc · business-edge · businesslogic · buysellads · buzzsprout · bytebot · bytenite · callminer · camino-ai · campaignhq · canva-enterprise · canvas · capgo · capsule · cardinal · carmd · cartes · cascade-strategy · catch-all-verifier · cdc-national-environmental-public-health-tracking · cdr-platform · celonis-ems · cerebras · certs365 · changenow · changes-page · channable · channeladvisor · charthop · chatbot-builder · chatbotic · chatfai · chatfuel-dashboard-api- · chatlayer · chatrace · chatspark · cheddar · chimp-rewriter · chroma-cloud · chucknorris · circl-hash-lookup · cisco-meraki · civicrm · claap · clappia · claris-filemaker-server-admin-api · claris-filemaker-server-data-api · claris-filemaker-server-odata-api · clear-books · clearly-defined · click2mail2 · clickhelp · clinchpad · clio-australia · clio-canada · clio-eu · clockwork-recruiting · cloud-66 · cloudbees · cloudfill · cloudflare-api-key · cloudflare-r2 · cloudlayer · cloudpresenter · cloudtables · cobalt · codat · codeberg · codeclassify · codefresh · codeq-natural-language-processing-api · codeqr · coderpad · codescene · codex · cogmento · cohere-platform · coinapi · coinbase-commerce · coinbase-developer-platform · coincatch · coinlore · columns-ai · concord · confluent · congress-gov · consulta-unica · contact-enhance · contentful-graphql · contentgroove · convolo-ai · copperx · corporate-merch · countly · coupontools · covalent · cradl-ai · cratedb-cloud · crimeometer · cronfree · cronlytic · crossmint · crove-app · crowd-dev · crowdstrike-falcon · cryptlex · crypto-apis-by-alternative · cryptowatch · cube-cloud · cufinder · cults · curated-letters · current-rms · customer-guru · cvr-dev · cyberark-certificate-manager · d2l-brightspace · d7-networks · dacast · dachser · daftara · damstra-forms · dandelion · dante-ai · darksky-api · dart · darwinbox · dasha-ai · data-police-uk · data-soap · dataiku · dataset · datawaves · datumbox · dayschedule · daytona · dbt · dealcloud · dear · decodo · deep-tagger · deepimage · deeplogix · deepsource · defastra · deftship · degreed · delivery-march · demandbase · deployhq · detectify · dev-to · devcycle · devrev · dexatel · dhl-parcel · diabatix-coldstream · dictionary-api · diffchecker · diffy · digitalocean-gradient-ai-serverless-inference · digitalriver · dingconnect · directus · docker-engine · docker-hub · docnify · documenterra · docusign-developer · docutray · docuwriter-ai · domain-group · donedone · doppler-secretops · dopplerai · dots- · dpd-connect · dpd-shipping · dpd2 · dreamhost · dreamstudio · dromo · dropboard · dropmark · droxy · dynamic-content-snippet · dynamics-365-business-central-api · eaccounting · easy-projects · easy8 · easydns · easyfill-ai · easyhire · easyly · easypromos · easysendy · echtpost-postcards · edapp · educateme · efinder · egestor · elastic-cloud · element · elmah-io · elopage · email-on-acid · email-verifier-api · emailchef · emailverify-io · embedapi · emboss · encodian · enedis · enrichley · enrow · eppo · epsy · equifax · escrow · estreamdesk · ethereum · etrusted · eversign · everstox · evervault · exact · exact-mails · excalidraw · exhibitday · extensiv-integration-manager · extruct-ai · eyepop-ai · ezeep-blue · f15five · factorial-api-keys · faraday · faros · fedex · fileforge · finerworks · finlight-me · firebase-admin-sdk · firmalyzer-iotvas · fixer-io · flash-by-velora-ai · flexie · flipando · florm · flowiseai · flowla · fluent-support · fly-io · followup · forcemanager · formpress · forms-on-fire · formtitan · foxy · fractel · franconnect · frappe · fraudlogix · freelancer · freshstatus · frontapp · frontegg · frontify · ftrack · full-contact · gagelist · gainsight-nxt · gainsight-px · gami5d · gan-ai · gatekeeper · gemini-public · genderapi-io · generated-photos · genpage · geodb-cities · getemails · getform · getswift · ghost-org-admin-api · ghost-org-content-api · giantcampaign · gigasheet · gistly · gitter · gloria-ai · gloww · gmodstore · go-upc · gobio-link · godial · goodbits · goodreads · google-ad-manager · google-address-validation · google-appsheet · google-chat-service-account-key · google-cloud · google-cloud-document-ai · google-cloud-translate · google-dialogflow · google-directory · google-fit-developer-app · google-identity · google-maps-platform · google-marketplace · google-palm-api · google-postmaster-tools-api · google-recaptcha · google-safebrowsing · google-tag-manager · goqr-me · gorillastack · govee · gozen-growth · gptzero-detect-ai · grab-your-reviews · grabpenny · graceblocks · grafbase · graphy · greenhouse-job-board-api · greenspark · greptile · griptape · groovehq · groundhogg · gryd · guardrails · h-supertools-analytics-tool · hackerone · hamsa · hana · handelsregister-ai · hansei · harmonic · harpa-ai · harry-potter-api · hashnode · hasura · hathr-ai · have-i-been-pwned · headless-testing · heedjy · height · helcim · helicone · helium · help-scout-api-keys · helpdesk · helpdocs · helpspace · herobot-chatbot-marketing · heroku · heylibby · highrise · hiver-omni · hogia · homerun · hotspotsystem · howuku · hr-cloud · https-airbyte-com · httpsms · hub-planner · hullo · humaans · humanlayer · humanloop · hybrid-analysis · hygraph · hypeauditor · hyperise · iauditor-by-safetyculture · ibm-cloud-natural-language-understanding · ibm-cloud-speech-to-text · ibm-x-force-exchange · ical · idealspot · ideta · idx-broker · ifthenpay · ignisign · ikigai · illumidesk · imagekit-io · imagga · imagior · imejis-io · imperva-waf · implisense-api · impression · incorta · indiefunnels · inferable · influxdb-cloud · infolobby · infusionsoft · inksprout · inmobile · insertchat · insites · instant · intelitruth · intellexer-api · intelliflo-office · intelliprint · intervals-icu · interzoid · intrinio · intuiface · invidious · ionos-hosting-services · ip2geo · ipbase · ipdata-co · ipgeolocation · ipinfo-io · ipregistry · iqair-airvisual · iscraper · ispring-learn · itemize · jeffreyai · jellyreach · jina-reader · jira-service-desk · jlcpcb · jo4 · jobsoid-careers-portal · jooble · jooto · joplin · jp-funda · junip · kadoa · kaggle · kakao · kaleido · kanbanize · keen-io · kenjo · keycloak · keysender · keyzy · kindo · kite-suite · kiwihr · klaxoon · knorish · knowfirst · koala-ai · kodagpt · komos · konfhub · kontent-ai · kordiam · koyeb · kraken · kualitee · kucoin-futures · kvdb · kvstore-io · kyvio · l2s · l3mbda · labs64-netlicensing · labsmobile · lahar · lambdatest · lamini · langbase · larger-io · launchnotes · layerone-docx · lead-identity-check · leadboxer · leadiq · leadoku · leadzen-ai · leiga · lessaccounting · lessonspace · let-s-enhance · lettria · letzai · lexoffice · libraria · lightpanda · lightspeed-ecom-c-series · lightspeed-x · limitless-ai · limoexpress · line-messaging-api · linearb · linguapop · lingvanex-translation-api · linkish · linode · linqs-cc · listen-notes · live-score-api · livekit · llamaindex · lmnt · lobste-rs · local-reviews · locate · logfire · loggly-send-data · loginradius · logistia-route-planner · logoraisr · loomio · loopmessage · loyjoy · lumin-pdf · luminous · luno · maestra · magicalapi · magnetic · magnetite · mailblaze · mailgenius · mailify · mailninja · mailosaur · mailrefine · mailsoftly · mainwp · mallabe · mapbox · mapulus · marcom-robot · marketing-master-io · marketplacer · markettime · matterport · mav · maxmind-geoip2 · maxmind-minfraud · mboum · mctime · mediatoolkit · meetingpulse · meetstream-ai · meetup · megaventory · melissa-data · membado · memix · mergemole · metatext-ai-inference-api · metatext-ai-pre-build-ai-models-api · meteomatics-weather-api · mexc · microbilt-developer · microsoft-365 · microsoft-authenticator · microsoft-azure-ai-translator · microsoft-azure-monitor · microsoft-bookings · microsoft-dynamics-365-sales · microsoft-graph-api · microsoft-graph-api-daemon-app · microsoft-sharepoint-dev · microsoft-viva-goals · middesk · miestro · milvus · minform · minio · mintlify · miro-custom-app · mission-mobile · mitra · mixpanel-service-account · miyn · mobilemonkey · mobivate · mobygames · mode · modeck · modelry · modern-treasury · mojotxt · momentum-ams · moonmail · moorcheh · more-trees- · morningmate · mozilla-observatory · mslm-cloud · muapi · murf · murlist · musicbrainz · mux · mx-technologies · mymemory · myotp-app · mythictext · n1n · n8n-io · namecheap · nango · nasdaq-data-link-time-series-and-table-data- · nationalize · navigatr · ncscale · neetodesk · neetoform · neetoinvoice · neetokb · neo4j-auradb · neon-api-keys · neon-postgres · nerv · netatmo · netcore · neuronwriter · neutrino · new-sloth · new-york-times · news-api · newscatcher · newsletter · newslit · nextlead · nexudus · niftykit · nightfall-ai · nile-database · niledesk · ninjaone · nmbrs · nmkr · noor · nordigen · northflank · notarize · notiff-io · notion-api-key · nozbe-teams · nuclino · nutrient-document-web-services-api · nutrient-workflow-automation · nuvemshop · nyckel · obolus · octagon · octoparse · octopus-deploy · office-365-management · offlight · offorte · oksign · okx-wallet · omniconvert · omnivore · onbee-app · one-ai · onedesk · onehash · ones2u · onesaas · onesec-mail · onesignal-rest-api · onethread · oneuptime · ongage · online-live-support · onlyoffice-docspace · onstrategy · open-exchange-rates · opencti · openperplex · opensea · opensrs · openum · operating · optimoroute · oracle-cloud-infrastructure · order-sender · orgo · originality-ai · orq-ai · orufy-bookings · oto · otter-waiver · ottertext · outlign · owen-wilson · owl-protocol · oxford-dictionaries · paazl · page-x · paigo · palatine-speech · palavir-compliance · papertrail · paradym · parallel-web-systems · parma · parsio-io · partnerize · passslot · patchwork · path-of-exile · paved · payhere · peach · peakon-employee-voice · peerdom · pencil-spaces · penpot · permit-io · persanaai · persona · phemex · phonely · picky-assist · pidj · piggy · pikaso · pilvio · pingback · pinghome · piped · pipeline · pirate-weather · piwik-pro · pixelbin · pixiebrix · placekey · plaid · plainly · planhat · planly · planso-forms · planview-leankit · plasmic · platerecognizer · playwright · plentyone · plisio · pobuca-connect · pokeapi · polly · polly-help · polygonscan · polymer-co · portabilling · portfolio-optimizer · postgrid-verify · postmaster · postnitro · postnl · power-automate · practiceq · practitest · prepr-graphql · prerender · pretix · prisma-management-api · prismic · privatebin · pro-ledger · procfu · procore-sandbox · productlane · profileapi · progress-agentic-rag · project-bubble · promptmate-io · proovl · propelauth · propeller · proprofs-knowledge-base · proprofs-quiz-maker · proworkflow · proxy-spider · public-record · publisherkit · pulsetic · pulumi · puppeteer · push-by-techulus · pusher · pushsafer · qase · qntrl · qryptal · qstash · quadratic · qualaroo · qualetics · qualys · quickbooks-sandbox · quickmail-io · quriiri · rafflys · ragie · railsr · railway · ramp-sandbox · range · rapid-url-indexer · rapid7-insight-platform · rasa · rat-genome-database · ratecard · raven-tools · reachmail · real-id · recreation-gov · recruitis · redash · redcircle-api · redis-cloud-rest-api · reduct-video · referral-rocket · regal · reipro · reishost · rejoiner · relavate · release0 · relink-url-shortener · relintex-crm · remarkety · remotelock · renderio · rendi · repuso · reputation-lyncs · retailed · retool · returnista · revamp-crm · revel-systems · reviewflowz · reviews-io · revolt · reward-sciences · rewardful · rewiser · riku-ai · ringba · rinkel · ritekit · rkvst · roblox · robopost · rocketadmin · rocketskip · rockset · rosette-text-analytics · roundtable · route4me · rss · rudderstack-transformation · rumble · rumi-ai · runpod · sage-crm · sailpoint · sales-simplify · salesforce-rest-api · saleslens · salespype · salesroom · salestown · san-francisco-open-data-datasf · sap-s-4hana-cloud-sandbox · sapling-ai · sare · satuit · satws · saucelabs · scale-ai · scalr · scheduleonce · scopemaster · scoredetect · scrape-creators · scrape-it-cloud · scrapein- · scrapeops · scrapingbot · scrapingdog · scrappey · screendesk · screenshot-fyi · search-api · security-reporter · securitytrails · selectpdf · sellix · semaphore · semgrep · sendbird · sendbird-ai-chabot · sendfox-personal-access-token · sendicate · sendloop · sensibo · seqera · serenity-ai-hub · serpdog · serphouse · serpnode · serveravatar · serwersms-pl · seventodos · sftp-password-based-auth · shadertoy · sheetdb · sherpa · shift4 · shipengine · shippotoken · shopwaive · short · shortpixel · showpad · shuffle · shutterstock · sidetracker · sifter · sigma · sign-plus · signal · signatureapi · signaturely · signerx · signpath · siit · similarweb-digitalrank-api · simla-com · simple-analytics · simplebackups · simpleem · simplekpi · simplelocalize · sinch · sinch-messagemedia · sitecreator-io · skillzrun · skwirrel · skyciv · slottable · smartengage · smartrmail · smartroutes · smarty · smartymeet · smashsend · sms-fusion · sms-it · sms-magic · sms-messages · sms8 · smslink-nc · snapchat-marketing · snapdocs · snov · snyk · social-fetch · softledger · solcast · sonarcloud · speak-ai · specific · speechace · spider · spike · spiritme · splunk-http-event-collector · splynx · spondyr · spoonacular · sportsdata · sproutgigs · spydra · ssh-password-based-auth · sslmate-cert-spotter-api · stack-ai · stack-overflow-for-teams · stackshare-api · stammer-ai · starloop · starton · stiply · stock-news-api · stocknewsapi · storerocket · stormboard · stormglass-io · storyscale · straico · straker-verify · streamlabs · streamwish · strety · stripo · studio-by-ai21-labs · successeve · suitecrm · summit · sumo-logic · sunshine-conversations · super-carl · supercast · superdocu · supernotes · supportivekoala · survey2connect · surveymethods · survser · swaggerhub · swapcard-exhibitor · swiftype · switchboard · sylius · symbl-ai · syncmate-by-assitro · synthflow · szybkisms · taggun · taleez · talend · talenox · talkspirit · tapform · tave · team-sms · teamcamp · teamdeck · teamgate · teamioo · telesign · teltel · tento8 · terminus-app · tess-ai-by-pareto · testlocally · testmo · testmonitor · testrail · tettra · textcortex · textgain · textlocal · the-bookie · the-colony · the-magic-drip · thesportsdb · thoughtful-gpt · thoughtly · thoughtspot · threescribe · thunder-compute · tick · ticketsauce · tidy · tiktok-ads-manager · tiledesk · time-tracker-by-ebillity · timekit · timelink · timeular · tinybird · tisane-labs · tldr · token-metrics · tomba · toolhouse · tpscheck · transform · transifex · translate-com · travel-code · trawlingweb · tricentis-qtest · triggre · tripadvisor-content-api · trolley · trugrid-securerdp · trunkrs · tubular · turbohire · turbosmtp · turbot-pipes · turso · tuskr · tutor-lms · twin · twocaptcha · txt-werk · typeflo · typeflowai · typless · u301 · uber-direct · uberduck · uchat · uipath-automation-hub · uk-gov-vehecle-enquiry-api · unirateapi · unity-cloud-build · universal-api · universal-summarizer-by-kagi · unstructured · unthread · upbooks · upollo · ups · upstash-redis · upwave · urlbae · urlbox-io · urltopdf · usersketch · uservoice · usps · utopian-labs · utradea · v1ce · v7-darwin · validemail · vatfix-plus · vc-deal-flow-signal · vectera · vectorshift · veedea · venly · vercel-token-auth · verdict-as-a-service · veremark · verifiedemail · verifone · verifybee · verticalresponse · veryfi · vext · vibe-prospecting · viewdns-info · vincario · virifi · virtualsms · visibot · visitor-queue · vitel-phone · vivifyscrum · vivocalendar · vk · voice · voice-ai · voice-monkey · voicemaker · voilanorbert · voluum-session-auth · voxapp · vryno · vybit · waboxapp · wafrow · waitlist · walletap · warpcast · watchsignals · weaviate · webcrawler-api · webmerge · webscrape-ai · webscraper-io · webspellchecker · webvizio · weglot · welcome · weworkbook · what-are-those · whautomate · whimsical · white-swan · whosonlocation · widgetform · wildberries · winston-ai · wire2air · wit-ai · withings · wix-api-key · wolfram-alpha · woodelivery · woopra · woovi · wordpress-org · workboard · worksnaps · world-news-api · woxo · wp-maps · writer · wubook-ratechecker · wuf · xano-metadata-api · xeggex · xero-accounting-api · xero-payroll · xverify · y-gy · yahoo-fantasy-sports · yanado · yay-com · ybug · yepcode · yespo · yext · yext-sandbox · yoast-seo · yoplanning · yotpo-loyalty-referrals · you-need-a-budget · youtube-analytics-api · youtube-data-api · yr · yumpu · yutori · zapr-link · zenedu · zenfulfillment · zenscrape · zenserp · zerotier · zest · zoho-assist · zoho-bugtracker · zoho-catalyst · zoho-commerce · zoho-expense · zoho-fms · zoho-sprints · zoho-subscriptions · zoho-tables · zoom-admin · zowie · zylvie · zyte-api

### Nango seulement (430)

1Password (Events API) · 3CX · A-Leads · Absorb LMS · AbuseIPDB · Acumatica · Addepar (OAuth) · Adobe · Adobe Analytics · ADOXX (Client Credentials) · ADP Lyric · ADP Workforce Now Next Generation · Agentcard · AgentLine · Agiloft · Altium 365 · Altrata · Anarlog (MCP) · Anrok · Anthropic Administrator · APIKO · Apple App Store · Apple Business Manager · Apple Calendar · Appstle Subscriptions · Arcmira · Asin · Astalty · Astro (MCP) · athenahealth · Atlar · Atlas.so · Atlassian · Atlassian Cloud Admin · Atlassian Government Cloud · Atlassian Service Account (API Token) · Attention · Autodesk · Autosana · Autumn · Auvik · Availity · Avalara · Avanan · Aviationstack · AWS Inspector2 · AWS Multi-Service · AWS SigV4 Proxy · AxisCare · Back Market · BatchData · Beeline VMS · BeyondTrust Privileged Remote Access · BigChange · Bing Webmasters · Bitdefender · Bliro · Bluebeam · Booking.com · BrightCrowd · Buildium · bunny.net · Caly · Candis · Carta · CCH Axcess · CDW · Cerby · Certn · Certn Partner · Chameleon-i · Chartboost · ChartQuery · Chatarmin · ChatGPT Enterprise (SCIM API) · Check · Checkbox · Checkr Partner · Circle.so · Cisco Duo Admin API · Clari Copilot · ClickHouse · Cloudentity · cloudlayer.io · Cloudsmith · Clover · Codegen · Coinlayer · Command Alkon · CompanyEnrich · ConductorOne · ConnectSecure · ConnectWise RMM · Conta Azul · Convex · Coros · Correios · Coupa Compass · Court Rules · CrowdStrike · CrowTerminal · Cursor Admin · Databricks Account (OAuth) · DataCandy · Datev · Datto RMM · Dentally · Dialpad WFM · Digits · DiscoLike · dope.security · Dot · Dualentry (MCP) · eClinicalWorks (FHIR) · ECU360 (Test) · Emarsys Core API (WSSE) · Embat · Energy Performance Certificates (Gov.UK) · Entrata · Envoice · Epic (FHIR) · Epicor Prophet 21 · ePost (KLARA) · Ergo · Ethena · EvaluAgent · Everflow · ExchangeRate-API · Exotel · Fairing · Fanvue · Fax for Agents · Fern (Public API) · Fiber AI · FigJam · Fiix · Financial Datasets · Finta · Fireworks AI · Firstbase · Fitbit · Fixer · Flatfile · Fleetio · Flyte · Freshworks · Fuentio · Fuse · Gainsight CC · Garmin · Gebrüder Weiss · Gerrit · GetYouTubeTranscript · Glyphic · Google Health · Google Service Account · Grammarly · Grammarly SCIM · Greenhouse Harvest (Client Credentials V3) · Greenhouse Harvest Partner (V3) · HackerRank Work · Hail · Haus (Experiment Results API) · Heabsy · Health Gorilla · Help Scout Docs · Help Scout Mailbox · Heymarket · Hibob Service User · HighQ · Holiday API · HourSquare · HubRise · Humaans.io · HuntAPI · HydraDB · Hyperline · Hyperspell (MCP) · IDS Fulfillment · iManage Work · ImmyBot · Impact · Inboxapp (MCP) · Infor (ION API) · INGENIOUS.BUILD · Instagram · Inteliquent · Intuit · ipdata · IT Glue · Jamf Pro (Client Credentials) · Jamie · JazzHR · JFrog · JobDiva · Juniper Mist · Justworks · Kandji · Keeper (SCIM) · Kintone User API · Konnektive · Krea · Laylo · LeadMagic · Leapsome · Lessonly · Lightfield · Lightspeed Retail (X-Series) · LINE Yahoo Ads · LinkHut · Litmos · Live Tennis API · Loom (SCIM) · Lovable (MCP) · Lumos · Malwarebytes · MartLLM · Maximizer (Cloud) · MCP Server OAuth2 (Generic) · Medallia · Mediastack · MEDITECH Greenfield · Meilisearch · Melhor Envio · Meta Ads (MCP) · Meta Marketing API · Microsoft · Microsoft Ads · Microsoft Business Central · Microsoft Defender (Client Credentials) · Microsoft Dynamics 365 Finance and Operations · Microsoft Exchange Online Admin (Client Credentials) · Microsoft People · Microsoft Planner · Microsoft PowerPoint (Client Credentials) · Mimecast · MIP Cloud · MIP On Premise · ModernLoop · Modjo AI · ModMed · Momentum.io · Money Forward Cloud Invoice · MYOB · N-able N-central · n8n · Neon · Nerdio · NetDocuments · NetSapiens · New Relic Ingest · NewsAPI · NewsData.io · Next Cloud OCS · Nexthink · Ninety.io · NinjaOne RMM · NinjaOne SaaS Backup · Nooks (OAuth) · Northbeam · Nyne AI · Okendo · Omni Analytics · OneDrive Personal · Onlogist · Onshape · Oomnitza · Open Hands · Optum Real · Oracle Aconex · Oracle Cloud Identity · Oracle Fusion Cloud (HCM) · Orange Logic · Orb · Ordinal · Paligo · Passportal · Pave · Pax8 · Paximal (MCP) · Paycom · Perdoo · Perimeter81 · Perk · Personio Recruiting · Pingboard · Pipedream (API Key) · Planning Center Online (OAuth) · Podscribe · Positionstack · PracticeFusion · Private API (Bearer Auth) · Privatus Analytics · Prive · ProductNow (MCP) · Promobrands · PRTG Classic · Publora · Pushpay ChMS (v1) · pVerify · Qualia · Quipteams · Ragie AI · Rapid7 · Readwise Reader · Reapit Connect · Redo · ResearchDesk · Resova · Revivn · Rippling Shop App · Rizamo (MCP) · Robinhood (MCP) · Rock Gym Pro · RUN Powered by ADP · RyderShip · Sage · Sage 200 · Sage 300 Construction and Real Estate · Sage HR · SAGE Member · Sage People · Salesforce Experience Cloud · SAP Business One · SAP Concur · SAP Fieldglass · SAP SuccessFactors · Scavio · Schwab · Scrape.do · ScrollStash (MCP) · SearchApi · Sedna (OAuth) · Semble · SentinelOne · Serpstack · SharePoint Online (v2) · ShopWorks · Sigma Computing · Simpplr · Skio · Snapchat (Ads API) · Sociality (MCP) · Sophos Central · SpotDraft (MCP) · Squareup · Statamic · Statista · Statsig · Statuspal · Stedi (Healthcare) · Stitch (MCP) · StoreCensus · Streamline AI · Stripe Connect · Stripe Express · Superfiliate · SureContact · symplr CTM (ClearConnect) · Syncore · Tanium · TapClicks · TD SYNNEX · TD SYNNEX StreamOne Ion · Tempo · Tenable · TestMu AI · TextUs · The Swarm · TheirStack · Thomson Reuters Legal Tracker · Threads · TikTok Accounts · TikTok Ads · TikTok Personal · Timetastic · TIMOCOM · Tiny ERP · Tomorrow.io · Torii · Tracify · Trading Economics · Transporeon Appointment Scheduling (Client Credentials) · Transporeon Carrier Interface (Basic Auth) · Trigger.dev · Trigify IO (MCP) · Triple Whale · Twenty CRM · Twinfield · Uber · UKG Pro (Workforce Management) · UKG Pro HCM (Client Credentials) · UKG Ready · UMAPI (Adobe User Management API) · Unanet · Unauthenticated · Userstack · Valley (API Key) · Vanta · Vantage Apparel · VEED (via fal.ai) · Veeva Vault · Veille · Viewpoint Vista · Visions Awards · Walmart Marketplace · Wave Accounting · WeatherAPI.com · Weatherstack · Weflow · WeJam AI · Whoop · Wildix PBX · Wingify (VWO) · Wiseagent · Wispr Flow (MCP) · Workato · Workday Adaptive Planning (Basic Auth) · WorkOS · Workpath · Yahoo · Yandex · Yokoy · Zapier NLA · Zenefits · Zero · Zip · Zoho · Zorus · Zscaler (OneAPI)

### Activepieces seulement (188)

1ClickImpact · Activepieces Platform · Actual Budget · Afforai · AI Answer · AiPrise · Aminos · AMPECO · AnyHook GraphQL · AnyHook Websocket · Apache Kafka · AppFollow · AskHandle · AskNews · Assembled · Avian · AWS Bedrock · AWS Secrets Manager · Azure Active Directory · Azure Communication Services · Blockscout · Bocha · Bokio · Bolna AI · Bookedin · Call-rounded · Cartloom · Cashfree Payments · Certopus · Chainalysis Screening API · Chat Aid · Cisco Webex Meetings · Clicdata · Cloutly · Comfy.ICU · ConnectUC · Contextual AI · Contiguity · Coralogix · Couchbase · Cryptolens · CyberArk · Dashworks · DataFuel · Datalab · Dato CMS · DETECTING-AI.COM · Devin AI · DIMO · Dittofeed · DocsBot · Doctly AI · DuckDB · Emailit · eSignatures · Ethereum Name Service (ENS) · Facebook Leads · Famulor AI - Voice Agent · Fathom Analytics · Fellow.ai · FileToPDF · Flipando AI · Fliqr AI · Floqer · Flow Helper · Flowise · FlowParser · Foreplay · Fountain · Fragment · Gameball · GCloud Pub/Sub · GenerateBanners · GhostCMS · GoodMem · Google Document AI · Google Search · GPTZero · GreenPT · Griptape Cloud · GuideLite · HashiCorp Vault · Hastewire · HTTP (OAuth2) · Hume AI · IBM Cognos Analytics · iLoveAPI · ImageRouter · iMeetify · Influencers.club · Instantly.ai · Intruder · Jira Cloud · Jira Service Management Operations · JSON · Jungle Grid · Kallabot · Kapso · Kimai · Knock · Leap AI · Letta · Lightfunnels · Line Bot · Linka · LLMRails · LobsterMail · LocalAI · LogRocket · Lucidya · Magical API · MagicSlides · Mailchain · Matomo · Medullar · Mempool · Metatext · Microsoft 365 Copilot · ModelsLab · MotionTools · Moveo · Mysendingbox · NinjaPipe · Omni · Omni HR · OpenMic AI · Opportify · Pastefy · Paywhirl · PeekShot · Pinch Payments · Plausible Analytics · Plunk · Pocketbase · PollyBot AI · Presenton · Produktly · PromoteKit · PromptMate · Qawafel · Queue · QuickBooks Desktop (via Conductor) · Quickzu · raia · RapidText AI · re:tune · Respaid · Returning AI · Robolly · RSS Feed · Saastic · Saleor · Salsa · Sardis · Scenario · Serpstat · Sessions.us · SimplePDF · SimpliRoute · SimplyPrint · SkyPrep · SlashedCloud · SOAP · Sofya · Stable Dffusion web UI · SurrealDB · Talkable · Teable · Teamhood · Tenzo · TimeOps · Tiny Talk AI · Total CMS · TrueLayer · Umami · UXsniff · ValidatedMails · Valyu · VidLab7 · Vidnoz · Village · Visible · Vouchery · Vtiger · Wafeq · Wedof · WhatsScale · Zoo

### n8n seulement (46)

Agent Channel Approval · Agent Decision · Agent Decision Response · Api Template Io · Aws Certificate Manager · Aws Cognito · Aws Comprehend · Aws Dynamo DB · Aws Elb · Aws Rekognition · Aws Ses · Aws Sns · Aws Sqs · Aws Transcribe · Cal · Dynamic Credential Check · E2e Test · E2e Test Polling · Evaluation Trigger.node.ee.js · File Maker · Flow · Freshworks Crm · Google Cloud Natural Language · Google Firebase Cloud Firestore · Google Firebase Realtime Database · GSuite Admin · Lingva Nex · Lone Scale · Magento2 · Message An Agent · Microsoft Entra · Microsoft Excel Share Point · Netscaler Adc · Npm · One Simple Api · Oracle Sql · Sentry Io · Sms77 · Spreadsheet File · Syncro Msp · The Hive Project · Time Saved · Url Scan Io · Venafi Tls Protect Cloud · Venafi Tls Protect Datacenter · Whats App
