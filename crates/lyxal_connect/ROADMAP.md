# `lyxal_connect` — feuille de route

Évolutions à venir, d'après le plan du programme « catalogue complet »
([`implementation_plan.md`](implementation_plan.md), validé par le CTO) et l'inventaire des
services ([`CATALOGUE_INVENTAIRE.md`](CATALOGUE_INVENTAIRE.md)). Ce qui existe est décrit par le
[`README.md`](README.md).

Décision du CTO (2026-12-01) : les essais réels attendent que **tout le catalogue soit terminé** ;
chaque connecteur couvre **son service complet** ; le catalogue vise **tous les connecteurs
possibles**.

## Lot A — finir le socle (validé par le CTO)

A1 (format à grande échelle), A1 bis (catalogue par lots, recherche sur un seul index trié par
pertinence), A2 (adresses paramétrées, GraphQL, connexion d'application Microsoft, en-tête de
la clé et OAuth 2.0 du connecteur HTTP générique), A3 (compte de service Google, délégation à
l'échelle du domaine), A4 (adresse réaffichée, rotation sans coupure du secret, vérification
HMAC paramétrée et signatures asymétriques, poignées de main `GET` et `POST`, abonnements du lot B)
A5 (interrogation de Microsoft Graph par requête delta, de Stripe et de Drive ; intervalle
modifiable ; reprise des suppressions chez le fournisseur avec le jeton gardé), A6 (mesures de
l'hôte, compteurs d'utilisation par organisation et par jour écrits par lots) et A7
(authentifications du catalogue : installation d'application GitHub, clé composée, signature AWS
SigV4) sont faits : voir le `README.md` et le plan (§5.1 bis, §5.2 bis, §5.3 bis, §5.4 bis,
§5.5 bis, §5.6 bis, §5.7 bis). Le lot A est terminé ; OAuth 1.0a et le certificat client TLS
restent reportés (« Plus tard »).

## Chaîne de génération

G1 (générateur OpenAPI, cas générés, rapport, relecture outillée), G2 (entrées GraphQL,
Google Discovery et Dropbox Stone) et G3 (tableau de bord du catalogue, suivi des
spécifications, `CONNECTORS.md`) sont faits : voir le `README.md` (« Chaîne de génération ») et
le plan (§6.1 bis, §6.1 ter, §6.4 bis). À venir :

* Déclencheurs `polling` générés (proposés seulement par G1, à décider : README, « Décisions
  prises en PR G1 »).
* Choix de G2 soumis au CTO (README, « Décisions prises en PR G2 ») : sélection des documents
  GraphQL, noms, routes Stone exclues.
* Choix de G3 soumis au CTO (README, « Décisions prises en PR G3 ») : clé `[source] download`,
  empreinte notée dans `coverage.md`, bornes du téléchargement.
* Tâche planifiée du suivi des spécifications (`spec_watch.py --fetch`) sur une machine
  d'outillage hors production (GitHub, Notion et Dropbox ont leur `[source] download`).

## Lot B — nouveaux connecteurs (validé par le CTO)

B1 (GitHub, Notion, Dropbox), B2 (HubSpot, Brevo, WhatsApp Business) et B3 (Qonto, Pennylane,
Shopify) sont faites : voir le `README.md` (« Connecteurs du lot B, PR B1 », « PR B2 » et
« PR B3 ») et le plan (§7.11, §7.12, §7.13). Le lot B est terminé ; restent :

* Reste de B1 : webhook d'application GitHub routé par `installation.id` ; application GitHub de
  l'installation partagée et parcours d'installation par redirection (README, « Décisions prises
  en PR A7 ») ; fichiers joints d'une version GitHub (`uploads.github.com`) ; webhook Dropbox
  routé vers plusieurs connexions et réveil de l'interrogation `files` ; en-têtes d'équipe de
  Dropbox (`Dropbox-API-Select-User`, `Dropbox-API-Path-Root`) ; webhook d'intégration publique
  de Notion vers plusieurs espaces de travail ; téléversements de Notion en plusieurs parties et
  sessions de téléversement de Dropbox (avec les fichiers en flux, « Plus tard »).
* Reste de B2 : webhooks d'application HubSpot (`X-HubSpot-Signature-v3`, corps en liste, routage
  par `portalId`) ; webhook d'application WhatsApp routé par identifiant du compte WhatsApp
  Business et inscription intégrée de Meta (fournisseur de solutions, plan §15 point 9) ;
  opérations `multipart/form-data` de HubSpot (fichiers, imports, HubDB, code source, Data
  Studio) ; imports CSV d'entreprises et d'affaires de Brevo ; téléchargement d'un média
  WhatsApp par son adresse temporaire (autre hôte) ; règle générée d'une entrée sans type
  (`max_serialized_length`, qui refuse un scalaire) à remplacer par une règle « toute valeur
  bornée » dans le générateur, puis régénération de tous les connecteurs générés.
* Reste de B3 : abonnements `qonto_webhook_subscription`, `pennylane_webhook_subscription` et
  `shopify_webhook_subscription` à confirmer sur les comptes d'essai des fournisseurs (essais
  réels) ; portées distinctes des écritures sensibles de Shopify (le schéma n'en déclare aucune :
  liste des portées par champ à relever dans la documentation) ; désactivation par organisation
  des écritures sensibles (virements, cartes) ; webhooks RGPD obligatoires d'une application
  Shopify publique (`customers/data_request`, `customers/redact`, `shop/redact`) ; résultat JSONL
  des opérations en masse de Shopify téléchargé en flux vers `lyxal_storage` (plan §15 point 11) ;
  téléversements `multipart/form-data` de Qonto (pièces jointes, imports de factures) et de
  Pennylane (7 opérations) ; règle « UUID en texte » du Core (signalée au CTO) puis régénération
  de Qonto.

## Complétion des connecteurs de la V1

Les quatre connecteurs de la V1 sont complétés (Stripe PR V1-1, Slack PR V1-2, Google PR V1-3,
Microsoft PR V1-4 : voir le `README.md`). Restent, par connecteur :

Stripe (toute l'API) est
fait (PR V1-1 : voir le `README.md`) ; restent pour Stripe l'envoi d'un fichier
(`POST /v1/files`) et le PDF d'un devis (`GET /v1/quotes/{quote}/pdf`), servis par l'hôte de
contenu `files.stripe.com`, à écrire à la main (encodeur `multipart_form_data`, sortie binaire),
et le choix de la casse des codes de devise, à trancher aux essais réels.
Slack (Web API) est fait (PR V1-2) ; restent l'envoi d'un fichier (demande de l'adresse, envoi des
octets et fin du téléversement par Rust, « Compléments du lot F4 »), le jeton d'utilisateur obtenu par OAuth
(`authed_user.access_token`, exigé par `search.*` et `admin.*`) et la désactivation par
organisation des écritures sensibles d'administration, et le script qui construit la description
de la Web API depuis la documentation de Slack, à commettre sous `scripts/connect/` pour une
régénération reproductible (`spec_watch.py`).
Google (36 services) est
fait (PR V1-3 : README, « Connecteurs de la V1, PR V1-3 : Google complet » ; plan §8.1 quater) ;
restent pour Google :

* Saisie du `developer-token` de Google Ads à part du secret client de l'application (route
  dédiée) : il se range aujourd'hui avec lui dans `lyxal_secrets`.
* Portée des 60 opérations qui n'en déclarent aucune (Gemini, YouTube, Search Console).
* Avis de Business Profile : API v4 distincte, absente de l'annuaire Discovery (service neuf).
* Détail des lignes d'un lot refusé en partie (index et raison, sans donnée du lot).
* Téléversements et téléchargements au-delà de 4 Mio (téléversement reprenable de Google, flux
  vers `lyxal_storage`, avec les fichiers en flux) ; téléversements à chemin `{+…}` exclus.
* Ressources de Vertex AI hors inférence, Cloud Identity hors groupes, Routes et Geocoding de
  Maps (hors Discovery) : à la demande.
* Désactivation par organisation des écritures sensibles (suppressions), comme pour le lot B.
* Entrées décrites au-delà de 2 niveaux d'objets (`[inputs] max_depth`) si la taille du paquet
  le permet (découpage en plusieurs connecteurs ou paquet plus compact).
* Tâche planifiée `spec_watch.py --fetch` sur l'annuaire Discovery.

Microsoft (29 services de Microsoft Graph v1.0) est fait (PR V1-4 : README, « Connecteurs de la
V1, PR V1-4 : Microsoft complet » ; plan §8.1 quinquies) ; restent pour Microsoft :

* Portées par opération : la table des permissions de Graph (`[permissions]`) donne leur
  permission déléguée de moindre privilège à 1 671 opérations générées ; restent sans portée
  exigée 934 opérations absentes de la table (navigations non documentées par Microsoft) et 53 à
  permissions d'application seulement : à compléter par `[scopes]` à mesure que la table les
  couvre (régénération après `spec_watch.py` sur la table, dont l'empreinte est notée dans
  `coverage.md` mais n'est pas encore suivie). `AlsoRequires` de la table offertes, non exigées.
* Services de l'inventaire hors de Graph : Power BI, Azure DevOps, Clarity, Dynamics 365
  Business Central, Dataverse, Dynamics 365 CRM, Azure Blob Storage et Azure Storage, Azure
  OpenAI, SQL Server, Cosmos DB (API, hôtes et autorisations propres) : connecteurs à part, à la
  demande ou dans les lots C.
* Contenus bruts (`$value`, contenu d'un fichier, photos, images de marque, contenu OneNote :
  346 opérations exclues) : fonctions propres ou flux vers `lyxal_storage` (fichiers de plus de
  4 Mio) ; dépôt d'un fichier par `drive_file_upload` (4 Mio) seulement.
* Hors du périmètre retenu, à la demande : chemins secondaires d'un utilisateur ou d'un groupe
  au-delà du premier niveau (mêmes opérations par `/me`, `/sites`, `/teams`, `/drives`),
  Entra ID Governance (licence P2), navigations profondes d'Excel, de SharePoint, d'Intune et de
  Teams, fonctions de calcul d'Excel, analyses de l'expérience utilisateur d'Intune
  (`coverage.md`, comptes par raison).
* `scopes_any` dans `slack`, `pennylane`, `pipedrive` et `todoist` : leurs exigences en alternatives
  n'exigent aujourd'hui que les portées communes ; une portée absente n'est vue qu'au refus du
  fournisseur.
* Compléments du lot F6, à la demande : heure dans le fuseau choisi (`Prefer: outlook.timezone`),
  identifiants stables d'Outlook (`IdType="ImmutableId"`), clé `transactionId` contre les
  doublons d'événements, sessions de dépôt (fichiers et pièces jointes de plus de 4 Mio),
  commentaire d'une alerte de sécurité (liste à la racine du corps), types dérivés du `handler`
  d'un écouteur d'authentification.
* Téléchargements par redirection des autres connecteurs (Box, Procore) : `http.redirect` existe,
  les hôtes de contenu restent à vérifier chez chaque éditeur.
* Désactivation par organisation des écritures sensibles (suppressions, réinitialisations
  d'appareils, mots de passe et clés d'applications), comme pour le lot B.
* Entrées décrites au-delà de 2 niveaux d'objets si la taille du paquet le permet.
* Tâche planifiée `spec_watch.py --fetch --max-bytes 67108864` (description de 45 Mio, au-delà
  des 32 Mio permis par défaut).

## Compléments des environnements de test

* Spendesk : autorisation donnée pour **toute une organisation** : le « qui suis-je » et l'essai demandent
  alors l'en-tête `X-Company-Id`, inconnu avant la connexion ; la personne choisit une seule entreprise.
* SumUp : personne à accès de plusieurs comptes marchands : le plus ancien nomme la connexion ; laisser
  choisir le marchand demanderait une étape de choix après l'autorisation (aucune n'existe).
* Régénération de `procore` et d'`inqom` : le générateur s'arrête sur des listes de requête que la
  description dit séparées par des virgules (`[inputs] comma_lists` à décider) ; relire l'effet de ce
  réglage sur chaque opération et chaque cas avant la prochaine génération.
* À confirmer aux essais réels, compte extérieur : portée demandée par Factorial pour
  `GET /api_public/credentials` (la description et la page des portées se contredisent), `GET /me` de
  Procore avec un compte de service, `sub` et `email` d'Inqom, `fullName` de Swan.
* Une application OAuth par environnement et par portée : l'application la plus ancienne en service d'une
  organisation, sinon de l'installation, sert à toutes ses autorisations. Tester et travailler en même temps
  demande deux organisations ; choisir l'application au début de l'autorisation reste à faire si le besoin
  est confirmé.
* Autres services à environnement de test sur d'autres hôtes : Zoho CRM (adresse à relever), PayFit et les
  services dont l'éditeur en ouvre un.
* À confirmer aux essais réels : casse de l'en-tête `X-Qonto-Staging-Token` (Qonto la dit significative,
  HTTP l'ignore), chemin de Légifrance dans le bac à sable de PISTE.

## Lots P — suite ordonnée du catalogue

[`CONNECTEURS_PAR_SECTEUR.md`](CONNECTEURS_PAR_SECTEUR.md) (plan par secteur d'activité) et
[`CONNECTEURS_A_VENIR.md`](CONNECTEURS_A_VENIR.md) : 24 lots de
services dans l'ordre (P1 à P24), ajouts nécessaires au format (A1 à A9), accès à demander aux éditeurs et
seuil au-delà duquel un connecteur ne s'écrit que sur demande. Cette liste fixe l'ordre ; les restes des
lots C ci-dessous y sont repris. P1 à P14 sont réalisés (README,
« Connecteurs du lot P1 » à « du lot P14 »), Digiforma et Smoobu exceptés.

Compléments du lot P1 :

* **PrestaShop** : écritures par le webservice (corps XML, ajout A6) ; commandes par l'Admin API quand
  l'éditeur les publiera ; création d'un client (elle exige un mot de passe).
* **Dolibarr** : ligne de contrat (refus rendu `false` dans un `200`, sans raison) ; dépôt de fichiers ;
  webhooks de l'instance.
* **WordPress** : dépôt d'un média (fichier binaire, ajout A2) ; types de contenu ajoutés par les
  extensions.
* **Magento** : images des produits (Base64), retours, devis et comptes d'entreprise d'Adobe Commerce ;
  Adobe Commerce hébergé par Adobe (connexion par le compte Adobe) ; appels en masse.
* **Odoo** : autres modèles et actions selon les besoins ; autres champs liés en écriture (lignes d'une
  nomenclature, contacts d'une société, coordonnées bancaires), aujourd'hui refusés ; versions avant 19 (autre API).
* Déclencheurs : aucun ; une liste triée par date de modification pourrait en servir.

Compléments du lot P2 :

* **Salesforce** : chargement en masse, rapports, flux et actions rapides, connexion d'application, suppression
  par lot (à condition de nommer l'objet) ; déclencheurs (événements de changement).
* **Close** : les 44 opérations au corps non décrit, quand Close le publiera ; déclencheur (clé de signature en
  hexadécimal, à admettre dans le format).
* **Crisp** : jeton d'extension (offre Lyxal sur leur place de marché) ; déclencheur (signature sur
  `[horodatage;corps]`, à admettre).
* **noCRM.io** : déclencheur (signature SHA-1 sans clé HMAC : relecture de la fiche plutôt que signature) ;
  dépôt de fichiers ; suppression par lot.
* **Aircall** : exports et transcription en direct.
* **folk** : traitements par lot, dont chaque ligne a son propre résultat.

Compléments du lot P3 :

* **GoCardless** : virements sortants (chaque requête signée en ECDSA P-521, RFC 9421 : besoin de
  `lyxal_crypto`) ; coordonnées bancaires chiffrées (JSON Web Encryption).
* **Mollie** : comptes professionnels et virements (en-tête `X-Client-Signature`, signature par la clé de
  l'organisation) ; dépôt de fichiers ; révocation du jeton OAuth (appel `DELETE`, non déclarable).
* **PayPal** : alertes (signature RSA sur un texte qui contient le CRC32 du corps, certificat à télécharger et à
  vérifier) ; pièces d'un litige ; appel au nom d'un autre marchand (`PayPal-Auth-Assertion`).
* **Stancer** : alertes (clé HMAC écrite en hexadécimal, à admettre dans le format, comme pour Close).
* **PayPlug** : relevés comptables ; connexion OAuth 2.0 des partenaires.
* **Square** : envoi d'images et de pièces (deux parties, dont une en JSON) ; révocation du jeton OAuth (en-tête
  `Client`, non déclarable).

Compléments du lot P4 :

* **Corps binaire brut** (à admettre dans le format) : 22 dépôts de pièce jointe de Xero, 12 envois de fichier de
  MyUnisoft (écritures, relevés, factures, immobilisations).
* **Xero** : paie, relevés bancaires et finance, réservés par Xero ; journal comptable, réservé à une offre
  certifiée.
* **Sage Active** : génération depuis le schéma, quand Lyxal pourra le télécharger ; dépôt de fichier ; Portugal.
* **MyUnisoft** : création des alertes (bêta réservée aux partenaires, secret en entrée).
* **VosFactures** : pièces jointes (dépôt en trois temps par une adresse signée).
* **Chift** : sous-environnements, ouverts sur demande.

Compléments du lot P5 :

* **Jira et Confluence** : trouver l'identifiant du site (`cloud_id`) tout seul après l'accord OAuth, au lieu de le
  saisir (à admettre dans le moteur) ; jeton d'API sans portées, servi par `<site>.atlassian.net` ; versions installées
  chez le client (Data Center).
* **Jira** : sprints et tableaux agiles (autre API) ; alertes créées par l'application OAuth (signature JWT).
* **Confluence** : curseur lu dans l'adresse de la page suivante (`_links.next`), à admettre dans le format ; il
  remplacerait 59 fonctions propres.
* **GitLab** : registres de paquets, exécuteurs, variables et administration, si un client les demande.
* **Bitbucket** : jetons d'accès d'un dépôt ou d'un projet (en `Bearer`) ; journaux des pipelines.
* **Miro** : envoi de plusieurs fichiers à la fois ; administration de l'offre Enterprise.
* **Smartsheet** : alertes (défi `Smartsheet-Hook-Challenge` à rendre en réponse, à admettre) ; envoi d'un fichier en
  corps binaire brut (à admettre, comme pour Xero et MyUnisoft).

Compléments du lot P6 :

* **Samsara** : alertes (signature sur `v1:horodatage:corps`, clé en Base64 : contenu signé à admettre dans le format) ; versions d'essai, quand Samsara les fixera.
* **Kizeo Forms** : API v4 et alertes, quand leur documentation sera complète.
* **Yuman** : alertes, annoncées par le site mais non documentées.
* **Dashdoc** : envoi d'un document en plusieurs parties ; comptes américains (autre adresse).
* **Mapotempo** : administration de plateforme, si un revendeur la demande.

Compléments du lot P7 :

* **Digiforma** : lire le schéma GraphQL avec un compte, puis générer.
* **Moodle** : API REST de Moodle 5.3, quand elle couvrira ces
  fonctions ; envoi de fichiers.
* **Dendreo** : contacts, créneaux, inscriptions et règlements, quand la V2 les offrira ; webhooks, quand le calcul de leur
  signature sera publié.
* **Wedof** : webhooks, même condition.
* **360Learning** : envoi d'un cours SCORM (au-delà des 4 Mio d'une requête).

Compléments du lot P14 :

* **DocuSeal, PDFMonkey** : télécharger le fichier final à l'adresse signée rendue dans la réponse, sans jamais la rendre à l'appelant
  (format à décider) ; webhooks ensuite.
* **Universign** : webhooks, quand `lyxal_crypto` vérifiera PS256 (décision du CTO) ; cachets ; mentions de consentement en formulaire.
* **Dropbox Sign** : accord par code (champ `state` à l'échange, autre adresse de renouvellement) ; plusieurs fichiers par envoi.
* **Docusign** : seconde clé HMAC ; formulaires et espaces de travail.
* **NAF 2025** : valeur de `nomenclatureActivitePrincipale…` à relever après le 5 janvier 2027 ; API Sirene 4, avant mi-2028.

Compléments du lot P13 :

* **Partoo** : suite des trois listes annoncées sans paramètre de page, après l'essai réel.
* **Trustpilot** : webhooks, quand leur signature sera documentée ; API « Data Solutions ».
* **Buffer** : envoi d'un fichier (adresse de téléversement signée).
* **Pinterest** : téléversement de vidéos, écritures publicitaires, rapports publicitaires différés ; déclencheur, si l'ordre des listes est
  garanti un jour ; attente demandée dans le texte d'un refus 400.

Compléments du lot P12 :

* **Octopush** : déclencheur sans secret partagé, si l'essai réel montre qu'aucun en-tête ne peut être ajouté (interrogation).
* **Batch** : téléchargement des exports (hôte de la redirection à connaître).
* **Customer.io** : journal du compte (autre clé), API Pipelines (clé d'une source), envoi de fichiers (`multipart/form-data`).
* **La Growth Machine** : webhooks de la messagerie, si le service les signe un jour.

Compléments du lot P11 :

* **eBay** : écran d'accord (nom de redirection `RuName` envoyé à la place de l'adresse de retour : ajout de format) ; remboursements,
  API Finances et Post-Order, qui exigent la signature des messages (besoin `lyxal_crypto`) ; publicité (`sell_marketing`) et envois
  de fichiers (`sell_feed`).
* **Back Market** : `User-Agent` propre à chaque marchand, si l'essai réel montre un refus (ajout de format).
* **Shippo** : webhooks, dont la seule protection est un secret écrit dans l'adresse ; jeton JWT des plateformes.
* **UPS** : alertes de suivi (webhook) ; envoi de documents d'image ; remise protégée.
* **Lengow** : dépôt de fichiers.
* **Colissimo** : code sécurisé de retour ; suivi, points de retrait et documents, qui relèvent d'autres services de La Poste.
* **Curseurs** : le contrôle du curseur qui n'avance pas ne couvre ni `body_cursor`, ni `graphql_cursor`, ni `continue_operation` ;
  le nombre de pages les borne déjà.

Compléments du lot P10 :

* **HubRise** : changements d'état des commandes, si le service offre un filtre sur la date de modification ou signe ses alertes
  sous une forme que Lyxal vérifie ; connexion au niveau du compte ; envoi d'images.
* **Lightspeed Retail** : images de produits en plusieurs parties (ajout A2) ; alertes signées.
* **Lightspeed Restaurant** : alertes, protégées par un identifiant et un mot de passe `Basic` ; réservations, pour les plateformes agréées.
* **TheFork** : alertes, et opérations de caisse (API distincte).
* **Innovorder** : description à reprendre si l'éditeur publie un fichier OpenAPI.

Compléments du lot P9 :

* **Smoobu** (non réalisé) : chaque requête porte une signature HMAC-SHA256. La primitive existe dans `lyxal_crypto` ; composer
  une nouvelle signature de requête demande la décision du CTO, comme pour l'API v1 d'OVHcloud et Outscale (ajout A8).
* **Guesty** : jeton gardé entre deux redémarrages, si la limite de cinq demandes par 24 heures gêne en réel.
* **Hostaway** : webhooks, quand un identifiant et un mot de passe `Basic` pourront être vérifiés à la réception.
* **Mews, Beds24** : webhooks, si l'éditeur les signe.
* **Cloudbeds** : envoi de fichiers, dont la forme n'est pas décrite ; page suivante dans le corps des recherches comptables ;
  OAuth 2.0, si Lyxal devient partenaire.

Compléments du lot P8 :

* **Hibob** : webhooks, quand HMAC-SHA512 sera admis en vérification (ajout A7) ; curseur imbriqué (`pagination.cursor`) des listes
  rendues page par page à l'appelant ; envoi de documents en plusieurs parties.
* **Personio** : deux signatures dans un même en-tête pendant une rotation du secret ; envoi d'un document de candidature.
* **Recruitee** : CV, lettres et images en plusieurs parties, quand leur forme sera documentée.
* **Workable** : webhooks, si l'éditeur les signe ; OAuth 2.0, réservé aux applications inscrites chez lui.
* **Welcome to the Jungle** : opérations des partenaires, si un accord est signé.

## Lots C

Lots de ≈ 15 connecteurs, par intérêt pour la France puis par demande (inventaire, colonne
« Lot ») : C1 réalisé en partie (README, « Connecteurs du lot C1 ») ; C2 réalisé (README,
« Connecteurs du lot C2 ») ; C3 réalisé en partie (README, « Connecteurs du lot C3 ») ; C4
réalisé en partie (README, « Connecteurs du lot C4 ») ; C5 réalisé en partie (README,
« Connecteurs du lot C5 ») ; C6 réalisé en partie (README, « Connecteurs du lot C6 ») ; C6 bis
réalisé (Swan : README, « Connecteurs du lot C6 bis ») ; C7 réalisé en partie (README, « Connecteurs du lot C7 ») ;
C7 bis réalisé en partie (README, « Connecteurs du lot C7 bis ») ;
C7 ter réalisé en partie (README, « Connecteurs du lot C7 ter ») ;
C7 quater réalisé en partie (README, « Connecteurs du lot C7 quater ») ;
lot C7 quinquies (relation client et communication) réalisé en partie (README, « Connecteurs du lot C7 quinquies ») ;
lot C7 sexies (prospection et recherche) réalisé en partie (README, « Connecteurs du lot C7 sexies ») ;
lot C7 septies (webinaires et commerce de gros, JSON:API) réalisé (README, « Connecteurs du lot C7 septies ») ;
lot C8 a (gestion du travail et prise de rendez-vous) réalisé (README, « Connecteurs du lot C8 a ») ;
lot C8 b (communauté, marketing, site web, réunions et tableaux) réalisé (README, « Connecteurs du lot C8 b ») ;
lot C8 c (formulaires, bases, marketing et comptabilité) réalisé, Telegram reporté (README, « Connecteurs du lot C8 c ») ;
lot C9 a (support client, téléphonie, courriel et boutique) réalisé (README, « Connecteurs du lot C9 a ») ;
lot C10 a (rendez-vous, projets, support client, courriel et fichiers) réalisé (README, « Connecteurs du lot C10 a ») ;
lot C10 b (relation client, courriel et abonnements) réalisé (README, « Connecteurs du lot C10 b ») ;
lot C11 a (ventes, marketing, conception, tableurs et analytique) réalisé (README, « Connecteurs du lot C11 a ») ;
lot C11 b (prospection, support interne, bases, formulaires, réunions et personnel) réalisé (README,
« Connecteurs du lot C11 b ») ;
lot C12 a (rendez-vous, relation client, documents à signer, liens courts et enquêtes) réalisé (README,
« Connecteurs du lot C12 a ») ;
C3 bis programme France ci-dessous ; Telegram (C8), reste de C9, de C10, de C11 et de C12, C13 à C29 intérêt fort ;
C30 à C122 moyen ; C123 à C153 faible ; puis la longue traîne à la demande. Compléments du lot
C1 :

* PayFit : OAuth 2.0 des partenaires ; types des événements remis par Svix (forme des charges
  non documentée publiquement ; en-têtes `svix-*` à confirmer aux essais réels).
* Lucca : comptes `.ch` et bacs à sable payants (`*.sandbox.<serveur>.luccasoftware.com`, liste
  des serveurs non publiée), webhooks, interrogation des
  collaborateurs par `lastUpdatedAt`, envoi de fichier `multipart/form-data`.
* Yousign : abonnement de webhook tenu en Rust et réception `X-Yousign-Signature-256`, envois
  `multipart/form-data` de documents, de cachets et d'archives.
* INSEE Sirene : API V4 (officielle à la mi-2027), pagination par curseur à fin égale.

Compléments du lot C2 :

* RNB (Référentiel national des bâtiments) : écritures (création, modification, fusion, scission
  de bâtiments) par jeton de compte (`Token …` dans `Authorization`, moyen à ajouter) ; bac à
  sable `sandbox.rnb-api.beta.gouv.fr`.
* Gels des avoirs (DG Trésor) : hôte injoignable le 2026-12-21, à reprendre.
* Sitadel (permis de construire, SDES) : aucune description lisible par machine trouvée (API
  DiDo) ; à reprendre quand elle sera publiée.
* Cadastre d'Etalab (archives et fichiers par commune) : fichiers entiers au-delà de 4 Mio ;
  lecture en flux vers `lyxal_storage` à prévoir.
* Géoplateforme : géocodage par lot (`multipart/form-data` de CSV) et projets asynchrones (jeton
  de projet, compte Géoplateforme).
* Opendatasoft et Data Fair : exports et fichiers entiers (vers `lyxal_storage`).
* API Carto : pagination `_start` / `_limit` déclarée quand la taille par défaut des pages sera
  documentée.

Compléments du lot C3 :

* Météo-France (reporté) : les descriptions du portail (`portail-api.meteofrance.fr`, 22 API)
  déclarent des adresses sans hôte (`http:///public/DPObs/v2`), ne décrivent pas les réponses de
  succès (CSV, JSON, GeoJSON, PNG ou PDF selon `format`) et ne portent pas de licence ; le nom de
  l'en-tête de la clé d'API n'est pas documenté sans compte (le portail montre un jeton OAuth 2.0
  d'une heure, `client_credentials` en Basic sur `portail-api.meteofrance.fr/token`). À reprendre
  à l'ouverture du compte : hôte, en-tête de la clé, formats de réponse.
* France Travail (reporté) : les descriptions OpenAPI de francetravail.io ne sont servies qu'à
  une session du portail (`/api-peio/v2/api/<id>/openapi` refusé sans elle) ; aucune copie
  officielle lisible par machine ailleurs. À reprendre avec un compte.
* La Poste, Okapi (reporté ; Colissimo est livré au lot P11) : le portail `developer.laposte.fr` ne sert les
  descriptions qu'à un environnement de projet d'un compte (le catalogue public ne donne que les
  noms des API). À reprendre avec un compte.
* Légifrance : adresse de production (`api.piste.gouv.fr/dila/legifrance/lf-engine-app`) et point
  de jeton (`oauth.piste.gouv.fr/api/oauth/token`, `client_credentials`) à confirmer aux essais
  réels : la description officielle ne déclare que le bac à sable, sous un ancien chemin
  (`/dila/legifrance-beta/…`) que la foire aux questions de l'API ne donne plus.
* Judilibre : OAuth 2.0 `client_credentials` de PISTE (un point de jeton par environnement :
  l'adresse de jeton ne suit pas encore l'étiquette `environment`) ; export par lots
  (`GET /export`, déprécié par la Cour de cassation).
* INSEE Melodi : filtres par dimension propre à un jeu de données (noms de paramètres libres :
  fonction propre à écrire), fichiers entiers et CSV (vers `lyxal_storage`).
* INSEE Métadonnées : six opérations (définition d'un concept, séries et opérations
  statistiques, indicateur, rapport qualité) dont les réponses renvoient à des schémas extérieurs
  que le portail ne publie pas ; version 1 de l'API.
* INSEE Séries chronologiques : lecture du SDMX-ML (XML rendu en texte) en données structurées.
* BDNB : plans à clé (Open Plus, Expert) et leurs tables ; géocodage (clé) ; tuiles vectorielles ;
  neuf tables et jointures de plus de 64 colonnes filtrables (`batiment_groupe_complet…`, DPE et
  audits complets), au-delà du nombre de paramètres de requête d'une opération déclarée.
* Webstat : exports de fichiers entiers (comme les autres portails Opendatasoft).

Compléments du lot C4 :

* Plateformes agréées, connecteur générique XP Z12-013 (reporté) : la norme se télécharge chez
  l'AFNOR, mais ses fichiers associés (descriptions des API d'une plateforme agréée) ne sont
  servis qu'à un compte de la boutique AFNOR ; l'archive des spécifications externes de la DGFiP
  ne contient pas de description OpenAPI de la norme. Un document normatif n'est jamais recopié.
  À reprendre avec un compte AFNOR : lire les fichiers, vérifier qu'ils se laissent générer
  (adresse de la plateforme en étiquette d'adresse, OAuth 2.0), sinon `[source] download`
  impossible et connecteur écrit depuis la norme sur plan propre.
* Chorus Pro (livré au lot CM2 pour l'API « Factures », 22 opérations) : les autres API
  (Structures, Utilisateurs, Transverses, Engagements juridiques, Demandes de paiement de
  travaux…) n'ont aucune description publique lisible par machine (portail PISTE et communauté
  Chorus Pro injoignables le 2026-12-23 ; seule copie publique, celle de betagouv, « Factures »
  seulement) : à générer depuis les descriptions servies par PISTE à un compte, dans le même
  paquet (même moyen, mêmes fonctions de réponse). À confirmer aux essais réels : chemin de
  production, authentification du client au point de jeton, portée, recherche sans critère
  comme essai, codes `codeRetour`, taille des fichiers déposés et téléchargés (réponses bornées
  à 4 Mio), quotas de PISTE.
* Evoliz (livré au lot CM1) : envois de fichier `multipart/form-data` (pièces jointes, modèles
  de documents, logo, conditions générales de vente : 5 opérations exclues) ; à confirmer aux
  essais réels : `links.next` sur la dernière page, six lectures rendues sans pagination par la
  description (rapports, balance, grand livre, conditions générales), entrées à formes mêlées
  (`oneOf`) contrôlées par leur type seul, contenu de fichier en base64 dans le corps JSON
  (4 Mio au plus), effet d'une seconde connexion sur le premier jeton ; webhooks d'Evoliz non
  étudiés.
* Sellsy : forme du corps de la demande de jeton (JSON dans la documentation, formulaire envoyé),
  fin de liste en recherche de position et `GET /staffs/me` d'une connexion d'application à
  confirmer aux essais réels ; envois de fichier `multipart/form-data` (11 opérations) ; `POST
  /batch` ; abonnement de webhook chez Sellsy tenu en Rust et vérification de sa signature ;
  interrogation des documents par date de modification ; débit à déclarer quand il sera chiffré.
* Axonaut : « qui suis-je » (fonction propre sur `GET /api/v2/me`, qui ne projette pas la clé
  rendue) ; filtre `custom_fields` (deepObject) ; webhooks ; débit non documenté.
* Abby : OAuth 2.0 des applications tierces (code, PKCE S256, renouvellement à rotation de 180
  jours ; adresses d'autorisation et de jeton non publiées dans la documentation) ; « qui
  suis-je » (fonction propre sur `GET /v2/company/me`) ; réception des webhooks signés (`t=…,v1=…`
  HMAC-SHA256 de `t.corps`, secret `whsec_` rendu une fois à la création : point d'arrivée à
  secret saisi, ou abonnement tenu en Rust) ; images d'article et fichiers de thème (adresse
  signée hors des hôtes déclarés) ; suite des tâches par `lastTask` ; débit non publié.
* Tiime (reporté) : documentation `developers.tiime.fr` (readme.io) d'une API v2 en bêta
  réservée aux cabinets comptables ; description OpenAPI non téléchargeable sans compte.
* Iopole (reporté) : documentation `docs.iopole.com` en pages ; `api.iopole.com/v1/openapi.json`
  répond 401 sans jeton.
* Libeo (reporté) : `docs.libeo.io` injoignable le 2026-12-22.
* Esker, Generix, Docoon, iPaidThat (reportés) : aucun portail de développeur public trouvé
  (`developer.esker.com`, `developer.generixgroup.com`, `developers.docoon.com`,
  `docs.ipaidthat.io` sans hôte ; `app.ipaidthat.io/inv/api/v2/docs/` en 404) ; API servies aux
  clients et partenaires. À reprendre avec un accès partenaire.

Compléments du lot C5 :

* Urssaf, Tierce déclaration Pajemploi (reporté) : la copie publique de la description
  (`betagouv/api_gouv_swaggers`, `api-pajemploi.json`, Swagger 2.0, 12 opérations, hôte
  `api.urssaf.fr`, chemin `/tiersdecl/v1/paje`, portée `tiersdecl.paje`, sans licence) ne déclare
  que des flux OAuth 2.0 par code et implicite à des adresses internes à l'Urssaf
  (`provider.urssaf.recouv`). Le moyen réel (connexion d'application ou accord du particulier) et
  ses adresses publiques ne sont pas connus sans le portail : à reprendre avec l'habilitation.
* Urssaf, Tierce déclaration Cesu et auto-entrepreneur (reportés) : descriptions servies par
  `portailapi.urssaf.fr` (injoignable le 2026-12-22) à un compte habilité ; aucune copie publique.
* Urssaf, Tiers de prestation : adresse de l'API (hôte du point de jeton et chemin
  `x-basePathProxy` réunis), identifiants du client dans le corps de la demande de jeton et
  réponse de la recherche sans critère à confirmer aux essais réels (une recherche refusée
  rend-elle un 4xx, ou un 200 dont `errors` est seul rempli ? dans le second cas l'essai de
  connexion réussirait à tort : fonction propre à écrire alors) ; environnement de test
  (`environment`, §3.1 de `CONNECTORS.md`) quand son adresse sera lue sur le portail : aucune
  source publique ne la donne ; suivi des demandes de
  paiement par interrogation ; débit non documenté.
* Factorial : réception des webhooks (secret `challenge` renvoyé dans l'en-tête
  `x-factorial-wh-challenge` de chaque livraison : point d'arrivée à secret saisi, ou abonnement
  tenu en Rust ; 5 opérations des abonnements exclues d'ici là) ; envois de fichier
  `multipart/form-data` (7 opérations : documents, pièces de tâche, messages de recrutement) ;
  jeton d'utilisateur (sans `resource_owner_type=company`) ; interrogation
  par date de modification (16 listes à filtre `updated_from` ou voisin) ; PKCE d'un client
  confidentiel et débit des lectures à confirmer aux essais réels ; version datée suivante de
  l'API (une par trimestre) par régénération.
* Taleez : envois de document (`multipart/form-data`, 2 opérations) ; réception des webhooks
  (documentation `help.taleez.com/webhooks`, vérification non décrite par la description) ; clé
  publique non offerte ; corps des erreurs et permissions par opération à confirmer aux essais
  réels.
* Silae (reporté) : documentation `silae-api.document360.io` derrière une connexion ; aucune
  description servie sans compte ; API réservée aux partenaires (souscription à un produit).
* Edenred (reporté) : portail `developer.edenred.com` injoignable le 2026-12-22 ; catalogue
  d'API à accès sur demande, descriptions servies à un compte partenaire.
* Swile (reporté) : aucune description publique de l'API du produit français ; la seule
  description servie sans compte est celle d'une passerelle pour le Brésil, hors cible.
* Combo, Skello (reportés) : aucun portail de développeur public trouvé (`developers.combohr.com`
  et `developers.skello.io` injoignables le 2026-12-22) ; API servies aux partenaires.
* Expensya, N2F (reportés) : aucune description lisible par machine servie sans compte
  (`developers.expensya.com` injoignable le 2026-12-22 ; `api.n2f.com` répond 403).
* API DSN et API DPAE : plan propre (moyen « session », corps compressé), inchangé.

Compléments du lot C6 bis (Swan) :

* Rejets typés (réalisé au lot F2 : type du rejet rendu en `provider_code`) : restent
  `verifyBeneficiary` (en développement chez Swan ; son succès rend un jeton à remettre au
  virement : à décider) et les champs secondaires des succès à plusieurs champs (14 mutations :
  un seul champ rendu par `[graphql.results]` ; retirer l'entrée rend le membre de succès
  entier, rupture de la sortie à décider).
* Incarnation d'un utilisateur par un jeton de projet (en-tête `x-swan-user-id`) : réglage de
  connexion ou entrée, à décider ; d'ici là les opérations sensibles passent par une connexion
  au jeton d'utilisateur.
* Consentement par la signature du serveur (`grantConsentWithServerSignature`, clé privée du
  partenaire) : exclu, décision de produit.
* Webhooks (réception réalisée au lot F2 : déclencheur `events`, secret partagé saisi) :
  abonnement créé par l'API et tenu en Rust (schéma d'abonnement propre, secret tiré par Lyxal
  de 36 caractères au plus, rangé dans `lyxal_secrets`) ; création, modification et sonde d'un
  abonnement exclues d'ici là ; longueur minimale d'un secret partagé saisi, à décider pour tous
  les déclencheurs à secret `supplied`.
* Listes sans requête racine, à écrire à la main (documents propres avec pagination de la
  connexion imbriquée) : IBAN virtuels, relevés et factures d'un compte, transactions d'un
  compte, ordres permanents, bénéficiaires de confiance, sources d'alimentation, mandats.
* Téléversements par adresse signée (pièces justificatives, pièces d'identité, dépôt de
  capital, justificatif d'une transaction : 4 mutations) ; opérations annoncées « Coming soon »
  (litiges, paiement de proximité, création d'utilisateur) et « Internal Beta » (renouvellement
  de vérification) à reprendre quand Swan les sert ; parcours sans jeton (`public…`) hors d'un
  connecteur.
* Interrogation des transactions et des événements de compte par date de mise à jour.
* À confirmer aux essais réels : demande de jeton (corps, PKCE, portées, rotation du jeton de
  renouvellement), jeton admis par opération, forme des erreurs et des rejets, champs de succès
  nuls, fin des listes, débit (non publié), codes de pays alpha-3.

Compléments du lot C6 :

* SumUp : réception des webhooks (changement d'état d'un paiement en ligne, sans signature :
  l'objet est relu par l'API ; changement d'état d'un paiement sur lecteur) ; pagination de
  l'historique des transactions (`links[rel=next].href` en paramètres : aucun style déclaré) ;
  connexion d'application `client_credentials` (documentée, absente de la description) ;
  « qui suis-je » d'une clé d'API (aucune lecture ne désigne son marchand) ; export CSV des versements ; fin de la liste
  des ventes, portées accordées et débit à confirmer aux essais réels.
* HelloAsso : enregistrement de l'adresse de notification par l'API (schéma d'abonnement
  `helloasso_notification`, réservé aux partenaires : la clé `signatureKey` serait rangée par
  Rust ; 3 opérations qui rendent cette clé exclues d'ici là, la clé est saisie) ; remboursement
  (authentification forte de la personne) ; fin des listes de l'annuaire par une page vide à confirmer ; renouvellement du
  jeton d'une clé d'association par le jeton de renouvellement (limites du point de jeton) et
  forme des listes d'articles vendus à confirmer aux essais réels.
* Spendesk : total rendu sur chaque page des listes de la version 1 à confirmer aux essais
  réels (`wallet_load_list` sans total : sans pagination) ;
  téléversements par adresse signée (justificatifs, factures reçues : 4 opérations) ; réception
  des webhooks (secret rendu à la création : abonnement tenu en Rust, 2 créations exclues d'ici
  là) ; interrogation des factures et des contrats par date
  de modification ; corps de la demande de jeton de la clé d'API et séparateur des portées à
  confirmer aux essais réels.
* Bridge (livré au lot CM2, 39 opérations) : jeton d'un utilisateur demandé par
  `external_user_id` (un moyen `session` n'a qu'une forme de corps de connexion ; le lot
  déclare `user_uuid`) ; webhooks (signature et abonnement à lire dans la documentation) ;
  pièce jointe d'une transaction (la réponse rend une adresse de téléchargement sans
  authentification, d'un autre hôte : opération exclue) ; déclencheurs par interrogation des
  transactions (`since`) ; à confirmer aux essais réels : opérations de l'application appelées
  par une connexion `session`, partage du débit entre connexions, `next_uri` de la dernière
  page.
* Fintecture (livré au lot CM3, 11 opérations PIS, requêtes signées par la
  signature du lot M3) : webhooks, virement sortant et autres API reportés
  (« Compléments de CM3 » du lot M ci-dessous).
* Alma (livré au lot CM1, 16 opérations) : la description publique (blocs de la référence) ne
  décrit presque aucune réponse ; à faire avec une description complète ou aux essais réels :
  sorties des opérations, débit, notifications de
  paiement (IPN) et leur vérification, opérations absentes des pages publiques.
* Treezor (reporté) : connexion d'application avec certificat client TLS (besoin de
  `lyxal_crypto`, déjà noté pour le lot A7) ; aucune description servie sans compte.
* Powens, Mangopay (`docs.mangopay.com` : description refusée sans compte, 401),
  Lemonway, HiPay, Lyra (PayZen, Systempay),
  Monext, Shine, Agicap (reportés) : aucune description lisible par machine servie sans compte
  aux adresses sondées le 2026-12-22 (documentation HTML seule ; `developer.agicap.com` et
  `docs.monext.fr` injoignables, la référence « Monext Retail » étant en HTML).

Compléments du lot C7 :

* Procore (livré : 574 opérations du cœur d'un chantier) : reste de l'API (2 775 opérations
  hors du périmètre : engagements et marchés, factures de sous-traitants, ordres de
  modification, soumissions, inspections, incidents, plannings, matériel, feuilles de temps,
  estimation, appels d'offres, maquettes, flux de validation), dans le même paquet tant qu'il
  tient sous 3 000 opérations et 64 services ; envois de fichiers `multipart/form-data`
  (fichiers et versions, dépôts de plans, pièces jointes : 8 opérations du périmètre) ;
  téléchargements rendus par une redirection vers une adresse signée (3 opérations) ; filtres
  et regroupements en tableaux d'objets des lignes du budget et des prévisions (paramètres de
  requête écartés : aucune forme déclarée ne les écrit) ; webhooks (abonnement par l'API, à
  lire) ; bac à sable mensuel (copie d'une entreprise réelle) et zones hors des États-Unis ;
  déclencheurs par interrogation (`filters[updated_at]`) ; à confirmer aux essais
  réels : débit, PKCE, durée et rotation du jeton de renouvellement, compte de service
  (`client_credentials`), corps des erreurs, intervalles de dates des filtres, fin des listes.
* Inqom (livré : opérations des chemins `/v1` et `/provisioning`) : API de facturation
  (161 opérations, requêtes OData), de paiement (82) et d'analytique (80), décrites à part, sous
  d'autres chemins et d'autres portées ; dépôt d'une pièce comptable et import d'un fichier de
  dossiers (`multipart/form-data`) ; fichier du gabarit d'import (binaire déclaré en JSON) ;
  pagination des lignes d'écriture par le transport (fin lue
  dans une autre opération : aucun style) ; déclencheur par interrogation des
  lignes modifiées (`changedAfter`) ; à confirmer aux essais réels : demande de jeton, portées,
  durée du jeton, débit, forme des dates, réponses des `GET` qui écrivent.
* Fieldwire (reporté) : description lisible (634 blocs OpenAPI de la référence, 123
  étiquettes) et moyen `session` existant (jeton d'API échangé contre un jeton d'accès), mais la
  suite des listes est rendue dans des en-têtes de réponse (`X-Has-More`, `X-Last-Synced-At`)
  qu'aucun style de pagination ne lit : style à ajouter d'abord (lot de format : contrôle Rust,
  lecture SurrealQL, générateur), puis connecteur généré ; hôtes par région (`client-api.us` et
  `client-api.eu.fieldwire.com` : étiquette d'adresse).
* PlanRadar (description servie dans l'application seulement, `401` sans compte), MyUnisoft
  (documentation Postman ; clé de partenaire `X-Third-Party-Secret` jointe à un jeton saisi :
  en-têtes joints à étendre au moyen `bearer`, ou moyen `composite_key`, à lire avec un compte
  de partenaire), Finalcad (documentation Postman, offre Entreprise), Archireport (service
  joignable, documentation derrière un jeton), Divalto (aucun portail public), Cegid, EBP, EBP
  Bâtiment et Sage (portails partenaires sur inscription) : reportés, aucune description publique
  lisible par machine.

Compléments du lot F5 :

* **SendGrid, déclencheur** : signature ECDSA P-256 de l'horodatage suivi du corps, que
  `lyxal_crypto` ne vérifie pas (signature ES256 seulement) ; le corps en tableau est prêt.
* **Sellsy, déclencheur** : empreinte SHA-1 simple du secret et du corps, hors HMAC : besoin
  `lyxal_crypto` à soumettre.
* **BambooHR, déclencheur** : contenu `body+timestamp` prêt ; forme et unité de l'horodatage de
  l'en-tête non documentées, à relever sur une livraison réelle.
* **Box** : signature secondaire (rotation chez Box sans coupure) ; **QuickBooks** : webhook
  d'application routé par entreprise, quand le compte extérieur d'une connexion est l'entreprise
  (`realmId` lu au retour de l'autorisation).
* **Attentes propres sans unité documentée** : Brevo (`x-sib-ratelimit-reset`) et Pipedrive ;
  attente fixe après un `429` sans délai (Airtable, 30 s) ; débit secondaire de GitHub rendu en `403`.
* **Champs de jeton tirés de la connexion** : Zoom (`account_credentials`, `account_id`), Box
  (`box_subject_type`, `box_subject_id`), Zendesk (`expires_in`) ; connexion d'application de Shopify.
* **Refus en `403` d'un jeton expiré** (Axonaut, Alma, Ankorstore, Weezevent) : à observer avec un
  compte avant d'y déclencher un renouvellement.
* **HubSpot** : recherche sans suite déclarée (200 éléments par page, 10 000 au plus) ; **Freshdesk** :
  300 pages au plus. **Zoho CRM** : centres du Japon et du Canada. **Typeform** : second centre
  européen. **Trello** : OAuth 2.0 d'Atlassian. **Stripe** : en-tête facultatif `Stripe-Account`.
* **Opérations Google et Microsoft** : traitements avant et après l'appel non comparés un à un.

Compléments du lot C11 a :

* **Pipedrive** : champs personnalisés des pistes ; envoi de fichiers ; canaux de messagerie.
* **Klaviyo** : déclencheur (HMAC du corps suivi d'un horodatage en date HTTP) ; objets propres, envoi
  d'image.
* **Figma** : jeton d'organisation ; rendus d'images (adresses signées, à télécharger en Rust).
* **Grist** : instance hébergée par le client (adresse choisie, avec contrôle SSRF) ; pièces jointes ;
  déclencheur (corps en tableau, sans signature) ; opérations réservées à la clé d'API.
* **PostHog** : instance hébergée par le client ; OAuth 2.0 à client public ; HogQL quand sa lecture seule
  est garantie par la documentation.

Compléments du lot C12 a :

* **Cal.com** : hôte européen quand la documentation de l'API le nomme ; instance hébergée par le client
  (adresse choisie, avec contrôle SSRF) ; organisations ; mesures.
* **Attio** : courriels ; envoi et téléchargement de fichiers ; écritures bêta des attributs d'appel.
* **PandaDoc** : déclencheur (signature dans l'adresse, corps en tableau) ; envoi et téléchargement de documents en flux, par
  l'hôte.
* **Bitly** : images des codes QR ; modifications par lot, avec un résultat lu par élément.
* **SurveyMonkey** : déclencheur (réponse à la requête `HEAD` de contrôle de l'adresse ; la signature
  HMAC-SHA1 en Base64 est déjà exprimable, sa clé « identifiant`&`secret » se saisissant d'un bloc) ; ajouts
  groupés de contacts et de destinataires, avec un résultat lu par élément.
* **Connecteurs plus anciens** : relire le maximum documenté de chaque pagination par rang ou décalage dont
  l'entrée de taille n'est pas bornée (`activecampaign`, `bdnb`, `brevo`, `github`, `helloasso`, `infomaniak`,
  `intercom`, `lemlist`, `qonto`, `scaleway`, `webflow`…) : `[inputs.maximums]` du générateur sert à la borner.
* À confirmer aux essais réels : points listés dans le README.

Compléments du lot C11 b :

* **Hunter** : API d'essai (entreprises semblables, signaux, occasions) quand elle est stable ; webhooks
  s'ils sont signés un jour.
* **Freshservice** : versions, projets, contrats, achats, logiciels, temps passés, pages d'état ; envoi
  de pièces jointes ; OAuth 2.0 quand une lecture désigne le compte.
* **Baserow** : instance hébergée par le client (adresse choisie, avec contrôle SSRF) ; envoi de fichiers.
* **Fathom** : OAuth 2.0 quand une lecture désigne le compte.
* **BambooHR** : déclencheur (lot F5 ci-dessous) ; OAuth 2.0 ; champs
  personnalisés choisis par l'administrateur ; fichiers.
* À confirmer aux essais réels : points listés dans le README.

Compléments du lot C10 b :

* **Zoho CRM** : centres du Japon, du Canada et d'Arabie saoudite, et bacs à sable, quand l'adresse
  d'autorisation à employer est documentée ; pièces jointes ; traitements de masse ; déclencheur par
  les notifications (abonnement qui expire, jeton recopié dans le corps).
* **Mailgun** : déclencheur (signature écrite dans le corps) ; pièces jointes ; région `au`.
* **Chargebee** : relevés de mesure (`<site>.ingest.chargebee.com`) et offres, sur leur propre hôte :
  adresse de base par opération portant une étiquette.
* À confirmer aux essais réels : points listés dans le README.

Compléments du lot C10 a :

* **Régions** (choix fermé d'hôtes, lot M4) : Twilio (hôtes `api.<edge>.<région>.twilio.com`, produits
  offerts par région à relire) ; Typeform, second centre européen (`api.typeform.eu`, point de jeton non
  documenté).
* **Intercom** : images insérées dans le HTML d'un message : adresses signées à retirer du texte.
* **SendGrid, webhooks** : vérification ECDSA P-256 (`lyxal_crypto`).
* **Box** : contenu des fichiers (téléchargement par redirection en Rust ; envoi en `multipart` par
  `upload.box.com`, 4 Mio au plus ou en flux) ; Doc Gen
  quand le nom de sa portée est connu.
* **Linear** : administration, intégrations, abonnements en direct ; portées partielles
  (`issues:create`, `comments:create`).
* **Harvest** : description à écrire par Lyxal ; demande un en-tête rempli par la configuration.
* À confirmer aux essais réels : points listés dans le README.

Compléments du lot C9 a :

* **Zoho** : 24 services après Zoho CRM (lot C10 b), chacun par le même choix de centre de données.
* **LinkedIn** : agrément du programme à obtenir ; identifiant rendu dans un en-tête de réponse ;
  version datée à suivre chaque année ; reconnexion tous les 60 jours sans jeton de renouvellement.
* **Zendesk** : exports incrémentaux rendus une page à la fois :
  arrêt sur « fin de flux » (`end_of_stream: true`) absent des styles de pagination. Pièces jointes, centre d'aide,
  conversations, objets personnalisés.
* **Twilio** : listes répétées dans un corps de formulaire (`MediaUrl`, `StatusCallbackEvent`) ;
  pièces jointes et enregistrements par téléchargement en Rust ; autres produits (Conversations,
  Studio, TaskRouter) ; OAuth 2.0.
* **WooCommerce** : appels groupés (résultat par élément rendu dans un `200`) ; parcours
  d'autorisation de la boutique (`/wc-auth/v1/authorize`).
* **Freshdesk** : pièces jointes, mise à jour en masse, automatisations, traductions d'articles ;
  webhooks non signés.
* **MailerLite** : contenu des courriels bloc par bloc, étapes et déclencheurs d'une automatisation,
  modèles, fichiers, boutiques.
* **Descriptions écrites par Lyxal** (MailerLite, WooCommerce, Freshdesk) : relire la documentation
  avant chaque version, le suivi automatique ne la voit pas.
* À confirmer aux essais réels : points listés dans le README.

Compléments du lot C8 c :

* **Telegram** : jeton du robot dans le chemin de l'adresse (`/bot<jeton>/<méthode>`) : forme
  d'application d'un secret à ajouter aux moyens et à `lyxal_outbound`, avec masquage de l'adresse
  (erreurs, journaux, mesures) ; description officielle absente, documentation HTML précise.
* **Airtable, webhooks** : le secret MAC n'est rendu qu'à la création par l'API : abonnement écrit en
  Rust (création, renouvellement tous les 7 jours, lecture des charges par curseur), signature
  `X-Airtable-Content-MAC` (`hmac-sha256=`) ; téléversement d'une pièce jointe par son hôte propre.
* **QuickBooks** : `realmId` lu dans l'adresse de retour OAuth (paramètre du fournisseur à
  déclarer) ; pièces jointes, rapports,
  virements, écritures de journal, envoi d'une facture ; déduplication événement par
  événement d'une livraison qui en porte plusieurs.
* **Typeform** : fichiers des répondants par téléchargement en Rust.
* **Jotform** : fichiers des répondants par téléchargement en Rust ; webhooks non signés.
* **ActiveCampaign** : webhooks non signés ; reste de l'API (SMS, WhatsApp, segments, objectifs, agendas) ; hôtes
  autres que `api-us1.com`.
* À confirmer aux essais réels : points listés dans le README.

Compléments du lot C8 b :

* **Discord, événements** : réponse `204` ou `PONG` à un `PING` signé (Ed25519) : poignée de main
  à ajouter ; déclencheur ensuite.
* **Zoom, événements** : vérification et poignée de main `zoom_url_validation` prêtes ; il manque
  le retrait de champs avant la boîte d'arrivée (liens d'entrée et mots de passe des réunions).
* **monday.com, webhooks** : jeton JWT HS256 dans `Authorization` : vérification à étudier.
* **Zoom, compte de service** (`grant_type=account_credentials`, `account_id`) : forme de demande
  de jeton absente du moyen `oauth2_client_credentials`.
* **Révocation OAuth de Webflow** : le champ attendu s'appelle `access_token`.
* Zoom : chat, salles et administration du compte. monday.com : listes à numéro de page dans une variable
  GraphQL ; formulaires, tableaux de bord et refus rendus dans `success`. Mailchimp : opérations
  par lot. Webflow : filtres `deepObject` des articles.
* À confirmer aux essais réels : points listés dans le README.

Compléments du lot C8 a :

* **Webhooks créés par l'API** (Asana, ClickUp, Calendly) : abonnements tenus en Rust, comme ceux
  du lot B ; aujourd'hui le webhook se crée chez le fournisseur et se saisit.
* **Données reçues par webhook** : le corps d'un événement Calendly porte les liens d'annulation et
  de report de l'invité ; retrait de champs déclarés avant la boîte d'arrivée à étudier.
* **Révocation OAuth** de Calendly et de Todoist (corps JSON, client en `Basic`) : forme absente de
  la demande de révocation.
* Asana : interrogation par `GET /events` (premier jeton de suivi rendu dans un `412`) ;
  déclencheurs par interrogation proposés dans `coverage.md` ; exports et pièces jointes par le
  transfert d'un fichier par Rust (« Compléments du lot F4 »).
* Todoist : `label_id` et `filter_id` décrits comme des entiers (le service rend des identifiants en
  texte) : l'appelant remet un entier ; à revoir aux essais réels.
* ClickUp : assignation d'un commentaire à un groupe à sa modification (type de la description
  contraire à son exemple) ; `opt_fields` d'Asana limité à 4 096 caractères.
* Trello : membres et étiquettes multiples d'une carte à la modification, champs `cover`, options
  de champ personnalisé (non décrites) ; envois de fichiers.
* À confirmer aux essais réels : points listés dans le README.

Compléments du lot C7 septies :

* Livestorm (livré : 41 opérations) : webhooks (création reçue avec une adresse de rappel, appels
  non signés : point d'arrivée à secret dans l'adresse à étudier) ; déclencheur par interrogation
  des événements et des sessions (`filter[updated_since]`) ; enregistrements d'une session par le
  transfert d'un fichier par Rust (« Compléments du lot F4 ») ; à confirmer aux essais réels : PKCE
  et corps de l'échange du code, droits exigés par `GET /organization`, débit par palier.
* Ankorstore (livré : 67 opérations) : abonnement de webhook tenu en Rust (secret de signature rendu à la création) ;
  exports de facturation et étiquettes de transport par le transfert d'un fichier par Rust ; à
  confirmer aux essais réels : portée `*`, signature des webhooks reçus, résultat des opérations
  atomiques, débit horaire, choix de la marque quand un compte en porte plusieurs.
* **Limite du format déclaré** : une entrée à `null` vaut absente ; un attribut d'une ressource
  JSON:API (ou de tout corps déclaré) ne peut pas être effacé par `null`.

Compléments du lot C7 sexies :

* lemlist (livré : 205 opérations) : webhooks (la création reçoit le secret de signature :
  abonnement à tenir en Rust, secret tiré par Lyxal et rangé dans `lyxal_secrets`, vérification
  à étudier) ; comptes d'envoi (mots de passe SMTP et IMAP) et connexion d'un fournisseur
  d'enrichissement (clé d'API) : hors d'un connecteur ; exports des statistiques, appels et
  brouillons (adresses signées : chemin Rust qui les retire ou les suit) ; opérations dont le
  `2xx` porte **un résultat par élément** sans résultat d'ensemble (invitations de l'équipe,
  enrichissement en masse, recherche de contacts par entreprise, étape passée pour plusieurs
  prospects, fusions de contacts et d'entreprises par lots) : style de lecture à décider,
  aujourd'hui une fonction propre par opération comme `email_send` de Mailjet ; variables
  personnalisées d'un prospect (paramètres de requête à noms libres : liaison à ajouter au
  format) ; étapes de séquence de type `api` (adresse appelée par lemlist, non reprise) ;
  message vocal (multipart) ; doublons et opérations en bêta ; achat de noms de domaine et de
  boîtes ; export CSV des contacts désabonnés (aucune liste JSON équivalente) ; déclencheurs par
  interrogation (`activity_list`, `deliverability_incident_list` proposé par le générateur) ;
  à confirmer aux essais réels : `Basic` à nom d'utilisateur vide, barre oblique finale de
  deux chemins, forme de `campaign_list` (tableau, ou objet avec `version=v2`), fin des listes
  sans total, pointeur `/0/isPaused` de `lead_resume`, valeurs de `ok` et de `success` des
  29 écritures en `success_code`, débit (20 appels par 2 secondes).
* Algolia (livré : 44 opérations des API Search et Recommend) : clés d'API (création, lecture,
  modification, restauration : jamais par une opération déclarée) ; journal des requêtes ;
  sources IP autorisées ; API Analytics, A/B Testing, Insights, Query Suggestions,
  Personalization, Ingestion, Monitoring (autres hôtes, régions en étiquette d'adresse) et
  Composition ; hôtes de repli (`{app_id}-dsn.algolia.net`, `{app_id}-1` à `-3.algolianet.com`)
  non déclarés ; suite des pages portée dans le corps (`page`, `cursor` de `index_browse`) :
  demandée par l'appelant, aucun style de pagination ne lie une page dans un corps libre ;
  attente de la fin d'une tâche (`index_task_get`) laissée à l'appelant ; à confirmer aux
  essais réels : identifiant de l'application en minuscules dans l'hôte, segment `*` des
  chemins, casse des en-têtes, débit.

Compléments du lot C7 quinquies :

* Agorapulse (livré : 43 opérations) : médias d'une publication (la création rend une adresse de
  téléversement signée : chemin Rust à écrire) ; webhooks `PUBLISHING_POST` et `INBOX_ITEM`
  (signature HMAC-SHA256 dans `X-Hook-Signature`, vérification `hmac` existante ; aucun point
  d'abonnement décrit : déclencheur à écrire quand la forme est connue) ; « qui suis-je » ; à
  confirmer aux essais réels : essai `organization_list`, suite des listes par `offset`, corps
  d'erreur, débit.
* Mailjet (livré : 101 opérations de l'API de courriel) : webhooks d'événements
  (`eventcallbackurl` : abonnement à tenir en Rust, l'adresse de rappel porte le secret, comme
  `brevo_webhook`) ; Parse API ; Content API (`openapi-passport.yaml` : gabarits, images en
  multipart, jetons d'accès à exclure) ; API SMS (autre hôte, jeton `Bearer`) ; import CSV (API
  DATA en `text/plain`) ; vérification de liste (facturée, résultat par adresse de
  téléchargement) ; lectures `dns` (jeton de propriété) et demandes d'inscription (clé de
  confirmation) : chemin Rust qui retire le champ ; région des États-Unis (`api.us.mailjet.com`,
  étiquette d'adresse) ; déclencheurs par interrogation (`message_list`, `contact_list`) ; à
  confirmer aux essais réels : `Limit`, `Offset` et `Sort` sur les 25 listes où ils sont
  ajoutés, fin des listes, corps d'erreur, débit, statut HTTP d'un lot de la Send API v3.1
  dont des messages sont refusés (`2xx` ou `400` : les deux sont lus par `email_send`).
* Front (livré : 227 opérations de l'API « Core ») : pièces jointes et avatar (multipart) et
  téléchargements binaires (25 Mo) ; exports d'activité (adresse de téléchargement) ; création
  et modification d'un canal (identifiants, adresse de rappel) ; API des canaux d'application
  et des modules d'extension ; webhooks d'application et de règle (signature
  `X-Front-Signature`) ; déclencheur par
  interrogation des événements ; à confirmer aux essais réels : adresses des pages suivantes
  sous `<entreprise>.api.frontapp.com`, réponse du point de jeton (`expires_at`), débit par
  palier (le format ne déclare qu'un débit par seconde : 1 déclaré pour 50 par minute).
* Mention est livré au lot P13 ; lemlist et Algolia au lot C7 sexies, Livestorm au lot C7 septies, Batch
  au lot P12.
* Corrections apportées aux connecteurs du lot C7 quater (README, « Corrections du lot C7 quinquies ») ;
  à confirmer aux essais réels : forme `/data` des listes `mail_hosting_list`,
  `domain_zone_list` et `account_user_list` d'Infomaniak (la description ne la décrit pas).
* **Générateur, limites relevées** : textes sans longueur déclarée bornés à 4 096 caractères
  (réglage `[inputs.text_lengths]` par champ) ; `[rate_limit]` des réglages recopié sans contrôle dans l'en-tête
  (une clé inconnue n'est refusée qu'à la lecture du paquet par Rust).

Compléments du lot F3 (sorties et paginations des connecteurs livrés) :

* **Listes paginées à données voisines** : une liste paginée garde sa sortie réduite, même quand la
  page porte aussi des données (agrégats d'une recherche de Sellsy, `state` et `sha` du statut
  combiné d'un commit de GitHub). Environ 160 opérations au plus d'après les cas enregistrés, hors
  l'enveloppe `object` et `url` de Stripe ; à rendre entières avec un pointeur `items` dans la pagination, au cas par cas.
* **Connecteurs corrigés sans régénération** (description changée en ligne : google, hubspot,
  pennylane, yousign ; description à reconstituer depuis la référence : alma, boxtal, qonto, slack) :
  la prochaine régénération, depuis la description à jour, est à relire avec ses écarts.

Compléments du lot F4 (secrets retirés des réponses) :

* **Transfert d'un fichier par Rust** : les opérations dont l'objet est une adresse signée sont
  exclues, et les adresses accessoires retirées. À écrire : un chemin Rust qui lit l'adresse et
  transfère les octets vers ou depuis `lyxal_storage` sans la rendre. Concernés : envoi de fichier
  (Slack, Dropbox, OneDrive, Shopify, Notion), documents et exports (exports comptables de
  Pennylane, étiquettes de Boxtal, rapports de Sendcloud, documents de Factorial, Spendesk et
  Procore, rapports Copilot de GitHub, export de Swan, contenu d'un flux WhatsApp), pièces jointes
  (Qonto, Pennylane, Notion, Lucca, Procore, Microsoft).
* **Secret à remettre à un navigateur** (`client_secret` d'un paiement Stripe, session d'un
  composant intégré, jeton de visiteur HubSpot) : route de l'hôte qui le remet au seul navigateur
  concerné, si un module en a besoin.
* **Secrets en entrée** : quelques opérations reçoivent encore un secret de l'appelant (valeur d'un
  secret d'application Stripe, mots de passe de comptes Google et Microsoft, secret de signature
  d'un webhook Qonto ou GitHub). À décider : référence à une fiche de `lyxal_secrets`, ou exclusion.
* **Connecteurs corrigés sans régénération** : aux huit du lot F3 s'ajoutent abby, bridge, notion et
  shopify ; même relecture à la prochaine régénération.

Compléments du lot C7 quater :

* Scaleway (livré : 331 opérations de 13 produits) : Instances, Elastic Metal, Apple silicon,
  conteneurs et fonctions Serverless, Cockpit, bases Redis, MongoDB et Serverless SQL, files de
  messages, hébergement web, enregistrement de noms de domaine (commandes facturées) : autres
  descriptions de la référence, à choisir par `[services.files]` dans la limite de 64 services ;
  Secret Manager et Key Manager (secrets par nature : hors connecteur) ; Object Storage (API S3,
  moyen `aws_sigv4` par région, à part) ; clés d'API d'IAM, kubeconfig, certificats, sauvegardes
  exportées et journaux des bases (chemin Rust qui range ou retire le secret) ; déclencheurs par
  interrogation proposés par le rapport (`dns_zone_list`, `iam_log_list`,
  `transactional_email_email_list`) ; webhooks des courriels transactionnels (remise par SNS, à
  étudier) ; « qui suis-je » ; à confirmer aux essais réels : essai `iam_ssh_key_list` avec une
  clé limitée à un produit, forme des corps d'erreur, débit, taille de page maximale, listes
  sans pagination décrite. `lyxal_infra` garde son propre adaptateur Scaleway (DNS, DNS inverse,
  inventaire) : aucun lien avec ce connecteur.
* Infomaniak (livré : 225 opérations de 8 services) : OAuth 2.0 par code (portées dans
  l'extension `x-scopes` de chaque opération : lecture à ajouter au générateur) ; reste de l'API
  (1 400 opérations : kDrive, kChat, kMeet, lettres d'information, billetterie, vidéo et radio,
  IA, URL courtes, filtres, signatures et accès du courrier, conversion de médias, invitations) ;
  sites d'un hébergement web (réponses à mot de passe) ; achat et transfert de noms de domaine
  (commandes facturées) ; liste des adresses d'un service de courrier (curseur sans suite
  décrite) ; paramètres `filter` en `deepObject` ; à confirmer aux essais réels : débit
  (60 appels par minute), enveloppe et fin des listes, code `/error/code`, portées d'un jeton.
* OVHcloud (livré : 164 opérations des API `domain` et `vps` de l'API v1, Europe, par un compte
  de service OAuth 2.0) : **signature propre de l'API v1** (clé d'application, secret
  d'application et clé de consommateur ; empreinte SHA-1 de la requête dans `X-Ovh-Signature`)
  non écrite — besoin `lyxal_crypto` (SHA-1 n'y est offert qu'en vérification HMAC) à décider
  par le CTO ; OAuth 2.0 par code (déclaré par les descriptions) ; API v2 (suite des listes dans
  l'en-tête `X-Pagination-Cursor` : style de pagination à ajouter) ; autres API v1 (`cloud`,
  `dedicated`, `ip`, `hosting`, `email`, `sms`, `order`, `me` complet) ; points d'accès du
  Canada et des États-Unis (adresse de base et point de jeton propres : deux étiquettes
  d'adresse) ; paramètre `iamTags` ; à confirmer aux essais réels : jeton d'un compte de service
  accepté par l'API v1, point de jeton et portée `all`, politique IAM exigée, forme des corps
  d'erreur, débit.
* Gandi (reporté) : référence de l'API v5 en pages HTML (sources RAML non publiées),
  `openapi.json` servi `401` sans clé. IONOS (reporté) : descriptions servies `401` sans compte.
  Clever Cloud (reporté) : description OpenAPI publique, authentification OAuth 1.0a (moyen
  absent, besoin `lyxal_crypto`) ; jetons d'API récents à étudier. Outscale (reporté) : signature
  propre « OSC4 » de chaque requête. o2switch : non étudié.

Compléments du lot C7 ter :

* Ringover (livré : 165 opérations de l'API publique v2) : webhooks (18 événements décrits ;
  créer un webhook rend sa clé de signature `signing_key` : abonnement à tenir en Rust, clé
  rangée dans `lyxal_secrets`, puis déclencheur ; schéma de signature à lire dans la
  documentation à ce moment) ; création d'un contact (`POST /contacts`, corps à deux formes :
  opération à écrire à la main) ; envoi d'un enregistrement à Empower (`multipart/form-data`) et
  import CSV de prospects ; téléchargement d'un fichier du CDN ; statistiques d'Empower à sortie
  JSON ou CSV ; salles de conférence et réunions à code d'accès (chemin Rust qui retire le
  code) ; provisionnement SCIM (hors connecteur) ; « qui suis-je » ; déclencheurs par
  interrogation (journal des appels par `last_id_returned`) ; à confirmer aux essais réels : clé
  acceptée sans préfixe dans `Authorization`, hôte de la région des États-Unis, fin des listes
  par décalage, plafond `limit_offset`, débit (2 par seconde), forme des corps d'erreur.
* iAdvize (livré : 55 opérations de l'API GraphQL) : mutations dont les refus sont rendus dans
  `userErrors` d'une réponse `200` (8 : rattachements d'un utilisateur professionnel, suppression
  d'un utilisateur, message d'un robot) et anonymisations à issue `succeeded` (2) : style
  d'erreur lisant une liste de refus à côté d'un objet nul à proposer au CTO, ou fonctions
  propres ; création et modification d'un utilisateur (mot de passe en entrée : chemin Rust) ;
  indicateurs `metrics` (champs à arguments obligatoires), réponses aux enquêtes de
  satisfaction et données personnalisées d'une conversation (documents à écrire à la main) ;
  unions non développées dans les sélections (`KnowledgeSource.details`, `RoutingRule.routingMode`,
  `Conversation.customData`) ; webhooks et API REST historique ; « qui suis-je » ; à confirmer
  aux essais réels : demande de jeton `grant_type=password` et sa durée, limite de 10 connexions
  par minute, plafond de `first`, forme de `errors[].extensions.code`, débit.
* Didomi (reporté) : description OpenAPI 3.0.2 publique (`api.didomi.io/docs`, sans licence) ;
  le moyen `session` suffit (`POST /v1/sessions`, clé d'API et secret contre un jeton d'une
  heure) ; la description est trop inexacte pour générer : listes décrites en tableaux quand le
  service rend `{ total, limit, skip, data }`, `$limit` et `$skip` absents de la plupart des
  listes, schémas référencés manquants (`#/definitions/…`), paramètre de chemin non déclaré ;
  à reprendre avec une description corrigée à la main (pagination, sorties) puis générée.
* Docage (reporté) : description OpenAPI 3.1.1 publique (`api.docage.com/openapi/v2-fr.json`,
  sans licence), Basic (adresse électronique et clé d'API) ; toutes les listes sont des `GET` à
  corps de requête, que le transport déclaré n'envoie pas et que le générateur exclut, et le
  dépôt des documents d'un parcours de signature est en `multipart/form-data` de fichiers
  (`POST /TransactionFiles`, création complète d'une transaction) : formats à décider avant le
  connecteur (corps d'un `GET` ; envoi de fichiers).
* Diabolocom (collection Postman seulement), Sarbacane et Societe.com (références
  en pages HTML), Pappers (documentation refusée depuis l'environnement, `403`, aucune
  description servie sans clé), Plezi (portail des développeurs injoignable, description de
  l'application en `500`), Kaspr, Axeptio, Oodrive Sign et Contralia
  (aucune description publique trouvée le 2026-12-23) : reportés, aucune description publique
  lisible par machine.

Compléments du lot C7 bis :

* Sendcloud (livré : 117 opérations de l'API v3) : envois `multipart/form-data` (fichiers d'un
  ticket d'assistance, documents d'une expédition : 2 opérations) ; contrats transporteurs et
  connexions de remise des événements créés ou modifiés (identifiants du transporteur, secret
  de la destination en entrée : à tenir en Rust avec `lyxal_secrets`) ; documents d'un colis en
  ZPL ou PNG (choisis par l'en-tête `Accept`, non repris : PDF seul) ; suite de la liste des
  retours (adresses `next` rendues dans le corps, en `http://` dans l'exemple : `cursor` gardé
  en entrée) ; « qui suis-je » (fonction propre sur `GET /organization`) ; déclencheurs par
  interrogation (`updated_after` des expéditions) ; API des points relais d'un autre hôte
  (`servicepoint.sendcloud.sc`) et API v2 ; à confirmer aux essais réels : jeton demandé avec la
  portée `api` (portées fines offertes, aucune exigée), en-tête `Link` de chaque liste, secret
  du webhook (clé de signature de l'intégration, sinon clé secrète de l'API), débit.
* Weezevent (livré : 122 opérations de WeezTicket, WeezAccess et WeezPay) : webhooks (créés par
  Weezevent à la demande, signés par PBKDF2-HMAC-SHA256, corps en mot de passe et secret en
  sel, en-tête `SIGNATURE_256` : aucune vérification existante ne le couvre, primitive à
  demander au CTO pour `lyxal_crypto`) ; organisation en configuration de la connexion
  (`organization_id` est une entrée de chaque opération) et « qui suis-je » ; webservice
  d'import de billets et API WeezCrew (GraphQL, autre hôte, clé `x-heavent-api-key`) ; API
  historique v3 (dépréciée) ; à confirmer aux essais réels : réponse de l'essai
  (`service_check` : liste vide pour une tâche inconnue), en-tête `Link` des listes de WeezPay,
  listes de WeezTicket rendues entières, débit.
* Boxtal (livré : 7 opérations de l'API v3) : souscriptions aux webhooks (clé de validation
  `webhookSecret` en entrée et en sortie : abonnement à tenir en Rust ; signature HMAC-SHA256 du
  corps dans `x-bxt-signature`, encodage non documenté : déclencheur à écrire après un essai
  réel) ; serveur de test (`api.boxtal.build`, autre domaine) ; jeton temporaire
  (`POST /iam/account-app/token`) ; à confirmer aux essais réels : débit, forme des documents
  d'expédition, codes d'erreur.
* Mirakl (reporté) : descriptions OpenAPI servies derrière l'authentification du portail
  (`401` le 2026-12-23) ; adresse propre à chaque opérateur de place de marché (adresse
  saisie) ; clé dans `Authorization` sans préfixe (`token_template`).
* Mondial Relay, Chronopost (webservices SOAP / XML : hors des formats du paquet) :
  reportés.
* Hiboutik (description JSON servie dans chaque compte seulement, adresse
  `{compte}.hiboutik.com`), WiziShop, Zelty, Zenchef (documentation non joignable sans compte),
  Cdiscount (référence d'Octopia en pages, sans description lisible par machine), Lightspeed
  (plusieurs produits et API distincts, à étudier un par un) et leboncoin (API réservée aux
  partenaires) : reportés, aucune description publique lisible par machine.

### Programme France

Établi par la revue du 2026-12-21 (inventaire, « Services français ») : les lots regroupent les
connecteurs par conditions d'accès, puis par domaine, et sont faits dans l'ordre ci-dessous. Les
besoins marqués **CTO** demandent une décision avant la PR du lot ; « à demander » liste ce que
l'entreprise qui utilise Lyxal obtient elle-même, une fois, avant les essais réels (délais
d'instruction non publiés sauf mention contraire).

1. **C3 bis — INPI RNE** (Registre national des entreprises) : livré au lot CM1 en lecture
   (14 opérations écrites depuis les documentations PDF). Reste : durée réelle du jeton et
   filtres des listes à confirmer, dépôt de
   formalités (écritures, hors périmètre). À demander : compte INPI et accès API du RNE. Le lot C3 (comptes gratuits) est
   réalisé en partie (README, « Connecteurs du lot C3 ») ; ses reports et compléments sont
   listés ci-dessus (« Compléments du lot C3 »). À demander pour les essais réels du lot C3 :
   comptes PISTE (applications Légifrance et Judilibre), La bonne alternance et Webstat (libre
   service, immédiat).
2. **C4 — facturation électronique** (réception obligatoire au 2026-09-01, émission des PME au
   2027-09-01) : réalisé en partie (README, « Connecteurs du lot C4 » : Axonaut, Sellsy, Abby).
   Reste, listé ci-dessus (« Compléments du lot C4 ») : connecteur générique des plateformes
   agréées selon XP Z12-013 (compte AFNOR pour les fichiers associés), les API de Chorus Pro
   autres que « Factures » (livrée au lot CM2), Tiime, Docoon, Esker, Generix, Iopole, iPaidThat, Libeo (descriptions
   non publiées : accès partenaire). À demander : contrat de l'entreprise avec **sa** plateforme
   agréée (liste DGFiP de 159 opérateurs) et ses identifiants d'API ; compte PISTE, raccordement
   API déclaré dans Chorus Pro et compte technique (qualification puis production) ; pour les
   essais réels du lot : comptes d'essai Axonaut, Sellsy (application OAuth) et Abby (offre avec
   accès à l'API). L'annuaire du
   PPF reste hors cible (réservé aux plateformes agréées) : il est lu par la plateforme agréée.
3. **C5 — social et paie** : réalisé en partie (README, « Connecteurs du lot C5 » : Factorial,
   Taleez, Urssaf Tiers de prestation). Reste, listé ci-dessus (« Compléments du lot C5 ») :
   Urssaf Tierce déclaration (Pajemploi, Cesu, auto-entrepreneur : descriptions et adresses
   d'autorisation par le portail, compte habilité), Silae, Combo, Edenred,
   Expensya, N2F, Skello, Swile (descriptions non publiées : accès partenaire). À demander :
   habilitation Urssaf (souscription sur `portailapi.urssaf.fr`, `habilitation-api@urssaf.fr`,
   CGU de l'API) par l'entreprise ou le tiers déclarant ; accès partenaires des éditeurs (Silae,
   Edenred, Swile) ; pour les essais réels du lot : compte d'essai Factorial (application OAuth
   et clé d'API), compte Taleez avec accès à l'API, identifiants Urssaf de l'organisme de
   services à la personne.
   **API DSN et API DPAE** (net-entreprises, MSA, URSSAF ; retours Agirc-Arrco, prévoyance,
   CNAM) : plan propre. Elles sont en HTTP (guide v6.9), mais demandent un jeton de session
   obtenu par un corps XML (`POST /authentifier/1.0/`, en-tête `Authorization: DSNLogin
   jeton=…`), un dépôt en corps `text/plain` compressé gzip, un port 8443 et des retours suivis
   par interrogation : nouveau moyen « session » et corps compressé, **CTO** ; la production du
   fichier DSN (norme NEODeS) est un moteur de paie, décision de produit **CTO** (Lyxal dépose
   des fichiers produits ailleurs, ou produit la DSN). À demander : inscription de l'entreprise
   au service DSN de net-entreprises ; pour un dépôt par Lyxal en concentrateur : signature de
   la charte des concentrateurs et inscription au GIP-MDS, essais sur
   `test-services.net-entreprises.fr`.
4. **C6 — banque et paiement** : réalisé en partie (README, « Connecteurs du lot C6 » : SumUp,
   HelloAsso, Spendesk). Reste, listé ci-dessus (« Compléments du lot C6 ») : Powens,
   Mangopay, HiPay, Lemonway, Lyra (PayZen, Systempay), Shine,
   Treezor, Agicap, Monext (Swan : livré au lot C6 bis ; Fintecture : livré au lot CM3 ; PayPlug et Stancer : livrés au lot P3). Les comptes bancaires passent par un agrégateur agréé
   (Bridge, Powens) : les API DSP2 des banques sont hors cible (agrément ACPR et certificats
   eIDAS). À demander : contrats commerciaux avec Bridge ou Powens (environnement d'essai
   gratuit), comptes marchands des prestataires de paiement.
5. **C7 — BTP, ERP, comptabilité** : réalisé en partie (README, « Connecteurs du lot C7 » :
   Procore, périmètre du cœur d'un chantier, et Inqom). Reste, listé ci-dessus (« Compléments
   du lot C7 ») : reste de l'API de Procore, Fieldwire (style de pagination par en-têtes à
   ajouter d'abord), PlanRadar, Finalcad, Archireport, Divalto, Cegid, EBP et EBP
   Bâtiment, Sage (France). Batappli, Obat, Tolteck, Graneet, Onaya et
   Extrabat : aucune documentation d'API trouvée le 2026-12-21, à reprendre s'ils en publient.
   À demander : inscription de Lyxal aux portails partenaires de Cegid, EBP, Sage et MyUnisoft
   (descriptions non publiques ; portail de Sage en 403 depuis l'environnement) ; comptes
   d'essai Procore (bac à sable de développeur), Inqom (recette), PlanRadar, Fieldwire et
   Finalcad.
6. **C7 bis — commerce et logistique** : réalisé en partie (README, « Connecteurs du lot
   C7 bis » : Sendcloud, Boxtal, Weezevent). Reste, listé ci-dessus (« Compléments du lot
   C7 bis ») : Mirakl, Mondial Relay,
   Chronopost, Cdiscount, WiziShop, leboncoin (pro), Hiboutik, Lightspeed, Zelty,
   Zenchef. À demander : comptes marchands ou vendeurs (Sendcloud, Boxtal, Ankorstore), client
   d'API de Weezevent (remis par son assistance), accès aux portails de Mirakl et d'Hiboutik.
7. **C7 ter — signature, téléphonie, marketing, données d'entreprises** : réalisé en partie
   (README, « Connecteurs du lot C7 ter » : Ringover, iAdvize). Reste, listé ci-dessus
   (« Compléments du lot C7 ter ») : Didomi (description à corriger à la main), Docage (`GET` à
   corps de requête et dépôts multipart d'abord), Oodrive Sign,
   Contralia, Diabolocom, Sarbacane, Plezi, Axeptio, Pappers, Societe.com, Kaspr. À demander :
   comptes et clés des éditeurs (Ringover, iAdvize, Didomi, Docage) et, pour ceux qui n'en
   publient pas, une description lisible par machine de leur API.
8. **C7 quater — hébergeurs français** : réalisé en partie (README, « Connecteurs du lot
   C7 quater » : Scaleway, Infomaniak, OVHcloud). Reste, listé ci-dessus (« Compléments du lot
   C7 quater ») : Gandi et IONOS (aucune description lisible sans compte), Clever Cloud
   (OAuth 1.0a), Outscale (signature propre), signature de l'API v1 d'OVHcloud et son API v2.
   À demander : comptes et clés des hébergeurs, compte de service OVHcloud et sa politique IAM.
9. **Lot C7 quinquies — relation client et communication** : réalisé (README, « Connecteurs du
   lot C7 quinquies » : Agorapulse, Mailjet, Front ; Mention au lot P13). À demander : comptes et clés d'essai des trois
   éditeurs livrés.
10. **Lot C7 sexies — prospection et recherche** : réalisé en partie (README, « Connecteurs du
    lot C7 sexies » : lemlist, Algolia). Reste, listé ci-dessus (« Compléments du lot
    C7 sexies »). À demander : une clé d'API lemlist et une application Algolia d'essai.
11. **Lot C7 septies — webinaires et commerce de gros** : réalisé (README, « Connecteurs du lot
    C7 septies » : Livestorm, Ankorstore ; corps JSON:API du générateur). À demander : un jeton et
    une application OAuth Livestorm, une application Ankorstore.
12. **Lot C8 a — gestion du travail et prise de rendez-vous** : réalisé (README, « Connecteurs du
    lot C8 a » : Asana, ClickUp, Calendly, Todoist, Trello). À demander : un compte
    d'essai et une application OAuth chez les cinq éditeurs livrés.
13. **Lot C8 b — communauté, marketing, site web, réunions et tableaux** : réalisé (README,
    « Connecteurs du lot C8 b » : Discord, Mailchimp, Webflow, Zoom, monday.com). À demander : un compte
    d'essai et une application OAuth chez les cinq éditeurs livrés.
14. **Lot C8 c — formulaires, bases, marketing et comptabilité** : réalisé (README, « Connecteurs du
    lot C8 c » : Typeform, Airtable, Jotform, ActiveCampaign, QuickBooks Online). Reste du lot C8 :
    Telegram. À demander : un compte d'essai chez les cinq éditeurs, une application OAuth chez
    Typeform, Airtable et Intuit (clés de développement pour le bac à sable, puis de production).
15. **Lot C9 a — support client, téléphonie, courriel et boutique** : réalisé (README, « Connecteurs
    du lot C9 a » : Zendesk, Twilio, MailerLite, WooCommerce, Freshdesk). Reste du lot C9 :
    LinkedIn, services de Zoho autres que le CRM. À demander : un compte d'essai chez Zendesk, Twilio, MailerLite et
    Freshdesk, une boutique WooCommerce d'essai en `https`, un client OAuth Zendesk.
16. **Lot C10 a — rendez-vous, projets, support client, courriel et fichiers** : réalisé (README,
    « Connecteurs du lot C10 a » : Acuity Scheduling, Linear, Intercom, SendGrid, Box). À demander :
    un compte d'essai chez les cinq éditeurs, une application OAuth chez Acuity, Linear, Intercom et
    Box.
17. **Lot C10 b — relation client, courriel et abonnements** : réalisé (README, « Connecteurs du lot
    C10 b » : Zoho CRM, Mailgun, Chargebee). Reste du lot C10 : Harvest. À
    demander : une organisation et un client OAuth Zoho ouvert à plusieurs centres, un compte Mailgun
    en région européenne, un site d'essai Chargebee.
18. **Lot C11 a — ventes, marketing, conception, tableurs et analytique** : réalisé (README,
    « Connecteurs du lot C11 a » : Pipedrive, Klaviyo, Figma, Grist, PostHog). À demander : un compte
    d'essai chez les cinq éditeurs, une application OAuth chez Pipedrive, Klaviyo, Figma et Grist.
19. **Lot C11 b — prospection, support interne, bases, formulaires, réunions et personnel** : réalisé
    (README, « Connecteurs du lot C11 b » : Hunter, Freshservice, Baserow, Tally, Fathom, BambooHR). Reste
    du lot C11 : Mattermost, Okta, Discourse, NocoDB. À demander : un compte d'essai et une clé
    chez les six éditeurs.
20. **Lot C12 a — rendez-vous, relation client, documents à signer, liens courts et enquêtes** : réalisé
    (README, « Connecteurs du lot C12 a » : Cal.com, Attio, PandaDoc, Bitly, SurveyMonkey). Customer.io est
    livré au lot P12. À demander : un compte d'essai et une application OAuth
    chez les cinq éditeurs, dont un compte européen chez SurveyMonkey.

Hors programme :

* **EDI Douane par API** (Delta H7, Delta IE, Gamma 2, ANTES) : plan propre ; OAuth 2.0 et
  messages XML, rappels vers l'opérateur, et **certification de la solution logicielle** par le
  service de certification de la Douane, demandée par l'éditeur (Lyxal).
* **EBICS** : hors modèle (signatures et chiffrement XML, certificats X.509 absents de
  `lyxal_crypto`) ; besoin cryptographique à porter au **CTO** seulement sur demande d'un client.
* **Hors cible** : API Entreprise (administrations et éditeurs de logiciels pour les
  administrations), API Particulier et API réservées aux administrations, Chorus Pro G2B,
  annuaire du PPF, API DSP2 des banques ; FranceConnect et ProConnect relèvent de `lyxal_auth`
  (fournisseurs d'identité, habilitation DataPass), pas d'un connecteur.

## Lot M — moyens d'authentification manquants (plan validé en partie le 2026-12-22, délégation : M3 validée par le CTO le 2026-12-23 ; certificat client TLS : pas maintenant ; OAuth 1.0a : non)

Plan §17 : ce qui manque aux services reportés des lots C3 à C6, en deux groupes. **M1, CM1, M2,
CM2, F1, F2, M3 et CM3 sont réalisés** (connecteur `fintecture` : README, « Connecteur
Fintecture (lot CM3) », décisions hors plan validées par le CTO le 2026-12-23 (délégation), plan §17.23 ; signature HTTP
de chaque requête : README, « Signature HTTP des requêtes (lot M3) » ; formats hors authentification : README, « Formats hors
authentification (lot F1) » et « Membre rendu d'une union GraphQL (lot F2) » ; gabarit de l'en-tête du jeton et moyen « session » : README, « Jeton de
session et gabarit de l'en-tête du jeton (lot M1) » ; connecteurs `evoliz`, `alma` et
`inpi_rne` : README, « Connecteurs Evoliz, Alma et INPI RNE (lot CM1) » ; en-têtes secrets
joints à un jeton et encodage Base64 d'un en-tête composé : README, « En-têtes secrets joints à
un jeton (lot M2) » ; connecteurs `chorus_pro` et `bridge` : README, « Connecteurs Chorus Pro
et Bridge (lot CM2) ») ; reste à faire :

* **Compléments de CM2** : API de Chorus Pro autres que « Factures », jeton Bridge par
  `external_user_id`, webhooks et pièces jointes de Bridge (« Compléments du lot C4 » et « du
  lot C6 » ci-dessus) ; essais réels des deux connecteurs (compte PISTE, raccordement et compte
  technique de Chorus Pro en qualification ; application Bridge d'essai) ;
* **Essais réels de CM1** : durée du jeton, effet d'une seconde connexion sur le premier jeton,
  verrouillage du compte après des refus, nombre de sessions permises ;
* **Version du secret d'une connexion** : le jeton de session gardé par un nœud suit la
  configuration lue par l'appel de connexion, pas les parties saisies (aucune fonction ne les
  remplace aujourd'hui) ; le jour où une connexion par clé pourra changer de secret, la
  préparation d'un appel devra rendre une marque de version du secret (`lyxal_secrets`) ; les
  parties jointes à un jeton (M2) ne sont pas concernées : elles sont relues à chaque appel ;
* **Compléments de CM3** (connecteur `fintecture`, 11 opérations PIS ; décisions
  hors plan validées par le CTO le 2026-12-23 (délégation), plan §17.23) :
  * **webhooks** : la signature des notifications de Fintecture est produite avec la clé
    publique de l'application (en-têtes `Signature`, `Digest`, `Date`, `X-Request-ID`) ; la
    vérifier demande un **déchiffrement RSA par la clé privée** de l'application, primitive absente de `lyxal_crypto` — **besoin cryptographique à décider
    par le CTO** (`lyxal_standards_and_checklist.md` §11.3), rien n'est écrit ; aucun
    déclencheur d'ici là (suivi des paiements par les lectures) ;
  * **virement sortant** (`POST /pis/v2/request-for-payout`) : portée `payout` d'une
    application de paiement sortant inscrite à part ; un moyen `oauth2_client_credentials`
    demande ses seules `default_scopes` (ici `pis`) — il faudrait des portées choisies par la
    connexion pour sa demande de jeton ;
  * **autres API** : clients et vérifications (portée `customers`, 9 opérations), mandats
    électroniques (`e-mandates`, 4), ressources `/res/v1` (banques, comptes de test : en-tête
    `app_id` seul, sans jeton ni signature, 5), information sur les comptes AIS (jeton d'un
    utilisateur par un parcours propre à chaque banque, 9), administration OAC (bêta, autre
    client OAuth, 30) ;
  * déclencheur par interrogation des paiements (filtre par date) ; « qui suis-je »
    (`GET /res/v1/applications`, autre moyen) ;
  * **essais réels** (compte et application de production, clé RSA inscrite) : portée `pis`,
    durée du jeton, tolérance d'horloge sur `Date`, taille de clé exigée, statut d'une signature
    refusée, forme de `links.next`, débit ;
* **Compléments de `token_params`** : autres sources que `client_id` (aucune aujourd'hui ;
  jamais un secret), champs supplémentaires de l'échange d'un code ou du renouvellement
  (`oauth2_code`), non offerts ;
* **Secret client d'une application supprimée** : détruit à la suppression quand sa fiche est
  celle du seul consommateur `lyxal_connect`, visibilité `restricted` ; une fiche créée
  autrement est laissée en place (à purger à la main) — à décider : exiger cette forme à
  l'activation d'une connexion, ou créer la fiche par `lyxal_connect` ;
* **Compléments de M3** : rotation de la clé de signature avec chevauchement (aujourd'hui une
  nouvelle clé remplace l'ancienne), cache de la clé par nœud (lue dans `lyxal_secrets` à
  chaque appel), journal et événement de l'enregistrement et de la destruction de la clé,
  fiche de la clé (et du secret client) d'une organisation supprimée laissée dans le
  coffre-fort ; décisions hors plan de M3 validées par le CTO le 2026-12-23 (délégation) (plan §17.22) ;
* **Groupe B, besoins `lyxal_crypto` signalés, décidés par le CTO le 2026-12-23** (plan
  §17.8) : certificat client TLS (Treezor ; règle §11.3 n° 10 à changer) : pas maintenant ;
  OAuth 1.0a (signature HMAC-SHA1) : non.

Chaque PR de socle est suivie de la PR des connecteurs qu'elle débloque (plan §17.12).

## Étape finale — essais réels

Après le dernier lot : un parcours complet par connecteur (autorisation, renouvellement,
révocation, lecture et écriture par service, pagination, webhook réel, interrogation réelle,
suppression d'une connexion avec ses abonnements) sur les comptes d'essai listés au plan (§9) ;
confirmation des règles des fournisseurs écrites depuis leur documentation ; retrait du plan et
de `RECHERCHE_SOURCES.md` (ce qui reste vrai repris dans le `README.md` et `CONNECTORS.md`).

## Plus tard

* Fichiers de plus de 4 Mio en flux vers `lyxal_storage` (téléchargements, opérations en masse).
* Poussée Gmail par Pub/Sub (demande `RsaPublicKey::from_jwk` dans `lyxal_crypto`, décision L26).
* Notifications « riches » chiffrées de Microsoft (déchiffrement RSA-OAEP absent de `lyxal_crypto`).
* Vérification `ecdsa_p256` des webhooks (SendGrid) et HMAC-SHA512 (Paystack) : attendent
  `lyxal_crypto` (plan §10.4, lots C10 et C38).
* Débit des webhooks partagé entre les nœuds.
* OAuth 1.0a et certificat client TLS (besoins `lyxal_crypto`, plan §10.4 et §17.8 : surface
  exacte, risques, recommandation) ; EBICS hors HTTP (programme France, « Hors programme »).
* Écran de la console et éditeur de connecteurs (charte §15).
* Remplacement de la clé d'un compte de service sans recréer la connexion (rotation chez Google),
  avec `act_as` (plan §15 point 6) : avec les lots suivants du catalogue (décision du CTO du
  2026-12-02) ; aujourd'hui une nouvelle connexion.

## Points soumis au CTO

* Besoins signalés (lot F5, aucune implémentation) : vérification ECDSA P-256 et SHA-1 simple dans
  `lyxal_crypto` (« Compléments du lot F5 »).
* Besoins signalés (lot C12 a, aucune implémentation) : signature d'un webhook lue dans l'adresse
  (PandaDoc) ; champs retirés du corps d'un webhook avant son rangement (Cal.com, comme Fathom).
  Rendus possibles par le lot F5, à écrire : attente propre de Cal.com et de SurveyMonkey
  (`rate_limit.wait`), déclencheur de SurveyMonkey (poignée de main `head_ok`).
* Besoins signalés (lot C11 b, aucune implémentation) : champs d'une fiche choisis par l'administrateur de la connexion, à la
  place d'une liste fermée (BambooHR) ; champs retirés du corps d'un webhook avant son rangement (Fathom).
* Besoins signalés (lot C11 a, aucune implémentation) : portées en alternatives (Pipedrive) ; adresse de
  renouvellement distincte du point de jeton (Figma) ; opération réservée à un moyen quand deux moyens se
  posent de la même façon (Grist) ; horodatage en date HTTP dans la vérification `hmac` (Klaviyo) ; client OAuth public désigné par l'adresse d'un document,
  sans secret (PostHog) ; clés d'objet propres à chaque compte dans un corps déclaré (Pipedrive).
* Besoins signalés (lot C10 b, aucune implémentation) : signature écrite dans le corps (Mailgun) ;
  adresse de base par opération portant une étiquette d'adresse (Chargebee) ; portée d'un seul module
  acceptée à la place de la portée générale (Zoho CRM) ; secret d'une application différent par région
  (Zoho).
* Besoins signalés (lot C10 a, aucune implémentation) : portées équivalentes contrôlées localement
  (Zendesk, Box, Linear) ; vérification ECDSA P-256 (SendGrid) ; signature à deux clés (Box) ; téléchargement
  par redirection (Box) ; retrait d'adresses signées dans un texte HTML (Intercom) ; en-tête rempli
  par la configuration d'une connexion (Harvest) ; règle du Core pour un texte UUID.
* Besoins signalés (lot C9 a, aucune implémentation) : listes répétées dans un
  corps de formulaire (Twilio) ; arrêt de pagination sur un booléen de fin (Zendesk) ; résultat par
  élément d'un appel groupé (WooCommerce) ; retrait de champs dans les données reçues par webhook
  (WooCommerce : clé d'une commande).
* Besoins signalés (lot C8 c, aucune implémentation) : secret dans un segment de chemin (Telegram) ;
  paramètre de l'adresse de retour OAuth gardé en configuration (`realmId` d'Intuit) ; abonnement
  de webhook d'Airtable écrit en Rust ; retrait de champs dans les données reçues par webhook (Typeform).
* Besoins signalés (lot C8 b, aucune implémentation) : ceux des « Compléments du lot C8 b ».
* Besoins signalés (lot C8 a, aucune implémentation) : retrait de champs dans les données reçues par webhook ;
  révocation OAuth à corps JSON ou à client en `Basic`.
* Décisions prises au lot C7 septies, absentes du plan, validées par le CTO le 2026-12-24
  (délégation) (README, « Décisions prises
  au lot C7 septies », plan §17.30) : corps JSON:API d'une ressource mis à plat sans réglage ;
  réponse entière quand elle porte des ressources liées ; adresses publiques d'un événement
  Livestorm rendues, lien personnel, code d'accès et enregistrements retirés ; webhooks de
  Livestorm sans déclencheur ; première marque d'Ankorstore en « qui suis-je » ; production seule.
* Besoins signalés (lot C7 septies, aucune implémentation) : règle du Core pour un UUID gardé en
  texte (la règle `uuid` rend un type de SurrealDB ; déjà signalé) ; `null` explicite dans un
  corps déclaré.
* Décisions prises au lot C7 sexies, absentes du plan (README, « Décisions prises au lot C7 sexies », plan
  §17.27, validées par le CTO le 2026-12-24 (délégation)) : deux connecteurs livrés (lemlist, Algolia) ; deux
  changements du générateur (`[inputs.body_omitted]`, cas enregistré d'un moyen
  `composite_key`) ; lemlist en `basic` à nom d'utilisateur vide, « qui suis-je » écrit à la
  main, adresses de rappel non reprises, 29 écritures en `success_code`, opérations à résultat
  par élément exclues, téléphone en texte libre ; Algolia limité aux API Search et Recommend,
  étiquette d'adresse `app_id`, clés d'API, journal et sources IP exclus, corps libres bornés.
* Besoins signalés (lot C7 sexies, aucune implémentation) : lecture d'un résultat par élément
  dans une réponse `2xx` (lemlist ; déjà rencontré avec Mailjet) ; liaison de paramètres de
  requête à noms libres (variables d'un prospect de lemlist) ; pagination dont la page ou le
  curseur est porté dans le corps de la requête (Algolia, base de prospection de lemlist).
* Décisions prises au lot C7 quinquies, absentes du plan (README, « Décisions prises au lot C7 quinquies », plan
  §17.26, **validées par le CTO le 2026-12-24 (délégation)**) : trois connecteurs livrés sur dix services étudiés ;
  corrections de sortie et de pagination de trois connecteurs du lot C7 quater par leurs
  réglages, versions gardées en `0.1.0` (cause corrigée au lot F3) ; quatre
  changements du générateur (`[inputs.list_query]`, `[inputs] skip_binary`, cas d'une liste
  déclarée, paramètre de chemin sans schéma lu comme un texte) ; exclusions par prudence (adresses de rappel pouvant porter des identifiants,
  jeton de propriété DNS, clé d'inscription, adresses de téléchargement et de téléversement) ;
  moyens de Front pris dans sa documentation publique, suffixe d'hôte `api.frontapp.com` ;
  nom « lot C7 quinquies » partagé avec un lot de l'inventaire.
* Besoins signalés (lot C7 quinquies, aucune implémentation) : téléversement par adresse signée (Agorapulse) ; abonnement de webhook à adresse de rappel
  (Mailjet) ; relecture des sorties de repli et des paginations sans éléments du générateur ; débit par minute dans le format (`rate_limit`).
* Décisions prises au lot C7 quater, absentes du plan (README, « Décisions prises au lot
  C7 quater », plan §17.25, **validées par le CTO le 2026-12-23 (délégation)**) : trois connecteurs livrés sur cinq hébergeurs
  visés ; catégorie `hosting` ; périmètres de Scaleway (13 produits), d'Infomaniak (8 services)
  et d'OVHcloud (`domain`, `vps`, `GET /me`) par les réglages ; description d'Infomaniak non
  recopiée malgré la licence MIT qu'elle déclare (texte introuvable) ; moyen d'OVHcloud pris
  dans sa documentation publique et non dans les descriptions ; exclusions par prudence
  (adresses de téléchargement signées, fichiers SMD, jetons de résiliation, clés d'API d'IAM en
  entier) ; motif du nom d'un enregistrement DNS d'Infomaniak réécrit ; deux réglages du
  générateur (schéma écrit à côté de la référence d'un paramètre ; valeurs admises écrites
  entre guillemets).
* Besoins signalés (lot C7 quater, aucune implémentation) : signature SHA-1 de l'API v1
  d'OVHcloud et OAuth 1.0a (Clever Cloud) — `lyxal_crypto` ; signature « OSC4 » d'Outscale ;
  pagination par en-tête de curseur (API v2 d'OVHcloud) ; portées lues dans `x-scopes`
  (Infomaniak) ; paramètres de requête `deepObject`.
* Décisions prises au lot C7 ter, absentes du plan (README, « Décisions prises au lot C7 ter »,
  plan §17.24, validées par le CTO le 2026-12-23 (délégation)) : garde `connect_connection_app_guard` qui écrit
  `connect_app.guarded_at` à chaque rattachement d'une connexion, fermeture d'une application
  (`fn::connect_app_close`) avant la destruction de ses secrets, application laissée désactivée
  après une destruction en échec, écritures de garde hors du journal, refus
  `CONNECT_APP_DISABLED` d'un parcours OAuth dont l'application n'est plus active ; deux
  connecteurs livrés sur quinze services visés ; catégorie `telephony` ; région de Ringover en
  étiquette d'adresse et clé posée sans préfixe ; numéros d'exemple entiers du fournisseur
  gardés dans les cas de Ringover ; schéma d'iAdvize extrait du script de sa documentation ;
  moyen `session` pour l'échange par mot de passe d'iAdvize ; mutations d'iAdvize à
  `userErrors` exclues ; clé publique de la messagerie authentifiée jamais sélectionnée.
* Formats signalés (lot C7 ter, aucune implémentation) : corps de requête d'un `GET` (Docage) ;
  liste de refus rendue à côté d'un objet nul dans une réponse GraphQL `200` (`userErrors`
  d'iAdvize) ; garde non vérifiée sur TiKV (moteur indisponible dans l'environnement).
* Décisions prises au lot C7 bis, absentes du plan (README, « Décisions prises au lot C7 bis »,
  validées par le CTO le 2026-12-23 (délégation)) : catégories `logistics` et `events` ; cas d'un moyen `basic` produits par le
  générateur (en-tête attendu) et rejoués par le banc ; types déclarés ensemble contrôlés par
  `allowed_types` et réglage `[inputs] merge_alternatives` du générateur ; description de Boxtal lue dans la
  réponse que charge sa page de documentation ; aucune portée fine exigée par les opérations
  de Sendcloud ; essai de Weezevent écrit à la main sur une tâche inconnue ; exclusions des
  opérations qui reçoivent ou rendent un secret ; liste des retours de Sendcloud sans suite
  par le transport ; déclencheur `events` de Sendcloud à secret saisi.
* Besoin cryptographique signalé (lot C7 bis, aucune implémentation) : vérification des
  webhooks de Weezevent par PBKDF2-HMAC-SHA256 (absente de `lyxal_crypto`).
* Décisions prises au lot M1, absentes du plan (README, « Décisions prises au lot M1 »,
  validées par le CTO le 2026-12-22 (délégation)) : déconnexion faite par le nœud qui garde le jeton seulement, à la révocation comme
  à la suppression ; codes réutilisés pour un appel de connexion indisponible et une
  déconnexion refusée ; gardes (un appel de connexion à la fois, recul après un refus) limitées
  au moyen « session » ; en-têtes de connexion sans `encoding` (M2) ; étiquettes d'adresse de
  source `config` seulement ; contrôle des valeurs saisies ; littéral `{ "$value": … }`.
* Décisions prises au lot CM1, absentes du plan (plan §17.17, validées par le CTO le 2026-12-22 (délégation)) : cas `session` et
  gabarit du jeton produits par le générateur ; blocs d'Alma extraits et corrigés hors dépôt ;
  paquet `inpi_rne` écrit à la main avec des fonctions propres pour le curseur rendu en en-tête ;
  `ttl_seconds` de l'INPI choisi à une heure faute de durée documentée ; pagination d'Evoliz par
  `links.next` ; exclusions d'Evoliz ; corrections du moyen « session » (réserve exacte du corps
  de connexion, identité du jeton gardé).
* Décisions prises au lot M2, absentes du plan (plan §17.18, validées par le CTO le 2026-12-23 (délégation)) : parties d'une
  connexion d'application rangées au `secret_path` de la connexion ; en-têtes joints limités aux
  moyens `oauth2_client_credentials` et `session` (pas `oauth2_code`) et à un jeton appliqué en
  `bearer` ou `api_key_header` ; contrôle des valeurs saisies ; déconnexion sans en-têtes
  joints ; règles ajoutées à `fn::connect_definition_check` ; route de création ; correction du
  moyen « session » (jeton et identité gardés ensemble, plan §17.16 point 17).
* Décisions prises au lot F2, absentes du plan (plan §17.21, validées par le CTO le 2026-12-23 (délégation)) : `errors.rejection`
  en objet `{ pointer, success }` (types de succès déclarés, tout autre type rendu est un
  rejet) ; libellé `message` d'un rejet ni sélectionné ni lu (le plan le lisait) ;
  `provider_code` limité à un nom GraphQL ; rejet lu pour les mutations seulement ; document
  qui sélectionne `__typename` exigé ; mutation sans champ de succès unique rendue entière,
  `update_account_settings` ajoutée, `verifyBeneficiary` toujours exclue ; déclencheur `events`
  de Swan à secret saisi ; `provider_code` facultatif d'un cas enregistré.
* Décisions prises au lot F1, absentes du plan (plan §17.20), validées par le CTO le 2026-12-23 (délégation) :
  `pagination.total` aussi sur `offset_limit` et règle de la taille connue avec `page_number` ;
  clés `id_header`, `secret_encoding`, `secret_prefix` et forme de liste `versioned` de la
  vérification `hmac`, secret encodé contrôlé à la création et à la rotation (champs
  `secret_encoding` et `secret_prefix` des résultats) ; style d'erreur `success_code` (point 5
  du lot) et adresse relative d'une page suivante rendue complète par Rust (point 6), fonctions
  propres de Chorus Pro et de Bridge supprimées, réglage `[functions] response` du générateur
  retiré ; mot nu et adresse inchangée d'un `next_url` lus comme une fin de liste ; sortie sous
  une clé des listes converties de HelloAsso et de Spendesk (rupture de contrat) ; réglage
  `[inputs] base64_content` et limite de 4 000 000 de caractères des contenus de fichier de
  Chorus Pro ; description de Spendesk relue (empreinte nouvelle).
* Décisions prises au lot CM2, absentes du plan (plan §17.19, validées par le CTO le 2026-12-23 (délégation)) :
  réglage `[auth.operations]` du générateur (`[functions] response`, retiré au lot F1) ; cas d'une connexion
  d'application à parties (`connection: "application"`, demande de jeton servie) et branche du
  banc de rejeu ; environnement de PISTE en deux étiquettes d'adresse ; réponses de Chorus Pro
  lues par des fonctions propres (`codeRetour` ; déclarées depuis le lot F1) ; deux moyens pour Bridge et opérations d'un
  utilisateur réservées au moyen « session » ; suite relative des listes de Bridge rendue
  complète par des fonctions propres (par le transport depuis le lot F1) ; périmètre (API « Factures » seule, exclusions de Bridge).
* **Lot M, moyens d'authentification manquants** (plan §17 ; M3 validée par le CTO le 2026-12-23, réalisée, puis CM3 ; certificat client TLS : pas maintenant ; OAuth 1.0a : non) : décisions
  proposées L47 à L53 et dix points du §17.13 — ordre des PR, mot de passe d'une personne gardé
  dans le coffre-fort pour le moyen « session », jeton de session par nœud, gabarit de l'en-tête
  du jeton pour Alma, signature de Fintecture par la signature RSA existante de `lyxal_crypto`,
  clé de signature rangée avec l'application, certificat client TLS et OAuth 1.0a (recommandés :
  non), formats hors authentification.
* Décisions prises au lot C6 bis, absentes du plan (README, « Décisions prises au lot C6 bis ») :
  Swan généré depuis son schéma GraphQL sous licence MIT, recopié ; environnement en étiquette
  d'adresse ; mutations à résultat en union gardées, sortie au champ du succès, rejet typé dans
  un `200` rendu en `CONNECT_RESPONSE_INVALID` ; mutations à consentement gardées quand
  `consentUrl` est rendu, toutes sensibles ; réglages nouveaux du générateur (`[graphql]
  union_results`, `rejections`, `edge_nodes`, `implementations`, `expand`, `omit_fields`,
  `[graphql.results]`, `[graphql.scalars]`). Besoins relevés alors, réalisés au lot F2 : lecture
  du membre rendu d'une union (type du rejet en `provider_code`), sortie d'une mutation à
  plusieurs membres de succès, réception des webhooks (`x-swan-secret`) ; **non réalisés** :
  sortie de plusieurs champs d'un succès ; en-tête d'incarnation `x-swan-user-id` ;
  consentement par signature du serveur.
* Décisions prises au lot C6, absentes du plan (README, « Décisions prises au lot C6 ») : trois
  connecteurs livrés sur dix-huit services visés, les autres reportés avec leur raison ; SumUp :
  traitement d'un paiement par les données de la carte exclu (PCI DSS), portées en alternatives
  offertes sans être exigées ; HelloAsso : remboursement à authentification forte exclu,
  pagination par numéro de page plutôt que par le jeton rendu sans fin ; Spendesk : listes de la
  version 1 rendues entières faute de style lisant le total. Besoins relevés, **non réalisés** :
  moyen combiné de Bridge (clé composée et jeton d'utilisateur par appel de connexion, voisin du
  moyen « session » ; réalisé depuis : lots M2 et CM2) ; signature HTTP des requêtes de Fintecture (réalisée depuis : lots M3 et CM3, sans primitive nouvelle de `lyxal_crypto`) ; certificat client TLS de Treezor ; style de pagination par total de Spendesk et fin par page vide d'un
  jeton de HelloAsso (formats déclarés ; réalisés depuis : lot F1) ; vérification
  `x-ha-signature` de HelloAsso (réalisée depuis : lot F1, vérification `hmac` de la PR A4).
* Décisions prises au lot C5, absentes du plan (README, « Décisions prises au lot C5 ») : trois
  connecteurs livrés sur treize services visés, les autres reportés avec leur raison ; réglage
  nouveau du générateur `[inputs.body_patterns]`, valeurs admises déclarées sur un tableau lues
  comme celles de ses éléments ; Urssaf lu depuis la copie d'api.gouv.fr, un
  connecteur par API, adresse de Tiers de prestation réunie depuis la description et à
  confirmer, Pajemploi reporté (adresses d'autorisation internes seules déclarées) ; Factorial à
  version datée dans l'adresse, pagination écrite par liste, abonnements de webhook exclus ;
  Taleez par clé secrète seule.

* Décisions prises au lot C4, absentes du plan (README, « Décisions prises au lot C4 ») : trois
  connecteurs livrés sur quatorze services visés, les autres reportés avec leur raison ; réglages
  nouveaux du générateur `[writes] sensitive`, `[inputs] bracket_lists` et `[inputs]
  free_objects`, liste de libellés d'un entier non reprise comme énumération ; Sellsy paginé par
  recherche de position, compte extérieur = collaborateur du jeton ; Abby par clé d'API seule,
  création de webhook et téléversements par adresse signée exclus ; règle « UUID en texte »
  manquante au Core.

* Programme France (revue du 2026-12-21, lots C2 à C7 quater) : ordre et taille variable des lots
  (bis, ter, quater plutôt qu'une renumérotation des lots C8 à C18 du plan) ; nouveau moyen
  d'authentification « session » (jeton obtenu par identifiant et mot de passe : INPI RNE, API
  DSN et DPAE) ; moyen combiné OAuth 2.0 et seconde clé en en-tête (Chorus Pro, `cpro-account` : besoin
  confirmé au lot C4, réalisé aux lots M2 et CM2) ; moyen « session » demandé aussi par Evoliz (`POST /api/login`, lot C4) ;
  corps de requête compressé gzip (dépôt DSN) ; décision de produit sur la DSN (dépôt de fichiers
  produits ailleurs ou moteur de paie) et sur l'inscription de Lyxal en concentrateur ; demande
  de certification EDI Douane ; EBICS laissé hors modèle (besoins `lyxal_crypto`).

* Décisions prises en PR B2, absentes du plan (README, « Décisions prises en PR B2 ») : HubSpot
  non recopiée (aucune licence) et périmètre de 107 API (1 184 opérations au lieu de 1 454),
  opérations sans OAuth et jetons SMTP exclus, services regroupés (64 au plus par paquet), OAuth
  sans PKCE ni révocation, webhooks d'application HubSpot et WhatsApp non faits (webhook
  WhatsApp saisi par connexion), interrogation des objets du CRM par la recherche (10 000
  résultats au plus par requête), modifications des spécifications recopiées (exemples de
  jetons, motif E.164 de Meta), Brevo plus large que le plan (315 opérations), SSO et clés de
  sous-compte exclus, entrée sans type de Brevo écrite à la main, exemples corrigés dans
  `[cases.input]`, en-tête `User-Agent` de Meta gardé en entrée, changements du générateur
  (plusieurs fichiers, `[services.files]`, versions datées, `[paths.fixed]`, portées communes,
  motifs de jetons).

* Décisions prises en PR B1, absentes du plan (README, « Décisions prises en PR B1 ») : Notion non
  recopiée (aucune licence), routes GitHub exclues (`302` seules, application, client OAuth,
  `uploads.github.com`), webhook d'application GitHub non routé, téléversements bornés à 4 Mio,
  webhooks de Notion et de Dropbox saisis par connexion, interrogation de Notion à la minute,
  règle du Core manquante (UUID sans tirets), première requête de Dropbox par adresse complète,
  `metadata_json` en texte, en-têtes d'équipe de Dropbox non offerts, pas de révocation RFC 7009
  chez Dropbox, clé d'une suppression Dropbox par chemin, débits supposés, changements du
  générateur (`[headers]`, `[effects]`, `[cases.input]`, `host_suffixes`, unions de formes mêlées).

* Décisions prises en PR A7, absentes du plan (README, « Décisions prises en PR A7 ») : clé de
  l'application GitHub saisie par connexion avec son identifiant, installation en étiquette
  d'adresse `config`, droit `connect.connection.manage`, clé PKCS#8 ou PKCS#1 (rangée en
  PKCS#8), jeton d'installation en
  mémoire sans révocation, code `CONNECT_APP_KEY_INVALID`, noms des parties seuls remis à la base
  pour une clé composée, région AWS littérale ou étiquette, `s3` seul à empreinte du corps en
  en-tête et chemin encodé une fois, corps AWS signé entier (pas de `STREAMING-…`), liste
  `apply` à part dans les schémas.

* Décisions prises en PR A6, absentes du plan (README, « Décisions prises en PR A6 ») : clé
  `[organisation, jour, connexion, service]` et service `""` des appels refusés avant la
  préparation, classes (refusé : aucune requête partie ; en échec : une requête partie), octets des
  corps seulement (`Body::len` ajouté à `lyxal_outbound`), essais de connexion comptés, worker par
  nœud plutôt qu'une tâche du planificateur, lot refusé écarté et lot en échec de transport gardé
  tel quel puis renvoyé sans double compte (identifiant de lot, table `connect_usage_batch` gardée
  7 jours), dernière écriture par l'hôte après le drainage HTTP, bornes de la mémoire, réglage `usage_retention_days` de l'installation seulement,
  lecture par organisation seulement (une lecture de toute l'installation est-elle voulue ?) et
  période de 400 jours au plus (`CONNECT_USAGE_RANGE_INVALID`), mesures des webhooks partagées avec
  la sonde.
* Décisions prises en PR A5, absentes du plan (README, « Décisions prises en PR A5 ») : courrier
  Microsoft par dossier (`/me/messages/delta` absent de Graph v1.0), agenda Microsoft par
  `calendarView/delta` dans une fenêtre déclarée qui glisse (`/me/events/delta` du plan n'existe
  qu'en beta), OneDrive par `token=latest`, clés bornées par version,
  résumés bornés rangés, curseur de Stripe (plus grand `created`, « 0 » sans événement), jeton de
  Drive refusé (`404`, `400` sur `pageToken`), paramètres `{ poll, interval_seconds }` et prochaine
  passe recalculée, garde de génération et code `CONNECT_CLEANUP_FENCED`, fonction
  `fn::connect_connection_cleanup_hold`, recul (5 minutes doublées, 24 heures au plus), reprises
  suspendues pour une connexion à réautoriser ou révoquée, renouvellement permis pendant la garde,
  ancien abonnement d'un point retiré confié aux reprises, secrets de signature détruits aussitôt,
  abonnement neuf orphelin sans reprise, sonde.

* Décisions prises en PR A4, absentes du plan (README, « Décisions prises en PR A4 ») : nouveau
  secret d'une rotation dans une nouvelle fiche, paramètres `{ webhook, overlap_seconds }`,
  fonctions de bascule et d'abandon, une rotation à la fois (chevauchement compris), nouveau secret
  accepté dès son rangement, ancien abonnement supprimé juste après la bascule, ancien secret rendu
  à un abonnement modifié en place si la bascule échoue, origine `handshake` (Asana, Notion) reçue
  une seule fois, jeton de vérification de Meta tiré par Lyxal (et non égal au secret, comme le
  disait le plan), jeton de Notion réaffiché, codes de déclaration `CONNECT_SIGNATURE_INVALID` et
  `CONNECT_HANDSHAKE_REQUIRED`, clé `body_format`, `GET` hors poignée de main en `404`, abonnements
  du lot B écrits d'après la documentation.
* Décisions prises en PR A2, absentes du plan (README, « Décisions prises en PR A2 ») : GraphQL
  exécuté dans A2, valeurs des étiquettes gardées à part (`address`) et fixées à la création,
  étiquette `token` en valeur nue, points permis dans une étiquette du chemin, essai et « qui
  suis-je » par moyen d'authentification, `header_config`, lecture de `connect_app` par
  `connect.worker`, versions des paquets inchangées ; OAuth du connecteur HTTP générique : compte
  extérieur `app:<clé>` sans pointeur, portées permises = celles de l'application propre, refus
  de destination d'un point OAuth rendu `CONNECT_DESTINATION_FORBIDDEN`, `oauth2_jwt_bearer`
  refusé à un connecteur à adresse choisie, purge d'une application propre jamais servie après un
  jour, routes qui créent l'application propre depuis l'objet `oauth` du corps.
* Décisions prises en PR A1 bis (README, « Décisions prises en PR A1 bis ») : classement par
  pertinence des 500 premières opérations trouvées (champ `partial` au-delà) plutôt que de toutes ;
  règle de `fn::connect_enabled` écrite dans la condition de la recherche ; contrôle des
  opérations par colonnes et par définitions distinctes des champs d'entrée (le détail d'une
  erreur désigne la place dans la colonne, plus l'opération).
* Installation d'un paquet proche de la limite de 16 Mio : 25 s sur le serveur, 33 s embarqué,
  dans une transaction gardée par un jeton de 60 s. À décider : garder la limite (recommandé :
  aucun connecteur connu n'en approche ; à remesurer sur la machine de production), ou la
  ramener à 8 Mio.
* Décisions prises en PR A1, absentes du plan (README, « Décisions prises en PR A1 ») : cas
  enregistrés hors du paquet, lignes d'opérations par version avec `listed`, littéral
  `{ "$value" }`, clés de la page suivante, publication à chaud en JSON `{ files }` enregistrée après installation,
  installation par les routes de l'hôte, tâche `connect.catalog_install` nocturne, sonde limitée
  aux tables du module, codes `CONNECT_PACKAGE_INVALID` et `CONNECT_DEFINITION_FORBIDDEN_STATEMENT`.
* Réinstallation d'un paquet changé par une release au moment d'une exécution (aujourd'hui : tâche
  nocturne et lancement après l'enregistrement de la release) : à décider.
* Hors du module : `lyxal_runtime` lit `(INFO FOR DB).functions` à chaque démarrage d'un nœud
  (1,2 s avec 40 000 fonctions d'environ 1 Kio ; 0,15 à 0,3 s avec les 5 000 à 10 000 attendues).
  Remède du plan §3.4 non appliqué (plan §5.1 bis, point 7 : pas d'`INFO FOR FUNCTION` en 3.3.4,
  erreur « fonction inconnue » non typée par le SDK). Recommandé : garder, et remesurer quand le
  catalogue dépassera 10 000 fonctions.
* `fn::connect_package_list` et `fn::connect_definition_list` résument chaque ligne avant de
  paginer (une lecture de la version en service par paquet) : à remesurer avec 7 500 paquets
  enregistrés (non mesuré en A1 bis).
* Décisions prises en PR 5, absentes du plan précédent (README, « Décisions prises en PR 5 ») :
  droit `connect.webhook.manage` pour les abonnements d'interrogation, passe au nom de l'auteur,
  une page par appel et par écriture (10 pages par passe), curseur gardé en fin de passe, contrat
  `{ items, cursor }` et code `CONNECT_POLL_CURSOR_INVALID` ajouté à la liste fermée, un événement
  par lot, boîte d'arrivée à source (`webhook` ou `poll`), intervalle doublé à chaque échec
  (6 h au plus), seuils de la sonde (15 minutes de retard, 5 échecs de suite), contexte
  `teardown` de la suppression d'une connexion.
* Décisions prises en PR 4, absentes du plan précédent (README, « Décisions prises en PR 4 ») :
  routes `/api/v1/connect/endpoints`, connecteur `webhook` de réception seule, vérification `none`
  retirée, cycle de vie des abonnements écrit en Rust (schéma `stripe_webhook_endpoint` ajouté),
  clé de l'adresse gardée avec le secret de signature, abonnements tenus au nom de l'auteur du
  point, message d'un espace Slack sans connexion accepté sans être rangé.
* Coût mesuré d'un appel (README, « Mesure des allers-retours ») : la préparation (≈ 20 à 30 ms,
  moteur de validation du Core) et la lecture d'une valeur saisie dans `lyxal_secrets` (≈ 33 à
  50 ms) dominent. Remèdes possibles, non appliqués : cache court en mémoire des valeurs saisies,
  ou lecture sans ticket pour le consommateur annoncé comme pour `managed_token` ; regroupement de
  la préparation et de la fonction de requête en une instruction. Mesure à refaire en compilation
  optimisée et sur un serveur distant.
* Encodeur `multipart_related` ajouté à la liste fermée (téléversement Google Drive) : SurrealQL
  n'a pas de sérialisation JSON pour fabriquer la partie des métadonnées.
