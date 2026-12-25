# Connecteurs par secteur d'activité

Étude faite le 2026-12-25, pour que chaque métier français ait une réponse. Elle complète [`CONNECTEURS_A_VENIR.md`](CONNECTEURS_A_VENIR.md) (lots P1 à P24) sans le remplacer : ce qui est déjà planifié y reste, ce document dit **ce qui manque encore, métier par métier**.

**Marques.** **[V]** : page ou fichier ouvert pendant l'étude. **[S]** : supposé, vu seulement dans un résumé de recherche ou connu par ailleurs ; à confirmer avant d'écrire le connecteur.

**Présence.** n8n, AP (Activepieces), PD (Pipedream), AB (Airbyte), NG (Nango) : recherche par nom dans les cinq projets ouverts téléchargés. Le rang Zapier (Z) et Make (MK) viennent de l'inventaire du dépôt, non relus. « 0/5 » veut dire : aucun nom trouvé, ce qui est courant pour un logiciel français.

**Rang.** **I** : indispensable au métier. **U** : utile. Les logiciels dont l'accès doit être demandé sont dans des tableaux à part.

**Taille.** « op. » : opérations comptées dans le fichier de description. « ~N pages » : pages de référence comptées dans l'index de la documentation, donc un ordre de grandeur. Un nombre est toujours brut, avant exclusions.

**Chiffres d'usage.** « éditeur » : chiffre publié par l'éditeur lui-même, non contrôlé. « aucun chiffre trouvé » : cherché ou regardé sur le site, rien de fiable.

**Injoignable d'ici** : le site n'a pas répondu depuis cet environnement. Cela ne prouve pas que l'API n'existe pas.

## En bref

- Les **22 sections** de la nouvelle nomenclature ont une réponse, découpées en 28 fiches de métiers.
- **114 services** avec une source technique ouverte manquent aux lots P1 à P24, dont **27 indispensables** à leur métier, plus une quarantaine pour l'agriculture, l'automobile et l'assurance (dont 14 indispensables, quelques-uns communs aux deux comptes). Quelques-uns étaient déjà cités dans les accès à demander ou la deuxième vague, sans source vérifiée.
- **Le vrai blocage français** : coiffure, pharmacie, notaires, syndics, crèches, aide à domicile, campings et industrie travaillent avec des logiciels **sans documentation publique**. Là, il faut des accords, pas du code.
- **Meilleur gain immédiat** : un connecteur Opendatasoft générique, puis Wedof, Apimo, Billetweb, BeezUP et Trackdéchets.

## 1. Le cadre : la nomenclature de l'Insee

- **Jusqu'au 31/12/2026** : NAF rév. 2, 21 sections (A à U) [S pour le nombre, pages de l'Insee vues en partie].
- **À partir du 1er janvier 2027** : **NAF 2025, 22 sections (A à V)** [V : les 22 pages de section ouvertes, la page W n'existe pas]. Tous les codes APE changent à cette date [V : <https://www.insee.fr/fr/information/9167164>].

Le document suit donc la NAF 2025, qui sera seule en vigueur dans une semaine. Changement principal : l'ancienne section J (information et communication) est coupée en deux, J et K ; les lettres suivantes se décalent d'un rang.

**Conséquence pour un connecteur livré** : `insee_sirene` rendra des codes APE de la nouvelle nomenclature. À vérifier dans les modules qui comparent des codes APE.

| NAF 2025 | Section | NAF rév. 2 | Où dans ce document |
|---|---|---|---|
| A | Agriculture, sylviculture, pêche | A | §3 |
| B | Industries extractives | B | §4 |
| C | Industrie manufacturière | C | §5 |
| D | Électricité, gaz, vapeur, air conditionné | D | §6 |
| E | Eau, assainissement, déchets, dépollution | E | §7 |
| F | Construction | F | §8 |
| G | Commerce | G | §9 ; automobile, §10 |
| H | Transports et entreposage | H | §11 |
| I | Hébergement et restauration | I | §12 et §13 |
| J | Édition, diffusion, production de contenu | J (partie) | §14 |
| K | Télécommunications, informatique, conseil | J (partie) | §15 |
| L | Finance et assurance | K | §16 ; assurance, §17 |
| M | Immobilier | L | §18 |
| N | Activités spécialisées, scientifiques et techniques | M | §19 |
| O | Services administratifs et de soutien | N | §20 |
| P | Administration publique | O | §21 |
| Q | Enseignement | P | §22 |
| R | Santé et action sociale | Q | §23 et §24 |
| S | Arts, sports, loisirs | R | §25 et §26 |
| T | Autres services (associations, coiffure, réparation, funéraire) | S | §27 et §28 |
| U | Ménages employeurs | T | §29 |
| V | Organismes extraterritoriaux | U | §30 |

## 2. Le socle commun à tous les métiers

Ce que toute entreprise utilise. Il est déjà bien couvert : c'est la suite des lots P qui le termine.

| Besoin | Livré | Planifié | Encore bloqué |
|---|---|---|---|
| Messagerie, agenda, fichiers | google, microsoft, slack, zoom, dropbox, box, discord | Mattermost, Nextcloud (P19) | — |
| Vente et relation client | hubspot, pipedrive, zoho_crm, sellsy, axonaut, attio, brevo | P1, P2, P18 | — |
| Comptabilité et facturation | pennylane, evoliz, abby, inqom, quickbooks, axonaut | P4 | Cegid, EBP, Sage 50/100, Tiime |
| Facturation électronique | chorus_pro, pennylane, evoliz, abby | connecteur générique XP Z12-013 | fichiers AFNOR |
| Paie, RH, recrutement | payfit, lucca, factorial, bamboohr, taleez | P8 | **Silae**, Skello, Combo, Swile, Edenred |
| Banque et paiement | qonto, bridge, swan, stripe, sumup, fintecture, alma | P3, P15 | Agicap, Mangopay |
| Signature et documents | yousign, pandadoc | P14 | — |
| Rendez-vous, formulaires | calendly, cal_com, acuity, typeform, tally, jotform | — | — |
| SMS, téléphone, courriels | twilio, ringover, whatsapp, brevo, mailjet | P2, P12, P20 | — |
| Vérifier une entreprise | insee_sirene, inpi_rne, bodacc, recherche_entreprises | — | Pappers |

**Manques du socle**, trouvés pendant cette étude :

| Service | Présence | Métier, usage en France | Source technique | Authentification | Taille | Ce qui bloque | Rang |
|---|---|---|---|---|---|---|---|
| **Opendatasoft générique** (adresse du portail saisie) | 0/5 | Tous. Le même logiciel sert déjà 7 de nos connecteurs ; il sert aussi l'éducation, le sport, l'Assurance Maladie, l'énergie, les finances locales et de nombreuses villes et régions | [V] même API Explore v2.1 que `data_economie` ; portails ouverts : data.education.gouv.fr (342 jeux), data.ameli.fr (51), ODRÉ (184), data.ofgl.fr (96), caisse des dépôts (89), dgal.opendatasoft.com (1) | aucune ; clé facultative selon le portail [S] | 7 op. (déjà écrites) | Rien : adresse saisie, déjà livrée avec WooCommerce | I |
| **Data Fair générique** (adresse saisie) | 0/5 | Énergie, collectivités. Même logiciel que `data_ademe` et `data_laposte` | [V] opendata.enedis.fr, opendata.agenceore.fr | aucune | 17 op. (déjà écrites) | Rien | U |
| **data.gouv.fr** | 0/5 | Tous : listes officielles déposées en fichiers (organismes de formation, RNCP, FINESS, ventes immobilières, copropriétés…) | [V] `www.data.gouv.fr/api/1/datasets/…` répond en JSON ; description complète non relevée | [S] aucune en lecture | à compter | Les gros fichiers se téléchargent en entier : hors format | U |
| **VIES** (TVA européenne) | 0/5 | Tous : contrôler le numéro de TVA d'un client européen | [V] `ec.europa.eu/assets/taxud/vow-information/swagger_publicVAT.yaml` | aucune | 3 op. | Rien | U |
| **OpenProject** (libre) | 0/5 | Projets, installé chez le client ; aucun chiffre trouvé | [V] `community.openproject.org/api/v3/spec.json` | Basic avec clé | 350 op. | Fichier en OpenAPI 3.2 : lecture par notre générateur à vérifier | U |
| **Snipe-IT** (libre) | PD NG | Parc informatique et matériel ; aucun chiffre trouvé | [V] `snipe-it.readme.io/llms.txt` | [S] Bearer | ~120 pages | Description à réunir | U |

> **Conseil** : faire les deux connecteurs génériques en premier. Avec du travail déjà fait, ils ouvrent d'un coup une dizaine de secteurs.

## 3. A — Agriculture, sylviculture, pêche

### Usage en France

| Logiciel ou source | Chiffre | Nature |
|---|---|---|
| Logiciel spécialisé dans l'exploitation (2023) | grandes cultures 49 %, polyculture-élevage 56 %, viticulture 45 %, maraîchage et horticulture 49 %, fruits 30 %, bovins viande 51 % | Insee, « Agriculture et outils numériques » [V] : **la source la plus sûre** |
| Outils d'aide à la décision (2023) | environ 40 % en grandes cultures, viticulture et polyculture | Insee [V] |
| Accès à Internet sur l'exploitation (2023) | plus des trois quarts ; 90 % pour les moyennes et grandes | Insee [V] |
| MesParcelles (Chambres d'agriculture) | plus de 40 000 utilisateurs, 800 conseillers | Chiffre éditeur |
| Geofolia (Isagri) | 10 millions d'hectares gérés | Chiffre éditeur |
| Isagri, groupe | plus de 150 000 clients dans le monde | Base tierce [S] |
| Sencrop (racheté par Isagri, janvier 2025) | plus de 40 000 stations, 30 000 agriculteurs, 35 pays | Presse agricole [V], chiffres éditeur |
| Weenat, Baqio, Ekylibre, SMAG, Process2Wine | aucun chiffre neutre trouvé | — |

### Déjà livrés ou déjà prévus qui servent ce secteur

| Besoin | Livré | Prévu |
|---|---|---|
| Parcelles agricoles déclarées (RPG), cadastre, appellations | `api_carto` (module RPG confirmé), `geoplateforme` | — |
| Empreinte environnementale des aliments (AGRIBALYSE) | `data_ademe` (jeu lu par son identifiant) | — |
| Rappels de produits | `data_economie` | — |
| Vente directe, encaissement, expédition | `shopify`, `woocommerce`, `sumup`, `stripe`, `sendcloud`, `boxtal`, `ankorstore` | PayPlug, Mapotempo |
| Compta, factures, associations et coopératives | `pennylane`, `inqom`, `evoliz`, `helloasso` | MyUnisoft, Dolibarr, Odoo |
| Paie, saisonniers | `payfit`, `factorial` | voir lots RH |
| Météo officielle | — | Météo-France (compte gratuit déjà en liste) |
| Saisies de terrain | — | Kizeo Forms |

### L'indispensable

| Service | Présence, rang Zapier | Secteur, pourquoi | Source technique | Authentification | Taille | Ce qui bloque |
|---|---|---|---|---|---|---|
| **Isagri** (Geofolia, élevage, Isacompta, Isafact, Isapaye) | absent des sources | Premier groupe français du logiciel agricole : parcelles, interventions, troupeaux, factures, comptabilité, paie | [V] page « Découvrez nos API » et portail `developers.groupeisagri.com` ; documentation dite publique et essai possible | [V] OAuth sur HTTPS | non compté (liste chargée par script) | Lecture du portail avec un navigateur ; accord de partenariat pour la production [V] |
| **Sencrop** | absent des sources | Stations météo connectées, français | [V] OpenAPI `api.sencrop.com/v1/openAPI` | [V] Bearer, Basic partenaire ou OAuth 2.0 | 39 op. | Compte partenaire pour l'essai réel |
| **Weenat** | absent des sources | Capteurs météo et sol, français | [V] OpenAPI `dev.weenat.com/docs/public/openapi_specs.yaml` | [V] clé d'API en en-tête | 14 op., lecture | Rien pour écrire ; essai gratuit de 30 jours et 100 requêtes |
| **Baqio** | absent des sources | Vente de vin : clients, commandes, stocks, factures ; français | [V] OpenAPI `api-doc.baqio.com/openapi.json` | [V] Basic | 58 op. | Rien ; une adresse de démonstration existe |
| **Agence Bio** | absent des sources | Vérifier qu'un producteur ou un transformateur est certifié bio | [V] Swagger 2.0 `opendata.agencebio.org/api/gouv_api_swagger.json` ; appel réel réussi | [V] aucune | 2 op. | Rien |
| **Hub'Eau** | absent des sources | Eau : débits, prélèvements, nappes, qualité, eau potable ; utile aussi au BTP et aux collectivités | [V] une description OpenAPI par thème sur `hubeau.eaufrance.fr` | [V] aucune | 61 op. sur 9 thèmes | Rien ; « ventes de produits phytosanitaires » et « niveaux des nappes » : descriptions en erreur 404 à deux essais |

### L'utile

| Service | Présence, rang Zapier | Secteur, pourquoi | Source technique | Authentification | Taille | Ce qui bloque |
|---|---|---|---|---|---|---|
| **Open Food Network** (Open Food France) | absent des sources | Circuits courts, paniers, producteurs ; logiciel libre | [V] `swagger/v0.yaml`, `v1.yaml`, `dfc.yaml` du dépôt | [V] clé `X-Spree-Token` | 49 + 7 + 34 op. | Rien ; adresse saisie |
| **Ekylibre** | absent des sources | Gestion d'exploitation, libre et français | [V] site et routes du dépôt (API v1 et v2) | [S] jeton d'utilisateur | ~20 à 30 op. | Description à écrire ; adresse saisie |
| **agrirouter** | absent des sources | Échange de données entre machines de marques différentes | [V] OpenAPI 3.1 `agrirouter.com/api/openapi.json` | [V] OAuth 2.0 d'application | 38 op. | Inscription ; environnement d'essai disponible |
| **John Deere** Operations Center | absent des sources | Parcelles, travaux et machines | [V] portail `developer.deere.com` ouvert, contenu chargé par script | [S] OAuth 2.0 | non compté | Compte ; description à obtenir |
| **CLAAS connect**, **CNH** (Case IH, New Holland), **Trimble** | absent des sources | Mêmes données, autres marques | [V] portails ouverts | [S] OAuth 2.0 | non compté | Accès partenaire |
| **Leaf Agriculture** | absent des sources | Un seul accès à John Deere, CLAAS, CNH, Trimble… | [V] OpenAPI `docs.withleaf.io/openapi.yaml` ; webhooks signés HMAC-SHA256 | [V] Bearer, OAuth 2.0 | 258 op. | Service payant étranger ; à comparer aux accès directs |
| **farmOS** | absent des sources | Gestion d'exploitation, libre | [V] `farmos.org/development/api/` (JSON:API) | [V] OAuth 2.0 | non compté | Usage français faible [S] ; adresse saisie |
| **Open-Meteo** | absent des sources | Prévisions, dont modèles de Météo-France ; utile aussi au BTP | [V] `open-meteo.com/en/docs/meteofrance-api` | [V] aucune | ~10 op. [S] | Description à écrire ; conditions d'usage commercial à vérifier |
| **OpenWeather** | 5/7 (AB MK n8n NG PD) | Météo la plus reprise par les projets ouverts | [V] `openweathermap.org/api` | [S] clé dans l'adresse | non compté | Description à écrire |
| **Sentinelle phyto (Amacunia)** | absent des sources | Produits phytosanitaires autorisés | [V] `phyto.amacunia.fr/openapi.json` | [V] aucune | 4 op. | Acteur privé : préférer le fichier E-Phy de l'Anses, lu par data.gouv.fr tabulaire |
| **Enseignement agricole**, **ZABAL** | absent des sources | Données publiques agricoles | [V] portails Opendatasoft | [V] aucune | même modèle que nos portails livrés | Rien ; intérêt limité |

Données publiques lues par **data.gouv.fr tabulaire** (tableau de l'automobile, §10) : E-Phy (produits phytosanitaires), surfaces et cheptels bio.

### Accès à demander

| Éditeur | Demande, en une phrase | Constat |
|---|---|---|
| **Isagri** | Partenariat pour mettre en production, une seule demande pour toute la gamme et pour Sencrop | Parcours décrit : tester, acter le partenariat, passer en production [V] |
| **MesParcelles** (Chambres d'agriculture) | Accès à une API ou à un export automatique des parcelles et interventions | Aucune documentation publique trouvée |
| **SMAG** (Farmer) | Documentation de l'API | Une adresse d'API répond [V], pas de documentation |
| **Process2Wine**, **Vintrace** | API de cave et de vigne | Rien de public trouvé |
| **MyEasyFarm**, **Karnott** | Documentation de l'API | Karnott : l'API répond, documentation introuvable |
| **Arvalis** | Ouverture du catalogue de `portail-api.arvalis.fr` | Portail ouvert, liste non visible sans compte |
| **MSA** | Habilitation | API réservée aux administrations habilitées |

Sans documentation publique trouvée : Javelot, Aptimiz, Samsys, Hygo, xFarm, Cropwise, Lely, DeLaval, Medria, Cagette.net, Socleo, Agdatahub, Idele. RNM et Agreste : sites publics, aucune API trouvée. API « IFT » du ministère : annoncée, adresse en erreur 404.

### Ordre proposé
1. Sans attendre personne : Weenat, Sencrop, Baqio, Agence Bio, Hub'Eau.
2. Demande à Isagri tout de suite : c'est l'accès qui compte le plus.
3. Vente directe : Open Food Network. Logiciel libre : Ekylibre.
4. Machines : agrirouter et John Deere, puis CLAAS et CNH ; Leaf seulement si les accès directs échouent.
5. Météo générale : Météo-France quand le compte existe ; Open-Meteo sinon.

## 4. B — Industries extractives (mines, carrières)

- **Livrés utiles** : le socle ; api_carto, geoplateforme (cartes), chorus_pro.
- **Planifiés** : GMAO et transport des lots P6.
- **Manquants** : **Camino**, le cadastre minier de l'État, a une API ouverte (fiche data.gouv.fr lue [V], documentation non relevée) ; à faire seulement sur demande. Aucun logiciel de carrière avec documentation publique trouvé.
- **Réponse** : pas de lot propre. C'est un très petit nombre d'entreprises ; elles se servent du socle, de l'industrie (§5) et du transport (§11).

## 5. C — Industrie

**Métiers** : fabrication, mécanique, agroalimentaire, textile, bois, boulangerie industrielle, imprimerie, maintenance d'atelier.

- **Livrés utiles** : le socle, sendcloud, boxtal, data_ademe (Base Carbone).
- **Planifiés** : Odoo et Dolibarr (P1, avec leurs modules de fabrication), Business Central (P24), Akeneo (P23).

| Service | Présence | Métier, usage en France | Source technique | Authentification | Taille | Ce qui bloque | Rang |
|---|---|---|---|---|---|---|---|
| **MaintainX** | PD | Maintenance (GMAO) ; aucun chiffre trouvé pour la France | [V] OpenAPI publique | [S] Bearer | 196 op. | Rien | U |
| **Katana** | AP AB | Fabrication PME, vente en ligne ; aucun chiffre trouvé | [V] `developer.katanamrp.com/llms.txt` | [S] Bearer | ~310 pages | Description à réunir depuis les pages | U |
| **MRPeasy** | 0/5 | Fabrication, petites séries ; aucun chiffre trouvé | [V] `mrpeasy.readme.io/llms.txt` | [S] clé et secret | ~130 pages | Description à réunir | U |
| **Fiix** | NG | Maintenance ; aucun chiffre trouvé | [V] documentation ouverte | à relever | à compter | Description à écrire | U |
| **Ecobalyse** | 0/5 | Affichage environnemental, textile et alimentaire (service de l'État) | [V] `ecobalyse.beta.gouv.fr/api` | [S] jeton pour le détail | 19 op. | Rien | U |

**Imprimerie et impression à la demande**

| Service | Présence | Métier, usage en France | Source technique | Authentification | Taille | Ce qui bloque | Rang |
|---|---|---|---|---|---|---|---|
| **Prodigi** | 0/5 | Impression à la demande ; aucun chiffre trouvé | [V] `prodigi.com/print-api/docs/openapi.yml` | clé `X-API-Key` | 103 op. | Rien | U |
| **Printful** | PD NG | Impression et textile à la demande, liée aux boutiques en ligne ; aucun chiffre trouvé | [V] `developers.printful.com/docs/` (v1 et v2 en essai) | [S] Bearer | à compter | Choisir la version | U |

| Accès à demander | Métier, usage | Constat |
|---|---|---|
| **Sylob, Silog** (groupe Forterro) | ERP et GPAO des PME industrielles françaises ; aucun chiffre trouvé | [V] sites ouverts, aucune documentation d'API publique |
| Clipper, VIF | GPAO mécanique ; ERP agroalimentaire | Injoignables d'ici |
| Mobility Work, DimoMaint, Carl | GMAO françaises | [V] sites ouverts, pas de documentation publique |
| Realisaprint, Exaprint | Imprimeurs en ligne pour revendeurs | Page `/api/` de Realisaprint vide ; Exaprint en erreur |

- **Logiciels libres du métier** : Odoo, Dolibarr et ERPNext (fabrication), openMAINT (maintenance), InvenTree (stock de pièces). Commencer par Dolibarr et Odoo, déjà en P1.
- **Ordre** : Odoo et Dolibarr → demande à Forterro → MaintainX → Katana. **Constat franc** : la GPAO française est presque entièrement fermée.

## 6. D — Énergie

**Métiers** : fournisseurs, courtiers, installateurs solaires, bornes de recharge, suivi de consommation des bâtiments.

- **Livrés utiles** : data_ademe (DPE, RGE, Base Carbone), data_economie (prix des carburants [V]).

| Service | Présence | Métier, usage en France | Source technique | Authentification | Taille | Ce qui bloque | Rang |
|---|---|---|---|---|---|---|---|
| **Netatmo** | PD | Chauffage, mesure, domotique ; aucun chiffre trouvé | [V] documentation ouverte | [S] OAuth 2.0 | à compter | Description à écrire | U |
| **Impact CO2** (ADEME) | 0/5 | Bilan carbone simple | [V] `impactco2.fr/doc/api` ; fichier de description non atteint | [S] clé facultative | à compter | Adresse du fichier à relever | U |
| **Climatiq** | 0/5 | Calcul d'émissions ; aucun chiffre trouvé | [V] documentation ouverte | [S] Bearer | à compter | Description à écrire | U |
| **Open Charge Map** | 0/5 | Bornes de recharge | [V] documentation ouverte | [S] clé | à compter | Rien de connu | U |

| Accès à demander | Métier, usage | Constat |
|---|---|---|
| **Enedis Data Connect** (Linky) | Consommation et production électriques des clients, avec leur accord. Gestionnaire du réseau pour l'essentiel du pays [S] | [V] <https://datahub-enedis.fr/services-api/data-connect/> ; contrat à signer. L'éditeur annonce une nouvelle version 2026, déjà en bac à sable |
| **GRDF ADICT** (Gazpar) | Même usage pour le gaz | [V] <https://sites.grdf.fr/web/portail-api-grdf-adict> ; souscription |
| **RTE** | Signaux Ecowatt et Tempo, production nationale | [V] <https://data.rte-france.com> ; compte gratuit |

- **Données publiques** : ODRÉ, Agence ORE, open data d'Enedis (par les deux connecteurs génériques du §2), carte des réseaux de chaleur France Chaleur Urbaine (4 op.).
- **Logiciels libres** : Home Assistant ; ThingsBoard pour les capteurs (description de 872 op. [V], à restreindre).
- **Ordre** : demander Enedis, GRDF et RTE tout de suite (délai) → génériques → Netatmo.

## 7. E — Eau, déchets, dépollution

**Métiers** : collecte, recyclage, désamiantage, assainissement, curage.

- **Livrés utiles** : data_ademe (données SINOE sur les déchets [V]).

| Service | Présence | Métier, usage en France | Source technique | Authentification | Taille | Ce qui bloque | Rang |
|---|---|---|---|---|---|---|---|
| **Trackdéchets** (État) | 0/5 | Bordereaux de déchets dangereux et amiante : passage obligé de la profession [S] | [V] `developers.trackdechets.beta.gouv.fr` ; GraphQL sur `api.trackdechets.beta.gouv.fr` | jeton du compte (Bearer [S]) | à compter par introspection | Inscription du client sur Trackdéchets. Écritures sensibles | I |
| **Hub'Eau** | 0/5 | Qualité et niveau de l'eau ; 13 API | [V] descriptions ouvertes de l'hydrométrie (15 op.) et de l'eau potable (4 op.) | aucune | ~100 op. en tout [S] | Rien | U |
| **VigiEau** | 0/5 | Restrictions d'eau par adresse ; utile aussi aux paysagistes, golfs, collectivités | [V] `api.vigieau.gouv.fr/swagger-json` | aucune | 11 op. | Rien | U |

- **Accès à demander** : SI-Amiante (repérages et plans de retrait), 14 op., accès restreint [V].
- **Ordre** : **Trackdéchets d'abord** : usage obligatoire pour les déchets dangereux [S], API d'État documentée, absente des cinq projets ouverts.

## 8. F — Construction

**Métiers** : gros œuvre, artisans, plombiers, électriciens, diagnostiqueurs, promoteurs.

- **Livrés** : procore, bdnb, rnb, data_ademe (RGE, DPE), geoplateforme, api_carto.
- **Planifiés** : Kizeo Forms, Yuman, Synchroteam (P6).
- **Déjà dans les accès à demander** : PlanRadar, Finalcad, Archireport, Praxedo, Extrabat, Batappli, Obat, Tolteck, Graneet.

| Service | Présence | Métier, usage en France | Source technique | Authentification | Taille | Ce qui bloque | Rang |
|---|---|---|---|---|---|---|---|
| **Autodesk Platform Services** (Construction Cloud, BIM) | PD NG | Bureaux d'études, architectes, grands chantiers ; aucun chiffre trouvé | [V] dépôt public `aps-sdk-openapi`, un fichier par service | OAuth 2.0 | grand ; périmètre à fixer | Envoi de maquettes : hors format (A2) | I |
| **BIMData** | 0/5 | Maquettes numériques, éditeur français ; aucun chiffre trouvé | [V] `api.bimdata.io/doc` | [S] OAuth 2.0 ou clé | à compter | Rien de connu | U |

| Accès à demander | Métier, usage | Constat |
|---|---|---|
| **Organilog** | Interventions, artisans, maintenance ; plus de 1 800 entreprises (éditeur) | [V] page « API Web Service » <https://fr.organilog.com/api-web-service/>, sans référence technique détaillée |
| Liciel | Diagnostic immobilier | [V] site ouvert, pas de documentation publique |

- **Données publiques** : Géorisques (risques par adresse, en maintenance le 25/12/2026 : à revoir), Sitadel (déjà reporté).
- **Ordre** : P6 → accès Batappli, Obat, Organilog → Autodesk.

## 9. G — Commerce

**Métiers** : boutique de quartier, boulangerie, fleuriste, opticien (§23), pharmacie (§23), grande distribution, grossiste, vente en ligne.

- **Livrés** : woocommerce, shopify, ankorstore, stripe, sumup, alma, sendcloud, boxtal, klaviyo, brevo, algolia.
- **Planifiés** : PrestaShop, Magento (P1), Square (P3), Lightspeed (P10), Lengow, eBay, Back Market (P11), avis clients (P13), Akeneo, Amazon, Etsy, Wix (P23).
- **Déjà dans les accès à demander** : Hiboutik, Cashpad, Mirakl, Cdiscount, leboncoin, ManoMano.

**Caisse, stock, fidélité**

| Service | Présence | Métier, usage en France | Source technique | Authentification | Taille | Ce qui bloque | Rang |
|---|---|---|---|---|---|---|---|
| **Loyverse** (cité en deuxième vague) | PD NG | Caisse gratuite des petits commerces ; aucun chiffre français trouvé | [V] `developer.loyverse.com/docs/` (Redoc : description extractible) | [S] Bearer ou OAuth 2.0 | à compter | Rien | I |
| **Zettle** (PayPal) | 0/5 | Encaissement mobile ; aucun chiffre trouvé | [V] documentation ouverte | [S] OAuth 2.0 | à compter | Description à réunir | U |
| **Smile.io** | 0/5 | Fidélité, boutiques en ligne ; aucun chiffre trouvé | [V] `dev.smile.io/llms.txt` | [S] Bearer | ~160 pages, guides compris | Description à réunir | U |
| **LoyaltyLion** | PD NG | Fidélité, boutiques en ligne ; aucun chiffre trouvé | [V] OpenAPI publique | à relever | 36 op. | Rien | U |
| **Yotpo** | PD AB NG | Avis et fidélité ; aucun chiffre trouvé | [V] `docs.yotpo.com/llms.txt` | [S] clé et jeton | ~270 pages | Plusieurs API sous un nom : périmètre à fixer | U |

**Places de marché et flux produits**

| Service | Présence | Métier, usage en France | Source technique | Authentification | Taille | Ce qui bloque | Rang |
|---|---|---|---|---|---|---|---|
| **BeezUP** | 0/5 | Diffusion des produits sur les places de marché, éditeur français ; aucun chiffre trouvé | [V] `api-docs.beezup.com/swagger.json` (Swagger 2.0) | clé `Ocp-Apim-Subscription-Key` | 259 op. | Rien | I |
| **Octopia / Cdiscount** | 0/5 | Place de marché française ; déjà dans les accès à demander | [V] **nouveau** : référence publique `developer.octopia-io.net/api-reference/` | [S] OAuth 2.0 | à compter | On peut écrire ; compte vendeur pour essayer | I |
| **Channable** | PD | Flux produits ; aucun chiffre trouvé | [V] `api.channable.com/v1/openapi` | à relever | 25 op. | Rien | U |
| **Zalando** | 0/5 | Mode ; aucun chiffre trouvé | [V] `developers.merchants.zalando.com`, un fichier OpenAPI par API | [S] OAuth 2.0 | à compter | Compte marchand | U |
| **Vinted Pro** (cité en deuxième vague) | 0/5 | Seconde main professionnelle ; aucun chiffre trouvé | [V] `pro-docs.svc.vinted.com` (HTML et Postman) | à relever, signature possible (A8) | à compter | Conversion Postman (A9) | U |

**Alimentation et données produits**

| Service | Présence | Métier, usage en France | Source technique | Authentification | Taille | Ce qui bloque | Rang |
|---|---|---|---|---|---|---|---|
| **Open Food Facts** et **Open Prices** | 0/5 | Fiches produits par code-barres : épicerie, grande distribution, restauration | [V] descriptions publiques | aucune en lecture | 13 + 61 op. | Rien | U |

| Accès à demander | Métier, usage | Constat |
|---|---|---|
| **Fastmag, Openbravo** (Orisha) | Caisse et stock des chaînes de mode et de magasins ; aucun chiffre trouvé | [V] page `fastmag.fr/api` vide |
| **Crisalid, Synapsy** | Caisses de boulangerie. Synapsy : plus de 2 500 commerçants (éditeur, vu en recherche [S]) | Aucune documentation publique trouvée |
| Tactill, Clyo, Popina | Caisses françaises | Refus (403) ou injoignables |
| Splio | Fidélité et marketing des enseignes | [V] espace développeur lisible seulement dans un navigateur |
| Agena3000, GS1 France | Fiches produits de la grande distribution | [V] sites ouverts, pas de documentation publique |
| Interflora, Florajet | Commandes des fleuristes | [V] sites ouverts, aucune API publique vue |

- **Données publiques** : RappelConso (rappels de produits) et prix des carburants sont **déjà accessibles** avec notre connecteur `data_economie` [V, 19 554 rappels]. À montrer aux clients, sans rien écrire.
- **Boulangerie et fleuriste** : aucun logiciel propre au métier avec une API publique. La réponse est : caisse (Loyverse, SumUp, Square, Lightspeed), livraison (§13) et socle.
- **Ordre** : P1 PrestaShop → P3 et P10 (caisses) → BeezUP → Octopia → Loyverse → fidélité.

## 10. G — Commerce et réparation automobiles

### Usage en France

| Logiciel ou source | Chiffre | Nature |
|---|---|---|
| GTA Pro (Infopro Digital Automotive, marque ETAI) | plus de 5 000 garages équipés | Chiffre éditeur, repris par un comparatif [V] |
| Nextlane (ex-Imaweb) | plus de 10 000 concessions, 11 marchés d'Europe | Chiffre éditeur, repris par un comparatif [V] ; aucun détail pour la France |
| CileaMastercar | 1 200 utilisateurs par jour, 500 garages | Chiffre éditeur [V] ; la même page dit aussi « 50 garages » : à prendre avec réserve |
| DARVA (échanges assureurs, experts, réparateurs) | environ 13 000 entreprises dont 9 000 carrossiers, près de 6 millions de dossiers par an | auto-infos.fr [S] : article vu dans la recherche, page bloquée à l'ouverture |
| Fleetee (location) | « plus de 500 loueurs » (accueil), « plus de 200 » (page API) | Chiffres éditeur [V], contradictoires |
| Fiducial (Vulcain, V-Mobility), EBP, Solware, ETAI | cités comme acteurs principaux d'un marché très morcelé, sans part de marché | Rapport de l'ANFA [S] : vu dans la recherche |
| Planet VO², Spider VO, Webfleet, Geotab, Keyloop | aucun chiffre pour la France trouvé | — |

### Déjà livrés ou déjà prévus qui servent ce secteur

| Besoin | Livré | Prévu |
|---|---|---|
| Clients, devis, factures, comptabilité | `axonaut`, `sellsy`, `abby`, `evoliz`, `pennylane`, `inqom`, `chorus_pro` | Dolibarr, Odoo, Sage, VosFactures |
| Paiement en plusieurs fois, encaissement | `alma`, `sumup`, `stripe`, `qonto`, `fintecture` | PayPlug, Stancer, GoCardless |
| Rendez-vous, rappels, téléphone | `google`, `microsoft`, `calendly`, `ringover`, `whatsapp`, `brevo` | smsmode, Aircall |
| Signature du bon de commande ou du contrat de location | `yousign` | Universign, Docusign, Goodflag |
| Prix des carburants, rappels de produits, centres de contrôle technique et leurs prix | `data_economie` (jeux lus par leur identifiant) | — |
| Consommation et CO₂ des véhicules neufs (jeu `ademe-car-labelling`, confirmé [V]) | `data_ademe` (jeu lu par son identifiant) | — |
| Avis clients, suivi de flotte, terrain | — | Partoo, Avis Vérifiés, Trustpilot, Samsara, Kizeo Forms, Mapotempo |

**Rien à coder pour les données de l'État déjà couvertes** : il suffit de fournir les identifiants des jeux dans les modèles d'automatisation.

### L'indispensable

| Service | Présence, rang Zapier | Secteur, pourquoi | Source technique | Authentification | Taille | Ce qui bloque |
|---|---|---|---|---|---|---|
| **Leboncoin Auto (ex-API Argus)** | absent des sources | Cote, valeur résiduelle, fiche technique et identification par plaque : besoin commun du garage, du vendeur d'occasion, du loueur et de l'assureur | [V] `developer.leboncoin.auto` : collection Postman publiée, avec une description YAML de la valeur résiduelle | [V] demande de jeton `POST api.leboncoin.auto/oauth/token` | 282 requêtes, dont 138 en double anglais et beaucoup d'exemples : nettement moins d'opérations réelles | Contrat annuel, accès donnés par le service commercial [V] ; collection à convertir (A9). Distinct de l'API d'annonces leboncoin, déjà en liste |
| **Fleetee** | absent des sources | Location de véhicules, éditeur français : réservations, flotte, clients, factures, paiements | [V] OpenAPI v3 `app.fleetee.io/docs/api/v3/spec.yaml` (3.1) et v1 `…/docs/api/spec.yaml` | [V] deux en-têtes : `x-api-key` et `secret-key` (clé composée, déjà gérée) | 136 op. (v3), 44 (v1) | Rien pour écrire ; compte client et clé de test pour l'essai réel |
| **transport.data.gouv.fr** | absent des sources | Bornes de recharge et jeux de mobilité | [V] OpenAPI `transport.data.gouv.fr/api/openapi` | [V] aucune | 11 op. | Rien |
| **data.gouv.fr, API tabulaire** | absent des sources | Interroge tout fichier CSV publié sur data.gouv.fr : immatriculations, accidents, bornes… **Sert tous les secteurs** | [V] Swagger `tabular-api.data.gouv.fr/api/doc/swagger.json` | [V] aucune | 8 op. | Rien ; l'identifiant du fichier est à fournir |
| **Trackdéchets** (ministère de la Transition écologique) | absent des sources | Bordereaux de déchets dangereux : garages, carrossiers, casses, mais aussi **BTP** (amiante) et agriculture | [V] `developers.trackdechets.beta.gouv.fr`, API GraphQL ; un environnement d'essai est annoncé | [V] guide OAuth 2.0 ; [S] jeton personnel | non compté | Schéma à obtenir (génération GraphQL déjà disponible chez nous) |

### L'utile

| Service | Présence, rang Zapier | Secteur, pourquoi | Source technique | Authentification | Taille | Ce qui bloque |
|---|---|---|---|---|---|---|
| **apiplaqueimmatriculation.com** | absent des sources | Véhicule par plaque ou par numéro de série ; moins cher que l'Argus (dès 39 €/mois, éditeur) | [V] OpenAPI chez SwaggerHub (`APIPLAQUE/apiplaqueimmatriculation.com/1.0.0`) | non déclarée dans le fichier | 2 op. | Abonnement ; origine des données à vérifier |
| **immatriculationapi.com** | absent des sources | Même besoin, à la consultation (0,20 €) | [V] page de documentation, SOAP/XML et page REST | [S] nom d'utilisateur | ~1 op. pour la France | XML (A6), sauf si la page REST suffit |
| **Keyloop** | absent des sources | Logiciel de concession (groupes et marques premium) | [V] `developer.keyloop.io`, portail public : clients, commandes, stock, paiements | [S] OAuth 2.0 | non compté | Accès à demander ; descriptions du portail à lire |
| **AutoScout24** | absent des sources | Dépôt d'annonces ; 40 000 concessionnaires dans 7 pays (éditeur) | [V] `listing-creation.api.autoscout24.com/docs` (Markdown) | [V] Basic | non compté | Description à écrire ; compte de fournisseur de données |
| **mobile.de** | absent des sources | Annonces d'occasion vers l'Allemagne | [V] OpenAPI `services.mobile.de/seller-api/openapi.json` | [V] Basic | 49 op. | Compte vendeur ; usage français non mesuré |
| **Webfleet** (Bridgestone) | absent des sources | Suivi de flotte, présent en France | [V] PDF « WEBFLEET.connect 1.57.0 » et `developers.webfleet.com` | [V] compte, utilisateur, mot de passe et clé d'API, en paramètres | non compté | Description à écrire ; toutes les données passent par une seule adresse avec `action=` ; CSV par défaut, JSON avec `outputformat=json` [V] ; secrets dans les paramètres : point de sécurité à traiter |
| **Geotab** | absent des sources | Suivi de flotte, page française | [V] `developers.geotab.com/myGeotab/apiReference/methods` | [S] appel de connexion puis identifiant de session | non compté | JSON-RPC, description à écrire |
| **Fleetio** | 2/7 (AB NG) | Gestion et entretien de flotte | [V] OpenAPI `developer.fleetio.com/schemas/2025-05-05.yaml` | [V] deux en-têtes : `Authorization: Token …` et `Account-Token` | 318 op. | Usage français non mesuré |
| **Smartcar** | absent des sources | Kilométrage, batterie, position des voitures connectées, plusieurs marques | [V] `smartcar.com/docs/specs/full-vehicle.yaml`, `management.yaml`, `auth.yaml` | [V] OAuth 2.0 | 116 + 9 + 1 op. | Consentement du conducteur ; couverture en France à vérifier |
| **HQ Rental Software** | absent des sources | Location, international | [V] `api-docs.hqrentalsoftware.com/llms.txt` | non relevée | 222 pages (opérations et schémas) | Pages à réunir ; après Fleetee |
| **High Mobility**, **Enode** | absent des sources | Autres accès aux véhicules connectés et à la recharge | [V] documentations ouvertes | non relevée | non compté | Choisir un seul agrégateur : Smartcar d'abord |

### Accès à demander

| Éditeur | Demande, en une phrase | Constat |
|---|---|---|
| **Leboncoin Auto (Argus)** | Contrat annuel et compte de test pour la cote, la valeur résiduelle et l'identification par plaque | Documentation publique, accès par le service commercial [V] |
| **Fiducial** (Vulcain, V-Mobility) | Existe-t-il une API pour lire clients, véhicules, ordres de réparation et factures ? | Interfaces annoncées (DARVA, immatriculation), aucune documentation publique trouvée |
| **Solware** (winmotor, winmotor cloud) | Même demande | Idem |
| **Infopro Digital Automotive** (GTA Pro, Atelio, ETAI) | API du logiciel de garage et du chiffrage, conditions de licence des données | Sites ouverts [V], aucune documentation publique |
| **DARVA** (Sinapps) | Conditions d'homologation d'un logiciel pour les dossiers de carrosserie et de bris de glace | Homologation obligatoire [S] ; sert aussi l'assurance |
| **bee2link** (Planet VO²) | Accès au catalogue d'API | « Plus de 400 éditeurs connectés » et catalogue annoncés [V], documentation non publique |
| **Nextlane** | Programme partenaire et documentation | Plateforme dite ouverte [V], inscription nécessaire |
| **Spider VO** | API de stock et d'annonces | Site ouvert [V], rien trouvé |
| **TecAlliance** (TecDoc) | Accès au catalogue de pièces | Service web visible [V], licence nécessaire |
| **ANTS / SIV** (cartes grises) | Conditions pour un logiciel : habilitation, certificat, prestataire possible | Aucune API publique ; accès du professionnel habilité par certificat [S] |

Sans documentation publique trouvée, à ne traiter que si un client le demande : Gest'Garage, Embray, Garage Connect, AutoProGestion, Garage Studio, Vroomly, CileaMastercar, Cardiff VO, AutoCerfa, AAA Data, Autorigin, Eplaque, Cartegrise.com, Sidexa, Autossimo, Opisto, idGarages, FidCar, MotorK, La Centrale, autobiz, GAC Software, Optimum Automotive, Ocean (Orange), Echoes, Fleeti, Michelin Connected Fleet, Quartix, Lexio. HistoVec : site public, aucune API. Le service « immatriculation » d'API Particulier est réservé aux administrations habilitées [V]. Getaround : l'API des propriétaires semble arrêtée [S].

### Ordre proposé
1. Sans attendre personne : data.gouv.fr tabulaire, transport.data.gouv.fr, Fleetee, Trackdéchets.
2. Dès l'accès obtenu : Leboncoin Auto. Demandes à envoyer en même temps : Fiducial, Solware, Infopro (GTA Pro), DARVA.
3. Annonces : AutoScout24, mobile.de. Plaques à bas prix : apiplaqueimmatriculation.com.
4. Flottes : Webfleet, Geotab, puis Smartcar et Fleetio.
5. Concessions : Keyloop, bee2link, Nextlane.

## 11. H — Transport, logistique, livraison

**Métiers** : transporteurs, taxis et VTC, coursiers, entrepôts, commissionnaires, transport de voyageurs.

- **Livrés** : sendcloud, boxtal, data_laposte, geoplateforme.
- **Planifiés** : Dashdoc, Mapotempo, Samsara (P6), Colissimo, Shippo, UPS (P11). Mondial Relay et Chronopost attendent l'ajout A6.

| Service | Présence | Métier, usage en France | Source technique | Authentification | Taille | Ce qui bloque | Rang |
|---|---|---|---|---|---|---|---|
| **transport.data.gouv.fr** | 0/5 | Horaires, arrêts, bornes : point d'accès national | [V] `transport.data.gouv.fr/api/openapi` | aucune | 11 op. | Rien | U |
| **Navitia** | 0/5 | Itinéraires en transports publics, éditeur français ; aucun chiffre trouvé | [V] `api.navitia.io/v1/schema` (Swagger 2.0) | Basic | 269 op. | Beaucoup de variantes d'une même route : périmètre à fixer | U |
| **Shiptify** | 0/5 | Gestion du transport des chargeurs, éditeur français ; aucun chiffre trouvé | [V] `docs.shiptify.com/llms.txt` | à relever | ~75 pages | Description à réunir | U |
| **Stuart** | 0/5 | Livraison du dernier kilomètre en ville ; aucun chiffre trouvé | [V] `api-docs.stuart.com/openapi.yaml` | OAuth 2.0 | 22 op. | Rien | I |
| **Upply** | 0/5 | Prix du fret, éditeur français ; aucun chiffre trouvé | [V] `developers.upply.com/llms.txt` | [S] OAuth 2.0 | ~55 pages | Description à réunir | U |
| **Onfleet** | n8n AP PD AB | Tournées de livraison ; aucun chiffre trouvé pour la France | [V] `docs.onfleet.com/llms.txt` | [S] clé en Basic | ~70 pages | Description à réunir | U |
| **Linnworks** | AB | Stock et commandes multicanal ; aucun chiffre trouvé | [V] `apidocs.linnworks.net/llms.txt` | [S] jeton de session | ~650 pages | Volume : périmètre à fixer | U |
| **Geotab** | 0/5 | Suivi de flotte ; aucun chiffre trouvé | [V] documentation ouverte | [S] session | à compter | Appels à une seule adresse (style RPC) : description à écrire | U |
| **Traccar** (libre) | 0/5 | Suivi GPS de véhicules, installé chez le client ; aucun chiffre trouvé | [V] `traccar.org/api-reference/openapi.yaml` | Basic ou Bearer | 131 op. | Rien | U |

| Accès à demander | Métier, usage | Constat |
|---|---|---|
| **Mobilic** (État) | Temps de travail du transport routier léger, du déménagement et du transport sanitaire | [V] API GraphQL documentée `developers.mobilic.beta.gouv.fr` ; demande : <https://datapass.api.gouv.fr/demandes/api-mobilic/nouveau>. **Indispensable au métier** |
| Shippingbo, Hardis Reflex, Akanea, Monstock | Préparation de commandes, entrepôt, transport | [V] sites ouverts, pas de documentation publique |
| AntsRoute, B2PWeb, Truckonline, Timocom | Tournées, bourse de fret, informatique embarquée | [V] pas de documentation publique ; Timocom a un portail à accès |
| Relais Colis, Colis Privé, DHL | Transporteurs | Pas de documentation, ou refus (403). Sendcloud et Boxtal les couvrent en partie |

- **Taxis et VTC** : aucun logiciel avec documentation publique trouvé. Réponse : socle, paiement, itinéraires.
- **Données publiques** : DiaLog (arrêtés de circulation, `dialog.beta.gouv.fr/api/doc` [V]).
- **Ordre** : P6 Dashdoc → demande Mobilic → P11 Colissimo → Stuart → Shiptify.

## 12. I — Hébergement et tourisme

**Métiers** : hôtels, campings, locations, offices de tourisme, agences de voyages, activités.

- **Planifiés** : Mews, Cloudbeds, Guesty, Smoobu, Beds24, Hostaway (P9).
- **Livrés utiles** : le socle seulement. **C'est le secteur le moins servi aujourd'hui avec la restauration.**

| Service | Présence | Métier, usage en France | Source technique | Authentification | Taille | Ce qui bloque | Rang |
|---|---|---|---|---|---|---|---|
| **Apaleo** | PD NG | Hôtels ; aucun chiffre trouvé pour la France | [V] un Swagger par service : inventaire (31 op.), réservation (75 op.), d'autres à compter | OAuth 2.0 | > 106 op. | Rien | I |
| **DATAtourisme** (État) | 0/5 | Lieux, fêtes, activités de toute la France : offices, hôtels, agendas | [V] `api.datatourisme.fr/v1/docs` ; adresse du fichier non relevée | [S] clé gratuite | à compter | Compte gratuit | I |
| **Apidae** | 0/5 | Base des offices de tourisme, surtout Auvergne-Rhône-Alpes et Sud [S] ; aucun chiffre trouvé | [V] `dev.apidae-tourisme.com` (HTML) | [S] clé et projet | à compter | Accès par un membre du réseau ; description à écrire | U |
| **Lodgify** | PD | Location saisonnière ; aucun chiffre trouvé | [V] `docs.lodgify.com/llms.txt` | [S] clé | ~80 pages | Description à réunir | U |
| **Hostfully** | 0/5 | Location saisonnière ; aucun chiffre trouvé | [V] `dev.hostfully.com/llms.txt` | [S] clé | ~190 pages | Description à réunir | U |
| **SiteMinder** | 0/5 | Diffusion des chambres ; aucun chiffre trouvé | [V] `developer.siteminder.com/llms.txt` | à relever | ~65 pages | Plusieurs API, dont certaines en XML (A6) [S] | U |
| **Bókun** | PD | Activités et visites ; aucun chiffre trouvé | [V] `api-docs.bokun.dev/rest-v1` | [S] signature propre de chaque requête | à compter | Ajout A8 à confirmer | U |
| **Duffel** | 0/5 | Billets d'avion, agences de voyages ; aucun chiffre trouvé | [V] documentation ouverte | [S] Bearer | à compter | Description à écrire | U |

| Accès à demander | Métier, usage | Constat |
|---|---|---|
| **Booking.com** (connectivité), **Airbnb**, **Expedia** | Première source de réservations [S] | [V] documentations publiques, mais usage réservé aux partenaires agréés. À passer par Apaleo, Mews ou Smoobu en attendant |
| **D-Edge, Amenitiz, Medialog, Thaïs PMS, Septeo Hospitality** | Logiciels d'hôtel français ; aucun chiffre trouvé | [V] sites ouverts, pas de documentation publique |
| **eSeason, Inaxel, Secureholiday (Ctoutvert)** | **Campings** ; aucun chiffre trouvé | [V] sites ouverts, pas de documentation ; aucun service de camping n'a pu être vérifié |
| Oracle OPERA Cloud | Hôtels de chaîne | [V] fichiers de description publics sur le dépôt d'Oracle ; environnement chez le client |
| Elloha, Guidap, Addock, Alliance Réseaux | Activités et offices français | [V] pas de documentation publique |

- **Données publiques** : classement des hébergements d'Atout France ([V] site ouvert, connexion demandée), OpenAgenda (§25).
- **Logiciels libres** : QloApps (hôtel, bâti sur PrestaShop).
- **Ordre** : P9 → Apaleo → DATAtourisme → demandes camping.

## 13. I — Restauration

**Métiers** : restaurants, cafés, restauration rapide, cantines, traiteurs, cuisines de livraison.

- **Planifiés** : Lightspeed Restaurant, Innovorder, HubRise, TheFork (P10).
- **Déjà dans les accès à demander** : Zelty, Zenchef, L'Addition (12 000 clients selon un comparatif tiers [S]), Cashpad.

| Service | Présence | Métier, usage en France | Source technique | Authentification | Taille | Ce qui bloque | Rang |
|---|---|---|---|---|---|---|---|
| **Koust** | 0/5 | Stock, recettes, achats ; éditeur français, plus de 1 000 clients (éditeur), 40 partenaires dont des caisses | [V] `koustapp.com/ords/rest/docs/index.html` | à relever | à compter | Rien de connu | I |
| **Deliverect** | 0/5 | Réunit les commandes de livraison vers la caisse ; aucun chiffre trouvé | [V] `developers.deliverect.com/llms.txt` | [S] OAuth 2.0 | ~90 pages, guides compris | Compte partenaire pour essayer | I |
| **Deliveroo** | 0/5 | Livraison de repas ; aucun chiffre trouvé | [V] `api-docs.deliveroo.com` | [S] OAuth 2.0 | à compter | Agrément du restaurant ou du partenaire | I |
| **Resos** | 0/5 | Réservation de tables ; aucun chiffre trouvé pour la France | [V] `resos.com/openapi.json` | Basic | 111 op. | Rien | U |
| **SevenRooms** | 0/5 | Réservation, groupes haut de gamme ; aucun chiffre trouvé | [V] documentation ouverte | à relever | à compter | Accès par contrat [S] | U |
| **Otter** | 0/5 | Commandes de livraison ; aucun chiffre trouvé | [V] `docs-connect.tryotter.com/llms.txt` | [S] OAuth 2.0 | ~110 pages | Application à faire valider [S] | U |
| **Flipdish** | 0/5 | Commande en ligne, bornes ; aucun chiffre trouvé | [V] `developers.flipdish.com/llms.txt` | [S] OAuth 2.0 | ~680 pages | Volume : périmètre à fixer | U |

| Accès à demander | Métier, usage | Constat |
|---|---|---|
| **Uber Eats** | Livraison de repas | Page visée absente (404) : portail partenaire à retrouver |
| **Tiller** (SumUp) | Caisse de restaurant | [V] documentation derrière connexion |
| Octopus HACCP, Traqfood, ePackPro | Hygiène. Octopus : plus de 20 000 professionnels (éditeur) | [V] sites ouverts, pas de documentation publique |
| Yokitup, Melba, Adoria, Inpulse | Achats et recettes | [V] pas de documentation publique |
| Ma Cantine (État) | Déclaration annuelle de la restauration collective | [V] page « développement et API » ; accès restreint |

- **Données publiques** : Alim'confiance (contrôles d'hygiène) par le connecteur Opendatasoft générique [V].
- **Logiciels libres** : TastyIgniter (commande et réservation).
- **Ordre** : P10 → Koust → Deliverect (un seul connecteur, plusieurs plateformes) → Deliveroo → demandes Zelty, L'Addition, Zenchef.

## 14. J — Édition, médias, production de contenu

**Métiers** : presse, radio, podcast, vidéo, musique, édition de livres, photographes.

- **Livrés** : google (YouTube et ses statistiques compris), mailchimp, brevo, webflow, figma, posthog, bitly.
- **Planifiés** : WordPress (P1), Mention, Buffer, Pinterest (P13), Canva (P20).

| Service | Présence | Métier, usage en France | Source technique | Authentification | Taille | Ce qui bloque | Rang |
|---|---|---|---|---|---|---|---|
| **Dailymotion** | 0/5 | Vidéo des médias, éditeur français ; aucun chiffre trouvé | [V] `developers.dailymotion.com/llms.txt` | [S] OAuth 2.0 | ~65 pages | Description à réunir ; envoi de vidéo hors format (A2) | I |
| **Vimeo** (cité en deuxième vague) | AP PD NG | Vidéo professionnelle ; aucun chiffre trouvé | [V] `developer.vimeo.com/api/reference` ; fichier refusé sans jeton (401) | [S] OAuth 2.0 ou jeton | à compter | Compte gratuit pour lire le fichier | U |
| **Ausha** | 0/5 | Podcast, éditeur français ; aucun chiffre trouvé | [V] `developers.ausha.co/docs/1.0/overview` | [S] Bearer | à compter | Description à écrire | U |
| **Spotify** | n8n AP PD AB NG | Musique, podcasts | [V] description OpenAPI de l'éditeur | OAuth 2.0 | 55 op. | Usage par beaucoup d'utilisateurs soumis à validation [S] | U |
| **Criteo** | AB | Publicité en ligne, éditeur français ; aucun chiffre trouvé | [V] un fichier OpenAPI par produit (marketing : 96 op.) | OAuth 2.0 | 96 op. et plus | Rien | U |
| **Meltwater** | 0/5 | Veille de presse ; aucun chiffre trouvé | [V] portail développeur ouvert | [S] clé | à compter | Contrat client | U |

| Accès à demander | Métier, usage | Constat |
|---|---|---|
| AFP | Dépêches | Refus (403) ou injoignable |
| Radio France | Grilles et podcasts publics | [V] compte ouvert, API GraphQL |
| Cision, Europresse, Onclusive, Tagaday | Relations presse, veille | [V] sites ouverts, pas de documentation publique |
| Wedia, Keepeek, Ephoto | Photothèques d'entreprise françaises | Keepeek : connexion demandée ; autres sans documentation |
| Dilicom, Electre | Commandes de livres entre libraires et éditeurs | Dilicom injoignable d'ici ; Electre non regardé |

- **Données publiques** : Gallica et catalogue de la BnF ([V] `api.bnf.fr`), TMDB (cinéma, 152 op. [V]), MusicBrainz [V].
- **Ordre** : P1 WordPress et P13 → Dailymotion → Ausha → Criteo. Meta et TikTok restent liés à l'ajout A5.

## 15. K — Télécommunications, informatique, conseil

**Métiers** : agences web, éditeurs, infogérance, conseil en systèmes.

C'est le secteur **le mieux couvert**. Livrés : github, linear, notion, scaleway, ovhcloud, infomaniak, posthog, asana, monday, freshservice. Planifiés : P5, P19, P21, P22, P24.

- **Manquants** : OpenProject et Snipe-IT, déjà au §2. Rien d'autre d'indispensable.
- **Données publiques** : fichiers de l'Arcep sur la couverture [V], par data.gouv.fr.
- **Ordre** : suivre les lots P, sans lot propre.

## 16. L — Finance (hors assurance)

**Métiers** : banques, gestion de patrimoine, courtage en crédit, recouvrement, affacturage.

- **Livrés** : qonto, bridge, swan, spendesk, fintecture, stripe, info_financiere, webstat, bodacc.
- **Planifiés** : Powens, Lemonway, HiPay, Adyen (P15).

| Service | Présence | Métier, usage en France | Source technique | Authentification | Taille | Ce qui bloque | Rang |
|---|---|---|---|---|---|---|---|
| **Creditsafe** | 0/5 | Solvabilité des clients ; aucun chiffre trouvé | [V] `doc.creditsafe.com` (description lisible) | [S] jeton par connexion | à compter | Contrat pour essayer | I |
| **Dun & Bradstreet Direct+** | 0/5 | Solvabilité internationale ; aucun chiffre trouvé | [V] documentation ouverte | [S] connexion d'application | à compter | Contrat ; description à écrire | U |

| Accès à demander | Métier, usage | Constat |
|---|---|---|
| **Harvest, Manymore, Upsideo** | Gestion de patrimoine française ; aucun chiffre trouvé | [V] sites Harvest et Upsideo ouverts, API d'Upsideo vivante sans documentation ; Manymore en erreur |
| Altares, Ellisphere | Solvabilité française | [V] pas de documentation publique |
| Orias | Vérifier l'inscription d'un courtier | [V] un service web existe sur `ws.orias.fr` ; mode d'accès non trouvé |
| Kyriba | Trésorerie des grandes entreprises | Portail en erreur (503) |

- **Données publiques** : gel des avoirs (injoignable d'ici, déjà reporté) ; GECO de l'AMF (fonds), site sans API vue.
- **Ordre** : P15 → Creditsafe → demande Harvest.

## 17. L — Assurance et courtage

### Usage en France

| Logiciel ou source | Chiffre | Nature |
|---|---|---|
| Courtiers immatriculés à l'ORIAS (2024) | 26 953 | Presse [S], pas lu à l'ORIAS |
| Modulr | plus de 2 000 courtiers abonnés, 2 millions de contrats (2022) | Chiffre éditeur |
| Lya Protect | plus de 850 cabinets, 50 agents, 8 mutuelles | Chiffre éditeur [V] |
| Assurevo | plus de 500 courtiers et conseillers inscrits | Chiffre éditeur [V] |
| Courtigo, Assur3D, Smalltox, Weenova, Netsoft | aucun chiffre trouvé | — |

### Déjà livrés ou déjà prévus qui servent ce secteur

| Besoin | Livré | Prévu |
|---|---|---|
| Identité, dirigeants, procédures collectives du client professionnel | `recherche_entreprises`, `insee_sirene`, `inpi_rne`, `bodacc` | Pappers (accès à demander) |
| Signature du devoir de conseil et du contrat | `yousign` | Universign, Docusign, Goodflag |
| Prospection, relance, téléphone | `hubspot`, `brevo`, `lemlist`, `ringover`, `whatsapp`, `calendly` | Salesforce, Aircall, noCRM, smsmode |
| Prélèvement des primes, rapprochement | `stripe`, `qonto`, `bridge`, `fintecture` | GoCardless |
| Description du bâtiment à assurer | `rnb`, `bdnb`, `geoplateforme`, `data_ademe` (DPE) | — |
| Droit | `legifrance`, `judilibre` | — |
| Lecture des pièces | — | Mindee |
| Cote du véhicule | — | Leboncoin Auto (§10) |
| Gels des avoirs | — | hôte injoignable, déjà reporté |

### L'indispensable

| Service | Présence, rang Zapier | Secteur, pourquoi | Source technique | Authentification | Taille | Ce qui bloque |
|---|---|---|---|---|---|---|
| **Courtigo** | absent des sources | Logiciel de courtage français : clients, contrats, sinistres, quittances, tâches. **Seul logiciel de courtier dont la description est publique** | [V] OpenAPI 3.1 `courtigo.fr/downloads/integrations/courtigo-openapi.json` (version 0.7.0) ; webhooks annoncés | [V] clé `X-API-Key`, ou jeton à portées selon l'opération ; quelques opérations par session de navigateur, à exclure | 226 op. | Adresse propre à chaque cabinet (saisie) ; API jeune ; nombre de clients inconnu |
| **Géorisques** (État) | absent des sources | Risques naturels et technologiques d'une adresse : assurance, immobilier, BTP | [S] API connue ; site en maintenance aux deux essais | [S] ouvert, jeton pour la version récente | non compté | À relire quand le site revient |
| **Neat** | absent des sources | Assurance vendue avec un produit (commerce, vélo, électroménager), français : tarif, souscription, sinistre | [V] `docs.neat.eu/llms.txt` | [V] compte de service échangé contre un jeton | ~40 pages d'opérations | Pages à réunir ; compte commerçant |

### L'utile

| Service | Présence, rang Zapier | Secteur, pourquoi | Source technique | Authentification | Taille | Ce qui bloque |
|---|---|---|---|---|---|---|
| **Qover** | absent des sources | Assurance intégrée, belge, présent en Europe | [V] `docs.qover.com`, collection Postman publiée ; bac à sable | [S] clé d'API ou Bearer | 14 requêtes | Contrat ; conversion (A9) |
| **Seyna** | absent des sources | Assureur français des courtiers grossistes et délégataires | [V] `developers.seyna.eu` et `docs.seyna.eu` ouverts, fichiers refusés (403) | non relevée | non compté | Accès à demander |
| **ClimaScore** | absent des sources | Risque climatique d'une adresse | [V] `climascore.fr/api/v2/openapi.json` | [V] compte | 6 op. | Passer après Géorisques |
| **data.ameli.fr** | absent des sources | Statistiques de santé de l'Assurance maladie | [V] portail Opendatasoft | [V] aucune | même modèle que nos portails livrés | Rien ; sert surtout la santé |

### Accès à demander

| Éditeur | Demande, en une phrase | Constat |
|---|---|---|
| **Modulr** | API pour lire clients, contrats et sinistres du cabinet | Le plus grand nombre de courtiers annoncé ; page API non lisible (blocage 429) |
| **Lya Protect** | API et entrée dans leur place de marché | Intégrations annoncées [V], aucune documentation |
| **Assur3D** | Documentation et clé de test | L'adresse `/api` répond « non autorisé » [V] |
| **ORIAS** | Accès au service web de vérification des intermédiaires | Page derrière connexion [V] ; aucun jeu ouvert trouvé |
| **DARVA** (Sinapps) | Homologation, demande commune avec l'automobile | Voir §10 |
| **APRIL** | Ouverture du catalogue `developers.april.fr` | Portail ouvert, liste refusée sans compte [V] |
| **Generali France** | Ouverture du catalogue `developer.generali.fr` | Portail ouvert, catalogue non visible [V] |
| **Wakam** | Compte sur `developer.wakam.com` | Portail ouvert, contenu après connexion [V] |
| **Seyna** | Accès aux descriptions | Fichiers refusés (403) [V] |
| **Assurup** | Documentation de l'API pour les professionnels | API sur contact [V] |
| **OGGO Data** | Documentation du comparateur santé | Adresse d'API ouverte, documentation introuvable [V] |

Sans documentation publique trouvée, ou site injoignable : Assurevo, Weenova, Smalltox (catalogue d'API annoncé [V]), Netsoft, MAIA, Go-Insur, Cegedim Insurance Solutions, Prima Solutions, Guidewire, Applied Epic, Alan, Acheel, Leocare, Orus, Stoïk, Hokodo, Descartes, AXA, Allianz, MAIF, almerys, Viamedis, Santéclair, LesFurets, LeLynx, Assurland, Meilleurtaux. REGAFI et REFASSU (ACPR) : sites de consultation, aucune API vue.

### Ordre proposé
1. Sans attendre personne : Courtigo ; Géorisques dès le retour du site.
2. Demandes à envoyer d'abord : Modulr, Lya Protect, ORIAS, DARVA.
3. Assurance intégrée à la vente : Neat, puis Qover.
4. Porteurs de risque et grossistes : APRIL, Seyna, Wakam, Generali, selon les réponses.

## 18. M — Immobilier

**Métiers** : agences, syndics, gestion locative, promoteurs, diagnostiqueurs, espaces de travail partagés.

- **Livrés** : bdnb, rnb, data_ademe (DPE), geoplateforme, api_carto, yousign.
- **Déjà dans les accès à demander** : Hektor (plus de 8 000 agences, éditeur), Modelo/Netty, Périclès.

| Service | Présence | Métier, usage en France | Source technique | Authentification | Taille | Ce qui bloque | Rang |
|---|---|---|---|---|---|---|---|
| **Apimo** | 0/5 | Agences : biens, contacts, demandes ; aucun chiffre trouvé. Était classé « accès à demander » | [V] **nouveau** : la page `apimo.com/api/webservice` contient une description OpenAPI 3.0.3 complète | [S] identifiant et jeton | ~52 op., 39 chemins | Compte de partenaire pour essayer ; description à extraire de la page | I |
| **Whise** | 0/5 | Agences, surtout belges [S] ; aucun chiffre trouvé | [V] `api.whise.eu/v1/swagger` | jeton dans `Authorization` | 27 op. | Compte | U |
| **DossierFacile** (État) | 0/5 | Dossier de location vérifié | [V] `partenaire.dossierfacile.logement.gouv.fr` | [S] OAuth 2.0 | ~45 pages, guides compris | Demande de partenariat | I |
| **PriceHubble** | 0/5 | Estimation ; aucun chiffre trouvé | [V] `docs.pricehubble.com` | [S] jeton par connexion | à compter | Contrat | U |
| **Matterport** | PD | Visites virtuelles ; aucun chiffre trouvé | [V] portail développeur ouvert ; GraphQL [S] | [S] jeton | à compter | Rien de connu | U |
| **Nexudus** | PD | Espaces de travail partagés ; aucun chiffre trouvé | [V] `learn.nexudus.com/llms.txt` | [S] Basic ou jeton | ~320 pages, guides compris | Description à réunir | U |
| **OfficeRnD** | 0/5 | Espaces de travail partagés ; aucun chiffre trouvé | [V] `developer.officernd.com/llms.txt` | [S] OAuth 2.0 | ~170 pages | Description à réunir | U |

| Accès à demander | Métier, usage | Constat |
|---|---|---|
| **ICS, Seiitra, Crypto (Orisha), Vilogi** | **Syndics et gestion locative** ; aucun chiffre trouvé | Pas de documentation publique ; Vilogi injoignable |
| Matera, Rentila, BailFacile | Copropriété coopérative, propriétaires bailleurs | [V] pas de documentation publique |
| SeLoger, MeilleursAgents, Immodvisor, Opinion System | Annonces, avis | Refus, ou pas de documentation ; SeLoger non sondé |
| Yanport | Annonces et marché | [V] page de documentation présente, contenu non exploité |

- **Données publiques** : ventes immobilières (DVF), registre des copropriétés [V, fichiers sur data.gouv.fr], carte des loyers, Géorisques (en maintenance).
- **Ordre** : **Apimo** → DossierFacile → demandes Hektor, Modelo et un éditeur de syndic.

## 19. N — Professions spécialisées

**Métiers** : avocats, notaires, commissaires de justice, experts-comptables, architectes, agences de publicité, laboratoires, vétérinaires, photographes.

- **Livrés** : legifrance, judilibre, bodacc, inpi_rne, pennylane, inqom, evoliz, yousign, hubspot, agorapulse.
- **Planifiés** : MyUnisoft, Sage, Chift (P4), Docusign (P14).

| Service | Présence | Métier, usage en France | Source technique | Authentification | Taille | Ce qui bloque | Rang |
|---|---|---|---|---|---|---|---|
| **Clio** | PD NG, Z157 | **Avocats** ; usage en France non établi | [V] `docs.developers.clio.com/openapi.json` | [S] OAuth 2.0 | 334 op. | Adresse par région à déclarer [S]. Anglo-saxon : à ne faire que sur demande | U |
| **Provet Cloud** | 0/5 | **Vétérinaires** ; aucun chiffre français trouvé | [V] `developers.provet.com/restapi/` | OAuth 2.0 | à compter | Adresse par clinique ; compte | U |
| **Crossref** | 0/5 | Recherche, édition scientifique | [V] `api.crossref.org/swagger-docs` | aucune | 18 op. | Rien | U |
| **HAL** | 0/5 | Publications de la recherche française | [V] `api.archives-ouvertes.fr/docs` | aucune en lecture | à compter | Description à écrire | U |

| Accès à demander | Métier, usage | Constat |
|---|---|---|
| **Secib** (Septeo), **Kleos** (Wolters Kluwer), Jarvis Legal, Diapaz | **Avocats**. Secib : plus de 7 500 cabinets [S, site tiers] ; Kleos : plus de 20 000 utilisateurs [S, éditeur] | Pas de documentation publique ; une plateforme d'API Kleos est citée, injoignable d'ici |
| **Genapi** (Septeo), **Fichorga**, Quai des Notaires, Adnov | **Notaires** ; aucun chiffre trouvé | [V] pas de documentation publique. Profession très fermée : prendre contact, sans promettre |
| Doctrine, Predictice | Recherche juridique | Pas de documentation publique, ou refus |
| RCA, Welyb, Fulll, jedeclare | Experts-comptables | [V] pas de documentation publique |
| **Vetocom, Bourgelat, Dr Veto, Vetup** | **Vétérinaires** ; Vetocom et Dr Veto cités en tête par une étude payante [S] | [V] sites de Vetup et Vetocom sans documentation |
| I-CAD | Identification des chats et des chiens | [V] site ouvert, accès réservé aux professions habilitées [S] |

- **Commissaires de justice** : aucun logiciel avec source publique trouvé. Réponse : socle, signature, legifrance.
- **Architectes** : voir §8 (Autodesk, BIMData).
- **Agences de publicité** : voir §14 et les lots P12, P13, P20.
- **Données publiques** : annuaire des avocats [V, fichier data.gouv.fr].
- **Ordre** : lots P4 et P14 → demandes Septeo (avocats **et** notaires, un seul interlocuteur) et Wolters Kluwer → vétérinaires.

## 20. O — Services administratifs et de soutien

**Métiers** : intérim, sécurité privée, propreté, paysagistes, location de matériel, agences de voyages (§12), centres d'appels, accueil.

- **Livrés** : payfit, lucca, factorial, ringover, zendesk, freshdesk, hubspot.
- **Planifiés** : Kizeo Forms, Synchroteam, Yuman (P6), Aircall (P2).

| Service | Présence | Métier, usage en France | Source technique | Authentification | Taille | Ce qui bloque | Rang |
|---|---|---|---|---|---|---|---|
| **Kisi** | AB | **Contrôle d'accès** des bâtiments ; aucun chiffre trouvé | [V] `api.kisi.io/openapi/apps.yaml` | clé dans `Authorization` | 232 op. | Ouvrir une porte à distance : écriture sensible | U |
| **Verkada** | 0/5 | Caméras, accès, alarmes ; aucun chiffre trouvé | [V] `apidocs.verkada.com/llms.txt` | [S] clé et jeton court | ~170 pages | Images et visages : exclure ces opérations | U |

| Accès à demander | Métier, usage | Constat |
|---|---|---|
| **SEKUR** | **Sécurité privée** : planning, main courante, prépaie ; plus de 1 100 agences et 120 000 agents (éditeur) [V] | [V] API ouverte **incluse dans l'abonnement**, avec webhooks : <https://sekur.fr/sekur-connect/api/>. Clé réservée au propriétaire de l'agence ; référence technique non publique. **Meilleure piste du secteur** |
| Trackforce Valiant | Sécurité privée | Refus (403) |
| **Progiclean**, Propret | **Propreté** ; aucun chiffre trouvé | [V] Progiclean : site ouvert, connexion à Silae annoncée, pas d'API publique ; Propret injoignable |
| **Pixid**, Prato, Troops, Evolia | **Intérim** ; aucun chiffre trouvé | [V] sites de Pixid et d'Evolia ouverts, pas de documentation publique ; Prato injoignable, Troops refuse (403) |
| Genetec, Milestone, Salto | Vidéosurveillance, serrures | Portails ouverts, contenu réservé ou propre à une installation locale |

- **Location de matériel** : Booqable, Rentman et Current RMS sont dans Pipedream ; documentation non vérifiée, non proposés ici.
- **Ordre** : P6 → **SEKUR** → Progiclean → Pixid. Kisi seulement sur demande.

## 21. P — Administration publique et collectivités

**Métiers** : mairies, intercommunalités, départements, écoles, établissements publics, et **toute entreprise qui leur vend**.

- **Livrés** : chorus_pro, annuaire_administration, api_geo, boamp, journal_officiel, legifrance, geoplateforme, grist.
- **Planifiés** : Nextcloud, GLPI (P19).

| Service | Présence | Métier, usage en France | Source technique | Authentification | Taille | Ce qui bloque | Rang |
|---|---|---|---|---|---|---|---|
| **Démarche Numérique** (ex-Démarches simplifiées) | 0/5 | Dossiers des usagers ; aucun chiffre relevé | [V] schéma GraphQL public et `doc.demarche.numerique.gouv.fr/api-graphql` | jeton de l'administration (Bearer [S]) | à compter | Rien : notre chaîne GraphQL convient | I |
| **RDV Service Public** | 0/5 | Rendez-vous des maisons sociales, mairies, conseillers ; aucun chiffre relevé | [V] `rdv-solidarites.fr/api-docs/v1/api.json` | [S] jeton par connexion | 34 op. | Accès à demander à l'équipe pour essayer | I |
| **Aides-territoires** | 0/5 | Aides et subventions pour les collectivités | [V] `aides-territoires.beta.gouv.fr/api/docs.jsonopenapi` | clé dans `Authorization`, jeton à échanger [S] | 23 op. | Compte gratuit | I |
| **TED** (marchés européens) | 0/5 | Appels d'offres ; complète boamp | [V] `api.ted.europa.eu/api-v3.yaml` | Bearer ; recherche ouverte [S] | 11 op. | Rien | U |
| **API Dépôt et Base Adresse** | 0/5 | Adresses communales | [V] description ouverte | jeton pour publier [S] | 36 op. | Rien | U |
| **Qomon** | 0/5 | Contacts citoyens, élus et associations, éditeur français ; aucun chiffre trouvé | [V] `developers.qomon.com/llms.txt` | [S] Bearer | ~90 pages | Opinions politiques : donnée sensible au sens du RGPD, à encadrer | U |
| **Publik** (libre) | 0/5 | Guichet en ligne des collectivités ; aucun chiffre trouvé | [V] `doc-publik.entrouvert.com/dev/` | [S] signature propre dans l'adresse (A8) | à compter | Ajout A8 à étudier | U |

| Accès à demander | Métier, usage | Constat |
|---|---|---|
| **API Entreprise** et **API Particulier** | Pièces justificatives fournies d'administration à administration | [V] 47 et 56 op. ; **réservées aux administrations et à leurs éditeurs**, par DataPass. À demander si Lyxal vend aux collectivités |
| **JVS-Mairistem**, **Arpège**, Berger-Levrault, Ciril | Logiciels de mairie. JVS : plus de 15 000 collectivités ; Arpège : plus de 1 800 villes (éditeurs) [V] | [V] pas de documentation publique |
| **Libriciel** (i-Parapheur, Pastell, S²LOW ; libres) | Parapheur, envoi des actes et des comptes | [V] sites ouverts ; documentation d'API injoignable d'ici |
| PanneauPocket, Illiwap, IntraMuros | Informer les habitants. PanneauPocket : plus de 16 000 collectivités (éditeur) [V] | Pas de documentation publique |
| Atexo, AW Solutions, Maximilien, PLACE | Plateformes d'achat public | [V] pas de documentation publique ; boamp et TED couvrent la veille |
| FranceConnect, ProConnect | Connexion des usagers et des agents | [V] documentations publiques. **Relève de la connexion (`lyxal_auth`), pas d'un connecteur** |

- **Données publiques** : comptes des collectivités (OFGL, 96 jeux) par le générique ; marchés conclus (DECP, data.gouv.fr).
- **Ordre** : Démarche Numérique → Aides-territoires (sert aussi les associations) → RDV Service Public → demande Libriciel.

## 22. Q — Enseignement et formation

**Métiers** : organismes de formation, CFA, écoles privées, collèges et lycées, écoles supérieures, formateurs indépendants, soutien scolaire.

- **Livrés** : la_bonne_alternance, livestorm, zoom, google (Classroom compris), jours_feries, yousign, helloasso.
- **Planifiés** : Digiforma, Dendreo, Edusign, 360Learning, Moodle (P7). Digiforma : plus de 5 500 organismes [S, sites tiers].

**Organismes de formation et CFA**

| Service | Présence | Métier, usage en France | Source technique | Authentification | Taille | Ce qui bloque | Rang |
|---|---|---|---|---|---|---|---|
| **Wedof** | AP | **Dossiers CPF (Mon Compte Formation), certifications, passage vers France Compétences** ; aucun chiffre trouvé | [V] `www.wedof.fr/api/doc.json` (OpenAPI 3.0) | clé `X-API-KEY` | 243 op. | Compte pour essayer | I |
| **TalentLMS** | PD NG, Z474 | Cours en ligne ; aucun chiffre trouvé pour la France | [V] document PDF de l'API | [S] clé en Basic | à compter | Description à écrire | U |
| **Rise Up** | 0/5 | Formation en entreprise, éditeur français ; aucun chiffre trouvé | [V] `docs.api.riseup.ai` (Postman) | [S] connexion d'application | à compter | Conversion Postman (A9) | U |
| **Klaxoon** | PD | Ateliers et animation, éditeur français ; aucun chiffre trouvé | [V] `developers.klaxoon.com/klaxoon/llms.txt` | [S] OAuth 2.0 | ~40 pages | Description à réunir | U |

**Écoles et enseignement supérieur**

| Service | Présence | Métier, usage en France | Source technique | Authentification | Taille | Ce qui bloque | Rang |
|---|---|---|---|---|---|---|---|
| **Canvas LMS** | PD NG | Écoles supérieures ; aucun chiffre trouvé pour la France | [V] `canvas.instructure.com/doc/api/` | [S] OAuth 2.0 ou jeton | grand, à compter | Adresse par école ; périmètre à fixer | U |
| **IdRef** | 0/5 | Bibliothèques universitaires | [V] `abes-esr.github.io/openapi/idref.yaml` | aucune | 15 op. | Rien | U |

| Accès à demander | Métier, usage | Constat |
|---|---|---|
| **OPCO — « API Convergence »** | Envoyer contrats d'apprentissage, pièces et factures aux **11 OPCO** avec une seule norme | [V] article détaillé : la documentation est hébergée par le portail commun <https://www.cfadock.fr> ; page `api.cfadock.fr` avec connexion. [S] clé par OPCO et par CFA. **Indispensable aux CFA** |
| **EDOF / Mon Compte Formation** (Caisse des Dépôts) | Dossiers CPF | **Aucune API publique officielle trouvée.** Site injoignable d'ici. Wedof est la voie documentée |
| **Ypareo** (Ymag, Septeo) | Gestion des CFA ; plus de 2 500 clients [S, page d'un partenaire] | Une clé se crée dans le logiciel [S] ; pas de documentation publique |
| **Pronote, Pronote Campus** (Index Éducation, Docaposte) | Vie scolaire ; 90 % des collèges et lycées publics (éditeur) [V] | API web de Pronote Campus citée dans la plaquette de l'éditeur [S] ; pas de référence publique. Ne pas utiliser les bibliothèques non officielles de Pronote |
| **École Directe, Charlemagne** (Aplim) | Établissements privés ; aucun chiffre trouvé | [V] pas de documentation publique |
| Catalogue des formations en apprentissage, Certif Info, QuiForme (Inter-Carif-Oref) | Offre de formation et certifications | [V] descriptions ouvertes (3 à 7 op.), accès restreint |
| Teachizy, LearnyBox, Didask, Dokeos | Vente et diffusion de cours | Pas de documentation publique ; LearnyBox répond 403 |

- **Qualiopi** : il n'existe pas d'API de certification trouvée. La **liste publique des organismes de formation**, avec leur certification, est un fichier ouvert [V, data.gouv.fr] ; de même pour les répertoires RNCP et RS [V].
- **Données publiques** : annuaire des écoles et calendrier scolaire (data.education.gouv.fr [V]), par le générique.
- **Logiciels libres** : Moodle (P7), Chamilo, Canvas LMS.
- **Écarté** : la description de Pix (497 op.) est ouverte, mais ce sont surtout des routes internes de son site.
- **Ordre** : P7 → **Wedof** → demande CFADock → génériques → Ypareo et Index Éducation.

## 23. R — Santé

**Métiers** : médecins, infirmiers, kinésithérapeutes, dentistes, pharmacies, opticiens, laboratoires, centres de santé, hôpitaux.

> **À décider avant tout connecteur** : une donnée de santé d'un patient impose un **hébergeur certifié HDS** et des habilitations (Pro Santé Connect, Ségur). Tant que ce choix n'est pas fait, ne proposer que ce qui ne touche aucun patient : annuaires, nomenclatures, agenda sans motif.

- **Livrés utiles** : le socle, calendly, acuity.
- **Déjà dans les accès à demander** : Doctolib.

| Service | Présence | Métier, usage en France | Source technique | Authentification | Taille | Ce qui bloque | Rang |
|---|---|---|---|---|---|---|---|
| **Annuaire Santé** (Agence du Numérique en Santé) | 0/5 | Tous les professionnels et établissements, numéro RPPS | [V] description OpenAPI v2 publique ; documentation FHIR | clé `ESANTE-API-KEY` | 10 op. | Compte gratuit sur `portal.api.esante.gouv.fr` | I |
| **ORPHAcode** | 0/5 | Maladies rares | [V] `api.orphacode.org/openapi.json` | [S] clé libre | 32 op. | Rien | U |
| **ÉCLAIRE** (ministère) | 0/5 | Essais cliniques | [V] `eclaire-api.sante.gouv.fr/api-json` | [S] aucune | 6 op. | Rien | U |
| **Withings** | PD | Objets connectés, éditeur français ; aucun chiffre trouvé | [V] documentation ouverte | [S] OAuth 2.0 et signature | à compter | Donnée de santé : après la décision HDS | U |

| Accès à demander | Métier, usage | Constat |
|---|---|---|
| **Pharmagest (id.)** | **Pharmacies** ; 12 000 équipées (éditeur, plusieurs pays) [V] | Pas de documentation publique |
| Winpharma, Smart Rx, Leo | Pharmacies ; aucun chiffre trouvé | Pas de documentation publique ; Smart Rx ouvre des API à des partenaires [S] |
| **Weda** (Vidal), Medistory, HelloDoc | Médecins. Weda : plus de 23 000 utilisateurs (éditeur) [V] | Pas de documentation publique, ou injoignable |
| **Vega, Albus** | Paramédicaux. Vega : plus de 50 000 ; Albus : plus de 30 000 infirmiers (éditeurs) [V] | Pas de documentation publique |
| Julie, Desmos | Dentistes ; aucun chiffre trouvé | [V] pas de documentation publique |
| Cosium | Opticiens ; aucun chiffre trouvé | [V] pas de documentation publique |
| Maiia, KelDoc, Doctena | Rendez-vous | Refus (403) ou pas de documentation publique |
| Vidal | Base de médicaments | [V] API vivante, refusée sans clé ; documentation à demander |
| Mon espace santé, INSi, SESAM-Vitale, Pro Santé Connect | Services nationaux | Habilitation ou agrément. Projet à part entière |

- **Laboratoires d'analyses** : aucun logiciel avec source publique trouvé ; Lifen (échange de documents) injoignable.
- **Données publiques** : FINESS (établissements), base publique des médicaments (fichiers), data.ameli.fr (51 jeux) [V].
- **Logiciels libres** : OpenEMR (227 op. [V]) et OpenMRS, sans usage établi dans les cabinets français : non proposés.
- **Ordre** : décision HDS → Annuaire Santé → Doctolib → un éditeur par métier, en commençant par Pharmagest et Vega.

## 24. R — Action sociale : aide à domicile, crèches, EHPAD, handicap, insertion

- **Livré** : urssaf_tiers_prestation (avance immédiate du crédit d'impôt).
- **Planifié** : lots de paie et de planning.

| Service | Présence | Métier, usage en France | Source technique | Authentification | Taille | Ce qui bloque | Rang |
|---|---|---|---|---|---|---|---|
| **data·inclusion** | 0/5 | Structures et services d'insertion | [V] `api.data.inclusion.gouv.fr/api/openapi.json` | Bearer | 15 op. | Jeton à demander | U |
| **Marché de l'inclusion** | 0/5 | Fournisseurs inclusifs, pour les acheteurs | [V] description ouverte | [S] jeton | 16 op. | Jeton à demander | U |

| Accès à demander | Métier, usage | Constat |
|---|---|---|
| **API de la CAF pour les crèches** (PSU, par API Particulier) | Calcul automatique de la participation des familles | [S] page de la CAF vue en recherche ; pages de la CAF illisibles d'ici ; habilitation DataPass |
| **Ximi (Xelya), Ogust (Arche MC2), Progisap**, Apologic | **Aide à domicile** ; aucun chiffre trouvé | [V] pas de documentation publique ; celle d'Ogust est derrière connexion |
| **Meeko, Kidizz, Hoptis, AIGA** | **Crèches** ; aucun chiffre trouvé | [V] pas de documentation publique |
| **Titan** (Malta Informatique), Netsoins | **EHPAD** ; aucun chiffre trouvé | Pas de documentation publique ; Netsoins refuse (403). Donnée de santé |

- **Ordre** : demandes Ogust et Ximi → crèches → insertion. **Aucun logiciel d'aide à domicile ou de crèche n'est faisable aujourd'hui sans accord.**

## 25. S — Culture, spectacle, événements, patrimoine

**Métiers** : salles, festivals, musées, cinémas, bibliothèques, compagnies, organisateurs de salons.

- **Livrés** : weezevent, helloasso, brevo.
- **Planifiés** : Eventbrite, Pretix (P23).

| Service | Présence | Métier, usage en France | Source technique | Authentification | Taille | Ce qui bloque | Rang |
|---|---|---|---|---|---|---|---|
| **Billetweb** | 0/5 | Billetterie des petites structures, éditeur français ; aucun chiffre trouvé | [V] `www.billetweb.fr/api/openapi.json` | clé dans `Authorization` | 44 op. | Rien | I |
| **Pass Culture** (professionnels) | 0/5 | Offres et réservations ; plusieurs milliers de lieux, chiffres divergents (9 000 à 45 000 selon la date) [S] | [V] `backend.passculture.app/openapi.json` | Bearer | 50 op. | Compte professionnel et intégration à valider [S] | I |
| **OpenAgenda** | 0/5 | Agendas des villes et offices, éditeur français ; aucun chiffre trouvé | [V] `developers.openagenda.com` | [S] clé, et jeton pour écrire | ~30 pages | Description à écrire | I |
| **Koha** (libre) | 0/5 | **Bibliothèques** ; aucun chiffre trouvé | [V] `api.koha-community.org` : une description par version | [S] OAuth 2.0 | 367 op. | Adresse saisie ; choisir la version | U |
| **Swapcard** | PD | Salons et congrès, éditeur d'origine française [S] ; aucun chiffre trouvé | [V] `swapcard.dev/llms.txt` ; GraphQL | [S] jeton | ~80 pages | Schéma à récupérer avec une clé | U |
| **Eventmaker** | 0/5 | Salons et inscriptions, éditeur français ; aucun chiffre trouvé | [V] `developers.eventmaker.io/llms.txt` | [S] jeton | ~25 pages | Description à réunir | U |
| **Sowprog** | 0/5 | Programmation de concerts, éditeur français ; aucun chiffre trouvé | [V] `app.sowprog.com/api-docs-json` | à relever | 18 op. | Rien | U |

| Accès à demander | Métier, usage | Constat |
|---|---|---|
| SecuTix | Billetterie des grands musées et stades | [V] portail développeur ouvert ; environnement par client |
| Mapado, Yurplan, Dice, Shotgun | Billetterie | Pas de documentation publique exploitable, ou refus (Shotgun non sondé) |
| Orfeo, Heeds, Arenametrix, Rodrigue | Production et public des salles | [V] pas de documentation publique |
| Decalog, Archimed, PMB | Bibliothèques | [V] pas de documentation publique |
| GHS | Paie des intermittents | [V] pas de documentation publique |

- **Données publiques** : licences de spectacle, festivals (culture.data.gouv.fr), Gallica.
- **Logiciels libres** : Koha, Omeka S (collections de musées), Pretix.
- **Ordre** : **Billetweb** → Pass Culture → OpenAgenda → P23 → Koha.

## 26. S — Sport et loisirs

**Métiers** : salles de sport, yoga, clubs, piscines, padel, parcs de loisirs, professeurs indépendants.

| Service | Présence | Métier, usage en France | Source technique | Authentification | Taille | Ce qui bloque | Rang |
|---|---|---|---|---|---|---|---|
| **Mindbody** | PD NG MK | Studios de sport et bien-être ; aucun chiffre trouvé pour la France | [V] Swagger publique | clé `API-Key` et jeton d'employé [S] | 152 op. | Validation de l'application [S] | I |
| **Magicline** (Sport Alliance) | 0/5 | Salles de sport ; aucun chiffre trouvé | [V] `developer.sportalliance.com/llms.txt` | [S] clé par salle | ~67 pages | Portail partenaire | U |
| **Momence** | 0/5 | Studios ; aucun chiffre trouvé | [V] `api.docs.momence.com/llms.txt` | [S] OAuth 2.0 | ~80 pages | Description à réunir | U |
| **Strava** | n8n PD AB NG MK, Z86 | Suivi sportif, clubs | [V] Swagger publique | OAuth 2.0 | 31 op. | Règles d'usage des données strictes [S] | U |

| Accès à demander | Métier, usage | Constat |
|---|---|---|
| **Resamania** (Xplor) | Salles de sport françaises ; 1 500 clubs [S, éditeur] | [V] `api.resamania.com` vivante, refusée sans clé ; API en option payante [S] |
| **Deciplus, Heitz, bsport** | Salles, piscines, studios. Heitz : plus de 2 500 établissements (éditeur) [V] | Pas de documentation publique |
| SportEasy, Kalisport, Doinsport, Anybuddy | Clubs amateurs, padel | [V] pas de documentation publique |

- **Données publiques** : Data ES, tous les équipements sportifs, par le générique [V].
- **Clubs amateurs** : ce sont des associations, voir §27 ; helloasso est livré.
- **Ordre** : demandes Resamania, Deciplus, Heitz → Mindbody → Magicline.

## 27. T — Associations

- **Livré** : helloasso. **Planifié** : Dolibarr (P1). AssoConnect : 30 000 à 40 000 associations (éditeur), pas de documentation trouvée.

| Service | Présence | Métier, usage en France | Source technique | Authentification | Taille | Ce qui bloque | Rang |
|---|---|---|---|---|---|---|---|
| **Paheko** (ex-Garradin, libre, français) | 0/5 | Membres, cotisations, comptabilité ; aucun chiffre trouvé | [V] `paheko.cloud/api`, complète, en français | Basic | à compter, petite | Adresse saisie ; description à écrire | I |
| **CiviCRM** (libre) | PD | Grandes associations, dons ; aucun chiffre trouvé | [V] `docs.civicrm.org`, API v4 générique | [S] clé | peu d'op. génériques | Adresse saisie, comme Odoo | U |

| Accès à demander | Métier, usage | Constat |
|---|---|---|
| **AssoConnect**, **Yapla** | Gestion complète | [V] pas de documentation publique ; adresses supposées sans réponse |
| **API Association** (ministère) | Fiche officielle d'une association | [V] <https://www.data.gouv.fr/dataservices/api-association> ; version ouverte et version restreinte [S] |
| Ohme, iRaiser, Eudonet | Dons et collecte | [V] portail iRaiser ouvert ; pages de documentation refusées ou injoignables |

- **Subventions** : Aides-territoires (§21).
- **Ordre** : Paheko → Aides-territoires → demande AssoConnect → API Association.

## 28. T — Beauté, bien-être, réparation, pressing, funéraire

- **Livrés utiles** : acuity, calendly, sumup, brevo.

| Service | Présence | Métier, usage en France | Source technique | Authentification | Taille | Ce qui bloque | Rang |
|---|---|---|---|---|---|---|---|
| **SimplyBook.me** | AP PD | Rendez-vous, petites structures ; aucun chiffre trouvé | [V] documentation ouverte | [S] jeton par connexion | à compter | Moyen « session », déjà livré | I |
| **Phorest** | 0/5 | Salons et instituts ; aucun chiffre trouvé pour la France | [V] `developer.phorest.com/llms.txt` | [S] Basic | ~85 pages | Compte partenaire [S] | U |
| **Zenoti** | 0/5 | Chaînes de spas ; aucun chiffre trouvé pour la France | [V] `docs.zenoti.com/llms.txt` | [S] clé | ~280 pages | Périmètre à fixer | U |
| **Easy!Appointments** (libre) | 0/5 | Rendez-vous, installé chez le client | [V] `openapi.yml` du projet | Bearer ou Basic | 59 op. | Rien : adresse saisie | U |

| Accès à demander | Métier, usage | Constat |
|---|---|---|
| **Planity** | **Coiffure, instituts** ; plus de 30 000 professionnels en France (éditeur) [V], 50 000 à 60 000 selon des tiers [S] | Pas de documentation publique. **Premier manque de la beauté** |
| Treatwell, Booksy (a repris Kiute [S]), Ikosoft | Coiffure, instituts | [V] pas de documentation publique |

- **Réparation, pressing, cordonnerie** : aucun logiciel propre avec source publique trouvé. Réponse : caisse (§9) et interventions (§8).
- **Funéraire** : aucun logiciel avec source publique trouvé (les adresses essayées n'ont pas répondu). Réponse : socle.
- **Ordre** : demande Planity → SimplyBook.me → Easy!Appointments.

## 29. U — Ménages employeurs

Ce ne sont pas des entreprises clientes, mais les prestataires agissent pour elles.

- **Accès à demander** : tierce déclaration **Cesu** et **Pajemploi** de l'Urssaf [V, fiches data.gouv.fr], OAuth 2.0 d'application, accès par <https://portailapi.urssaf.fr>. Déjà prévu dans un plan propre.
- **Manquants** : rien d'autre. Le connecteur `urssaf_tiers_prestation` couvre l'avance immédiate.

## 30. V — Organismes extraterritoriaux

**Rien à faire.** Ambassades et organisations internationales : très peu d'entités, sans logiciel de métier commun ni besoin particulier trouvé. Le socle (messagerie, fichiers, projets) suffit.

## 31. Ordre conseillé des secteurs

L'ordre est un **jugement** fondé sur trois critères : ce qui est faisable **sans attendre un accord**, l'obligation ou l'usage français établi, et le nombre de métiers servis. Aucune étude de marché ne le mesure.

| Rang | Secteur | Pourquoi | Premier travail |
|---|---|---|---|
| 1 | **Socle, connecteurs génériques** (§2) | Déjà presque écrits ; servent une dizaine de secteurs | Opendatasoft et Data Fair génériques, VIES |
| 2 | **Commerce** (§9) | Le plus gros manque mesuré (PrestaShop, 19,3 % des boutiques), beaucoup de sources ouvertes | P1, P3, P10, puis BeezUP, Octopia, Loyverse |
| 3 | **Formation** (§22) | Demandé par le CTO ; Wedof ouvre les dossiers CPF | P7, Wedof ; demande CFADock |
| 4 | **Immobilier** (§18) | Apimo est faisable tout de suite, contrairement à ce qu'on pensait | Apimo, DossierFacile |
| 5 | **Restauration** (§13) | Rien de livré ; Koust et Deliverect documentés | P10, Koust, Deliverect |
| 6 | **Culture et événements** (§25) | Trois services français, petits et ouverts | Billetweb, Pass Culture, OpenAgenda |
| 7 | **Déchets et eau** (§7) | Usage obligatoire [S], API d'État documentée | Trackdéchets |
| 8 | **Collectivités et associations** (§21, §27) | API d'État ouvertes ; Aides-territoires sert les deux | Démarche Numérique, Aides-territoires, Paheko |
| 9 | **Agriculture** (§3) | Cinq services lisibles sans accord ; Isagri, le plus important, demande un partenariat | Weenat, Sencrop, Baqio, Agence Bio, Hub'Eau ; demande Isagri |
| 10 | **Hôtellerie et tourisme** (§12) | P9 d'abord ; les hôtels français restent fermés | P9, Apaleo, DATAtourisme |
| 11 | **Transport** (§11) | P6 et P11 couvrent l'essentiel | Demande Mobilic, Stuart |
| 12 | **Automobile** (§10) | Location et données publiques faisables ; garages et cote fermés | Fleetee, transport.data.gouv.fr ; demandes Leboncoin Auto, DARVA, logiciels de garage |
| 13 | **BTP** (§8) | Procore et données publiques livrés ; le reste dépend d'accords | P6, accès éditeurs |
| 14 | **Sécurité, propreté, intérim** (§20) | Une bonne piste : SEKUR | Demande SEKUR |
| 15 | **Assurance** (§17) | Un seul logiciel de courtier documenté | Courtigo ; demandes Modulr, Lya Protect, ORIAS, DARVA |
| 16 | **Beauté et sport** (§26, §28) | Leaders français fermés | Demandes Planity, Resamania ; SimplyBook.me, Mindbody |
| 17 | **Énergie** (§6) | Contrats longs : demander tôt, coder plus tard | Demandes Enedis, GRDF, RTE |
| 18 | **Droit, chiffre, finance, médias** (§14, §16, §19) | Bien servis par le socle ; logiciels de métier fermés | Creditsafe, Dailymotion ; demandes Septeo |
| 19 | **Industrie** (§5) | GPAO française fermée | Odoo, Dolibarr (P1), MaintainX |
| 20 | **Santé et social** (§23, §24) | Besoin fort, mais bloqué par la décision HDS et les habilitations | Décision HDS ; Annuaire Santé |
| — | Informatique (§15), mines (§4), ménages (§29), extraterritorial (§30) | Pas de lot propre | — |

**Ne pas confondre rang et importance** : la santé est 20e parce qu'elle est bloquée, pas parce qu'elle compte peu.

## 32. Demandes d'accès à lancer en premier

Elles prennent du temps et n'occupent aucun développeur. Elles s'ajoutent à la partie 5 de `CONNECTEURS_A_VENIR.md`.
La liste complète à suivre, avec les adresses et le message à copier, est au §7.H de
[`PLAN_ESSAIS_REELS.md`](../../docs/14-roadmap/PLAN_ESSAIS_REELS.md).

| N° | Service | Secteur | Où demander |
|---|---|---|---|
| 1 | API Convergence des OPCO | Formation | Un message par OPCO : [contacts techniques](https://www.cfadock.fr/portail_developpeur/Contacts) [V] |
| 2 | Enedis Data Connect | Énergie | <https://datahub-enedis.fr/services-api/data-connect/> [V] |
| 3 | Mobilic | Transport | interfacage@mobilic.beta.gouv.fr, puis visioconférence [V] ; la demande DataPass vient à la fin |
| 4 | Annuaire Santé | Santé | `portal.api.esante.gouv.fr` [adresse lue dans la fiche data.gouv.fr] ; compte gratuit |
| 5 | GRDF ADICT | Énergie | Compte « Entreprise » sur grdf.fr ; questions : equipe-grdf-adict@grdf.fr [V] |
| 6 | RTE | Énergie | <https://data.rte-france.com> [V] ; compte gratuit |
| 7 | SEKUR | Sécurité privée | <https://sekur.fr/sekur-connect/api/> [V] ; seul le propriétaire d'une agence cliente crée une clé |
| 8 | Septeo (Secib, Genapi, Ypareo, Hospitality) | Avocats, notaires, CFA, hôtels | Contact commercial ; **un interlocuteur, quatre métiers** |
| 9 | Planity | Beauté | Contact commercial |
| 10 | Pharmagest, Vega | Santé | Contact commercial, après la décision HDS |
| 11 | RDV Service Public | Collectivités | <https://rdv.numerique.gouv.fr/contact> [adresse lue dans la fiche data.gouv.fr] |
| 12 | Libriciel | Collectivités | Contact commercial |
| 13 | Isagri | Agriculture | <https://developers.groupeisagri.com/signup> [V] : le compte s'ouvre seul ; seul le jeton de test se demande, logiciel par logiciel |
| 14 | Leboncoin Auto (ex-Argus) | Automobile, assurance | <https://developer.leboncoin.auto> [V] ; contrat annuel, même pour le compte de test |
| 15 | DARVA | Automobile, assurance | Contact commercial ; homologation [S] |
| 16 | Fiducial, Solware, Infopro (GTA Pro) | Garages | Contact commercial de chacun |
| 17 | Modulr, Lya Protect | Courtiers | Contact de chacun ; ORIAS : [inscription en ligne au Web Service](https://www.orias.fr/webService/inscription) [V] |
| 18 | MesParcelles | Agriculture | Chambre d'agriculture |

## 33. Ce qui n'est pas vérifié

- **Aucun appel authentifié** n'a été fait et aucun compte n'a été créé. Les moyens d'authentification marqués [S] sont à lire dans la documentation.
- **Aucune description n'a été passée dans `generate.py`** : la compatibilité n'est pas prouvée.
- **Les tailles « ~N pages »** comptent des pages d'index, pas des opérations. « À compter » veut dire que la documentation est ouverte mais sans fichier relevé.
- **Parts de marché** : aucune source indépendante trouvée pour la caisse, la formation, la santé, l'hôtellerie, la beauté ou le droit. Les chiffres viennent presque tous des éditeurs.
- **« Pas de documentation publique »** veut dire : rien vu sur le site et aux adresses habituelles. Une documentation peut exister pour les clients.
- **Injoignables d'ici, à revoir** : ManoMano, Fnac, Veepee, Popina, Zenchef, Clipper, VIF, Shippeo, Bigblue, Cubyn, Netsoins, Lifen, HelloDoc, Apologic, Prato, Propret, Dilicom, Mon Compte Formation (professionnels), documentation de Libriciel, Géorisques (maintenance).
- **Non regardés** : Shotgun, SeLoger, Electre, logiciels de laboratoires d'analyses par leur nom, commissaires de justice, pressing, taxis.
- **NAF** : le nombre de sections de la NAF 2025 est vérifié page par page ; la table de passage entre les deux nomenclatures n'a pas été ouverte.

**Automobile, agriculture, assurance**

- **Aucun appel authentifié** : les moyens d'authentification viennent des descriptions, jamais d'un essai (seul l'appel ouvert à l'Agence Bio a été fait).
- **Portails chargés par script** (Isagri, John Deere, CNH, Generali, Arvalis, Seyna, Keyloop) : ouverts, mais leur liste d'opérations n'a pas été lue.
- **Géorisques** : en maintenance aux deux essais. **Hub'Eau** : deux thèmes en erreur 404. **API IFT** : erreur 404.
- **Bloqués par une protection anti-robot** : Modulr, auto-infos.fr, Gest'Garage, Oscaro, Opisto, LesFurets, LeLynx, REFASSU, Motive, Guidewire. « Rien de public trouvé » ne veut donc pas dire « n'existe pas ».
- **Chiffres d'usage** : presque tous annoncés par les éditeurs ; aucune part de marché trouvée.
- **Conditions d'usage commercial** non lues : Open-Meteo, services de recherche par plaque, HQ Rental, Leaf.
- **Tailles « non compté »** : à compter à l'ouverture de chaque lot.
