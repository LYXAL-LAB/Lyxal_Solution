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
| — | DGFiP | Liste des plateformes agréées de facturation électronique (candidatures) | https://www.impots.gouv.fr/je-consulte-la-liste-des-plateformes-agreees | 159 opérateurs |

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
  5221 dans une seule (annexe). 137 services français ou très utilisés en France ajoutés à la main.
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
  service à suivre, sans connecteur possible aujourd'hui.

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
| Projets, tâches, temps | 96 | 18 |
| Paie, RH, temps, recrutement | 94 | 31 |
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
| Événements, webinaires, billetterie | 22 | 3 |
| BTP, chantier, terrain | 15 | 15 |
| Identité, sécurité | 13 | 1 |
| Banque, agrégation bancaire | 12 | 8 |
| Administration, données publiques, entreprises | 12 | 12 |
| Objets connectés | 12 | 0 |
| Transport, expédition, flotte | 7 | 5 |
| Voyage, mobilité | 4 | 0 |
| Juridique | 2 | 1 |
| Santé | 2 | 2 |

## Services français ou très utilisés en France (liste établie à la main)

État de la documentation : « doc » = page d'API publique joignable le 2026-12-01 ; « nj » = adresse non
joignable depuis l'environnement de recherche (à vérifier) ; « priv » = pas d'API publique connue.

| Service | Catégorie | Authentification | Documentation | État | OpenAPI | Webhooks | Note |
| :-- | :-- | :-- | :-- | :-- | :-- | :-- | :-- |
| Qonto | Banque, agrégation bancaire | OAuth2 (PKCE) / clé | https://docs.qonto.com/ | doc | référence publique (index https://docs.qonto.com/llms.txt) ; OpenAPI à obtenir | webhooks signés (abonnements par API) | Business API ≈ 190 opérations |
| Shine | Banque, agrégation bancaire | OAuth2 | https://developers.shine.fr/ | doc | à vérifier | à vérifier | API réservée aux partenaires |
| Swan | Banque, agrégation bancaire | OAuth2 (client_credentials et utilisateur) | https://docs.swan.io/ | doc | GraphQL (schéma par introspection) | webhooks | banque embarquée (BaaS), GraphQL |
| Bridge (Bankin') | Banque, agrégation bancaire | client_id/secret + jeton utilisateur | https://docs.bridgeapi.io/ | doc | OpenAPI publiée par la documentation (à confirmer) | webhooks signés | agrégation bancaire DSP2 |
| Powens (Budget Insight) | Banque, agrégation bancaire | jeton | https://docs.powens.com/ | doc | à confirmer | webhooks | agrégation bancaire DSP2 |
| Fintecture | Paiement, encaissement | OAuth2 client_credentials + signature HTTP | https://docs.fintecture.com/ | doc | à confirmer | webhooks signés | paiement par virement (initiation DSP2) ; signature des requêtes à étudier |
| Treezor | Banque, agrégation bancaire | OAuth2 client_credentials | https://docs.treezor.com/ | doc | à confirmer | webhooks signés | BaaS |
| Stancer | Paiement, encaissement | clé (Basic) | https://www.stancer.com/documentation/ | doc | à confirmer | à vérifier | PSP français |
| PayPlug | Paiement, encaissement | clé (Bearer) | https://docs.payplug.com/ | doc | à confirmer | notification sans signature (relire l'objet par l'API) | PSP français |
| Lyra / PayZen / Systempay | Paiement, encaissement | Basic | https://docs.lyra.com/ | doc | à confirmer | IPN signée (HMAC-SHA256) | PSP français (banques populaires, caisses d'épargne) |
| Monext (Payline) | Paiement, encaissement | Basic | https://docs.monext.fr/ | nj | à vérifier | à vérifier | PSP français |
| Alma | Paiement, encaissement | clé | https://docs.almapay.com/ | doc | à confirmer | webhooks | paiement fractionné |
| Lemonway | Paiement, encaissement | OAuth2 client_credentials | https://documentation.lemonway.com/ | doc | à confirmer | notifications | paiement pour places de marché |
| Mangopay | Paiement, encaissement | OAuth2 client_credentials | https://docs.mangopay.com/ | doc | à confirmer | notifications (GET sans signature) | paiement pour places de marché |
| HiPay | Paiement, encaissement | Basic | https://developer.hipay.com/ | doc | à confirmer | notifications signées (SHA) | PSP français |
| SumUp | Paiement, encaissement | OAuth2 / clé | https://developer.sumup.com/ | doc | OpenAPI publiée (à confirmer) | webhooks | terminaux de paiement des artisans |
| EBICS (banques françaises) | Banque, agrégation bancaire | certificats X.509 (protocole EBICS) | https://www.ebics.org/ | doc | protocole XML, hors HTTP REST | — | hors modèle des connecteurs HTTP : décision du CTO |
| Edenred (Ticket Restaurant) | Paie, RH, temps, recrutement | OAuth2 | https://developer.edenred.com/ | nj | à vérifier | à vérifier | titres-restaurant |
| Swile | Paie, RH, temps, recrutement | OAuth2 | https://developers.swile.co/ | nj | à vérifier | à vérifier | titres-restaurant, avantages salariés |
| Pennylane | Comptabilité, trésorerie, dépenses | OAuth2 / jeton d'entreprise ou de cabinet | https://pennylane.readme.io/ | doc | référence readme.io (index https://pennylane.readme.io/llms.txt) ; OpenAPI v2 téléchargeable depuis la référence (à confirmer) | webhooks signés (abonnements par API) | API v2 ≈ 190 opérations ; plateforme agréée |
| Tiime | Comptabilité, trésorerie, dépenses | OAuth2 | https://developers.tiime.fr/ | doc | à vérifier | à vérifier | plateforme agréée |
| Indy | Comptabilité, trésorerie, dépenses | — | https://www.indy.fr/ | priv | — | — | pas d'API publique connue ; plateforme agréée |
| Dougs | Comptabilité, trésorerie, dépenses | — | https://www.dougs.fr/ | priv | — | — | pas d'API publique connue ; plateforme agréée |
| MyUnisoft | Comptabilité, trésorerie, dépenses | clé + jeton de cabinet | https://partenaires.api.myunisoft.fr/ | nj | à vérifier | — | logiciel des cabinets comptables ; plateforme agréée |
| Inqom | Comptabilité, trésorerie, dépenses | OAuth2 | https://developers.inqom.com/ | nj | à vérifier | — | cabinets comptables |
| ACD Groupe | Comptabilité, trésorerie, dépenses | — | https://www.acd-groupe.fr/ | priv | — | — | cabinets comptables ; API sur partenariat |
| Cegid (Loop, Quadra, XRP) | Comptabilité, trésorerie, dépenses | OAuth2 | https://developers.cegid.com/ | doc | à confirmer | à vérifier | plateforme agréée |
| Sage (France : Sage 50, 100, Generation Experts) | Comptabilité, trésorerie, dépenses | OAuth2 | https://developer.sage.com/ | nj | OpenAPI par produit (à confirmer) | à vérifier | plateforme agréée |
| EBP | Comptabilité, trésorerie, dépenses | OAuth2 | https://developpeurs.ebp.com/ | doc | à confirmer | à vérifier | TPE et artisans (EBP Bâtiment) |
| Axonaut | ERP, gestion commerciale | clé (userApiKey) | https://axonaut.com/api/v2/doc | doc | Swagger publié (à confirmer) | webhooks | CRM et facturation des TPE ; plateforme agréée |
| Sellsy | CRM, ventes, prospection | OAuth2 (PKCE) / client_credentials | https://api.sellsy.com/doc/v2/ | doc | OpenAPI v2 (Redoc, à confirmer) | webhooks | CRM et facturation ; plateforme agréée (TeamSystem Sellsy) |
| Evoliz | Facturation, devis, facturation électronique | clé + secret | https://www.evoliz.io/documentation | doc | à confirmer | à vérifier | facturation des TPE |
| VosFactures | Facturation, devis, facturation électronique | jeton | https://vosfactures.fr/api | doc | — | webhooks | plateforme agréée |
| Abby | Facturation, devis, facturation électronique | à vérifier | https://www.abby.fr/ | doc | à vérifier | — | plateforme agréée |
| Henrri | Facturation, devis, facturation électronique | — | https://www.henrri.com/ | priv | — | — | pas d'API publique connue |
| Zervant | Facturation, devis, facturation électronique | — | https://www.zervant.com/ | priv | — | — | pas d'API publique connue |
| Chorus Pro (AIFE) | Facturation, devis, facturation électronique | OAuth2 client_credentials (PISTE) + compte technique | https://developer.aife.economie.gouv.fr/ | nj | Swagger par API sur PISTE (https://piste.gouv.fr/) | — | facturation au secteur public ; interrogation des statuts |
| Portail public de facturation (annuaire) | Facturation, devis, facturation électronique | OAuth2 client_credentials (PISTE) | https://piste.gouv.fr/ | nj | Swagger sur PISTE (à confirmer) | — | annuaire des destinataires de la facturation électronique |
| Plateformes agréées (norme AFNOR XP Z12-013) | Facturation, devis, facturation électronique | OAuth2 (selon la plateforme) | https://www.impots.gouv.fr/je-consulte-la-liste-des-plateformes-agreees | doc | API normalisée par la norme XP Z12-013 (à confirmer) : un connecteur générique pour les plateformes qui la suivent | selon la plateforme | 159 opérateurs candidats listés par la DGFiP (liste téléchargée le 2026-12-01) |
| Docoon | Facturation, devis, facturation électronique | à vérifier | https://docoon.com | doc | à vérifier | — | plateforme agréée |
| Generix (Invoice Services) | Facturation, devis, facturation électronique | à vérifier | https://www.generixgroup.com/ | doc | à vérifier | — | plateforme agréée |
| Esker | Facturation, devis, facturation électronique | à vérifier | https://www.esker.fr | doc | à vérifier | — | plateforme agréée |
| Iopole | Facturation, devis, facturation électronique | OAuth2 | https://www.iopole.com | doc | à vérifier | à vérifier | plateforme agréée orientée API |
| Libeo | Facturation, devis, facturation électronique | OAuth2 | https://docs.libeo.io/ | nj | à vérifier | à vérifier | paiement des fournisseurs |
| Agicap | Comptabilité, trésorerie, dépenses | OAuth2 | https://developer.agicap.com/ | nj | à vérifier | à vérifier | trésorerie ; plateforme agréée |
| Spendesk | Comptabilité, trésorerie, dépenses | OAuth2 | https://developer.spendesk.com/ | doc | à confirmer | webhooks | dépenses ; plateforme agréée |
| Mooncard | Comptabilité, trésorerie, dépenses | — | https://www.mooncard.co/ | priv | — | — | API sur partenariat |
| N2F | Comptabilité, trésorerie, dépenses | clé | https://www.n2f.com/ | nj | à vérifier | — | notes de frais ; plateforme agréée |
| Expensya | Comptabilité, trésorerie, dépenses | OAuth2 | https://developers.expensya.com/ | nj | à vérifier | à vérifier | notes de frais |
| iPaidThat | Comptabilité, trésorerie, dépenses | à vérifier | https://www.ipaidthat.io/ | doc | à vérifier | — | collecte de factures ; plateforme agréée |
| Fygr | Comptabilité, trésorerie, dépenses | — | https://www.fygr.io/ | priv | — | — | trésorerie ; pas d'API publique connue |
| PayFit | Paie, RH, temps, recrutement | OAuth2 / clé | https://developers.payfit.io/ | doc | à confirmer | webhooks | paie des PME |
| Lucca | Paie, RH, temps, recrutement | clé (jeton d'API) | https://developers.lucca.fr/ | doc | à confirmer | webhooks | congés, temps, notes de frais ; plateforme agréée |
| Silae | Paie, RH, temps, recrutement | OAuth2 | https://www.silae.fr/api/ | doc | à confirmer | — | paie (cabinets et entreprises) |
| Combo (ex-Snapshift) | Paie, RH, temps, recrutement | clé | https://developers.combohr.com/ | nj | à vérifier | à vérifier | plannings (restauration, commerce) |
| Skello | Paie, RH, temps, recrutement | clé | https://developers.skello.io/ | nj | à vérifier | à vérifier | plannings |
| Factorial | Paie, RH, temps, recrutement | OAuth2 / clé | https://apidoc.factorialhr.com/ | doc | OpenAPI (à confirmer) | webhooks | SIRH des PME |
| Eurecia | Paie, RH, temps, recrutement | — | https://www.eurecia.com/ | priv | — | — | SIRH |
| OpenPaye | Paie, RH, temps, recrutement | — | https://www.openpaye.co/ | priv | — | — | paie |
| URSSAF (API Tierce déclaration, avance immédiate) | Administration, données publiques, entreprises | OAuth2 client_credentials | https://portailapi.urssaf.fr/ | nj | Swagger sur le portail (à confirmer) | — | services à la personne : avance immédiate du crédit d'impôt |
| Net-entreprises (DSN) | Administration, données publiques, entreprises | certificat / compte | https://net-entreprises.fr/ | doc | — | — | dépôt DSN : protocole propre, hors modèle REST simple |
| France Travail (ex-Pôle emploi) | Paie, RH, temps, recrutement | OAuth2 client_credentials | https://francetravail.io/ | doc | Swagger par API (à confirmer) | — | offres d'emploi, candidats |
| HelloWork | Paie, RH, temps, recrutement | — | https://www.hellowork.com/ | priv | — | — | recrutement ; diffusion par partenariat |
| Welcome to the Jungle (Welcome Kit) | Paie, RH, temps, recrutement | jeton | https://developers.welcomekit.co/ | doc | à confirmer | webhooks | ATS |
| Malt | Paie, RH, temps, recrutement | — | https://www.malt.fr/ | priv | — | — | pas d'API publique connue |
| API Entreprise | Administration, données publiques, entreprises | jeton (habilitation) | https://entreprise.api.gouv.fr/ | doc | OpenAPI publiée | — | données des entreprises pour les administrations (accès sur habilitation) |
| API Recherche d'entreprises | Administration, données publiques, entreprises | aucune | https://recherche-entreprises.api.gouv.fr/docs/ | nj | OpenAPI publiée (à confirmer) | — | recherche SIREN/SIRET ouverte |
| INSEE Sirene | Administration, données publiques, entreprises | clé (portail API INSEE) | https://portail-api.insee.fr/ | doc | OpenAPI publiée (à confirmer) | — | répertoire des entreprises |
| Base adresse nationale (API Adresse) | Administration, données publiques, entreprises | aucune | https://adresse.data.gouv.fr/outils/api-doc/adresse | doc | OpenAPI (à confirmer) | — | géocodage des chantiers |
| API Carto IGN (cadastre, urbanisme) | Administration, données publiques, entreprises | aucune | https://apicarto.ign.fr/api/doc/ | doc | Swagger publié | — | parcelles, PLU : utile au BTP |
| Météo-France | Administration, données publiques, entreprises | clé (portail) | https://portail-api.meteofrance.fr/ | doc | Swagger par API | — | intempéries de chantier |
| ADEME (DPE, entreprises RGE) | BTP, chantier, terrain | aucune / clé | https://data.ademe.fr/ | doc | OpenAPI (data-fair) | — | DPE des logements, artisans RGE |
| Pappers | Administration, données publiques, entreprises | clé | https://www.pappers.fr/api/documentation | nj | à confirmer | — | données légales des entreprises |
| Societe.com | Administration, données publiques, entreprises | clé | https://www.societe.com/ | doc | à vérifier | — | données des entreprises |
| Infogreffe | Administration, données publiques, entreprises | — | https://www.infogreffe.fr/ | priv | — | — | API sur contrat |
| API Particulier | Administration, données publiques, entreprises | jeton (habilitation) | https://particulier.api.gouv.fr/ | doc | OpenAPI publiée | — | réservée aux administrations |
| Yousign | Signature électronique | clé (Bearer) | https://developers.yousign.com/ | doc | OpenAPI téléchargeable (à confirmer) | webhooks signés (HMAC-SHA256) | signature électronique française |
| Universign | Signature électronique | Basic / jeton | https://docs.universign.com/ | doc | à confirmer | webhooks | signature et horodatage qualifiés |
| Docage | Signature électronique | clé | https://api.docage.com/ | doc | à confirmer | webhooks | signature électronique française |
| Contralia (Docapost) | Signature électronique | Basic | https://www.contralia.fr/ | nj | à vérifier | à vérifier | signature électronique |
| Oodrive Sign | Signature électronique | à vérifier | https://www.oodrive.com/ | doc | à vérifier | — | signature électronique |
| Lex Persona | Signature électronique | à vérifier | https://www.lex-persona.com/ | doc | à vérifier | — | signature électronique |
| Batappli | BTP, chantier, terrain | — | https://www.batappli.fr/ | priv | — | — | devis et factures du bâtiment ; pas d'API publique trouvée |
| Obat | BTP, chantier, terrain | — | https://www.obat.fr/ | priv | — | — | devis et factures du bâtiment ; pas d'API publique trouvée |
| Tolteck | BTP, chantier, terrain | — | https://www.tolteck.com/ | priv | — | — | devis et factures du bâtiment ; pas d'API publique trouvée |
| Extrabat | BTP, chantier, terrain | clé (sur demande) | https://www.extrabat.com/ | priv | — | — | gestion des artisans ; API sur demande |
| Graneet | BTP, chantier, terrain | — | https://www.graneet.com/ | priv | — | — | gestion des entreprises du BTP ; API sur demande |
| Sage Batigest | BTP, chantier, terrain | — | https://www.sage.com/fr-fr/ | priv | — | — | pas d'API publique connue |
| EBP Bâtiment | BTP, chantier, terrain | OAuth2 (EBP) | https://developpeurs.ebp.com/ | doc | à confirmer | — | voir EBP |
| Onaya | BTP, chantier, terrain | — | https://www.onaya.com/ | priv | — | — | pas d'API publique connue |
| Finalcad | BTP, chantier, terrain | OAuth2 | https://www.finalcad.com/ | doc | à vérifier | à vérifier | suivi de chantier |
| Archipad | BTP, chantier, terrain | — | https://www.archipad.com/ | priv | — | — | suivi de chantier |
| PlanRadar | BTP, chantier, terrain | clé | https://www.planradar.com/ | doc | OpenAPI (à confirmer) | webhooks | suivi de chantier (Autriche, très présent en France) |
| Procore | BTP, chantier, terrain | OAuth2 | https://developers.procore.com/ | doc | OpenAPI publiée (à confirmer) | webhooks | gestion de chantier (grands comptes) |
| Fieldwire | BTP, chantier, terrain | jeton | https://developers.fieldwire.com/ | doc | à confirmer | webhooks | suivi de chantier |
| Batiprix | BTP, chantier, terrain | — | https://www.batiprix.com/ | priv | — | — | bibliothèque de prix ; pas d'API publique connue |
| PrestaShop | Commerce en ligne, caisse, places de marché | clé (webservice) | https://devdocs.prestashop-project.org/ | doc | webservice XML (pas d'OpenAPI) | modules | boutique hébergée par le marchand (adresse choisie) |
| WiziShop | Commerce en ligne, caisse, places de marché | à vérifier | https://www.wizishop.fr/ | doc | à vérifier | — |  |
| Mirakl | Commerce en ligne, caisse, places de marché | clé | https://developer.mirakl.com/ | doc | OpenAPI par API (à confirmer) | — | places de marché |
| Cdiscount Marketplace | Commerce en ligne, caisse, places de marché | OAuth2 | https://dev.cdiscount.com/ | nj | à vérifier | — |  |
| leboncoin (pro) | Commerce en ligne, caisse, places de marché | à vérifier | https://developers.leboncoin.fr/ | nj | à vérifier | — | API réservée aux partenaires |
| Ankorstore | Commerce en ligne, caisse, places de marché | OAuth2 client_credentials | https://ankorstore.github.io/api-docs/ | doc | OpenAPI (à confirmer) | webhooks | grossiste en ligne |
| Hiboutik | Commerce en ligne, caisse, places de marché | Basic | https://www.hiboutik.com/api | doc | à confirmer | webhooks | caisse des commerçants |
| Zelty | Commerce en ligne, caisse, places de marché | jeton | https://api.zelty.fr/ | nj | à vérifier | webhooks | caisse des restaurants |
| Lightspeed (caisse) | Commerce en ligne, caisse, places de marché | OAuth2 | https://developers.lightspeedhq.com/ | doc | à confirmer | webhooks | caisse |
| Zenchef | Agenda, rendez-vous, réservation | jeton | https://docs.zenchef.com/ | nj | à vérifier | webhooks | réservation de restaurants |
| La Poste (Colissimo, suivi, adresses) | Transport, expédition, flotte | clé | https://developer.laposte.fr/ | doc | OpenAPI par API (à confirmer) | — | suivi des colis, étiquettes Colissimo |
| Mondial Relay | Transport, expédition, flotte | clé (webservice) | https://api.mondialrelay.com/ | doc | SOAP et REST (à confirmer) | — | points relais |
| Chronopost | Transport, expédition, flotte | compte (webservice) | https://www.chronopost.fr/ | nj | SOAP | — |  |
| Boxtal | Transport, expédition, flotte | OAuth2 / clé | https://developer.boxtal.com/ | doc | à confirmer | webhooks | comparateur de transporteurs |
| Sendcloud | Transport, expédition, flotte | Basic / OAuth2 | https://api.sendcloud.dev/ | doc | OpenAPI publiée (à confirmer) | webhooks signés (HMAC-SHA256) |  |
| HelloAsso | Paiement, encaissement | OAuth2 client_credentials | https://dev.helloasso.com/ | doc | Swagger publié (à confirmer) | notifications | associations |
| Weezevent | Événements, webinaires, billetterie | clé | https://api.weezevent.com/ | doc | à confirmer | webhooks | billetterie |
| noCRM.io | CRM, ventes, prospection | clé | https://www.nocrm.io/api | doc | à confirmer | webhooks | CRM français |
| Axeptio | Marketing, e-mailing, SMS | à vérifier | https://www.axept.io/ | nj | à vérifier | webhooks | consentement (RGPD) |
| Didomi | Marketing, e-mailing, SMS | OAuth2 client_credentials | https://developers.didomi.io/ | doc | OpenAPI (à confirmer) | webhooks | consentement (RGPD) |
| Sarbacane | Marketing, e-mailing, SMS | clé | https://developers.sarbacane.com/ | doc | à confirmer | webhooks | e-mailing français |
| iAdvize | Support client | OAuth2 | https://developers.iadvize.com/ | doc | GraphQL et REST (à confirmer) | webhooks | conversation client |
| Ringover | Téléphonie, SMS, centre d'appels | clé | https://developer.ringover.com/ | doc | OpenAPI (à confirmer) | webhooks | téléphonie d'entreprise française |
| Diabolocom | Téléphonie, SMS, centre d'appels | à vérifier | https://www.diabolocom.com/ | doc | à vérifier | webhooks | centre de contact |
| Kaspr | CRM, ventes, prospection | clé | https://developers.kaspr.io/ | nj | à vérifier | — | enrichissement de contacts |
| Dropcontact | CRM, ventes, prospection | clé | https://developer.dropcontact.com/ | doc | à confirmer | — | enrichissement d'adresses e-mail (RGPD) |
| Plezi | Marketing, e-mailing, SMS | clé | https://www.plezi.co/ | nj | à vérifier | webhooks | marketing automation des PME |
| OVHcloud | Développement, hébergement, supervision | clé applicative signée (SHA1) / OAuth2 | https://api.ovh.com/ | doc | schémas JSON (v1) et OpenAPI (v2) | — | signature SHA1 des requêtes v1 : besoin crypto à étudier ; OAuth2 en v2 |
| Scaleway | Développement, hébergement, supervision | clé (X-Auth-Token) | https://www.scaleway.com/en/developers/api/ | nj | OpenAPI publiée par produit | — | déjà utilisé par lyxal_infra |
| Gandi | Développement, hébergement, supervision | jeton (PAT) | https://api.gandi.net/docs/ | doc | OpenAPI publiée | webhooks | noms de domaine |
| Infomaniak | Développement, hébergement, supervision | jeton | https://developer.infomaniak.com/ | doc | OpenAPI (à confirmer) | — | hébergement suisse très utilisé en France |
| IONOS | Développement, hébergement, supervision | clé | https://developer.hosting.ionos.fr/ | nj | OpenAPI (à confirmer) | — |  |
| Doctolib | Santé | — | https://www.doctolib.fr/ | priv | — | — | pas d'API publique (intégrations réservées aux éditeurs partenaires) |
| Maiia | Santé | — | https://www.maiia.com/ | priv | — | — | pas d'API publique |
| Planity | Agenda, rendez-vous, réservation | — | https://www.planity.com/ | priv | — | — | pas d'API publique |
| Alan | Paie, RH, temps, recrutement | — | https://alan.com/ | priv | — | — | mutuelle ; API sur partenariat |
| Legalstart | Juridique | — | https://www.legalstart.fr/ | priv | — | — | pas d'API publique |
| Dolibarr | ERP, gestion commerciale | clé (DOLAPIKEY) | https://wiki.dolibarr.org/index.php/Module_Web_Services_API_REST_(developer) | doc | Swagger intégré à chaque instance (/api/index.php/explorer) | déclencheurs (modules) | ERP libre très utilisé par les TPE ; adresse choisie |
| Odoo | ERP, gestion commerciale | clé (JSON-2) / session | https://www.odoo.com/documentation/ | doc | JSON-RPC et API JSON-2 (pas d'OpenAPI ; modèles lus par l'API) | actions automatisées (webhooks sortants) | ERP (belge) très répandu ; adresse choisie |
| Divalto | ERP, gestion commerciale | — | https://www.divalto.com/ | doc | — | — | ERP ; API sur partenariat |
| WaveSoft | ERP, gestion commerciale | — | https://www.wavesoft.fr/ | priv | — | — | ERP des PME |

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
| 13 | Slack | Messagerie, chat, visio | OAuth2 / clé/jeton / deux étapes / personnalisée | [documentation des méthodes](https://docs.slack.dev/reference/methods) ✓ (384 méthodes, 306 op.) ; [slack-api-specs](https://github.com/slackapi/slack-api-specs) (ancienne, exemples) | v0 (V1 ✓) | 6 : AP MK N8 NG PD ZP | 8 | fort | V1 (slack) |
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
| 77 | Plateformes agréées (norme AFNOR XP Z12-013) | Facturation, devis, facturation électronique | OAuth2 (selon la plateforme) | API normalisée par la norme XP Z12-013 (à confirmer) : un connecteur générique pour les plateformes qui la suivent | selon la plateforme | 0 : — |  | très fort | C1 reporté : norme AFNOR XP Z12-013 payante, texte de la norme nécessaire |
| 78 | Lucca | Paie, RH, temps, recrutement | — | [OpenAPI 2024-11-01](https://developers.luccasoftware.com/openapi-specs/lucca-api@2024-11-01.json) ✓ (Apache 2.0 ; 76 op. dont 1 propre ; 3 exclues) | webhooks | 1 : PD |  | très fort | C1 (lucca) |
| 79 | Chorus Pro (AIFE) | Facturation, devis, facturation électronique | OAuth2 client_credentials (PISTE) + compte technique | Swagger par API sur PISTE (https://piste.gouv.fr/) | — | 0 : — |  | très fort | C1 reporté : Swagger sur PISTE seulement, compte PISTE et compte technique Chorus Pro de qualification nécessaires |
| 80 | Yousign | Signature électronique | — | [OpenAPI v3](https://developers.youtrust.com/openapi/public-api-v3.json) ✓ (162 op. ; 16 exclues) | X-Yousign-Signature-256 | 1 : MK |  | très fort | C1 (yousign) |
| 81 | Portail public de facturation (annuaire) | Facturation, devis, facturation électronique | OAuth2 client_credentials (PISTE) | Swagger sur PISTE (à confirmer) | — | 0 : — |  | très fort | C1 reporté : Swagger sur PISTE seulement, compte PISTE nécessaire |
| 82 | Dropcontact | CRM, ventes, prospection | clé/jeton | [OpenAPI](https://developer.dropcontact.com/openapi.json) ✓ (6 op.) | — | 5 : MK N8 NG PD ZP | 2116 | très fort | C1 (dropcontact) |
| 83 | Cegid (Loop, Quadra, XRP) | Comptabilité, trésorerie, dépenses | OAuth2 | à confirmer | à vérifier | 0 : — |  | très fort | C1 reporté : portail développeur sur inscription, description non publique |
| 84 | EBP | Comptabilité, trésorerie, dépenses | OAuth2 | à confirmer | à vérifier | 0 : — |  | très fort | C1 reporté : portail API (Azure APIM) sur inscription, description non publique |
| 85 | Odoo | ERP, gestion commerciale | OAuth2 / clé/jeton / deux étapes / personnalisée | JSON-RPC et API JSON-2 (pas d'OpenAPI ; modèles lus par l'API) | actions automatisées (webhooks sortants) | 5 : AP MK N8 NG PD |  | très fort | C1 reporté : pas de description OpenAPI (JSON-RPC et JSON-2, modèles propres à chaque base), connecteur écrit à la main dans un plan propre |
| 86 | Sage (France : Sage 50, 100, Generation Experts) | Comptabilité, trésorerie, dépenses | OAuth2 | OpenAPI par produit (à confirmer) | à vérifier | 0 : — |  | très fort | C1 reporté : portail développeur inaccessible (403), Sage 50 et Sage 100 sans API publique |
| 87 | noCRM.io | CRM, ventes, prospection | clé/jeton | documentation HTML seulement | webhooks | 4 : MK NG PD ZP | 636 | très fort | C1 reporté : aucune description lisible par machine |
| 88 | Sellsy | CRM, ventes, prospection | OAuth2 / OAuth2 client_credentials | [OpenAPI v2](https://docs.sellsy.com/api/v2/dist/sellsy.v2.latest.yaml) ✓ (449 op. décrites) | — ; webhooks (NG) | 4 : MK NG PD ZP | 702 | très fort | C1 bis : reporté au lot suivant (taille du lot) |
| 89 | Procore | BTP, chantier, terrain | OAuth2 | OpenAPI par groupe de ressources (684 groupes, ≈ 2 370 chemins) | webhooks | 4 : MK NG PD ZP | 819 | très fort | C1 bis : reporté (plus de 3 000 opérations, PR propre avec périmètre [scope]) |
| 90 | INSEE Sirene | Administration, données publiques, entreprises | clé (portail API INSEE) | [OpenAPI Sirene 3.11](https://api-apimanager.insee.fr/) ✓ (8 op.) | — | 0 : — |  | très fort | C1 (insee_sirene) |
| 91 | La Poste (Colissimo, suivi, adresses) | Transport, expédition, flotte | clé | OpenAPI par API (à confirmer) | — | 0 : — |  | très fort | C2 |
| 92 | Silae | Paie, RH, temps, recrutement | OAuth2 | à confirmer | — | 0 : — |  | très fort | C2 |
| 93 | Ringover | Téléphonie, SMS, centre d'appels | clé/jeton | OpenAPI (à confirmer) | webhooks | 4 : MK NG PD ZP | 1333 | très fort | C2 |
| 94 | API Recherche d'entreprises | Administration, données publiques, entreprises | aucune | OpenAPI publiée (à confirmer) | — | 0 : — |  | très fort | C2 |
| 95 | Base adresse nationale (API Adresse) | Administration, données publiques, entreprises | aucune | OpenAPI (à confirmer) | — | 0 : — |  | très fort | C2 |
| 96 | Axonaut | ERP, gestion commerciale | — | Swagger publié (à confirmer) | webhooks | 3 : MK PD ZP | 549 | très fort | C2 |
| 97 | Factorial | Paie, RH, temps, recrutement | OAuth2 / clé/jeton | OpenAPI (à confirmer) | webhooks | 3 : MK NG ZP | 1937 | très fort | C2 |
| 98 | Sendcloud | Transport, expédition, flotte | OAuth2 client_credentials | OpenAPI publiée (à confirmer) | webhooks signés (HMAC-SHA256) | 3 : MK NG PD |  | très fort | C2 |
| 99 | HelloAsso | Paiement, encaissement | — | Swagger publié (à confirmer) | notifications | 2 : MK ZP | 717 | très fort | C2 |
| 100 | Pappers | Administration, données publiques, entreprises | — | à confirmer | — | 2 : MK ZP | 2728 | très fort | C2 |
| 101 | Dolibarr | ERP, gestion commerciale | — | Swagger intégré à chaque instance (/api/index.php/explorer) | déclencheurs (modules) | 2 : MK PD |  | très fort | C2 |
| 102 | VosFactures | Facturation, devis, facturation électronique | — | — | webhooks | 2 : MK PD |  | très fort | C2 |
| 103 | Evoliz | Facturation, devis, facturation électronique | — | à confirmer | à vérifier | 1 : ZP | 1186 | très fort | C2 |
| 104 | Weezevent | Événements, webinaires, billetterie | — | à confirmer | webhooks | 1 : ZP | 1322 | très fort | C2 |
| 105 | Sarbacane | Marketing, e-mailing, SMS | — | à confirmer | webhooks | 1 : ZP | 1644 | très fort | C2 |
| 106 | Plezi | Marketing, e-mailing, SMS | — | à vérifier | webhooks | 1 : ZP | 1855 | très fort | C3 |
| 107 | SumUp | Paiement, encaissement | — | OpenAPI publiée (à confirmer) | webhooks | 1 : PD |  | très fort | C3 |
| 108 | Abby | Facturation, devis, facturation électronique | — | à vérifier | — | 1 : MK |  | très fort | C3 |
| 109 | Bridge (Bankin') | Banque, agrégation bancaire | — | OpenAPI publiée par la documentation (à confirmer) | webhooks signés | 1 : PD |  | très fort | C3 |
| 110 | Diabolocom | Téléphonie, SMS, centre d'appels | — | à vérifier | webhooks | 1 : MK |  | très fort | C3 |
| 111 | Fieldwire | BTP, chantier, terrain | — | à confirmer | webhooks | 1 : MK |  | très fort | C3 |
| 112 | IONOS | Développement, hébergement, supervision | — | OpenAPI (à confirmer) | — | 1 : MK |  | très fort | C3 |
| 113 | Mangopay | Paiement, encaissement | — | à confirmer | notifications (GET sans signature) | 1 : MK |  | très fort | C3 |
| 114 | Mirakl | Commerce en ligne, caisse, places de marché | — | OpenAPI par API (à confirmer) | — | 1 : MK |  | très fort | C3 |
| 115 | PrestaShop | Commerce en ligne, caisse, places de marché | — | webservice XML (pas d'OpenAPI) | modules | 1 : MK |  | très fort | C3 |
| 116 | Societe.com | Administration, données publiques, entreprises | — | à vérifier | — | 1 : MK |  | très fort | C3 |
| 117 | Spendesk | Comptabilité, trésorerie, dépenses | OAuth2 | à confirmer | webhooks | 1 : NG |  | très fort | C3 |
| 118 | Tiime | Comptabilité, trésorerie, dépenses | — | à vérifier | à vérifier | 1 : MK |  | très fort | C3 |
| 119 | WiziShop | Commerce en ligne, caisse, places de marché | — | à vérifier | — | 1 : MK |  | très fort | C3 |
| 120 | ADEME (DPE, entreprises RGE) | BTP, chantier, terrain | aucune / clé | OpenAPI (data-fair) | — | 0 : — |  | très fort | C3 |
| 121 | Alma | Paiement, encaissement | clé | à confirmer | webhooks | 0 : — |  | très fort | C4 |
| 122 | Ankorstore | Commerce en ligne, caisse, places de marché | OAuth2 client_credentials | OpenAPI (à confirmer) | webhooks | 0 : — |  | très fort | C4 |
| 123 | API Carto IGN (cadastre, urbanisme) | Administration, données publiques, entreprises | aucune | Swagger publié | — | 0 : — |  | très fort | C4 |
| 124 | Boxtal | Transport, expédition, flotte | OAuth2 / clé | à confirmer | webhooks | 0 : — |  | très fort | C4 |
| 125 | Didomi | Marketing, e-mailing, SMS | OAuth2 client_credentials | OpenAPI (à confirmer) | webhooks | 0 : — |  | très fort | C4 |
| 126 | Divalto | ERP, gestion commerciale | — | — | — | 0 : — |  | très fort | C4 |
| 127 | Docage | Signature électronique | clé | à confirmer | webhooks | 0 : — |  | très fort | C4 |
| 128 | Docoon | Facturation, devis, facturation électronique | à vérifier | à vérifier | — | 0 : — |  | très fort | C4 |
| 129 | EBP Bâtiment | BTP, chantier, terrain | OAuth2 (EBP) | à confirmer | — | 0 : — |  | très fort | C4 |
| 130 | Esker | Facturation, devis, facturation électronique | à vérifier | à vérifier | — | 0 : — |  | très fort | C4 |
| 131 | Finalcad | BTP, chantier, terrain | OAuth2 | à vérifier | à vérifier | 0 : — |  | très fort | C4 |
| 132 | Fintecture | Paiement, encaissement | OAuth2 client_credentials + signature HTTP | à confirmer | webhooks signés | 0 : — |  | très fort | C4 |
| 133 | France Travail (ex-Pôle emploi) | Paie, RH, temps, recrutement | OAuth2 client_credentials | Swagger par API (à confirmer) | — | 0 : — |  | très fort | C4 |
| 134 | Gandi | Développement, hébergement, supervision | jeton (PAT) | OpenAPI publiée | webhooks | 0 : — |  | très fort | C4 |
| 135 | Generix (Invoice Services) | Facturation, devis, facturation électronique | à vérifier | à vérifier | — | 0 : — |  | très fort | C4 |
| 136 | Hiboutik | Commerce en ligne, caisse, places de marché | Basic | à confirmer | webhooks | 0 : — |  | très fort | C5 |
| 137 | HiPay | Paiement, encaissement | Basic | à confirmer | notifications signées (SHA) | 0 : — |  | très fort | C5 |
| 138 | iAdvize | Support client | OAuth2 | GraphQL et REST (à confirmer) | webhooks | 0 : — |  | très fort | C5 |
| 139 | Infomaniak | Développement, hébergement, supervision | jeton | OpenAPI (à confirmer) | — | 0 : — |  | très fort | C5 |
| 140 | Iopole | Facturation, devis, facturation électronique | OAuth2 | à vérifier | à vérifier | 0 : — |  | très fort | C5 |
| 141 | iPaidThat | Comptabilité, trésorerie, dépenses | à vérifier | à vérifier | — | 0 : — |  | très fort | C5 |
| 142 | Lemonway | Paiement, encaissement | OAuth2 client_credentials | à confirmer | notifications | 0 : — |  | très fort | C5 |
| 143 | Lex Persona | Signature électronique | à vérifier | à vérifier | — | 0 : — |  | très fort | C5 |
| 144 | Lightspeed (caisse) | Commerce en ligne, caisse, places de marché | OAuth2 | à confirmer | webhooks | 0 : — |  | très fort | C5 |
| 145 | Lyra / PayZen / Systempay | Paiement, encaissement | Basic | à confirmer | IPN signée (HMAC-SHA256) | 0 : — |  | très fort | C5 |
| 146 | Mondial Relay | Transport, expédition, flotte | clé (webservice) | SOAP et REST (à confirmer) | — | 0 : — |  | très fort | C5 |
| 147 | Météo-France | Administration, données publiques, entreprises | clé (portail) | Swagger par API | — | 0 : — |  | très fort | C5 |
| 148 | Oodrive Sign | Signature électronique | à vérifier | à vérifier | — | 0 : — |  | très fort | C5 |
| 149 | OVHcloud | Développement, hébergement, supervision | clé applicative signée (SHA1) / OAuth2 | schémas JSON (v1) et OpenAPI (v2) | — | 0 : — |  | très fort | C5 |
| 150 | PayPlug | Paiement, encaissement | clé (Bearer) | à confirmer | notification sans signature (relire l'objet par l'API) | 0 : — |  | très fort | C5 |
| 151 | PlanRadar | BTP, chantier, terrain | clé | OpenAPI (à confirmer) | webhooks | 0 : — |  | très fort | C6 |
| 152 | Powens (Budget Insight) | Banque, agrégation bancaire | jeton | à confirmer | webhooks | 0 : — |  | très fort | C6 |
| 153 | Shine | Banque, agrégation bancaire | OAuth2 | à vérifier | à vérifier | 0 : — |  | très fort | C6 |
| 154 | Stancer | Paiement, encaissement | clé (Basic) | à confirmer | à vérifier | 0 : — |  | très fort | C6 |
| 155 | Swan | Banque, agrégation bancaire | OAuth2 (client_credentials et utilisateur) | GraphQL (schéma par introspection) | webhooks | 0 : — |  | très fort | C6 |
| 156 | Treezor | Banque, agrégation bancaire | OAuth2 client_credentials | à confirmer | webhooks signés | 0 : — |  | très fort | C6 |
| 157 | Universign | Signature électronique | Basic / jeton | à confirmer | webhooks | 0 : — |  | très fort | C6 |
| 158 | Welcome to the Jungle (Welcome Kit) | Paie, RH, temps, recrutement | jeton | à confirmer | webhooks | 0 : — |  | très fort | C6 |
| 159 | Agicap | Comptabilité, trésorerie, dépenses | OAuth2 | à vérifier | à vérifier | 0 : — |  | très fort | C6 |
| 160 | Axeptio | Marketing, e-mailing, SMS | à vérifier | à vérifier | webhooks | 0 : — |  | très fort | C6 |
| 161 | Cdiscount Marketplace | Commerce en ligne, caisse, places de marché | OAuth2 | à vérifier | — | 0 : — |  | très fort | C6 |
| 162 | Chronopost | Transport, expédition, flotte | compte (webservice) | SOAP | — | 0 : — |  | très fort | C6 |
| 163 | Combo (ex-Snapshift) | Paie, RH, temps, recrutement | clé | à vérifier | à vérifier | 0 : — |  | très fort | C6 |
| 164 | Contralia (Docapost) | Signature électronique | Basic | à vérifier | à vérifier | 0 : — |  | très fort | C6 |
| 165 | Edenred (Ticket Restaurant) | Paie, RH, temps, recrutement | OAuth2 | à vérifier | à vérifier | 0 : — |  | très fort | C6 |
| 166 | Expensya | Comptabilité, trésorerie, dépenses | OAuth2 | à vérifier | à vérifier | 0 : — |  | très fort | C7 |
| 167 | Inqom | Comptabilité, trésorerie, dépenses | OAuth2 | à vérifier | — | 0 : — |  | très fort | C7 |
| 168 | Kaspr | CRM, ventes, prospection | clé | à vérifier | — | 0 : — |  | très fort | C7 |
| 169 | leboncoin (pro) | Commerce en ligne, caisse, places de marché | à vérifier | à vérifier | — | 0 : — |  | très fort | C7 |
| 170 | Libeo | Facturation, devis, facturation électronique | OAuth2 | à vérifier | à vérifier | 0 : — |  | très fort | C7 |
| 171 | Monext (Payline) | Paiement, encaissement | Basic | à vérifier | à vérifier | 0 : — |  | très fort | C7 |
| 172 | MyUnisoft | Comptabilité, trésorerie, dépenses | clé + jeton de cabinet | à vérifier | — | 0 : — |  | très fort | C7 |
| 173 | N2F | Comptabilité, trésorerie, dépenses | clé | à vérifier | — | 0 : — |  | très fort | C7 |
| 174 | Scaleway | Développement, hébergement, supervision | clé (X-Auth-Token) | OpenAPI publiée par produit | — | 0 : — |  | très fort | C7 |
| 175 | Skello | Paie, RH, temps, recrutement | clé | à vérifier | à vérifier | 0 : — |  | très fort | C7 |
| 176 | Swile | Paie, RH, temps, recrutement | OAuth2 | à vérifier | à vérifier | 0 : — |  | très fort | C7 |
| 177 | URSSAF (API Tierce déclaration, avance immédiate) | Administration, données publiques, entreprises | OAuth2 client_credentials | Swagger sur le portail (à confirmer) | — | 0 : — |  | très fort | C7 |
| 178 | Zelty | Commerce en ligne, caisse, places de marché | jeton | à vérifier | webhooks | 0 : — |  | très fort | C7 |
| 179 | Zenchef | Agenda, rendez-vous, réservation | jeton | à vérifier | webhooks | 0 : — |  | très fort | C7 |
| 180 | Telegram | Messagerie, chat, visio | clé/jeton | [APIs.guru : telegram.org](https://api.apis.guru/v2/specs/telegram.org/5.0.0/openapi.json) | jeton partagé (secret_token) | 6 : AP MK N8 NG PD ZP | 57 | fort | C7 |
| 181 | Airtable | Bureautique, notes, tableurs, bases | OAuth2 / clé/jeton | par base (métadonnées) | X-Airtable-Content-MAC (hmac-sha256=) | 6 : AP MK N8 NG PD ZP | 28 | fort | C8 |
| 182 | Mailchimp | Marketing, e-mailing, SMS | OAuth2 / clé/jeton | à confirmer | sans signature (secret dans l'adresse) | 6 : AP MK N8 NG PD ZP | 19 | fort | C8 |
| 183 | Trello | Projets, tâches, temps | Basic / OAuth1 / clé/jeton | [swagger](https://developer.atlassian.com/cloud/trello/swagger.v3.json) | X-Trello-Webhook (HMAC-SHA1 corps + adresse) | 6 : AP MK N8 NG PD ZP | 29 | fort | C8 |
| 184 | ClickUp | Projets, tâches, temps | OAuth2 / clé/jeton | [APIs.guru : clickup.com](https://api.apis.guru/v2/specs/clickup.com/1.0.0/openapi.json) | décl. N8, AP 30, PD 7 | 6 : AP MK N8 NG PD ZP | 45 | fort | C8 |
| 185 | Discord | Messagerie, chat, visio | OAuth2 / clé/jeton | — | Ed25519 (interactions) | 6 : AP MK N8 NG PD ZP | 55 | fort | C8 |
| 186 | QuickBooks | Comptabilité, trésorerie, dépenses | OAuth2 | — | intuit-signature (HMAC-SHA256 Base64) | 6 : AP MK N8 NG PD ZP | 59 | fort | C8 (intuit) |
| 187 | Calendly | Agenda, rendez-vous, réservation | OAuth2 / clé/jeton | à confirmer | Calendly-Webhook-Signature (t=, v1=) | 6 : AP MK N8 NG PD ZP | 25 | fort | C8 |
| 188 | Typeform | Formulaires, sondages | OAuth2 / clé/jeton | — | Typeform-Signature (sha256= Base64) | 6 : AP MK N8 NG PD ZP | 27 | fort | C8 |
| 189 | Asana | Projets, tâches, temps | OAuth2 / clé/jeton | [Asana/openapi](https://github.com/Asana/openapi) | X-Hook-Secret (poignée de main) + X-Hook-Signature | 6 : AP MK N8 NG PD ZP | 36 | fort | C8 |
| 190 | monday.com | Projets, tâches, temps | OAuth2 / clé/jeton | GraphQL (introspection) | décl. AP 2, PD 10 | 6 : AP MK N8 NG PD ZP | 34 | fort | C8 |
| 191 | Zoom | Messagerie, chat, visio | OAuth2 / OAuth2 client_credentials / clé/jeton | [APIs.guru : zoom.us](https://api.apis.guru/v2/specs/zoom.us/2.0.0/openapi.json) | x-zm-signature (v0) + défi endpoint.url_validation | 6 : AP MK N8 NG PD ZP | 43 | fort | C8 |
| 192 | Todoist | Projets, tâches, temps | OAuth2 / clé/jeton | — | décl. AP 1, PD 8 | 6 : AP MK N8 NG PD ZP | 77 | fort | C8 |
| 193 | Webflow | Sites web, CMS | OAuth2 / clé/jeton | [APIs.guru : webflow.com](https://api.apis.guru/v2/specs/webflow.com/2023-03-01T164537Z/openapi.json) | décl. N8, AP 1, PD 8 | 6 : AP MK N8 NG PD ZP | 35 | fort | C8 |
| 194 | ActiveCampaign | Marketing, e-mailing, SMS | clé/jeton / personnalisée | — | décl. N8, AP 13, PD 18 | 6 : AP MK N8 NG PD ZP | 46 | fort | C8 |
| 195 | Jotform | Formulaires, sondages | clé/jeton / personnalisée | — | décl. N8, AP 1, PD 1 | 6 : AP MK N8 NG PD ZP | 32 | fort | C8 |
| 196 | LinkedIn | Réseaux sociaux, publicité | OAuth2 | — | décl. PD 1 | 6 : AP MK N8 NG PD ZP | 114 | fort | C9 |
| 197 | Twilio | Téléphonie, SMS, centre d'appels | Basic / clé/jeton | [twilio-oai](https://github.com/twilio/twilio-oai) | X-Twilio-Signature (HMAC-SHA1 Base64 adresse + paramètres) | 6 : AP MK N8 NG PD ZP | 70 | fort | C9 |
| 198 | Zendesk | Support client | Basic / OAuth2 / clé/jeton / personnalisée | [oas.yaml](https://developer.zendesk.com/zendesk/oas.yaml) | X-Zendesk-Webhook-Signature (Base64, horodaté) | 6 : AP MK N8 NG PD ZP | 90 | fort | C9 |
| 199 | Acuity Scheduling | Agenda, rendez-vous, réservation | OAuth2 / clé/jeton | — | décl. N8, AP 2, PD 3 | 6 : AP MK N8 NG PD ZP | 66 | fort | C9 |
| 200 | MailerLite | Marketing, e-mailing, SMS | clé/jeton | — | décl. N8, AP 4, PD 3 | 6 : AP MK N8 NG PD ZP | 62 | fort | C9 |
| 201 | WooCommerce | Commerce en ligne, caisse, places de marché | Basic / clé/jeton / personnalisée | — | X-WC-Webhook-Signature (Base64) | 6 : AP MK N8 NG PD ZP | 85 | fort | C9 |
| 202 | Zoho CRM | CRM, ventes, prospection | OAuth2 | — | décl. AP 3, PD 9 | 6 : AP MK N8 NG PD ZP | 75 | fort | C9 (zoho) |
| 203 | Freshdesk | Support client | Basic / clé/jeton / personnalisée | — | décl. PD 4 | 6 : AP MK N8 NG PD ZP | 181 | fort | C9 |
| 204 | Zoho Books | Comptabilité, trésorerie, dépenses | OAuth2 | — | décl. PD 4 | 5 : AP MK NG PD ZP | 244 | fort | C9 (zoho) |
| 205 | Zoho Mail | Messagerie, chat, visio | OAuth2 | — | décl. AP 1, PD 1 | 5 : AP MK NG PD ZP | 178 | fort | C9 (zoho) |
| 206 | Zoho Desk | Support client | OAuth2 | — | décl. PD 12 | 5 : AP MK NG PD ZP | 320 | fort | C9 (zoho) |
| 207 | Zoho Invoice | Comptabilité, trésorerie, dépenses | OAuth2 | — | décl. AP 1, PD 2 | 5 : AP MK NG PD ZP | 398 | fort | C9 (zoho) |
| 208 | Zoho Campaigns | Marketing, e-mailing, SMS | OAuth2 | — | décl. AP 3, PD 2 | 4 : AP MK PD ZP | 272 | fort | C9 (zoho) |
| 209 | Zoho Calendar | Agenda, rendez-vous, réservation | — | — | décl. PD 2 | 4 : MK NG PD ZP | 563 | fort | C9 (zoho) |
| 210 | Zoho Recruit | Paie, RH, temps, recrutement | — | — | décl. PD 2 | 4 : MK NG PD ZP | 632 | fort | C9 (zoho) |
| 211 | Zoho Inventory | Commerce en ligne, caisse, places de marché | — | — | décl. PD 4 | 4 : MK NG PD ZP | 866 | fort | C9 (zoho) |
| 212 | Zoho People | Paie, RH, temps, recrutement | — | — | — | 4 : MK NG PD ZP | 1259 | fort | C9 (zoho) |
| 213 | Zoho Forms | Formulaires, sondages | — | — | décl. PD 1 | 3 : MK PD ZP | 175 | moyen | C9 (zoho) |
| 214 | Zoho Sheet | Bureautique, notes, tableurs, bases | — | — | décl. PD 3 | 3 : MK PD ZP | 293 | moyen | C9 (zoho) |
| 215 | Zoho Bookings | Agenda, rendez-vous, réservation | OAuth2 | — | — | 3 : AP PD ZP | 394 | moyen | C9 (zoho) |
| 216 | Zoho Sign | Signature électronique | — | — | décl. PD 3 | 3 : MK PD ZP | 511 | moyen | C9 (zoho) |
| 217 | Zoho Cliq | Messagerie, chat, visio | — | — | décl. PD 2 | 3 : MK PD ZP | 542 | moyen | C9 (zoho) |
| 218 | Zoho WorkDrive | Fichiers, documents, GED | — | — | décl. PD 2 | 3 : MK PD ZP | 685 | moyen | C9 (zoho) |
| 219 | Zoho Projects | Projets, tâches, temps | — | — | décl. PD 6 | 3 : MK PD ZP | 783 | moyen | C9 (zoho) |
| 220 | Zoho Analytics | Analytique, BI | — | — | — | 3 : MK PD ZP | 1013 | moyen | C9 (zoho) |
| 221 | Zoho Notebook | Fichiers, documents, GED | — | — | décl. PD 3 | 3 : MK PD ZP | 2085 | moyen | C9 (zoho) |
| 222 | Zoho Survey | Formulaires, sondages | — | — | décl. PD 1 | 2 : PD ZP | 1021 | moyen | C9 (zoho) |
| 223 | Zoho Meeting | Messagerie, chat, visio | — | — | — | 2 : PD ZP | 1898 | moyen | C9 (zoho) |
| 224 | Zoho Writer | Fichiers, documents, GED | — | — | — | 2 : MK ZP | 2548 | moyen | C9 (zoho) |
| 225 | zoho-bigin | CRM, ventes, prospection | — | — | décl. PD 3 | 2 : NG PD |  | moyen | C9 (zoho) |
| 226 | Zoho SalesIQ | CRM, ventes, prospection | — | — | décl. PD 1 | 2 : MK PD |  | moyen | C9 (zoho) |
| 227 | Zoho Creator | Développement, hébergement, supervision | — | — | décl. PD 2 | 3 : MK PD ZP | 497 | faible | C9 (zoho) |
| 228 | Linear | Projets, tâches, temps | OAuth2 / clé/jeton | GraphQL (introspection) | Linear-Signature (HMAC-SHA256 hex) | 6 : AP MK N8 NG PD ZP | 144 | fort | C10 |
| 229 | Intercom | Support client | OAuth2 / clé/jeton / personnalisée | [Intercom-OpenAPI](https://github.com/intercom/Intercom-OpenAPI) | X-Hub-Signature (sha1=) | 6 : AP MK N8 NG PD ZP | 115 | fort | C10 |
| 230 | BambooHR | Paie, RH, temps, recrutement | Basic / OAuth2 / clé/jeton / personnalisée | — | décl. AP 1 ; webhooks (NG) | 6 : AP MK N8 NG PD ZP | 236 | fort | C10 |
| 231 | SendGrid | Marketing, e-mailing, SMS | clé/jeton / personnalisée | [sendgrid-oai](https://github.com/twilio/sendgrid-oai) | ECDSA P-256 (vérification absente de lyxal_crypto) | 6 : AP MK N8 NG PD ZP | 174 | fort | C10 |
| 232 | SurveyMonkey | Formulaires, sondages | OAuth2 / clé/jeton | — | décl. N8, AP 1, PD 3 | 6 : AP MK N8 NG PD ZP | 162 | fort | C10 |
| 233 | Harvest | Projets, tâches, temps | OAuth2 / clé/jeton | — | décl. PD 2 | 6 : AP MK N8 NG PD ZP | 312 | fort | C10 |
| 234 | Box | Fichiers, documents, GED | OAuth2 | [box-openapi](https://github.com/box/box-openapi) | deux clés HMAC-SHA256 (primaire, secondaire) | 6 : AP MK N8 NG PD ZP | 245 | fort | C10 |
| 235 | Mailgun | Marketing, e-mailing, SMS | Basic / clé/jeton / personnalisée | — | HMAC-SHA256 (horodatage + jeton dans le corps) | 6 : AP MK N8 NG PD ZP | 261 | fort | C10 |
| 236 | Chargebee | Comptabilité, trésorerie, dépenses | Basic / clé/jeton / personnalisée | — | décl. N8, AP 8, PD 20 | 6 : AP MK N8 NG PD ZP | 223 | fort | C10 |
| 237 | Bitly | Réseaux sociaux, publicité | OAuth2 / clé/jeton / personnalisée | — | décl. AP 1 | 6 : AP MK N8 NG PD ZP | 234 | fort | C10 |
| 238 | Customer.io | Marketing, e-mailing, SMS | Basic / clé/jeton / personnalisée | — | décl. N8, AP 1 | 6 : AP MK N8 NG PD ZP | 250 | fort | C10 |
| 239 | Lemlist | CRM, ventes, prospection | Basic / clé/jeton | — | décl. N8, AP 2, PD 2 | 6 : AP MK N8 NG PD ZP | 318 | fort | C10 |
| 240 | Copper | CRM, ventes, prospection | OAuth2 / clé/jeton / personnalisée | — | décl. N8, AP 11, PD 3 | 6 : AP MK N8 NG PD ZP | 277 | fort | C10 |
| 241 | Mailjet | Marketing, e-mailing, SMS | Basic / clé/jeton | — | décl. N8, PD 1 | 6 : AP MK N8 NG PD ZP | 276 | fort | C10 |
| 242 | Databricks | Analytique, BI | OAuth2 / OAuth2 client_credentials / clé/jeton / personnalisée | — | décl. N8 | 6 : AP MK N8 NG PD ZP | 739 | fort | C10 |
| 243 | Freshservice | Support client | Basic / clé/jeton / personnalisée | — | décl. AP 8, PD 4 | 6 : AP MK N8 NG PD ZP | 503 | fort | C11 |
| 244 | PostHog | Analytique, BI | OAuth2 / clé/jeton / personnalisée | — | décl. AP 1, PD 1 | 6 : AP MK N8 NG PD ZP | 537 | fort | C11 |
| 245 | Hunter | CRM, ventes, prospection | clé/jeton | — | décl. AP 1 | 6 : AP MK N8 NG PD ZP | 765 | fort | C11 |
| 246 | Mattermost | Messagerie, chat, visio | clé/jeton / personnalisée | — | décl. PD 1 | 6 : AP MK N8 NG PD ZP | 825 | fort | C11 |
| 247 | Okta | Identité, sécurité | OAuth2 / OAuth2 client_credentials / clé/jeton / personnalisée | — | décl. AP 1, PD 1 ; webhooks (NG) | 6 : AP MK N8 NG PD ZP | 946 | fort | C11 |
| 248 | Baserow | Bureautique, notes, tableurs, bases | clé/jeton / personnalisée | — | décl. AP 7, PD 1 | 6 : AP MK N8 NG PD ZP | 1023 | fort | C11 |
| 249 | Discourse | Messagerie, chat, visio | clé/jeton / personnalisée | — | décl. AP 5, PD 3 | 6 : AP MK N8 NG PD ZP | 1177 | fort | C11 |
| 250 | Grist | Bureautique, notes, tableurs, bases | OAuth2 / clé/jeton / personnalisée | — | décl. AP 2, PD 2 | 6 : AP MK N8 NG PD ZP | 1480 | fort | C11 |
| 251 | Figma | Bureautique, notes, tableurs, bases | OAuth2 / clé/jeton | — | décl. N8, AP 5, PD 1 | 6 : AP MK N8 NG PD ZP | 1643 | fort | C11 |
| 252 | Pipedrive | CRM, ventes, prospection | OAuth2 / clé/jeton | [openapi](https://developers.pipedrive.com/docs/api/v1) | Basic sur l'adresse | 5 : AP N8 NG PD ZP | 47 | fort | C11 |
| 253 | NocoDB | Bureautique, notes, tableurs, bases | clé/jeton / personnalisée | — | décl. PD 3 | 6 : AP MK N8 NG PD ZP | 2292 | fort | C11 |
| 254 | Tally | Formulaires, sondages | clé/jeton | — | décl. AP 1, PD 1 | 5 : AP MK NG PD ZP | 63 | fort | C11 |
| 255 | Salesforce | CRM, ventes, prospection | OAuth2 / OAuth2 client_credentials / clé/jeton / deux étapes | — | décl. N8, AP 9 ; webhooks (NG) | 5 : AP MK N8 NG ZP | 30 | fort | C11 (salesforce) |
| 256 | Klaviyo | Marketing, e-mailing, SMS | OAuth2 / clé/jeton | [klaviyo/openapi](https://github.com/klaviyo/openapi) | signature (à confirmer) | 5 : AP MK NG PD ZP | 64 | fort | C11 |
| 257 | Fathom | Messagerie, chat, visio | OAuth2 / clé/jeton | — | décl. AP 1, PD 1 ; webhooks (NG) | 5 : AP MK NG PD ZP | 76 | fort | C11 |
| 258 | Smartsheet | Bureautique, notes, tableurs, bases | OAuth2 / clé/jeton | — | décl. AP 4, PD 4 | 5 : AP MK NG PD ZP | 129 | fort | C12 |
| 259 | PandaDoc | Fichiers, documents, GED | OAuth2 / clé/jeton | — | décl. AP 6, PD 5 | 5 : AP MK NG PD ZP | 103 | fort | C12 |
| 260 | Xero | Comptabilité, trésorerie, dépenses | OAuth2 / OAuth2 client_credentials | [Xero-OpenAPI](https://github.com/XeroAPI/Xero-OpenAPI) | x-xero-signature + « intent to receive » | 5 : AP MK N8 NG ZP | 78 | fort | C12 |
| 261 | Docusign | Signature électronique | OAuth2 / personnalisée | [OpenAPI-Specifications](https://github.com/docusign/OpenAPI-Specifications) | X-DocuSign-Signature-1 (HMAC-SHA256 Base64) | 5 : AP MK NG PD ZP | 104 | fort | C12 |
| 262 | Constant Contact | Marketing, e-mailing, SMS | OAuth2 | — | décl. PD 2 | 5 : AP MK NG PD ZP | 98 | fort | C12 |
| 263 | WordPress | Sites web, CMS | OAuth2 / clé/jeton / personnalisée | — | décl. AP 1 | 5 : AP MK N8 NG ZP | 111 | fort | C12 |
| 264 | Netlify | Sites web, CMS | OAuth2 / clé/jeton | [APIs.guru : netlify.com](https://api.apis.guru/v2/specs/netlify.com/2.15.0/swagger.json) | décl. N8, AP 4, PD 4 | 5 : AP MK N8 PD ZP | 95 | fort | C12 |
| 265 | Eventbrite | Événements, webinaires, billetterie | OAuth2 / clé/jeton | — | décl. N8, PD 7 | 5 : MK N8 NG PD ZP | 113 | fort | C12 |
| 266 | RingCentral | Téléphonie, SMS, centre d'appels | OAuth2 | — | décl. AP 3, PD 10 | 5 : AP MK NG PD ZP | 123 | fort | C12 |
| 267 | PDF.co | Fichiers, documents, GED | clé/jeton | — | — | 5 : AP MK NG PD ZP | 148 | fort | C12 |
| 268 | beehiiv | Marketing, e-mailing, SMS | clé/jeton | — | décl. AP 4 | 5 : AP MK NG PD ZP | 130 | fort | C12 |
| 269 | Cal.com | Agenda, rendez-vous, réservation | OAuth2 / clé/jeton | — | décl. AP 3, PD 4 ; webhooks (NG) | 5 : AP MK NG PD ZP | 145 | fort | C12 |
| 270 | TickTick | Projets, tâches, temps | OAuth2 | — | décl. AP 1, PD 2 | 5 : AP MK NG PD ZP | 143 | fort | C12 |
| 271 | Attio | CRM, ventes, prospection | OAuth2 / clé/jeton | — | décl. AP 5, PD 10 ; webhooks (NG) | 5 : AP MK NG PD ZP | 167 | fort | C12 |
| 272 | Wufoo | Formulaires, sondages | clé/jeton / personnalisée | — | décl. N8, AP 2, PD 1 | 5 : AP MK N8 PD ZP | 154 | fort | C12 |
| 273 | Clockify | Projets, tâches, temps | clé/jeton | — | décl. N8, AP 3 | 5 : AP MK N8 PD ZP | 246 | fort | C13 |
| 274 | Apify | Analytique, BI | clé/jeton / personnalisée | — | décl. AP 2, PD 2 | 5 : AP MK NG PD ZP | 270 | fort | C13 |
| 275 | PayPal | Paiement, encaissement | OAuth2 / clé/jeton | — | vérification par l'API ou certificat (à étudier) | 5 : MK N8 NG PD ZP | 169 | fort | C13 |
| 276 | GetResponse | Marketing, e-mailing, SMS | OAuth2 / clé/jeton / personnalisée | — | décl. N8, PD 4 | 5 : AP MK N8 PD ZP | 217 | fort | C13 |
| 277 | Gumroad | Commerce en ligne, caisse, places de marché | OAuth2 / clé/jeton | — | décl. N8, PD 4 | 5 : MK N8 NG PD ZP | 195 | fort | C13 |
| 278 | Formstack | Formulaires, sondages | OAuth2 / clé/jeton | — | décl. N8, AP 2, PD 2 | 5 : AP MK N8 PD ZP | 214 | fort | C13 |
| 279 | EmailOctopus | Marketing, e-mailing, SMS | clé/jeton | — | décl. AP 5, PD 3 | 5 : AP MK NG PD ZP | 216 | fort | C13 |
| 280 | Help Scout | Support client | OAuth2 | — | décl. N8, AP 4, PD 7 | 5 : AP MK N8 PD ZP | 289 | fort | C13 |
| 281 | Vimeo | Messagerie, chat, visio | Basic / OAuth2 | [APIs.guru : vimeo.com](https://api.apis.guru/v2/specs/vimeo.com/3.4/openapi.json) | décl. AP 4, PD 3 | 5 : AP MK NG PD ZP | 251 | fort | C13 |
| 282 | Streak | CRM, ventes, prospection | Basic / clé/jeton | — | décl. AP 11, PD 11 ; webhooks (NG) | 5 : AP MK NG PD ZP | 271 | fort | C13 |
| 283 | SignNow | Signature électronique | OAuth2 / personnalisée | — | décl. AP 5, PD 2 | 5 : AP MK NG PD ZP | 257 | fort | C13 |
| 284 | CloudConvert | Fichiers, documents, GED | OAuth2 / clé/jeton | — | décl. AP 3, PD 3 | 5 : AP MK NG PD ZP | 309 | fort | C13 |
| 285 | Omnisend | Marketing, e-mailing, SMS | clé/jeton | — | décl. PD 2 | 5 : AP MK NG PD ZP | 319 | fort | C13 |
| 286 | Pinterest | Réseaux sociaux, publicité | OAuth2 | — | décl. AP 3, PD 2 | 5 : AP MK NG PD ZP | 382 | fort | C13 |
| 287 | VideoAsk | Formulaires, sondages | OAuth2 | — | décl. AP 4, PD 3 ; webhooks (NG) | 5 : AP MK NG PD ZP | 315 | fort | C13 |
| 288 | Teamwork | Projets, tâches, temps | OAuth2 / personnalisée | — | décl. AP 7, PD 5 | 5 : AP MK NG PD ZP | 359 | fort | C14 |
| 289 | NetSuite | Comptabilité, trésorerie, dépenses | OAuth2 / deux étapes / jeton (TBA) / personnalisée | — | — | 5 : AP MK NG PD ZP | 356 | fort | C14 |
| 290 | BigCommerce | Commerce en ligne, caisse, places de marché | OAuth2 / personnalisée | — | décl. AP 11, PD 3 | 5 : AP MK NG PD ZP | 383 | fort | C14 |
| 291 | YouCanBookMe | CRM, ventes, prospection | Basic / aucune / clé/jeton | — | décl. AP 1, PD 2 | 5 : AP MK NG PD ZP | 334 | fort | C14 |
| 292 | Resend | Marketing, e-mailing, SMS | clé/jeton | — | décl. AP 1 | 5 : AP MK NG PD ZP | 384 | fort | C14 |
| 293 | PDFMonkey | Fichiers, documents, GED | clé/jeton | — | décl. AP 1, PD 1 | 5 : AP MK NG PD ZP | 367 | fort | C14 |
| 294 | Demio | Événements, webinaires, billetterie | Basic / clé/jeton | — | décl. PD 1 | 5 : MK N8 NG PD ZP | 375 | fort | C14 |
| 295 | Aircall | Téléphonie, SMS, centre d'appels | Basic / OAuth2 | — | décl. AP 5, PD 5 | 5 : AP MK NG PD ZP | 402 | fort | C14 |
| 296 | Wrike | Projets, tâches, temps | OAuth2 | — | décl. AP 3, PD 3 | 5 : AP MK NG PD ZP | 453 | fort | C14 |
| 297 | Canva | Fichiers, documents, GED | OAuth2 / clé/jeton | — | — | 5 : AP MK NG PD ZP | 413 | fort | C14 |
| 298 | Ashby | Paie, RH, temps, recrutement | Basic / personnalisée | — | — | 5 : AP MK NG PD ZP | 478 | fort | C14 |
| 299 | ZeroBounce | Marketing, e-mailing, SMS | clé/jeton | — | — | 5 : AP MK NG PD ZP | 467 | fort | C14 |
| 300 | Productboard | Projets, tâches, temps | OAuth2 / clé/jeton | — | décl. AP 3, PD 2 | 5 : AP MK NG PD ZP | 489 | fort | C14 |
| 301 | Cloudinary | Fichiers, documents, GED | Basic / personnalisée | — | décl. AP 2 | 5 : AP MK NG PD ZP | 526 | fort | C14 |
| 302 | Gorgias | Commerce en ligne, caisse, places de marché | Basic / OAuth2 / personnalisée | — | décl. PD 6 | 5 : AP MK NG PD ZP | 744 | fort | C14 |
| 303 | Telnyx | Téléphonie, SMS, centre d'appels | clé/jeton | [APIs.guru : telnyx.com](https://api.apis.guru/v2/specs/telnyx.com/2.0.0/openapi.json) | décl. AP 1, PD 2 | 5 : AP MK NG PD ZP | 593 | fort | C15 |
| 304 | Parseur | Fichiers, documents, GED | clé/jeton | — | décl. AP 5, PD 5 | 5 : AP MK NG PD ZP | 508 | fort | C15 |
| 305 | Zendesk Sell | CRM, ventes, prospection | OAuth2 / personnalisée | — | décl. AP 8, PD 3 | 5 : AP MK NG PD ZP | 566 | fort | C15 |
| 306 | Gong | Messagerie, chat, visio | Basic / OAuth2 / clé/jeton | — | décl. PD 1 ; webhooks (NG) | 5 : MK N8 NG PD ZP | 622 | fort | C15 |
| 307 | Affinity | CRM, ventes, prospection | Basic / clé/jeton | — | décl. N8 ; webhooks (NG) | 5 : MK N8 NG PD ZP | 558 | fort | C15 |
| 308 | Sendy | Marketing, e-mailing, SMS | clé/jeton / personnalisée | — | — | 5 : AP MK N8 PD ZP | 623 | fort | C15 |
| 309 | Missive | CRM, ventes, prospection | clé/jeton | — | décl. AP 5, PD 2 | 5 : AP MK NG PD ZP | 662 | fort | C15 |
| 310 | Crisp | Support client | Basic / personnalisée | — | décl. AP 2, PD 3 | 5 : AP MK NG PD ZP | 647 | fort | C15 |
| 311 | Agile CRM | CRM, ventes, prospection | Basic / clé/jeton | — | décl. PD 3 | 5 : MK N8 NG PD ZP | 799 | fort | C15 |
| 312 | NeverBounce | CRM, ventes, prospection | clé/jeton | — | — | 5 : AP MK NG PD ZP | 609 | fort | C15 |
| 313 | FreeAgent | Comptabilité, trésorerie, dépenses | OAuth2 | — | décl. AP 4, PD 3 | 5 : AP MK NG PD ZP | 645 | fort | C15 |
| 314 | Invoice Ninja | Comptabilité, trésorerie, dépenses | clé/jeton / personnalisée | — | décl. N8 | 5 : AP MK N8 PD ZP | 611 | fort | C15 |
| 315 | Beamer | Projets, tâches, temps | clé/jeton | — | décl. AP 1 | 5 : AP MK NG PD ZP | 665 | fort | C15 |
| 316 | Wistia | Messagerie, chat, visio | clé/jeton | — | décl. AP 2, PD 4 | 5 : AP MK NG PD ZP | 688 | fort | C15 |
| 317 | Mollie | Paiement, encaissement | OAuth2 / clé/jeton | — | sans signature (relire l'objet) | 5 : AP MK NG PD ZP | 693 | fort | C15 |
| 318 | Mautic | Marketing, e-mailing, SMS | OAuth2 / clé/jeton / personnalisée | — | décl. N8, AP 4, PD 3 | 5 : AP MK N8 PD ZP | 886 | fort | C16 |
| 319 | Workable | Paie, RH, temps, recrutement | OAuth2 / clé/jeton | — | décl. N8, AP 2 | 5 : AP MK N8 NG ZP | 837 | fort | C16 |
| 320 | Canny | Support client | clé/jeton | — | décl. AP 4, PD 3 | 5 : AP MK NG PD ZP | 1001 | fort | C16 |
| 321 | Tapfiliate | Commerce en ligne, caisse, places de marché | clé/jeton | — | décl. PD 3 | 5 : AP MK N8 PD ZP | 1082 | fort | C16 |
| 322 | Readwise | Bureautique, notes, tableurs, bases | clé/jeton | — | décl. AP 1, PD 2 | 5 : AP MK NG PD ZP | 1076 | fort | C16 |
| 323 | Kustomer | Support client | clé/jeton | — | décl. PD 5 | 5 : AP MK NG PD ZP | 1315 | fort | C16 |
| 324 | Mixpanel | Réseaux sociaux, publicité | Basic / clé/jeton | — | — | 5 : AP MK NG PD ZP | 1135 | fort | C16 |
| 325 | PhantomBuster | Marketing, e-mailing, SMS | clé/jeton | — | décl. AP 1, PD 1 | 5 : AP MK N8 PD ZP | 1170 | fort | C16 |
| 326 | ServiceNow | Projets, tâches, temps | OAuth2 / OAuth2 client_credentials / clé/jeton / deux étapes / personnalisée | — | décl. AP 3 | 5 : AP MK N8 NG ZP | 1141 | fort | C16 |
| 327 | Onfleet | Projets, tâches, temps | clé/jeton | — | décl. N8, AP 18, PD 14 | 5 : AP MK N8 PD ZP | 1222 | fort | C16 |
| 328 | Datadog | Analytique, BI | OAuth2 / clé/jeton / personnalisée | — | décl. PD 1 | 5 : AP MK NG PD ZP | 1467 | fort | C16 |
| 329 | Tableau | Analytique, BI | deux étapes / personnalisée | — | décl. AP 9, PD 2 | 5 : AP MK NG PD ZP | 1298 | fort | C16 |
| 330 | Salesloft | CRM, ventes, prospection | OAuth2 / clé/jeton | [APIs.guru : salesloft.com](https://api.apis.guru/v2/specs/salesloft.com/v2/openapi.json) | décl. PD 3 | 5 : AP MK NG PD ZP | 1424 | fort | C16 |
| 331 | Elastic Email | Messagerie, chat, visio | clé/jeton | — | décl. PD 4 | 5 : AP MK NG PD ZP | 1873 | fort | C16 |
| 332 | Everhour | Projets, tâches, temps | clé/jeton | — | décl. PD 3 | 5 : AP MK NG PD ZP | 1709 | fort | C16 |
| 333 | Clearout | CRM, ventes, prospection | clé/jeton / personnalisée | — | — | 5 : AP MK NG PD ZP | 2002 | fort | C17 |
| 334 | Vero | Messagerie, chat, visio | clé/jeton | — | décl. AP 11 | 5 : AP MK N8 PD ZP | 2067 | fort | C17 |
| 335 | Sage Intacct | Comptabilité, trésorerie, dépenses | OAuth2 / deux étapes | — | décl. AP 5 | 5 : AP MK NG PD ZP | 2544 | fort | C17 |
| 336 | Gravity Forms | Formulaires, sondages | personnalisée | — | décl. AP 1, PD 1 | 4 : AP MK PD ZP | 33 | fort | C17 |
| 337 | Square | Paiement, encaissement | OAuth2 | [APIs.guru : squareup.com](https://api.apis.guru/v2/specs/squareup.com/2.0/openapi.json) | HMAC-SHA256 (adresse + corps) | 4 : AP MK PD ZP | 74 | fort | C17 |
| 338 | Manychat | Messagerie, chat, visio | clé/jeton | — | décl. PD 1 | 4 : AP MK PD ZP | 94 | fort | C17 |
| 339 | Circle | CRM, ventes, prospection | clé/jeton | — | décl. AP 2, PD 2 | 4 : AP MK PD ZP | 97 | fort | C17 |
| 340 | Supabase | Fichiers, documents, GED | OAuth2 / clé/jeton / personnalisée | — | décl. AP 1, PD 2 | 5 : AP MK N8 NG PD |  | fort | C17 |
| 341 | Close | CRM, ventes, prospection | OAuth2 / clé/jeton | — | décl. AP 3, PD 4 | 4 : AP NG PD ZP | 105 | fort | C17 |
| 342 | Postmark | Marketing, e-mailing, SMS | clé/jeton | [APIs.guru : postmarkapp.com:account](https://api.apis.guru/v2/specs/postmarkapp.com/account/0.9.0/swagger.json) | décl. N8, PD 4 | 5 : AP MK N8 NG PD |  | fort | C17 |
| 343 | CallRail | Téléphonie, SMS, centre d'appels | clé/jeton | — | décl. PD 3 | 4 : MK NG PD ZP | 118 | fort | C17 |
| 344 | Confluence | Fichiers, documents, GED | Basic / OAuth2 / personnalisée | [swagger-v3](https://developer.atlassian.com/cloud/confluence/swagger.v3.json) | décl. AP 5, PD 3 | 5 : AP MK N8 NG PD |  | fort | C17 (atlassian) |
| 345 | Metabase | Analytique, BI | clé/jeton / personnalisée | — | — | 5 : AP MK N8 NG PD |  | fort | C17 (meta) |
| 346 | Facebook Pages | Réseaux sociaux, publicité | OAuth2 | — | — | 4 : AP MK PD ZP | 60 | moyen | C17 (meta) |
| 347 | Facebook Lead Ads | Réseaux sociaux, publicité | OAuth2 | — | X-Hub-Signature-256 + défi GET | 3 : MK N8 ZP | 14 | moyen | C17 (meta) |
| 348 | Instagram for Business | Réseaux sociaux, publicité | OAuth2 | [APIs.guru : instagram.com](https://api.apis.guru/v2/specs/instagram.com/1.0.0/swagger.json) | — | 3 : AP MK ZP | 80 | moyen | C17 (meta) |
| 349 | Facebook Conversions | Réseaux sociaux, publicité | — | — | — | 2 : MK ZP | 41 | moyen | C17 (meta) |
| 350 | Jira | Projets, tâches, temps | Basic / OAuth2 / clé/jeton | [swagger-v3](https://developer.atlassian.com/cloud/jira/platform/swagger-v3.v3.json) | décl. N8, PD 4 ; webhooks (NG) | 3 : N8 NG PD |  | moyen | C17 (atlassian) |
| 351 | Jira Data Center | Projets, tâches, temps | Basic / OAuth2 / clé/jeton / personnalisée | — | décl. AP 3 | 3 : AP NG PD |  | moyen | C17 (atlassian) |
| 352 | Facebook | Réseaux sociaux, publicité | OAuth2 / clé/jeton | — | décl. N8 | 3 : MK N8 NG |  | moyen | C17 (meta) |
| 353 | Facebook Messenger | Messagerie, chat, visio | — | — | — | 2 : MK ZP | 150 | moyen | C17 (meta) |
| 354 | Facebook Custom Audiences | Réseaux sociaux, publicité | — | — | — | 2 : MK ZP | 164 | moyen | C17 (meta) |
| 355 | Jira Service Management | Support client | Basic / personnalisée | [APIs.guru : atlassian.com:jira](https://api.apis.guru/v2/specs/atlassian.com/jira/1001.0.0-SNAPSHOT/openapi.json) | décl. AP 1 | 2 : AP ZP | 282 | moyen | C17 (atlassian) |
| 356 | Metaview | Paie, RH, temps, recrutement | OAuth2 | — | — | 2 : NG ZP | 878 | moyen | C17 (meta) |
| 357 | confluence-data-center | Projets, tâches, temps | — | — | décl. PD 4 | 2 : NG PD |  | moyen | C17 (atlassian) |
| 358 | Bitbucket | Développement, hébergement, supervision | OAuth2 / clé/jeton | [APIs.guru : bitbucket.org](https://api.apis.guru/v2/specs/bitbucket.org/2.0/openapi.json) | décl. N8, PD 11 | 4 : MK N8 NG PD |  | faible | C17 (atlassian) |
| 359 | OpsGenie | Développement, hébergement, supervision | — | — | — | 3 : MK PD ZP | 971 | faible | C17 (atlassian) |
| 360 | Statuspage | Développement, hébergement, supervision | — | — | décl. PD 2 | 2 : MK PD |  | faible | C17 (atlassian) |
| 361 | Facebook Graph Api | Autre | OAuth2 / clé/jeton | — | — | 2 : N8 PD |  | faible | C17 (meta) |
| 362 | Segment | Analytique, BI | OAuth2 / clé/jeton | — | décl. PD 1 | 5 : AP MK N8 NG PD |  | fort | C18 |
| 363 | Paddle | Paiement, encaissement | clé/jeton | — | décl. AP 5 | 5 : AP MK N8 NG PD |  | fort | C18 |
| 364 | TidyCal | Agenda, rendez-vous, réservation | clé/jeton | — | décl. AP 3, PD 2 | 4 : AP MK PD ZP | 151 | fort | C18 |
| 365 | ShipStation | Commerce en ligne, caisse, places de marché | Basic / clé/jeton | [APIs.guru : shipstation.com](https://api.apis.guru/v2/specs/shipstation.com/1.0.0/openapi.json) | décl. PD 2 ; webhooks (NG) | 4 : MK NG PD ZP | 187 | fort | C18 |
| 366 | Connecteam | Paie, RH, temps, recrutement | clé/jeton | — | décl. PD 3 | 4 : MK NG PD ZP | 201 | fort | C18 |
| 367 | Campaign Monitor | Marketing, e-mailing, SMS | clé/jeton | — | décl. AP 4, PD 3 | 4 : AP MK PD ZP | 206 | fort | C18 |
| 368 | OnceHub | CRM, ventes, prospection | clé/jeton | — | décl. AP 9, PD 13 | 4 : AP MK PD ZP | 194 | fort | C18 |
| 369 | Instantly | Messagerie, chat, visio | clé/jeton | — | décl. PD 3 | 4 : MK NG PD ZP | 208 | fort | C18 |
| 370 | Kommo | CRM, ventes, prospection | personnalisée | — | décl. AP 4 | 4 : AP MK PD ZP | 198 | fort | C18 |
| 371 | Paperform | Formulaires, sondages | clé/jeton | — | décl. AP 2, PD 3 | 4 : AP MK PD ZP | 232 | fort | C18 |
| 372 | eBay | Commerce en ligne, caisse, places de marché | OAuth2 | [APIs.guru : api.ebay.com:sell-account](https://api.apis.guru/v2/specs/api.ebay.com/sell-account/v1.9.0/openapi.json) | — | 4 : MK NG PD ZP | 233 | fort | C18 |
| 373 | Trustpilot | Formulaires, sondages | OAuth2 / OAuth2 client_credentials | — | décl. PD 8 | 4 : MK NG PD ZP | 287 | fort | C18 |
| 374 | Dialpad | Téléphonie, SMS, centre d'appels | OAuth2 | — | décl. PD 4 | 4 : MK NG PD ZP | 247 | fort | C18 |
| 375 | Amazon S3 | Fichiers, documents, GED | OIDC / clé/jeton / personnalisée | Smithy (aws/api-models-aws) | décl. AP 1 | 4 : AP MK N8 ZP | 262 | fort | C18 (aws) |
| 376 | Amazon SES | Messagerie, chat, visio | personnalisée | Smithy (aws/api-models-aws) | — | 4 : AP MK PD ZP | 830 | fort | C18 (aws) |
| 377 | Amazon SNS | Messagerie, chat, visio | personnalisée | Smithy (aws/api-models-aws) | — | 3 : AP MK ZP | 931 | moyen | C18 (aws) |
| 378 | Amazon Redshift | Analytique, BI | OIDC / personnalisée | Smithy (aws/api-models-aws) | décl. AP 2 | 3 : AP MK ZP | 1272 | moyen | C18 (aws) |
| 379 | Amazon Seller Central | Commerce en ligne, caisse, places de marché | — | Smithy (aws/api-models-aws) | — | 2 : MK ZP | 553 | moyen | C18 (aws) |
| 380 | aws | Commerce en ligne, caisse, places de marché | OAuth2 / clé/jeton | Smithy (aws/api-models-aws) | décl. PD 11 | 2 : NG PD |  | moyen | C18 (aws) |
| 381 | amazon-selling-partner | Commerce en ligne, caisse, places de marché | OAuth2 | Smithy (aws/api-models-aws) | décl. PD 2 | 2 : NG PD |  | moyen | C18 (aws) |
| 382 | amazon | Commerce en ligne, caisse, places de marché | OAuth2 | Smithy (aws/api-models-aws) | — | 2 : NG PD |  | moyen | C18 (aws) |
| 383 | Aws Iam | Identité, sécurité | Basic | Smithy (aws/api-models-aws) | — | 2 : N8 NG |  | moyen | C18 (aws) |
| 384 | AWS Lambda | Autre | OIDC / personnalisée | Smithy (aws/api-models-aws) | décl. AP 1 | 3 : AP N8 ZP | 546 | faible | C18 (aws) |
| 385 | Amazon SQS | Développement, hébergement, supervision | personnalisée | Smithy (aws/api-models-aws) | décl. AP 1 | 3 : AP MK ZP | 1194 | faible | C18 (aws) |
| 386 | Amazon Bedrock | IA | — | Smithy (aws/api-models-aws) | — | 2 : MK ZP | 2237 | faible | C18 (aws) |
| 387 | Aws Textract | Autre | OIDC / personnalisée | Smithy (aws/api-models-aws) | — | 2 : AP N8 |  | faible | C18 (aws) |
| 388 | Clay | CRM, ventes, prospection | OAuth2 / clé/jeton | — | décl. AP 1 | 4 : AP MK NG ZP | 267 | fort | C19 |
| 389 | JustCall | Téléphonie, SMS, centre d'appels | Basic | — | décl. PD 2 | 4 : MK NG PD ZP | 286 | fort | C19 |
| 390 | Drip | Marketing, e-mailing, SMS | clé/jeton | — | décl. AP 10, PD 4 | 4 : AP MK PD ZP | 322 | fort | C19 |
| 391 | Holded | Comptabilité, trésorerie, dépenses | clé/jeton | — | décl. PD 2 | 4 : MK NG PD ZP | 305 | fort | C19 |
| 392 | Front | Support client | OAuth2 / clé/jeton | — | décl. AP 5 | 4 : AP MK NG ZP | 278 | fort | C19 |
| 393 | Respond.io | CRM, ventes, prospection | personnalisée | — | décl. AP 7 | 4 : AP MK PD ZP | 279 | fort | C19 |
| 394 | Mandrill | Marketing, e-mailing, SMS | clé/jeton | [APIs.guru : mandrillapp.com](https://api.apis.guru/v2/specs/mandrillapp.com/1.0/swagger.json) | — | 4 : N8 NG PD ZP | 350 | fort | C19 |
| 395 | Booqable | Commerce en ligne, caisse, places de marché | clé/jeton | — | décl. PD 2 | 4 : MK NG PD ZP | 360 | fort | C19 |
| 396 | SimplyBook.me | Agenda, rendez-vous, réservation | personnalisée | — | décl. AP 6, PD 3 | 4 : AP MK PD ZP | 358 | fort | C19 |
| 397 | SignRequest | Signature électronique | clé/jeton | — | — | 4 : AP MK PD ZP | 373 | fort | C19 |
| 398 | Knack | Fichiers, documents, GED | personnalisée | — | décl. PD 1 | 4 : AP MK PD ZP | 397 | fort | C19 |
| 399 | Salesmsg | Téléphonie, SMS, centre d'appels | OAuth2 / deux étapes | — | décl. PD 2 | 4 : MK NG PD ZP | 411 | fort | C19 |
| 400 | Moneybird | Comptabilité, trésorerie, dépenses | OAuth2 | — | décl. PD 1 | 4 : MK NG PD ZP | 429 | fort | C19 |
| 401 | Insightly | CRM, ventes, prospection | Basic / clé/jeton | — | décl. AP 3, PD 3 | 4 : AP NG PD ZP | 409 | fort | C19 |
| 402 | Formsite | CRM, ventes, prospection | — | — | décl. AP 1 | 4 : AP MK PD ZP | 390 | fort | C19 |
| 403 | Uscreen | Commerce en ligne, caisse, places de marché | clé/jeton | — | décl. AP 5 | 4 : AP MK PD ZP | 423 | fort | C20 |
| 404 | Heartbeat | Messagerie, chat, visio | clé/jeton | — | décl. AP 5, PD 3 | 4 : AP MK PD ZP | 451 | fort | C20 |
| 405 | Shippo | Commerce en ligne, caisse, places de marché | clé/jeton | — | décl. AP 2 | 4 : AP MK NG ZP | 406 | fort | C20 |
| 406 | Better Proposals | Facturation, devis, facturation électronique | clé/jeton | — | — | 4 : MK NG PD ZP | 416 | fort | C20 |
| 407 | Judge.me | Commerce en ligne, caisse, places de marché | OAuth2 / clé/jeton | — | décl. PD 1 | 4 : MK NG PD ZP | 437 | fort | C20 |
| 408 | SendFox | Marketing, e-mailing, SMS | clé/jeton | — | — | 4 : AP MK PD ZP | 443 | fort | C20 |
| 409 | Qwilr | Facturation, devis, facturation électronique | clé/jeton | — | décl. AP 7 | 4 : AP MK PD ZP | 445 | fort | C20 |
| 410 | bexio | Comptabilité, trésorerie, dépenses | OAuth2 | — | décl. AP 7 | 4 : AP MK PD ZP | 459 | fort | C20 |
| 411 | Softr | Fichiers, documents, GED | clé/jeton | — | décl. AP 1 | 4 : AP MK PD ZP | 570 | fort | C20 |
| 412 | Short.io | Marketing, e-mailing, SMS | clé/jeton / personnalisée | — | décl. AP 1 | 4 : AP MK NG ZP | 463 | fort | C20 |
| 413 | Recharge | Commerce en ligne, caisse, places de marché | clé/jeton | — | décl. PD 3 | 4 : MK NG PD ZP | 557 | fort | C20 |
| 414 | HeyReach | Marketing, e-mailing, SMS | clé/jeton | — | — | 4 : MK NG PD ZP | 480 | fort | C20 |
| 415 | 2Chat | Commerce en ligne, caisse, places de marché | clé/jeton | — | décl. PD 3 | 4 : MK NG PD ZP | 529 | fort | C20 |
| 416 | Formstack Documents | Fichiers, documents, GED | Basic | — | décl. PD 1 | 4 : MK NG PD ZP | 535 | fort | C20 |
| 417 | Personio | Paie, RH, temps, recrutement | OAuth2 client_credentials | [APIs.guru : personio.de:authentication](https://api.apis.guru/v2/specs/personio.de/authentication/1.0/openapi.json) | décl. PD 1 | 4 : MK NG PD ZP | 552 | fort | C20 |
| 418 | Basin | Formulaires, sondages | clé/jeton | — | décl. PD 1 | 4 : MK NG PD ZP | 528 | fort | C21 |
| 419 | Bluesky | Messagerie, chat, visio | personnalisée | — | décl. AP 6, PD 3 | 4 : AP MK PD ZP | 633 | fort | C21 |
| 420 | Lemon Squeezy | Commerce en ligne, caisse, places de marché | clé/jeton | — | décl. AP 16, PD 3 | 4 : AP MK PD ZP | 569 | fort | C21 |
| 421 | Moxie | CRM, ventes, prospection | personnalisée | — | décl. AP 32, PD 2 | 4 : AP MK PD ZP | 592 | fort | C21 |
| 422 | Cloudbeds | CRM, ventes, prospection | OAuth2 | — | décl. PD 4 | 4 : MK NG PD ZP | 547 | fort | C21 |
| 423 | HTML/CSS to Image | Fichiers, documents, GED | Basic | — | — | 4 : MK NG PD ZP | 585 | fort | C21 |
| 424 | Docparser | Fichiers, documents, GED | Basic | — | décl. PD 1 | 4 : MK NG PD ZP | 606 | fort | C21 |
| 425 | Finmo | CRM, ventes, prospection | Basic | — | — | 4 : MK NG PD ZP | 571 | fort | C21 |
| 426 | Folk | CRM, ventes, prospection | clé/jeton | — | décl. AP 8 ; webhooks (NG) | 4 : AP MK NG ZP | 590 | fort | C21 |
| 427 | CleverReach | Marketing, e-mailing, SMS | OAuth2 | — | décl. PD 2 | 4 : MK NG PD ZP | 642 | fort | C21 |
| 428 | Tremendous | Paiement, encaissement | OAuth2 | — | — | 4 : MK NG PD ZP | 660 | fort | C21 |
| 429 | Salesmate | CRM, ventes, prospection | clé/jeton | — | décl. PD 2 | 4 : MK N8 PD ZP | 648 | fort | C21 |
| 430 | SendPulse | Marketing, e-mailing, SMS | personnalisée | — | décl. AP 3 | 4 : AP MK PD ZP | 641 | fort | C21 |
| 431 | Deputy | Paie, RH, temps, recrutement | OAuth2 | — | décl. PD 3 | 4 : MK NG PD ZP | 696 | fort | C21 |
| 432 | BoldSign | Signature électronique | OAuth2 | — | décl. PD 3 | 4 : MK NG PD ZP | 698 | fort | C21 |
| 433 | Recruit CRM | Paie, RH, temps, recrutement | clé/jeton | — | décl. PD 2 | 4 : MK NG PD ZP | 678 | fort | C22 |
| 434 | Dropbox Sign | Signature électronique | OAuth2 | — | — | 4 : MK NG PD ZP | 691 | fort | C22 |
| 435 | Splitwise | Comptabilité, trésorerie, dépenses | OAuth2 / clé/jeton | — | décl. AP 1 | 4 : AP MK NG ZP | 670 | fort | C22 |
| 436 | Fortnox | Comptabilité, trésorerie, dépenses | OAuth2 | — | — | 4 : MK NG PD ZP | 996 | fort | C22 |
| 437 | Attentive | Messagerie, chat, visio | OAuth2 / clé/jeton | — | — | 4 : MK NG PD ZP | 697 | fort | C22 |
| 438 | Greenhouse | Paie, RH, temps, recrutement | Basic / OAuth2 | — | décl. AP 6, PD 3 | 4 : AP NG PD ZP | 822 | fort | C22 |
| 439 | Float | Agenda, rendez-vous, réservation | clé/jeton | — | décl. PD 3 | 4 : MK NG PD ZP | 873 | fort | C22 |
| 440 | Quentn | Marketing, e-mailing, SMS | clé/jeton | — | décl. PD 1 | 4 : MK NG PD ZP | 798 | fort | C22 |
| 441 | Recurly | Paiement, encaissement | clé/jeton | — | décl. PD 4 | 4 : AP MK PD ZP | 748 | fort | C22 |
| 442 | Docupilot | Fichiers, documents, GED | Basic | — | — | 4 : MK NG PD ZP | 772 | fort | C22 |
| 443 | DocuSeal | Signature électronique | clé/jeton | — | — | 4 : MK NG PD ZP | 756 | fort | C22 |
| 444 | Moosend | Marketing, e-mailing, SMS | clé/jeton | — | — | 4 : MK NG PD ZP | 803 | fort | C22 |
| 445 | Quaderno | Comptabilité, trésorerie, dépenses | personnalisée | — | décl. PD 2 | 4 : AP MK PD ZP | 845 | fort | C22 |
| 446 | PDF4me | Fichiers, documents, GED | clé/jeton | — | — | 4 : AP MK PD ZP | 846 | fort | C22 |
| 447 | Mem | Messagerie, chat, visio | clé/jeton | — | décl. AP 2 | 4 : AP MK PD ZP | 833 | fort | C22 |
| 448 | RocketReach | CRM, ventes, prospection | clé/jeton | — | — | 4 : MK NG PD ZP | 829 | fort | C23 |
| 449 | Upsales | CRM, ventes, prospection | clé/jeton | — | — | 4 : MK NG PD ZP | 1697 | fort | C23 |
| 450 | Smoove | Marketing, e-mailing, SMS | clé/jeton | — | décl. AP 4, PD 3 | 4 : AP MK PD ZP | 900 | fort | C23 |
| 451 | SavvyCal | CRM, ventes, prospection | OAuth2 / personnalisée | — | décl. AP 3, PD 1 | 4 : AP MK PD ZP | 821 | fort | C23 |
| 452 | CloudTalk | Téléphonie, SMS, centre d'appels | Basic | — | — | 4 : MK NG PD ZP | 857 | fort | C23 |
| 453 | MailerSend | Messagerie, chat, visio | clé/jeton | — | décl. PD 8 | 4 : MK NG PD ZP | 890 | fort | C23 |
| 454 | Acumbamail | Marketing, e-mailing, SMS | clé/jeton | — | décl. PD 3 | 4 : AP MK PD ZP | 974 | fort | C23 |
| 455 | VBOUT | Marketing, e-mailing, SMS | clé/jeton | — | décl. PD 4 | 4 : AP MK PD ZP | 1041 | fort | C23 |
| 456 | Outseta | CRM, ventes, prospection | personnalisée | — | décl. AP 6, PD 3 | 4 : AP MK PD ZP | 942 | fort | C23 |
| 457 | La Growth Machine | Marketing, e-mailing, SMS | clé/jeton | — | — | 4 : MK NG PD ZP | 926 | fort | C23 |
| 458 | Pylon | Support client | clé/jeton | — | — | 4 : AP MK NG ZP | 933 | fort | C23 |
| 459 | Zulip | Messagerie, chat, visio | clé/jeton | — | — | 4 : MK N8 PD ZP | 976 | fort | C23 |
| 460 | Egnyte | Fichiers, documents, GED | OAuth2 | — | décl. PD 2 | 4 : MK NG PD ZP | 1025 | fort | C23 |
| 461 | Placid | Fichiers, documents, GED | clé/jeton | — | — | 4 : AP MK PD ZP | 989 | fort | C23 |
| 462 | Waitwhile | Paie, RH, temps, recrutement | clé/jeton | — | décl. AP 2 | 4 : AP MK PD ZP | 1233 | fort | C23 |
| 463 | Brilliant Directories | CRM, ventes, prospection | clé/jeton / personnalisée | — | — | 4 : AP NG PD ZP | 1026 | fort | C24 |
| 464 | Leadfeeder | CRM, ventes, prospection | clé/jeton | — | décl. PD 2 | 4 : MK NG PD ZP | 1009 | fort | C24 |
| 465 | Breezy HR | Paie, RH, temps, recrutement | deux étapes | — | — | 4 : MK NG PD ZP | 1035 | fort | C24 |
| 466 | Hubstaff | Paie, RH, temps, recrutement | OAuth2 | — | décl. PD 2 | 4 : MK NG PD ZP | 1071 | fort | C24 |
| 467 | APITemplate.io | Fichiers, documents, GED | personnalisée | — | — | 4 : AP MK PD ZP | 1102 | fort | C24 |
| 468 | Lob | Marketing, e-mailing, SMS | Basic | — | — | 4 : MK NG PD ZP | 1119 | fort | C24 |
| 469 | Pushcut | Messagerie, chat, visio | clé/jeton | — | décl. N8, PD 1 | 4 : MK N8 PD ZP | 1139 | fort | C24 |
| 470 | Typefully | Messagerie, chat, visio | clé/jeton | — | décl. AP 1, PD 2 | 4 : AP NG PD ZP | 1127 | fort | C24 |
| 471 | ActiveTrail | Marketing, e-mailing, SMS | clé/jeton | — | — | 4 : MK NG PD ZP | 1050 | fort | C24 |
| 472 | SuperSaaS | Agenda, rendez-vous, réservation | Basic | — | décl. PD 3 | 4 : MK NG PD ZP | 1054 | fort | C24 |
| 473 | Deel | Paie, RH, temps, recrutement | OAuth2 | — | — | 4 : MK NG PD ZP | 1562 | fort | C24 |
| 474 | Outreach | CRM, ventes, prospection | OAuth2 | — | décl. PD 3 | 4 : MK NG PD ZP | 1132 | fort | C24 |
| 475 | Clearbit | CRM, ventes, prospection | clé/jeton | — | — | 4 : MK N8 PD ZP | 1202 | fort | C24 |
| 476 | Nifty | Paie, RH, temps, recrutement | OAuth2 | — | décl. AP 3, PD 2 | 4 : AP MK PD ZP | 1273 | fort | C24 |
| 477 | Braintree | Paiement, encaissement | OAuth2 | — | décl. PD 2 | 4 : MK NG PD ZP | 1152 | fort | C24 |
| 478 | Documint | Fichiers, documents, GED | clé/jeton | — | — | 4 : MK NG PD ZP | 1184 | fort | C25 |
| 479 | ClickMeeting | Messagerie, chat, visio | clé/jeton | — | — | 4 : MK NG PD ZP | 1147 | fort | C25 |
| 480 | Ecologi | Paiement, encaissement | clé/jeton | — | — | 4 : MK NG PD ZP | 1187 | fort | C25 |
| 481 | Twist | Messagerie, chat, visio | OAuth2 | — | décl. PD 7 | 4 : MK N8 PD ZP | 1293 | fort | C25 |
| 482 | Hive | Marketing, e-mailing, SMS | OAuth2 | — | décl. PD 2 | 4 : MK NG PD ZP | 1242 | fort | C25 |
| 483 | Accelo | Facturation, devis, facturation électronique | OAuth2 | — | décl. PD 2 | 4 : MK NG PD ZP | 1415 | fort | C25 |
| 484 | Bland AI | Support client | clé/jeton | — | — | 4 : AP NG PD ZP | 1309 | fort | C25 |
| 485 | Brex | Comptabilité, trésorerie, dépenses | OAuth2 / clé/jeton | — | décl. PD 1 | 4 : MK NG PD ZP | 1776 | fort | C25 |
| 486 | MessageBird | Téléphonie, SMS, centre d'appels | clé/jeton | — | décl. PD 1 | 4 : MK N8 PD ZP | 1380 | fort | C25 |
| 487 | FullEnrich | CRM, ventes, prospection | clé/jeton | — | — | 4 : MK NG PD ZP | 1402 | fort | C25 |
| 488 | Callingly | CRM, ventes, prospection | clé/jeton | — | décl. PD 4 | 4 : MK NG PD ZP | 1427 | fort | C25 |
| 489 | Kickbox | Messagerie, chat, visio | clé/jeton | — | — | 4 : MK NG PD ZP | 1423 | fort | C25 |
| 490 | CommCare | Formulaires, sondages | Basic | — | — | 4 : MK NG PD ZP | 1395 | fort | C25 |
| 491 | Shipday | Commerce en ligne, caisse, places de marché | clé/jeton | — | — | 4 : MK NG PD ZP | 1435 | fort | C25 |
| 492 | Files.com | Fichiers, documents, GED | clé/jeton | [APIs.guru : files.com](https://api.apis.guru/v2/specs/files.com/0.0.1/openapi.json) | — | 4 : MK NG PD ZP | 1434 | fort | C25 |
| 493 | Descript | Messagerie, chat, visio | clé/jeton | — | décl. AP 1 | 4 : AP MK PD ZP | 1510 | fort | C26 |
| 494 | Documentero | Fichiers, documents, GED | clé/jeton | — | — | 4 : MK NG PD ZP | 1569 | fort | C26 |
| 495 | Kizeo Forms | Formulaires, sondages | clé/jeton | — | décl. AP 6, PD 2 | 4 : AP MK PD ZP | 1722 | fort | C26 |
| 496 | Flexmail | Marketing, e-mailing, SMS | Basic | — | décl. PD 3 | 4 : MK NG PD ZP | 1842 | fort | C26 |
| 497 | Drift | Support client | OAuth2 / clé/jeton | — | décl. PD 2 | 4 : MK N8 PD ZP | 1810 | fort | C26 |
| 498 | Refiner | Formulaires, sondages | clé/jeton | — | décl. PD 2 | 4 : MK NG PD ZP | 1823 | fort | C26 |
| 499 | Feathery | Formulaires, sondages | OAuth2 client_credentials / clé/jeton | — | décl. AP 3 | 4 : AP NG PD ZP | 1733 | fort | C26 |
| 500 | Klenty | CRM, ventes, prospection | personnalisée | — | décl. PD 2 | 4 : AP MK PD ZP | 1849 | fort | C26 |
| 501 | Expensify | Comptabilité, trésorerie, dépenses | Basic | — | — | 4 : MK NG PD ZP | 1957 | fort | C26 |
| 502 | Emailable | Marketing, e-mailing, SMS | clé/jeton | — | — | 4 : MK NG PD ZP | 1825 | fort | C26 |
| 503 | numverify | Messagerie, chat, visio | clé/jeton | — | — | 4 : MK NG PD ZP | 1775 | fort | C26 |
| 504 | Mailercloud | Marketing, e-mailing, SMS | clé/jeton | — | — | 4 : MK NG PD ZP | 1875 | fort | C26 |
| 505 | remove.bg | Fichiers, documents, GED | clé/jeton | [APIs.guru : remove.bg](https://api.apis.guru/v2/specs/remove.bg/1.0.0/openapi.json) | — | 4 : MK NG PD ZP | 1819 | fort | C26 |
| 506 | DocuGenerate | Fichiers, documents, GED | clé/jeton | — | décl. PD 2 | 4 : MK NG PD ZP | 2031 | fort | C26 |
| 507 | LiveSwitch | Messagerie, chat, visio | OAuth2 | — | — | 4 : MK NG PD ZP | 1914 | fort | C26 |
| 508 | Thankster | Fichiers, documents, GED | clé/jeton | — | — | 4 : AP MK PD ZP | 1803 | fort | C27 |
| 509 | People Data Labs | CRM, ventes, prospection | clé/jeton | — | — | 4 : MK NG PD ZP | 1910 | fort | C27 |
| 510 | Uploadcare | Fichiers, documents, GED | clé/jeton | — | décl. PD 1 | 4 : MK NG PD ZP | 1907 | fort | C27 |
| 511 | QuickChart | Fichiers, documents, GED | — | [APIs.guru : quickchart.io](https://api.apis.guru/v2/specs/quickchart.io/1.0.0/openapi.json) | — | 4 : MK N8 PD ZP | 1905 | fort | C27 |
| 512 | Detrack | Agenda, rendez-vous, réservation | clé/jeton | — | — | 4 : MK NG PD ZP | 1918 | fort | C27 |
| 513 | Linkly | Marketing, e-mailing, SMS | clé/jeton | — | décl. PD 2 | 4 : MK NG PD ZP | 2171 | fort | C27 |
| 514 | E-goi | Marketing, e-mailing, SMS | clé/jeton | — | — | 4 : MK N8 PD ZP | 1992 | fort | C27 |
| 515 | MillionVerifier | Messagerie, chat, visio | clé/jeton | — | — | 4 : AP MK NG ZP | 1995 | fort | C27 |
| 516 | Bouncer | Marketing, e-mailing, SMS | clé/jeton | — | — | 4 : MK NG PD ZP | 2078 | fort | C27 |
| 517 | KrispCall | Téléphonie, SMS, centre d'appels | personnalisée | — | décl. AP 5, PD 4 | 4 : AP MK PD ZP | 2196 | fort | C27 |
| 518 | Templated | Fichiers, documents, GED | clé/jeton | — | — | 4 : MK NG PD ZP | 2182 | fort | C27 |
| 519 | Plivo | Téléphonie, SMS, centre d'appels | clé/jeton | — | décl. PD 2 | 4 : MK N8 PD ZP | 2233 | fort | C27 |
| 520 | Dub | Marketing, e-mailing, SMS | clé/jeton | — | décl. AP 2 | 4 : AP MK PD ZP | 2201 | fort | C27 |
| 521 | DocsAutomator | Fichiers, documents, GED | clé/jeton | — | — | 4 : MK NG PD ZP | 2253 | fort | C27 |
| 522 | Endorsal | Marketing, e-mailing, SMS | clé/jeton | — | décl. PD 1 | 4 : MK NG PD ZP | 2301 | fort | C27 |
| 523 | Sellercloud | Commerce en ligne, caisse, places de marché | deux étapes | — | décl. PD 2 | 4 : MK NG PD ZP | 2535 | fort | C28 |
| 524 | Drupal | Commerce en ligne, caisse, places de marché | deux étapes / personnalisée | — | décl. AP 3 | 4 : AP MK NG ZP | 2252 | fort | C28 |
| 525 | BigMailer | Marketing, e-mailing, SMS | clé/jeton | — | décl. PD 1 | 4 : MK NG PD ZP | 2408 | fort | C28 |
| 526 | CoinGecko | Commerce en ligne, caisse, places de marché | — | — | — | 4 : MK N8 PD ZP | 2771 | fort | C28 |
| 527 | EspoCRM | CRM, ventes, prospection | clé/jeton | — | décl. PD 1 | 4 : MK NG PD ZP | 2594 | fort | C28 |
| 528 | OpnForm | Formulaires, sondages | personnalisée | — | décl. AP 1, PD 1 | 4 : AP MK PD ZP | 2516 | fort | C28 |
| 529 | Prospeo | CRM, ventes, prospection | clé/jeton | — | — | 4 : MK NG PD ZP | 2790 | fort | C28 |
| 530 | Document360 | Support client | clé/jeton | — | décl. PD 1 | 4 : MK NG PD ZP | 2821 | fort | C28 |
| 531 | Abyssale | Fichiers, documents, GED | clé/jeton | — | — | 4 : MK NG PD ZP | 2781 | fort | C28 |
| 532 | Documenso | Signature électronique | clé/jeton | — | décl. PD 3 | 4 : MK NG PD ZP | 2816 | fort | C28 |
| 533 | BoloForms | Signature électronique | clé/jeton | — | décl. PD 3 | 4 : MK NG PD ZP | 2877 | fort | C28 |
| 534 | Enginemailer | Marketing, e-mailing, SMS | clé/jeton | — | — | 4 : MK NG PD ZP | 2748 | fort | C28 |
| 535 | Pushinator | Messagerie, chat, visio | clé/jeton | — | — | 4 : MK NG PD ZP | 2789 | fort | C28 |
| 536 | Smaily | Marketing, e-mailing, SMS | personnalisée | — | — | 4 : AP MK PD ZP | 2895 | fort | C28 |
| 537 | UpLead | CRM, ventes, prospection | clé/jeton | — | — | 4 : MK N8 PD ZP | 2873 | fort | C28 |
| 538 | Lever | Paie, RH, temps, recrutement | Basic / OAuth2 / personnalisée | — | — | 4 : AP MK NG PD |  | fort | C29 |
| 539 | Wealthbox | CRM, ventes, prospection | OAuth2 / clé/jeton | — | décl. AP 4, PD 9 | 4 : AP MK NG PD |  | fort | C29 |
| 540 | Raindrop | Fichiers, documents, GED | OAuth2 | — | décl. PD 2 | 4 : AP N8 NG PD |  | fort | C29 |
| 541 | Wise | Banque, agrégation bancaire | clé/jeton | — | décl. N8, PD 3 | 4 : MK N8 NG PD |  | fort | C29 |
| 542 | Reply.io | CRM, ventes, prospection | clé/jeton | — | décl. PD 8 | 4 : AP MK NG PD |  | fort | C29 |
| 543 | Freshsales | CRM, ventes, prospection | Basic / clé/jeton | — | décl. AP 5 | 4 : AP MK NG PD |  | fort | C29 |
| 544 | Lokalise | Fichiers, documents, GED | OAuth2 / clé/jeton | — | décl. AP 3, PD 3 | 4 : AP MK NG PD |  | fort | C29 |
| 545 | PredictLeads | CRM, ventes, prospection | Basic / personnalisée | — | décl. PD 4 | 4 : AP MK NG PD |  | fort | C29 |
| 546 | ConvertAPI | Fichiers, documents, GED | clé/jeton | — | — | 4 : AP MK NG PD |  | fort | C29 |
| 547 | Formbricks | Formulaires, sondages | clé/jeton / personnalisée | — | décl. AP 3, PD 1 | 4 : AP MK NG PD |  | fort | C29 |
| 548 | Carbone | Fichiers, documents, GED | clé/jeton | — | — | 4 : AP MK NG PD |  | fort | C29 |
| 549 | Emelia | CRM, ventes, prospection | clé/jeton | — | décl. N8 | 4 : MK N8 NG PD |  | fort | C29 |
| 550 | Matrix | Messagerie, chat, visio | clé/jeton / personnalisée | — | — | 4 : AP MK N8 PD |  | fort | C29 |
| 551 | Zuora | Paiement, encaissement | OAuth2 client_credentials / personnalisée | — | — | 4 : AP MK NG PD |  | fort | C29 |
| 552 | GoCardless | Paiement, encaissement | — | — | Webhook-Signature (HMAC-SHA256 hex) | 2 : MK ZP | 302 | fort | C29 |
| 553 | PagerDuty | Développement, hébergement, supervision | OAuth2 / clé/jeton | [api-schema](https://github.com/PagerDuty/api-schema) | décl. AP 3, PD 2 ; webhooks (NG) | 6 : AP MK N8 NG PD ZP | 275 | moyen | C30 |
| 554 | Pushover | Messagerie, chat, visio | clé/jeton / personnalisée | — | — | 6 : AP MK N8 NG PD ZP | 176 | moyen | C30 |
| 555 | GitLab | Développement, hébergement, supervision | OAuth2 / clé/jeton | [APIs.guru : gitlab.com](https://api.apis.guru/v2/specs/gitlab.com/v3/swagger.json) | décl. N8, AP 1, PD 10 ; webhooks (NG) | 6 : AP MK N8 NG PD ZP | 485 | moyen | C30 |
| 556 | Quickbase | Développement, hébergement, supervision | clé/jeton / personnalisée | — | décl. AP 2, PD 1 | 6 : AP MK N8 NG PD ZP | 422 | moyen | C30 |
| 557 | Bubble | Développement, hébergement, supervision | clé/jeton | — | — | 6 : AP MK N8 NG PD ZP | 479 | moyen | C30 |
| 558 | Bannerbear | Fichiers, documents, GED | clé/jeton | — | décl. AP 1 | 6 : AP MK N8 NG PD ZP | 777 | moyen | C30 |
| 559 | OpenAI | Développement, hébergement, supervision | clé/jeton | [APIs.guru : openai.com](https://api.apis.guru/v2/specs/openai.com/1.2.0/openapi.json) | décl. PD 4 | 5 : AP MK NG PD ZP | 48 | moyen | C30 |
| 560 | Contentful | Développement, hébergement, supervision | OAuth2 / clé/jeton / personnalisée | — | — | 6 : AP MK N8 NG PD ZP | 1828 | moyen | C30 |
| 561 | Mistral AI | IA | clé/jeton / personnalisée | — | décl. PD 3 | 6 : AP MK N8 NG PD ZP | 2023 | moyen | C30 |
| 562 | DeepL | IA | clé/jeton / personnalisée | — | — | 6 : AP MK N8 NG PD ZP | 2918 | moyen | C30 |
| 563 | Anthropic Claude | IA | clé/jeton | — | — | 5 : AP MK NG PD ZP | 89 | moyen | C30 |
| 564 | Razorpay | Paiement, encaissement | Basic / personnalisée | — | — | 5 : AP MK NG PD ZP | 368 | moyen | C30 |
| 565 | Retell AI | Messagerie, chat, visio | clé/jeton / personnalisée | — | décl. AP 3, PD 1 | 5 : AP MK NG PD ZP | 378 | moyen | C30 |
| 566 | OpenRouter | IA | clé/jeton | — | — | 5 : AP MK NG PD ZP | 712 | moyen | C30 |
| 567 | Pushbullet | Messagerie, chat, visio | OAuth2 / clé/jeton | — | décl. AP 1 | 5 : AP MK N8 PD ZP | 473 | moyen | C30 |
| 568 | ElevenLabs | IA | clé/jeton / personnalisée | [APIs.guru : elevenlabs.io](https://api.apis.guru/v2/specs/elevenlabs.io/1.0/openapi.json) | décl. PD 1 | 5 : AP MK NG PD ZP | 689 | moyen | C31 |
| 569 | Browse AI | Développement, hébergement, supervision | clé/jeton | — | décl. AP 2, PD 2 | 5 : AP MK NG PD ZP | 502 | moyen | C31 |
| 570 | AssemblyAI | IA | clé/jeton | — | décl. PD 1 | 5 : AP MK NG PD ZP | 701 | moyen | C31 |
| 571 | Firecrawl | Développement, hébergement, supervision | clé/jeton | — | — | 5 : AP MK NG PD ZP | 870 | moyen | C31 |
| 572 | Vapi | Messagerie, chat, visio | clé/jeton | — | décl. PD 1 | 5 : AP MK NG PD ZP | 936 | moyen | C31 |
| 573 | HeyGen | IA | OAuth2 / clé/jeton | — | décl. AP 2, PD 3 | 5 : AP MK NG PD ZP | 1047 | moyen | C31 |
| 574 | Airparser | Développement, hébergement, supervision | clé/jeton | — | décl. AP 1, PD 1 | 5 : AP MK NG PD ZP | 1205 | moyen | C31 |
| 575 | Gamma | Fichiers, documents, GED | clé/jeton / personnalisée | — | — | 5 : AP MK NG PD ZP | 1204 | moyen | C31 |
| 576 | Deepgram | Fichiers, documents, GED | clé/jeton | — | — | 5 : AP MK NG PD ZP | 1493 | moyen | C31 |
| 577 | DeepSeek | IA | clé/jeton | — | — | 5 : AP MK NG PD ZP | 1413 | moyen | C31 |
| 578 | Supadata | Fichiers, documents, GED | clé/jeton | — | — | 5 : AP MK NG PD ZP | 1630 | moyen | C31 |
| 579 | Fireberry | CRM, ventes, prospection | clé/jeton | — | décl. AP 1 | 5 : AP MK NG PD ZP | 1831 | moyen | C31 |
| 580 | Tavily | IA | clé/jeton | — | — | 5 : AP MK NG PD ZP | 1765 | moyen | C31 |
| 581 | Exa | IA | clé/jeton | — | décl. AP 1 | 5 : AP MK NG PD ZP | 2069 | moyen | C31 |
| 582 | 0CodeKit | ERP, gestion commerciale | clé/jeton | — | — | 5 : AP MK NG PD ZP | 2593 | moyen | C31 |
| 583 | Gladia | IA | clé/jeton | — | — | 5 : AP MK NG PD ZP | 2792 | moyen | C32 |
| 584 | Follow Up Boss | CRM, ventes, prospection | OAuth2 | — | — | 4 : MK NG PD ZP | 73 | moyen | C32 |
| 585 | ServiceM8 | Paie, RH, temps, recrutement | OAuth2 | — | décl. PD 5 | 4 : MK NG PD ZP | 182 | moyen | C32 |
| 586 | Strava | Réseaux sociaux, publicité | OAuth2 | — | décl. N8 | 4 : MK N8 NG ZP | 86 | moyen | C32 |
| 587 | Buffer | Réseaux sociaux, publicité | OAuth2 / clé/jeton | — | décl. AP 3 | 4 : AP MK NG ZP | 88 | moyen | C32 |
| 588 | ThriveCart | Paiement, encaissement | OAuth2 / clé/jeton | — | — | 4 : MK NG PD ZP | 93 | moyen | C32 |
| 589 | Systeme.io | Sites web, CMS | clé/jeton | — | décl. AP 6 | 4 : AP MK PD ZP | 124 | moyen | C32 |
| 590 | Granola | Bureautique, notes, tableurs, bases | OAuth2 / clé/jeton | — | décl. AP 2 ; webhooks (NG) | 4 : AP NG PD ZP | 131 | moyen | C32 |
| 591 | Airtop | Développement, hébergement, supervision | clé/jeton | — | décl. PD 1 | 5 : AP MK N8 NG PD |  | moyen | C32 |
| 592 | Housecall Pro | CRM, ventes, prospection | clé/jeton | — | — | 4 : AP MK PD ZP | 134 | moyen | C32 |
| 593 | Keap | CRM, ventes, prospection | OAuth2 | — | décl. N8 | 4 : MK N8 NG ZP | 149 | moyen | C32 |
| 594 | Motion | Projets, tâches, temps | clé/jeton | — | décl. AP 1, PD 1 | 4 : AP MK PD ZP | 180 | moyen | C32 |
| 595 | Podio | Projets, tâches, temps | OAuth2 | — | décl. AP 6, PD 7 | 4 : AP MK PD ZP | 211 | moyen | C32 |
| 596 | JobNimbus | CRM, ventes, prospection | clé/jeton | — | décl. PD 7 | 4 : MK NG PD ZP | 200 | moyen | C32 |
| 597 | Apollo | Analytique, BI | OAuth2 / clé/jeton | — | — | 4 : AP MK NG ZP | 184 | moyen | C32 |
| 598 | Bloomerang | Paiement, encaissement | clé/jeton | — | décl. PD 3 | 4 : AP MK PD ZP | 215 | moyen | C33 |
| 599 | CompanyCam | Bureautique, notes, tableurs, bases | clé/jeton | — | décl. PD 6 | 4 : MK NG PD ZP | 199 | moyen | C33 |
| 600 | WhatConverts | CRM, ventes, prospection | personnalisée | — | décl. AP 2, PD 2 | 4 : AP MK PD ZP | 207 | moyen | C33 |
| 601 | Luma | Projets, tâches, temps | clé/jeton | — | — | 4 : MK NG PD ZP | 240 | moyen | C33 |
| 602 | Ghost | Sites web, CMS | JWT / clé/jeton | — | — | 4 : MK N8 NG ZP | 225 | moyen | C33 |
| 603 | FreshBooks | Comptabilité, trésorerie, dépenses | OAuth2 | — | décl. PD 1 | 4 : MK NG PD ZP | 324 | moyen | C33 |
| 604 | Tumblr | Réseaux sociaux, publicité | OAuth2 | — | — | 4 : MK NG PD ZP | 335 | moyen | C33 |
| 605 | MeisterTask | Projets, tâches, temps | OAuth2 | — | décl. AP 9, PD 4 | 4 : AP MK PD ZP | 493 | moyen | C33 |
| 606 | GIPHY | Réseaux sociaux, publicité | clé/jeton | [APIs.guru : giphy.com](https://api.apis.guru/v2/specs/giphy.com/1.0/openapi.json) | — | 4 : MK NG PD ZP | 439 | moyen | C33 |
| 607 | SEMrush | Analytique, BI | clé/jeton | — | — | 4 : MK NG PD ZP | 450 | moyen | C33 |
| 608 | Pendo | Analytique, BI | OAuth2 client_credentials / clé/jeton | [APIs.guru : pendo.io](https://api.apis.guru/v2/specs/pendo.io/1.0.0/swagger.json) | — | 4 : AP NG PD ZP | 650 | moyen | C33 |
| 609 | SmartSuite | Bureautique, notes, tableurs, bases | personnalisée | — | décl. AP 2, PD 2 | 4 : AP MK PD ZP | 709 | moyen | C33 |
| 610 | Shortcut | Projets, tâches, temps | clé/jeton | — | décl. PD 1 | 4 : MK NG PD ZP | 831 | moyen | C33 |
| 611 | Ninox | Bureautique, notes, tableurs, bases | clé/jeton | — | décl. AP 1, PD 2 | 4 : AP MK PD ZP | 849 | moyen | C33 |
| 612 | Guru | Bureautique, notes, tableurs, bases | Basic | — | décl. PD 3 | 4 : MK NG PD ZP | 985 | moyen | C33 |
| 613 | ChartMogul | Réseaux sociaux, publicité | Basic | — | — | 4 : MK NG PD ZP | 1369 | moyen | C34 |
| 614 | Dovetail | Projets, tâches, temps | clé/jeton | — | — | 4 : MK NG PD ZP | 982 | moyen | C34 |
| 615 | Databox | Analytique, BI | clé/jeton | — | — | 4 : MK NG PD ZP | 1069 | moyen | C34 |
| 616 | Amazing Marvin | Projets, tâches, temps | clé/jeton | — | — | 4 : MK NG PD ZP | 1257 | moyen | C34 |
| 617 | Beeminder | Projets, tâches, temps | OAuth2 / clé/jeton | — | — | 4 : MK N8 PD ZP | 1319 | moyen | C34 |
| 618 | Hootsuite | Réseaux sociaux, publicité | OAuth2 | — | décl. AP 2, PD 1 | 4 : AP MK PD ZP | 1465 | moyen | C34 |
| 619 | Sea Table | Bureautique, notes, tableurs, bases | clé/jeton | — | décl. N8, PD 2 | 4 : MK N8 PD ZP | 1481 | moyen | C34 |
| 620 | BugHerd | Projets, tâches, temps | Basic | — | décl. PD 3 | 4 : MK NG PD ZP | 1565 | moyen | C34 |
| 621 | Taskade | Projets, tâches, temps | clé/jeton | — | décl. AP 6, PD 1 | 4 : AP MK PD ZP | 1623 | moyen | C34 |
| 622 | Eventzilla | Événements, webinaires, billetterie | clé/jeton | — | décl. PD 3 | 4 : MK NG PD ZP | 2076 | moyen | C34 |
| 623 | Stackby | Bureautique, notes, tableurs, bases | clé/jeton | — | — | 4 : MK N8 PD ZP | 2492 | moyen | C34 |
| 624 | DigitalOcean | Sites web, CMS | OAuth2 / clé/jeton | [APIs.guru : digitalocean.com](https://api.apis.guru/v2/specs/digitalocean.com/2.0/openapi.json) | — | 4 : AP NG PD ZP | 2762 | moyen | C34 |
| 625 | Aha! | Projets, tâches, temps | OAuth2 | — | — | 4 : MK NG PD ZP | 2618 | moyen | C34 |
| 626 | Favro | Projets, tâches, temps | Basic | — | — | 4 : MK NG PD ZP | 2772 | moyen | C34 |
| 627 | Flodesk | Marketing, e-mailing, SMS | — | — | décl. PD 3 | 3 : MK PD ZP | 51 | moyen | C34 |
| 628 | Kit | Marketing, e-mailing, SMS | clé/jeton | — | — | 3 : MK NG ZP | 58 | moyen | C35 |
| 629 | Wix | Commerce en ligne, caisse, places de marché | deux étapes | — | — | 3 : MK NG ZP | 67 | moyen | C35 |
| 630 | Jobber | CRM, ventes, prospection | OAuth2 | — | — ; webhooks (NG) | 3 : MK NG ZP | 91 | moyen | C35 |
| 631 | WPForms | Formulaires, sondages | — | — | — | 3 : MK PD ZP | 106 | moyen | C35 |
| 632 | Coda | Bureautique, notes, tableurs, bases | clé/jeton | — | décl. AP 1, PD 1 | 4 : AP N8 NG PD |  | moyen | C35 |
| 633 | Cognito Forms | Formulaires, sondages | clé/jeton | — | décl. AP 2 | 3 : AP MK ZP | 117 | moyen | C35 |
| 634 | Unbounce | Formulaires, sondages | — | — | décl. PD 1 | 3 : MK PD ZP | 138 | moyen | C35 |
| 635 | Wave | Comptabilité, trésorerie, dépenses | — | — | décl. PD 2 | 3 : MK PD ZP | 139 | moyen | C35 |
| 636 | ClickSend SMS | Téléphonie, SMS, centre d'appels | Basic | [APIs.guru : clicksend.com](https://api.apis.guru/v2/specs/clicksend.com/1.0.0/openapi.json) | décl. AP 1 | 3 : AP MK ZP | 133 | moyen | C35 |
| 637 | Whop | Commerce en ligne, caisse, places de marché | — | — | décl. PD 4 | 3 : MK PD ZP | 158 | moyen | C35 |
| 638 | Fillout Forms | Formulaires, sondages | clé/jeton | — | décl. AP 1 | 3 : AP MK ZP | 137 | moyen | C35 |
| 639 | UptimeRobot | Analytique, BI | clé/jeton | — | — | 4 : AP N8 NG PD |  | moyen | C35 |
| 640 | Lofty | CRM, ventes, prospection | clé/jeton | — | — | 3 : AP MK ZP | 141 | moyen | C35 |
| 641 | SerpApi | Analytique, BI | clé/jeton | — | — | 4 : AP MK NG PD |  | moyen | C35 |
| 642 | Clio | CRM, ventes, prospection | OAuth2 | — | décl. PD 3 | 3 : NG PD ZP | 157 | moyen | C35 |
| 643 | NASA | Analytique, BI | clé/jeton | [APIs.guru : nasa.gov:apod](https://api.apis.guru/v2/specs/nasa.gov/apod/1.0.0/openapi.json) | — | 4 : MK N8 NG PD |  | moyen | C36 |
| 644 | Basecamp | Projets, tâches, temps | OAuth2 | — | décl. PD 6 | 3 : NG PD ZP | 179 | moyen | C36 |
| 645 | Chatwork | Messagerie, chat, visio | — | — | décl. PD 2 | 3 : MK PD ZP | 170 | moyen | C36 |
| 646 | Evernote | Fichiers, documents, GED | — | — | décl. PD 3 | 3 : MK PD ZP | 202 | moyen | C36 |
| 647 | ServiceTitan | CRM, ventes, prospection | — | — | — | 3 : MK PD ZP | 171 | moyen | C36 |
| 648 | Givebutter | Paiement, encaissement | — | — | — | 3 : MK PD ZP | 191 | moyen | C36 |
| 649 | AWeber | Marketing, e-mailing, SMS | — | — | décl. PD 2 | 3 : MK PD ZP | 203 | moyen | C36 |
| 650 | Formidable Forms | Formulaires, sondages | — | — | — | 3 : MK PD ZP | 185 | moyen | C36 |
| 651 | ClickFunnels | Messagerie, chat, visio | personnalisée | — | décl. AP 8, PD 3 | 3 : AP PD ZP | 196 | moyen | C36 |
| 652 | AgencyZoom | CRM, ventes, prospection | deux étapes | — | — | 3 : MK NG ZP | 190 | moyen | C36 |
| 653 | LearnWorlds | Commerce en ligne, caisse, places de marché | — | — | — | 3 : MK PD ZP | 205 | moyen | C36 |
| 654 | Ecwid | Commerce en ligne, caisse, places de marché | — | — | décl. PD 1 | 3 : MK PD ZP | 220 | moyen | C36 |
| 655 | Pipefy | Projets, tâches, temps | — | — | décl. PD 7 | 3 : MK PD ZP | 304 | moyen | C36 |
| 656 | Instapaper | Marketing, e-mailing, SMS | — | — | — | 3 : MK PD ZP | 222 | moyen | C36 |
| 657 | Ticket Tailor | CRM, ventes, prospection | — | — | décl. PD 1 | 3 : MK PD ZP | 230 | moyen | C36 |
| 658 | Teamleader Focus | Facturation, devis, facturation électronique | OAuth2 | — | décl. PD 7 | 3 : NG PD ZP | 337 | moyen | C37 |
| 659 | SamCart | Commerce en ligne, caisse, places de marché | — | — | — | 3 : MK PD ZP | 235 | moyen | C37 |
| 660 | Toggl Track | Projets, tâches, temps | Basic / clé/jeton / personnalisée | — | décl. AP 7 | 3 : AP NG ZP | 242 | moyen | C37 |
| 661 | Bigin by Zoho CRM | CRM, ventes, prospection | OAuth2 | — | décl. AP 9 | 3 : AP MK ZP | 248 | moyen | C37 |
| 662 | Digistore24 | Marketing, e-mailing, SMS | — | — | décl. PD 3 | 3 : MK PD ZP | 260 | moyen | C37 |
| 663 | SimpleTexting | Téléphonie, SMS, centre d'appels | — | — | — | 3 : MK PD ZP | 255 | moyen | C37 |
| 664 | Hyros | Réseaux sociaux, publicité | — | — | — | 3 : MK PD ZP | 268 | moyen | C37 |
| 665 | Kartra | Marketing, e-mailing, SMS | — | — | — | 3 : MK PD ZP | 264 | moyen | C37 |
| 666 | Ontraport | Marketing, e-mailing, SMS | — | — | décl. PD 5 | 3 : MK PD ZP | 284 | moyen | C37 |
| 667 | Lawmatics | CRM, ventes, prospection | — | — | décl. PD 1 | 3 : MK PD ZP | 291 | moyen | C37 |
| 668 | Sender | Marketing, e-mailing, SMS | clé/jeton | — | décl. AP 7, PD 3 | 3 : AP PD ZP | 321 | moyen | C37 |
| 669 | Textmagic | Messagerie, chat, visio | — | — | — | 3 : MK PD ZP | 288 | moyen | C37 |
| 670 | Payhip | Commerce en ligne, caisse, places de marché | — | — | décl. PD 4 | 3 : MK PD ZP | 317 | moyen | C37 |
| 671 | tawk.to | Support client | — | — | décl. PD 3 | 3 : MK PD ZP | 300 | moyen | C37 |
| 672 | Salla | Commerce en ligne, caisse, places de marché | OAuth2 | — | décl. AP 14 | 3 : AP MK ZP | 313 | moyen | C37 |
| 673 | Capsule CRM | CRM, ventes, prospection | OAuth2 | — | décl. AP 4 | 3 : AP MK ZP | 314 | moyen | C38 |
| 674 | Marketo | Marketing, e-mailing, SMS | OAuth2 client_credentials | — | — | 3 : NG PD ZP | 316 | moyen | C38 |
| 675 | Paystack | Paiement, encaissement | — | — | — | 3 : MK PD ZP | 560 | moyen | C38 |
| 676 | WebinarGeek | Messagerie, chat, visio | — | — | décl. PD 5 | 3 : MK PD ZP | 323 | moyen | C38 |
| 677 | MyCase | CRM, ventes, prospection | OAuth2 | — | décl. AP 5 | 3 : AP MK ZP | 329 | moyen | C38 |
| 678 | Nutshell | CRM, ventes, prospection | — | — | décl. PD 3 | 3 : MK PD ZP | 484 | moyen | C38 |
| 679 | Read AI | Messagerie, chat, visio | OAuth2 | — | — | 3 : NG PD ZP | 343 | moyen | C38 |
| 680 | Jibble | Projets, tâches, temps | — | — | — | 3 : MK PD ZP | 391 | moyen | C38 |
| 681 | Hostaway | CRM, ventes, prospection | — | — | décl. PD 3 | 3 : MK PD ZP | 370 | moyen | C38 |
| 682 | KlickTipp | Marketing, e-mailing, SMS | clé/jeton | — | — | 3 : MK NG ZP | 338 | moyen | C38 |
| 683 | SureCart | Commerce en ligne, caisse, places de marché | — | — | décl. PD 53 | 3 : MK PD ZP | 893 | moyen | C38 |
| 684 | Lodgify | Agenda, rendez-vous, réservation | — | — | décl. PD 3 | 3 : MK PD ZP | 340 | moyen | C38 |
| 685 | Memberstack | Commerce en ligne, caisse, places de marché | — | — | décl. PD 2 | 3 : MK PD ZP | 365 | moyen | C38 |
| 686 | MOCO | CRM, ventes, prospection | — | — | décl. PD 3 | 3 : MK PD ZP | 362 | moyen | C38 |
| 687 | Donorbox | Paiement, encaissement | — | — | — | 3 : MK PD ZP | 347 | moyen | C38 |
| 688 | Streamtime | Projets, tâches, temps | — | — | décl. PD 2 | 3 : MK PD ZP | 386 | moyen | C39 |
| 689 | TeamUp | Bureautique, notes, tableurs, bases | — | — | décl. PD 3 | 3 : MK PD ZP | 371 | moyen | C39 |
| 690 | SignWell | Signature électronique | — | — | — | 3 : MK PD ZP | 361 | moyen | C39 |
| 691 | Humanitix | Événements, webinaires, billetterie | — | — | décl. PD 3 | 3 : MK PD ZP | 385 | moyen | C39 |
| 692 | Less Annoying CRM | CRM, ventes, prospection | — | — | décl. PD 4 | 3 : MK PD ZP | 468 | moyen | C39 |
| 693 | Livestorm | Événements, webinaires, billetterie | — | — | décl. PD 4 | 3 : MK PD ZP | 433 | moyen | C39 |
| 694 | Simpro | Projets, tâches, temps | OAuth2 | — | — | 3 : MK NG ZP | 372 | moyen | C39 |
| 695 | Grain | Messagerie, chat, visio | OAuth2 / clé/jeton | — | décl. PD 9 | 3 : NG PD ZP | 454 | moyen | C39 |
| 696 | Process Street | Bureautique, notes, tableurs, bases | — | — | décl. PD 3 | 3 : MK PD ZP | 403 | moyen | C39 |
| 697 | Recruitee | Paie, RH, temps, recrutement | clé/jeton | — | décl. PD 1 | 3 : NG PD ZP | 426 | moyen | C39 |
| 698 | Loops | Marketing, e-mailing, SMS | clé/jeton | — | — | 3 : AP MK ZP | 395 | moyen | C39 |
| 699 | Workiz | Agenda, rendez-vous, réservation | — | — | décl. PD 2 | 3 : MK PD ZP | 418 | moyen | C39 |
| 700 | Bonjoro | Support client | personnalisée | — | — | 3 : AP MK ZP | 404 | moyen | C39 |
| 701 | Go To Webinar | Messagerie, chat, visio | OAuth2 | — | — | 3 : MK N8 ZP | 407 | moyen | C39 |
| 702 | LiveChat | Support client | — | — | — | 3 : MK PD ZP | 412 | moyen | C39 |
| 703 | Revolut Business | Banque, agrégation bancaire | OAuth2 | — | — | 3 : MK NG ZP | 417 | moyen | C40 |
| 704 | Metricool | Réseaux sociaux, publicité | — | — | — | 3 : MK PD ZP | 448 | moyen | C40 |
| 705 | Podium | Messagerie, chat, visio | OAuth2 | — | — | 3 : MK NG ZP | 452 | moyen | C40 |
| 706 | pdfFiller | Fichiers, documents, GED | — | — | décl. PD 2 | 3 : MK PD ZP | 519 | moyen | C40 |
| 707 | GoCanvas | Formulaires, sondages | — | — | décl. PD 1 | 3 : MK PD ZP | 498 | moyen | C40 |
| 708 | Hospitable | CRM, ventes, prospection | — | — | — | 3 : MK PD ZP | 461 | moyen | C40 |
| 709 | Patreon | Paiement, encaissement | — | — | décl. PD 4 | 3 : MK PD ZP | 464 | moyen | C40 |
| 710 | NationBuilder | CRM, ventes, prospection | OAuth2 | — | — | 3 : NG PD ZP | 564 | moyen | C40 |
| 711 | Loyverse | Commerce en ligne, caisse, places de marché | — | — | décl. PD 3 | 3 : MK PD ZP | 505 | moyen | C40 |
| 712 | SharpSpring | Marketing, e-mailing, SMS | — | — | — | 3 : MK PD ZP | 481 | moyen | C40 |
| 713 | Cloze | CRM, ventes, prospection | — | — | décl. PD 3 | 3 : MK PD ZP | 514 | moyen | C40 |
| 714 | Outgrow | CRM, ventes, prospection | — | — | décl. PD 1 | 3 : MK PD ZP | 494 | moyen | C40 |
| 715 | Better Stack | Analytique, BI | clé/jeton | — | — | 3 : NG PD ZP | 517 | moyen | C40 |
| 716 | thanks.io | Marketing, e-mailing, SMS | — | — | décl. PD 3 | 3 : MK PD ZP | 620 | moyen | C40 |
| 717 | Hibob | Paie, RH, temps, recrutement | OAuth2 | — | — | 3 : MK NG ZP | 496 | moyen | C40 |
| 718 | SMSAPI | Téléphonie, SMS, centre d'appels | — | — | — | 3 : MK PD ZP | 551 | moyen | C41 |
| 719 | Vitally | CRM, ventes, prospection | — | — | décl. PD 1 | 3 : MK PD ZP | 533 | moyen | C41 |
| 720 | OnePageCRM | CRM, ventes, prospection | — | — | décl. PD 2 | 3 : MK PD ZP | 604 | moyen | C41 |
| 721 | Clientify | CRM, ventes, prospection | — | — | décl. PD 2 | 3 : MK PD ZP | 559 | moyen | C41 |
| 722 | Dext | Comptabilité, trésorerie, dépenses | — | — | décl. PD 1 | 3 : MK PD ZP | 534 | moyen | C41 |
| 723 | Qualtrics | Support client | OAuth2 | [APIs.guru : qualtrics.com](https://api.apis.guru/v2/specs/qualtrics.com/0.2/openapi.json) | — | 3 : MK NG ZP | 522 | moyen | C41 |
| 724 | Alegra | Comptabilité, trésorerie, dépenses | — | — | décl. PD 3 | 3 : MK PD ZP | 652 | moyen | C41 |
| 725 | Iterable | Marketing, e-mailing, SMS | clé/jeton | — | — | 3 : MK N8 ZP | 524 | moyen | C41 |
| 726 | AddEvent | Événements, webinaires, billetterie | clé/jeton | — | décl. AP 2, PD 2 | 3 : AP PD ZP | 578 | moyen | C41 |
| 727 | Crunchbase | CRM, ventes, prospection | clé/jeton | — | — | 3 : NG PD ZP | 562 | moyen | C41 |
| 728 | Landbot | Marketing, e-mailing, SMS | — | — | décl. PD 1 | 3 : MK PD ZP | 595 | moyen | C41 |
| 729 | Printavo | Commerce en ligne, caisse, places de marché | — | — | — | 3 : MK PD ZP | 624 | moyen | C41 |
| 730 | MaintainX | Projets, tâches, temps | — | — | décl. PD 1 | 3 : MK PD ZP | 615 | moyen | C41 |
| 731 | SlickText | Téléphonie, SMS, centre d'appels | — | — | — | 3 : MK PD ZP | 653 | moyen | C41 |
| 732 | JobAdder | Paie, RH, temps, recrutement | OAuth2 | — | — | 3 : MK NG ZP | 580 | moyen | C41 |
| 733 | Hotjar | Analytique, BI | — | — | — | 3 : MK PD ZP | 591 | moyen | C42 |
| 734 | Fatture in Cloud | Comptabilité, trésorerie, dépenses | — | — | — | 3 : MK PD ZP | 600 | moyen | C42 |
| 735 | Ko-fi | Paiement, encaissement | clé/jeton | — | décl. AP 4 | 3 : AP MK ZP | 613 | moyen | C42 |
| 736 | RegFox | Événements, webinaires, billetterie | — | — | décl. PD 3 | 3 : MK PD ZP | 630 | moyen | C42 |
| 737 | Timely | Bureautique, notes, tableurs, bases | OAuth2 | — | — | 3 : MK NG ZP | 631 | moyen | C42 |
| 738 | FunnelCockpit | CRM, ventes, prospection | — | — | — | 3 : MK PD ZP | 643 | moyen | C42 |
| 739 | Kudosity | Téléphonie, SMS, centre d'appels | clé/jeton | — | décl. AP 3 | 3 : AP PD ZP | 644 | moyen | C42 |
| 740 | Sakari SMS | Téléphonie, SMS, centre d'appels | — | [APIs.guru : sakari.io](https://api.apis.guru/v2/specs/sakari.io/1.0.1/openapi.json) | — | 3 : MK PD ZP | 646 | moyen | C42 |
| 741 | Pumble | Messagerie, chat, visio | — | — | décl. PD 2 | 3 : MK PD ZP | 703 | moyen | C42 |
| 742 | Laposta | Marketing, e-mailing, SMS | Basic | — | décl. PD 3 | 3 : NG PD ZP | 722 | moyen | C42 |
| 743 | Rentman | Projets, tâches, temps | — | — | décl. PD 2 | 3 : MK PD ZP | 720 | moyen | C42 |
| 744 | Miro | Bureautique, notes, tableurs, bases | OAuth2 / clé/jeton | — | — | 3 : MK NG ZP | 686 | moyen | C42 |
| 745 | Encharge | Marketing, e-mailing, SMS | — | — | décl. PD 3 | 3 : MK PD ZP | 750 | moyen | C42 |
| 746 | Action Network | Marketing, e-mailing, SMS | — | — | — | 3 : MK PD ZP | 690 | moyen | C42 |
| 747 | RepairShopr | Commerce en ligne, caisse, places de marché | — | — | décl. PD 3 | 3 : MK PD ZP | 775 | moyen | C42 |
| 748 | Inoreader | Sites web, CMS | — | — | décl. PD 4 | 3 : MK PD ZP | 725 | moyen | C43 |
| 749 | Recruiterflow | Paie, RH, temps, recrutement | clé/jeton | — | — | 3 : NG PD ZP | 927 | moyen | C43 |
| 750 | Handwrytten | Marketing, e-mailing, SMS | — | [APIs.guru : handwrytten.com](https://api.apis.guru/v2/specs/handwrytten.com/1.0.0/swagger.json) | — | 3 : MK PD ZP | 705 | moyen | C43 |
| 751 | Slybroadcast | Téléphonie, SMS, centre d'appels | — | — | — | 3 : MK PD ZP | 754 | moyen | C43 |
| 752 | Salesflare | CRM, ventes, prospection | — | — | décl. PD 5 | 3 : MK PD ZP | 1040 | moyen | C43 |
| 753 | Content Snare | Formulaires, sondages | — | — | décl. PD 3 | 3 : MK PD ZP | 764 | moyen | C43 |
| 754 | Syncro | Commerce en ligne, caisse, places de marché | — | — | — | 3 : MK PD ZP | 742 | moyen | C43 |
| 755 | Rebrandly | Marketing, e-mailing, SMS | — | — | décl. PD 2 | 3 : MK PD ZP | 779 | moyen | C43 |
| 756 | Appcues | Projets, tâches, temps | — | — | — | 3 : MK PD ZP | 747 | moyen | C43 |
| 757 | RescueTime | Projets, tâches, temps | — | — | décl. PD 1 | 3 : MK PD ZP | 753 | moyen | C43 |
| 758 | Arlo | Événements, webinaires, billetterie | — | — | — | 3 : MK PD ZP | 915 | moyen | C43 |
| 759 | Teamwork Desk | Support client | — | — | décl. PD 3 | 3 : MK PD ZP | 997 | moyen | C43 |
| 760 | FacturaDirecta | Comptabilité, trésorerie, dépenses | clé/jeton | — | — | 3 : NG PD ZP | 787 | moyen | C43 |
| 761 | Donately | Paiement, encaissement | Basic | — | décl. PD 3 | 3 : NG PD ZP | 937 | moyen | C43 |
| 762 | Contacts+ | CRM, ventes, prospection | — | — | — | 3 : MK PD ZP | 795 | moyen | C43 |
| 763 | GetAccept | Signature électronique | — | — | décl. PD 2 | 3 : MK PD ZP | 880 | moyen | C44 |
| 764 | WildApricot | CRM, ventes, prospection | — | — | décl. PD 3 | 3 : MK PD ZP | 864 | moyen | C44 |
| 765 | SuiteDash | Projets, tâches, temps | — | — | décl. PD 2 | 3 : MK PD ZP | 871 | moyen | C44 |
| 766 | StealthSeminar | Marketing, e-mailing, SMS | — | — | — | 3 : MK PD ZP | 852 | moyen | C44 |
| 767 | Transistor.fm | Messagerie, chat, visio | — | — | décl. PD 1 | 3 : MK PD ZP | 872 | moyen | C44 |
| 768 | Textline | Support client | — | — | — | 3 : MK PD ZP | 903 | moyen | C44 |
| 769 | Survicate | Support client | — | — | — | 3 : MK PD ZP | 986 | moyen | C44 |
| 770 | EasyCSV | Fichiers, documents, GED | — | — | — | 3 : MK PD ZP | 862 | moyen | C44 |
| 771 | SurveySparrow | Formulaires, sondages | — | — | décl. PD 4 | 3 : MK PD ZP | 957 | moyen | C44 |
| 772 | Wachete | Fichiers, documents, GED | — | — | décl. PD 1 | 3 : MK PD ZP | 917 | moyen | C44 |
| 773 | BaseLinker | Commerce en ligne, caisse, places de marché | clé/jeton | — | décl. PD 2 | 3 : NG PD ZP | 977 | moyen | C44 |
| 774 | Teamtailor | Paie, RH, temps, recrutement | clé/jeton | — | — | 3 : MK NG ZP | 895 | moyen | C44 |
| 775 | Creatomate | Messagerie, chat, visio | clé/jeton | — | — | 3 : MK NG ZP | 907 | moyen | C44 |
| 776 | Moonclerk | Paiement, encaissement | clé/jeton | — | décl. AP 5 | 3 : AP PD ZP | 909 | moyen | C44 |
| 777 | Big Cartel | Commerce en ligne, caisse, places de marché | — | — | décl. PD 2 | 3 : MK PD ZP | 924 | moyen | C44 |
| 778 | Cliengo | CRM, ventes, prospection | — | — | — | 3 : MK PD ZP | 929 | moyen | C45 |
| 779 | Userflow | Support client | — | — | décl. PD 3 | 3 : MK PD ZP | 948 | moyen | C45 |
| 780 | PreciseFP | CRM, ventes, prospection | OAuth2 | — | décl. PD 3 | 3 : NG PD ZP | 944 | moyen | C45 |
| 781 | Memberful | Commerce en ligne, caisse, places de marché | — | — | décl. PD 1 | 3 : MK PD ZP | 951 | moyen | C45 |
| 782 | ZoomInfo | CRM, ventes, prospection | OAuth2 client_credentials | — | — | 3 : MK NG ZP | 961 | moyen | C45 |
| 783 | Jumpseller | Commerce en ligne, caisse, places de marché | — | [APIs.guru : jumpseller.com](https://api.apis.guru/v2/specs/jumpseller.com/1.0.0/openapi.json) | décl. PD 2 | 3 : MK PD ZP | 1032 | moyen | C45 |
| 784 | Exact Online | Comptabilité, trésorerie, dépenses | OAuth2 | — | — | 3 : MK NG ZP | 978 | moyen | C45 |
| 785 | Ironclad | Fichiers, documents, GED | OAuth2 / OAuth2 client_credentials | — | décl. PD 3 | 3 : NG PD ZP | 1267 | moyen | C45 |
| 786 | Mailbox Power | Marketing, e-mailing, SMS | — | — | — | 3 : MK PD ZP | 994 | moyen | C45 |
| 787 | Swoogo | Événements, webinaires, billetterie | OAuth2 client_credentials | — | — | 3 : MK NG ZP | 993 | moyen | C45 |
| 788 | AidaForm | Formulaires, sondages | — | — | décl. PD 2 | 3 : MK PD ZP | 1028 | moyen | C45 |
| 789 | Manatal | Paie, RH, temps, recrutement | clé/jeton | — | — | 3 : MK NG ZP | 1017 | moyen | C45 |
| 790 | Infinity | Projets, tâches, temps | — | — | décl. PD 3 | 3 : MK PD ZP | 1062 | moyen | C45 |
| 791 | Vtiger CRM | CRM, ventes, prospection | — | — | décl. PD 1 | 3 : MK PD ZP | 1024 | moyen | C45 |
| 792 | Pointerpro | Formulaires, sondages | — | — | — | 3 : MK PD ZP | 1031 | moyen | C45 |
| 793 | PhoneBurner | Téléphonie, SMS, centre d'appels | — | — | — | 3 : MK PD ZP | 1094 | moyen | C46 |
| 794 | Zenkit | Projets, tâches, temps | — | — | décl. PD 4 | 3 : MK PD ZP | 1159 | moyen | C46 |
| 795 | Looker | Analytique, BI | OAuth2 / deux étapes | [APIs.guru : google.com](https://api.apis.guru/v2/specs/google.com/v3/openapi.json) | — | 3 : NG PD ZP | 1042 | moyen | C46 |
| 796 | Contactout | CRM, ventes, prospection | clé/jeton | — | — | 3 : NG PD ZP | 1201 | moyen | C46 |
| 797 | QuickEmailVerification | Messagerie, chat, visio | — | — | — | 3 : MK PD ZP | 1072 | moyen | C46 |
| 798 | Agendor | CRM, ventes, prospection | — | — | — | 3 : MK PD ZP | 1195 | moyen | C46 |
| 799 | Order Desk | Commerce en ligne, caisse, places de marché | — | — | décl. PD 2 | 3 : MK PD ZP | 1160 | moyen | C46 |
| 800 | Trafft | Agenda, rendez-vous, réservation | OAuth2 client_credentials | — | — | 3 : MK NG ZP | 1078 | moyen | C46 |
| 801 | SatisMeter | Support client | — | — | décl. PD 1 | 3 : MK PD ZP | 1123 | moyen | C46 |
| 802 | Freedcamp | Projets, tâches, temps | — | — | décl. PD 1 | 3 : MK PD ZP | 1189 | moyen | C46 |
| 803 | Simplesat | Support client | — | — | décl. PD 1 | 3 : MK PD ZP | 1108 | moyen | C46 |
| 804 | Corsizio | Commerce en ligne, caisse, places de marché | — | — | — | 3 : MK PD ZP | 1128 | moyen | C46 |
| 805 | Flock | Messagerie, chat, visio | — | — | — | 3 : MK PD ZP | 1200 | moyen | C46 |
| 806 | ClassMarker | Formulaires, sondages | Basic | — | — | 3 : NG PD ZP | 1148 | moyen | C46 |
| 807 | Cyberimpact | Marketing, e-mailing, SMS | clé/jeton | — | — | 3 : NG PD ZP | 1155 | moyen | C46 |
| 808 | SolarWinds Service Desk | Support client | — | — | — | 3 : MK PD ZP | 1151 | moyen | C47 |
| 809 | Sage Accounting | Comptabilité, trésorerie, dépenses | OAuth2 | — | décl. AP 8 | 3 : AP PD ZP | 1165 | moyen | C47 |
| 810 | Nimble | CRM, ventes, prospection | — | — | décl. PD 1 | 3 : MK PD ZP | 1232 | moyen | C47 |
| 811 | Parsio | Fichiers, documents, GED | clé/jeton | — | — | 3 : MK NG ZP | 1173 | moyen | C47 |
| 812 | Bettermode | Réseaux sociaux, publicité | personnalisée | — | décl. AP 3 | 3 : AP MK ZP | 1192 | moyen | C47 |
| 813 | Postscript | Téléphonie, SMS, centre d'appels | clé/jeton | — | — | 3 : MK NG ZP | 1182 | moyen | C47 |
| 814 | Formcarry | Formulaires, sondages | clé/jeton | — | décl. PD 1 | 3 : NG PD ZP | 1197 | moyen | C47 |
| 815 | Easyship | Commerce en ligne, caisse, places de marché | — | — | décl. PD 3 | 3 : MK PD ZP | 1253 | moyen | C47 |
| 816 | Formaloo | Formulaires, sondages | — | — | décl. PD 4 | 3 : MK PD ZP | 1252 | moyen | C47 |
| 817 | AroFlo | Projets, tâches, temps | — | — | — | 3 : MK PD ZP | 1212 | moyen | C47 |
| 818 | T2M URL Shortener | Marketing, e-mailing, SMS | — | — | — | 3 : MK PD ZP | 1223 | moyen | C47 |
| 819 | Fomo | Marketing, e-mailing, SMS | — | — | décl. PD 1 | 3 : MK PD ZP | 1241 | moyen | C47 |
| 820 | ArcSite | Facturation, devis, facturation électronique | clé/jeton | — | — | 3 : MK NG ZP | 1231 | moyen | C47 |
| 821 | Invision Community | Sites web, CMS | — | — | décl. PD 3 | 3 : MK PD ZP | 1394 | moyen | C47 |
| 822 | Invoiced | Comptabilité, trésorerie, dépenses | — | — | décl. PD 3 | 3 : MK PD ZP | 1421 | moyen | C47 |
| 823 | Ascora | ERP, gestion commerciale | clé/jeton | — | décl. PD 3 | 3 : NG PD ZP | 1332 | moyen | C48 |
| 824 | Referral Factory | Marketing, e-mailing, SMS | — | — | — | 3 : MK PD ZP | 1246 | moyen | C48 |
| 825 | Paymo | Commerce en ligne, caisse, places de marché | — | — | décl. PD 5 | 3 : MK PD ZP | 1420 | moyen | C48 |
| 826 | Twenty | CRM, ventes, prospection | personnalisée | — | décl. AP 2, PD 1 | 3 : AP PD ZP | 1316 | moyen | C48 |
| 827 | Fibery | Projets, tâches, temps | — | — | décl. PD 2 | 3 : MK PD ZP | 1438 | moyen | C48 |
| 828 | seven | Téléphonie, SMS, centre d'appels | clé/jeton | — | décl. AP 1, PD 2 | 3 : AP PD ZP | 1452 | moyen | C48 |
| 829 | Orderspace | Commerce en ligne, caisse, places de marché | — | — | décl. PD 8 | 3 : MK PD ZP | 1522 | moyen | C48 |
| 830 | Phaxio | Téléphonie, SMS, centre d'appels | — | — | — | 3 : MK PD ZP | 1307 | moyen | C48 |
| 831 | Placetel | Téléphonie, SMS, centre d'appels | — | — | — | 3 : MK PD ZP | 1289 | moyen | C48 |
| 832 | Vision6 | Marketing, e-mailing, SMS | — | — | décl. PD 6 | 3 : MK PD ZP | 1494 | moyen | C48 |
| 833 | awork | Bureautique, notes, tableurs, bases | — | — | décl. PD 3 | 3 : MK PD ZP | 1363 | moyen | C48 |
| 834 | WaiverFile | Formulaires, sondages | — | — | décl. PD 3 | 3 : MK PD ZP | 1473 | moyen | C48 |
| 835 | Clerk | Identité, sécurité | clé/jeton | — | — | 3 : NG PD ZP | 1498 | moyen | C48 |
| 836 | FlippingBook | Fichiers, documents, GED | clé/jeton | — | décl. PD 2 | 3 : NG PD ZP | 1428 | moyen | C48 |
| 837 | eTermin | Agenda, rendez-vous, réservation | Basic | — | — | 3 : NG PD ZP | 1377 | moyen | C48 |
| 838 | Retently | Support client | — | — | décl. PD 2 | 3 : MK PD ZP | 1412 | moyen | C49 |
| 839 | Signaturit | Signature électronique | — | — | décl. PD 1 | 3 : MK PD ZP | 1501 | moyen | C49 |
| 840 | ChargeOver | Paiement, encaissement | — | — | — | 3 : MK PD ZP | 1338 | moyen | C49 |
| 841 | Reamaze | Support client | — | — | — | 3 : MK PD ZP | 1334 | moyen | C49 |
| 842 | Stannp | Marketing, e-mailing, SMS | — | — | décl. PD 2 | 3 : MK PD ZP | 1443 | moyen | C49 |
| 843 | Signable | Signature électronique | — | — | — | 3 : MK PD ZP | 1346 | moyen | C49 |
| 844 | Robly | Marketing, e-mailing, SMS | — | — | décl. PD 2 | 3 : MK PD ZP | 1458 | moyen | C49 |
| 845 | Dixa | Support client | clé/jeton | — | décl. PD 5 | 3 : NG PD ZP | 1827 | moyen | C49 |
| 846 | Clarify | CRM, ventes, prospection | clé/jeton | — | — | 3 : NG PD ZP | 1378 | moyen | C49 |
| 847 | Chatra | Messagerie, chat, visio | — | — | — | 3 : MK PD ZP | 1397 | moyen | C49 |
| 848 | Typebot | Formulaires, sondages | — | — | décl. PD 1 | 3 : MK PD ZP | 1416 | moyen | C49 |
| 849 | SMS Alert | Téléphonie, SMS, centre d'appels | — | — | — | 3 : MK PD ZP | 1489 | moyen | C49 |
| 850 | Hiver | Support client | — | — | — | 3 : MK PD ZP | 1544 | moyen | C49 |
| 851 | Mailmodo | Marketing, e-mailing, SMS | — | — | décl. PD 1 | 3 : MK PD ZP | 1547 | moyen | C49 |
| 852 | SendOwl | Commerce en ligne, caisse, places de marché | — | — | décl. PD 4 | 3 : MK PD ZP | 1446 | moyen | C49 |
| 853 | Trainual | Paie, RH, temps, recrutement | — | — | — | 3 : MK PD ZP | 1450 | moyen | C50 |
| 854 | iLovePDF | Fichiers, documents, GED | — | — | décl. PD 1 | 3 : MK PD ZP | 1484 | moyen | C50 |
| 855 | Resource Guru | Agenda, rendez-vous, réservation | — | — | décl. PD 3 | 3 : MK PD ZP | 1656 | moyen | C50 |
| 856 | DataForSEO | Analytique, BI | — | — | — | 3 : MK PD ZP | 2970 | moyen | C50 |
| 857 | Kanban Tool | Projets, tâches, temps | — | — | décl. PD 12 | 3 : MK PD ZP | 1839 | moyen | C50 |
| 858 | eSputnik | Marketing, e-mailing, SMS | Basic | — | décl. PD 2 | 3 : NG PD ZP | 1589 | moyen | C50 |
| 859 | Gist | Support client | — | — | décl. PD 1 | 3 : MK PD ZP | 1700 | moyen | C50 |
| 860 | Airmeet | Messagerie, chat, visio | — | — | — | 3 : MK PD ZP | 1577 | moyen | C50 |
| 861 | Avaza | Projets, tâches, temps | — | [APIs.guru : avaza.com](https://api.apis.guru/v2/specs/avaza.com/v1/swagger.json) | — | 3 : MK PD ZP | 1511 | moyen | C50 |
| 862 | Avochato | Téléphonie, SMS, centre d'appels | — | — | — | 3 : MK PD ZP | 1505 | moyen | C50 |
| 863 | Updown.io | Analytique, BI | clé/jeton | — | décl. PD 3 | 3 : NG PD ZP | 1512 | moyen | C50 |
| 864 | Timing | Projets, tâches, temps | — | — | décl. PD 3 | 3 : MK PD ZP | 1639 | moyen | C50 |
| 865 | Clicksign | Facturation, devis, facturation électronique | — | — | — | 3 : MK PD ZP | 1542 | moyen | C50 |
| 866 | Sendlane | Marketing, e-mailing, SMS | — | — | — | 3 : MK PD ZP | 1567 | moyen | C50 |
| 867 | Buttondown | Marketing, e-mailing, SMS | clé/jeton | — | décl. AP 3 | 3 : AP MK ZP | 1571 | moyen | C50 |
| 868 | Dux-Soup | Marketing, e-mailing, SMS | — | — | — | 3 : MK PD ZP | 1675 | moyen | C51 |
| 869 | SegMetrics | Analytique, BI | — | — | — | 3 : MK PD ZP | 1652 | moyen | C51 |
| 870 | Quipu | Comptabilité, trésorerie, dépenses | — | — | — | 3 : MK PD ZP | 1738 | moyen | C51 |
| 871 | ProdPad | Projets, tâches, temps | — | — | décl. PD 11 | 3 : MK PD ZP | 2295 | moyen | C51 |
| 872 | CallPage | Messagerie, chat, visio | clé/jeton | — | décl. PD 1 | 3 : NG PD ZP | 1669 | moyen | C51 |
| 873 | DialMyCalls | Téléphonie, SMS, centre d'appels | Basic | — | — | 3 : NG PD ZP | 1632 | moyen | C51 |
| 874 | Infobip | Téléphonie, SMS, centre d'appels | — | — | décl. PD 2 | 3 : MK PD ZP | 1785 | moyen | C51 |
| 875 | Loop Returns | Commerce en ligne, caisse, places de marché | clé/jeton | — | décl. PD 3 | 3 : NG PD ZP | 1742 | moyen | C51 |
| 876 | Billit | Comptabilité, trésorerie, dépenses | clé/jeton | — | — | 3 : MK NG ZP | 1658 | moyen | C51 |
| 877 | Cardly | Marketing, e-mailing, SMS | clé/jeton | — | — | 3 : NG PD ZP | 1832 | moyen | C51 |
| 878 | HTML to Image | Fichiers, documents, GED | — | — | — | 3 : MK PD ZP | 1790 | moyen | C51 |
| 879 | Amplemarket | CRM, ventes, prospection | clé/jeton | — | — | 3 : MK NG ZP | 1711 | moyen | C51 |
| 880 | HeySummit | Événements, webinaires, billetterie | — | — | décl. PD 2 | 3 : MK PD ZP | 1731 | moyen | C51 |
| 881 | Ryver | Messagerie, chat, visio | — | — | — | 3 : MK PD ZP | 1712 | moyen | C51 |
| 882 | Tookan | Agenda, rendez-vous, réservation | — | — | — | 3 : MK PD ZP | 1854 | moyen | C51 |
| 883 | Hubflo | CRM, ventes, prospection | — | — | — | 3 : MK PD ZP | 1737 | moyen | C52 |
| 884 | Aimfox | Marketing, e-mailing, SMS | OAuth2 / clé/jeton | — | — | 3 : MK NG ZP | 1762 | moyen | C52 |
| 885 | Blink | Messagerie, chat, visio | — | — | — | 3 : MK PD ZP | 1876 | moyen | C52 |
| 886 | CodeREADr | Événements, webinaires, billetterie | — | — | décl. PD 1 | 3 : MK PD ZP | 1884 | moyen | C52 |
| 887 | timetonic | Bureautique, notes, tableurs, bases | — | — | décl. PD 4 | 3 : MK PD ZP | 1953 | moyen | C52 |
| 888 | Pinboard | Bureautique, notes, tableurs, bases | — | — | — | 3 : MK PD ZP | 1856 | moyen | C52 |
| 889 | KanbanFlow | Projets, tâches, temps | — | — | décl. PD 2 | 3 : MK PD ZP | 1888 | moyen | C52 |
| 890 | EmailListVerify | Marketing, e-mailing, SMS | — | — | — | 3 : MK PD ZP | 1892 | moyen | C52 |
| 891 | Viral Loops | Marketing, e-mailing, SMS | — | — | — | 3 : MK PD ZP | 1929 | moyen | C52 |
| 892 | Webling | CRM, ventes, prospection | personnalisée | — | décl. AP 2 | 3 : AP PD ZP | 1865 | moyen | C52 |
| 893 | SignalWire | Téléphonie, SMS, centre d'appels | — | — | décl. PD 2 | 3 : MK PD ZP | 1933 | moyen | C52 |
| 894 | User.com | Marketing, e-mailing, SMS | — | — | — | 3 : MK PD ZP | 1902 | moyen | C52 |
| 895 | Userlist | Marketing, e-mailing, SMS | — | — | — | 3 : MK PD ZP | 1999 | moyen | C52 |
| 896 | Geckoboard | Analytique, BI | — | — | — | 3 : MK PD ZP | 2050 | moyen | C52 |
| 897 | intelliHR | Paie, RH, temps, recrutement | — | — | décl. PD 3 | 3 : MK PD ZP | 2060 | moyen | C52 |
| 898 | Disqus | Support client | clé/jeton | — | — | 3 : MK N8 ZP | 1952 | moyen | C53 |
| 899 | JOIN | Paie, RH, temps, recrutement | — | — | — | 3 : MK PD ZP | 1972 | moyen | C53 |
| 900 | LiveAgent | Support client | — | — | décl. PD 1 | 3 : MK PD ZP | 2293 | moyen | C53 |
| 901 | CentralStationCRM | CRM, ventes, prospection | clé/jeton | — | décl. PD 2 | 3 : NG PD ZP | 2065 | moyen | C53 |
| 902 | ReferralHero | Marketing, e-mailing, SMS | — | — | décl. PD 1 | 3 : MK PD ZP | 2064 | moyen | C53 |
| 903 | Wiza | CRM, ventes, prospection | clé/jeton | — | — | 3 : NG PD ZP | 2053 | moyen | C53 |
| 904 | Billsby | Paiement, encaissement | — | — | décl. PD 3 | 3 : MK PD ZP | 2113 | moyen | C53 |
| 905 | TrackingTime | Projets, tâches, temps | — | — | — | 3 : MK PD ZP | 2128 | moyen | C53 |
| 906 | Instamojo | Paiement, encaissement | — | — | — | 3 : MK PD ZP | 2006 | moyen | C53 |
| 907 | TextIt | Téléphonie, SMS, centre d'appels | — | — | décl. PD 1 | 3 : MK PD ZP | 2018 | moyen | C53 |
| 908 | Slite | Fichiers, documents, GED | clé/jeton | — | — | 3 : AP PD ZP | 2103 | moyen | C53 |
| 909 | HitPay | Paiement, encaissement | OAuth2 | — | — | 3 : MK NG ZP | 2040 | moyen | C53 |
| 910 | MailerCheck | CRM, ventes, prospection | clé/jeton | — | — | 3 : AP MK ZP | 2092 | moyen | C53 |
| 911 | Postalytics | Marketing, e-mailing, SMS | — | — | décl. PD 1 | 3 : MK PD ZP | 2187 | moyen | C53 |
| 912 | Focuster | Projets, tâches, temps | — | — | — | 3 : MK PD ZP | 2115 | moyen | C53 |
| 913 | Frill | Paie, RH, temps, recrutement | clé/jeton | — | décl. AP 2 | 3 : AP MK ZP | 2125 | moyen | C54 |
| 914 | RenderForm | Marketing, e-mailing, SMS | — | — | décl. PD 1 | 3 : MK PD ZP | 2245 | moyen | C54 |
| 915 | ClearoutPhone | Téléphonie, SMS, centre d'appels | clé/jeton | — | — | 3 : AP MK ZP | 2141 | moyen | C54 |
| 916 | SMS Partner | Téléphonie, SMS, centre d'appels | — | — | — | 3 : MK PD ZP | 2138 | moyen | C54 |
| 917 | CalendarHero | Agenda, rendez-vous, réservation | clé/jeton | — | décl. PD 1 | 3 : NG PD ZP | 2203 | moyen | C54 |
| 918 | SparkPost | Marketing, e-mailing, SMS | — | — | — | 3 : MK PD ZP | 2238 | moyen | C54 |
| 919 | Lnk.Bio | Réseaux sociaux, publicité | — | — | — | 3 : MK PD ZP | 2257 | moyen | C54 |
| 920 | Air | Fichiers, documents, GED | — | — | — | 3 : MK PD ZP | 2200 | moyen | C54 |
| 921 | Common Ninja | Sites web, CMS | — | — | — | 3 : MK PD ZP | 2247 | moyen | C54 |
| 922 | Transcript Downloader | Bureautique, notes, tableurs, bases | — | — | — | 3 : MK PD ZP | 2283 | moyen | C54 |
| 923 | BulkGate | Téléphonie, SMS, centre d'appels | — | — | — | 3 : MK PD ZP | 2319 | moyen | C54 |
| 924 | change.photos | Fichiers, documents, GED | — | — | — | 3 : MK PD ZP | 2297 | moyen | C54 |
| 925 | PDF-API.io | Bureautique, notes, tableurs, bases | clé/jeton | — | — | 3 : NG PD ZP | 2447 | moyen | C54 |
| 926 | CloudCart | Commerce en ligne, caisse, places de marché | clé/jeton | — | décl. PD 3 | 3 : NG PD ZP | 2307 | moyen | C54 |
| 927 | Siteglide | Sites web, CMS | — | — | — | 3 : MK PD ZP | 2331 | moyen | C54 |
| 928 | ChMeetings | CRM, ventes, prospection | clé/jeton | — | — | 3 : NG PD ZP | 2420 | moyen | C55 |
| 929 | TaxJar | Commerce en ligne, caisse, places de marché | — | — | — | 3 : MK PD ZP | 2425 | moyen | C55 |
| 930 | timeBuzzer | Projets, tâches, temps | — | — | décl. PD 1 | 3 : MK PD ZP | 2584 | moyen | C55 |
| 931 | Appointo | Agenda, rendez-vous, réservation | clé/jeton | — | décl. PD 1 | 3 : NG PD ZP | 2371 | moyen | C55 |
| 932 | FeedBlitz | Marketing, e-mailing, SMS | clé/jeton | — | — | 3 : NG PD ZP | 2358 | moyen | C55 |
| 933 | Salesforge | CRM, ventes, prospection | — | — | — | 3 : MK PD ZP | 2376 | moyen | C55 |
| 934 | Wishpond | Sites web, CMS | — | — | — | 3 : MK PD ZP | 2369 | moyen | C55 |
| 935 | AnnounceKit | Projets, tâches, temps | — | — | décl. PD 3 | 3 : MK PD ZP | 2484 | moyen | C55 |
| 936 | SendX | Marketing, e-mailing, SMS | — | — | — | 3 : MK PD ZP | 2539 | moyen | C55 |
| 937 | UpViral | Réseaux sociaux, publicité | — | — | — | 3 : MK PD ZP | 2464 | moyen | C55 |
| 938 | TalentHR | Paie, RH, temps, recrutement | — | — | décl. PD 2 | 3 : MK PD ZP | 2887 | moyen | C55 |
| 939 | TimeCamp | Projets, tâches, temps | — | — | décl. PD 2 | 3 : MK PD ZP | 2554 | moyen | C55 |
| 940 | Taiga | Projets, tâches, temps | clé/jeton | — | décl. N8, PD 8 | 3 : N8 PD ZP | 2905 | moyen | C55 |
| 941 | LeadConnector | Marketing, e-mailing, SMS | OAuth2 | — | décl. AP 4 | 2 : AP ZP | 22 | moyen | C55 |
| 942 | Octopush SMS | Téléphonie, SMS, centre d'appels | personnalisée | — | — | 3 : AP PD ZP | 2563 | moyen | C55 |
| 943 | SMS Everyone | Téléphonie, SMS, centre d'appels | — | — | — | 3 : MK PD ZP | 2588 | moyen | C56 |
| 944 | Celoxis | Projets, tâches, temps | — | — | — | 3 : MK PD ZP | 2494 | moyen | C56 |
| 945 | Myphoner | Téléphonie, SMS, centre d'appels | — | — | — | 3 : MK PD ZP | 2510 | moyen | C56 |
| 946 | Zonka Feedback | Support client | — | — | décl. PD 1 | 3 : MK PD ZP | 2636 | moyen | C56 |
| 947 | GetScreenshot | Messagerie, chat, visio | — | — | — | 3 : MK PD ZP | 2644 | moyen | C56 |
| 948 | Veriphone | Commerce en ligne, caisse, places de marché | — | — | — | 3 : MK PD ZP | 2608 | moyen | C56 |
| 949 | Edusign | Signature électronique | — | — | décl. PD 3 | 3 : MK PD ZP | 2881 | moyen | C56 |
| 950 | Helpwise | Bureautique, notes, tableurs, bases | — | — | décl. PD 1 | 3 : MK PD ZP | 2793 | moyen | C56 |
| 951 | Transloadit | Fichiers, documents, GED | — | — | décl. PD 2 | 3 : MK PD ZP | 2765 | moyen | C56 |
| 952 | PhotoRoom | Fichiers, documents, GED | personnalisée | — | — | 3 : AP MK ZP | 2609 | moyen | C56 |
| 953 | DocsBot AI | Support client | clé/jeton | — | — | 3 : NG PD ZP | 2744 | moyen | C56 |
| 954 | FinalScout | CRM, ventes, prospection | clé/jeton | — | — | 3 : NG PD ZP | 2743 | moyen | C56 |
| 955 | Runn | Agenda, rendez-vous, réservation | — | — | — | 3 : MK PD ZP | 2703 | moyen | C56 |
| 956 | Tidely | Commerce en ligne, caisse, places de marché | clé/jeton | — | — | 3 : AP MK ZP | 2723 | moyen | C56 |
| 957 | ProAbono | Paiement, encaissement | — | — | décl. PD 3 | 3 : MK PD ZP | 2863 | moyen | C56 |
| 958 | Unisender | Marketing, e-mailing, SMS | — | — | décl. PD 4 | 3 : MK PD ZP | 2777 | moyen | C57 |
| 959 | Selzy | Marketing, e-mailing, SMS | — | — | décl. PD 3 | 3 : MK PD ZP | 2946 | moyen | C57 |
| 960 | Blue | Projets, tâches, temps | — | — | — | 3 : MK PD ZP | 2785 | moyen | C57 |
| 961 | BoxHero | Commerce en ligne, caisse, places de marché | clé/jeton | — | décl. PD 1 | 3 : NG PD ZP | 2807 | moyen | C57 |
| 962 | Reachinbox | Marketing, e-mailing, SMS | clé/jeton | — | décl. AP 7 | 3 : AP MK ZP | 2724 | moyen | C57 |
| 963 | Tolstoy | Fichiers, documents, GED | — | — | décl. PD 2 | 3 : MK PD ZP | 2803 | moyen | C57 |
| 964 | Uspacy | CRM, ventes, prospection | — | — | — | 3 : MK PD ZP | 2727 | moyen | C57 |
| 965 | AcyMailing | Marketing, e-mailing, SMS | — | — | décl. PD 3 | 3 : MK PD ZP | 2971 | moyen | C57 |
| 966 | GupShup | Messagerie, chat, visio | — | — | — | 3 : MK PD ZP | 2908 | moyen | C57 |
| 967 | Autopilot | Agenda, rendez-vous, réservation | clé/jeton | — | décl. N8 | 3 : MK N8 ZP | 2825 | moyen | C57 |
| 968 | Curated | Marketing, e-mailing, SMS | clé/jeton | — | décl. PD 4 | 3 : NG PD ZP | 2979 | moyen | C57 |
| 969 | Workast | Projets, tâches, temps | — | — | décl. PD 1 | 3 : MK PD ZP | 2990 | moyen | C57 |
| 970 | People HR | Paie, RH, temps, recrutement | — | — | — | 3 : MK PD ZP | 2999 | moyen | C57 |
| 971 | Zigpoll | Formulaires, sondages | clé/jeton | — | — | 3 : MK NG ZP | 2952 | moyen | C57 |
| 972 | Kajabi | Commerce en ligne, caisse, places de marché | — | — | — | 2 : MK ZP | 65 | moyen | C57 |
| 973 | Quo | Téléphonie, SMS, centre d'appels | — | — | — | 2 : MK ZP | 83 | moyen | C58 |
| 974 | LinkedIn Ads | Réseaux sociaux, publicité | — | — | décl. PD 2 | 2 : PD ZP | 99 | moyen | C58 |
| 975 | Enrich Layer | CRM, ventes, prospection | clé/jeton | — | — | 3 : AP NG PD |  | moyen | C58 |
| 976 | Lusha | Analytique, BI | clé/jeton | — | — | 3 : AP MK PD |  | moyen | C58 |
| 977 | Mastodon | Messagerie, chat, visio | personnalisée | — | décl. AP 4, PD 4 | 3 : AP MK PD |  | moyen | C58 |
| 978 | Form Io | Formulaires, sondages | clé/jeton / personnalisée | — | décl. N8, AP 2 | 3 : AP N8 PD |  | moyen | C58 |
| 979 | OpenPhone | Commerce en ligne, caisse, places de marché | clé/jeton | — | décl. AP 5, PD 4 | 3 : AP MK PD |  | moyen | C58 |
| 980 | e-conomic | Comptabilité, trésorerie, dépenses | Basic | — | — | 3 : MK NG PD |  | moyen | C58 |
| 981 | Returnless | Commerce en ligne, caisse, places de marché | clé/jeton | — | décl. PD 4 | 3 : MK NG PD |  | moyen | C58 |
| 982 | Toggl | Bureautique, notes, tableurs, bases | clé/jeton | — | décl. N8, PD 4 | 3 : MK N8 PD |  | moyen | C58 |
| 983 | Unleashed Software | ERP, gestion commerciale | clé/jeton | — | — | 3 : MK N8 PD |  | moyen | C58 |
| 984 | LinkedIn Conversions | Réseaux sociaux, publicité | — | — | — | 2 : MK ZP | 120 | moyen | C58 |
| 985 | Mindbody | CRM, ventes, prospection | clé/jeton | — | — | 3 : MK NG PD |  | moyen | C58 |
| 986 | Mural | Bureautique, notes, tableurs, bases | OAuth2 | — | décl. PD 3 | 3 : MK NG PD |  | moyen | C58 |
| 987 | Amplitude | Analytique, BI | Basic / OAuth2 | — | — | 3 : MK NG PD |  | moyen | C58 |
| 988 | OneNote | Fichiers, documents, GED | — | — | — | 3 : MK NG PD |  | moyen | C59 |
| 989 | Workday | Paie, RH, temps, recrutement | Basic / OAuth2 / deux étapes / personnalisée | — | décl. AP 14, PD 1 | 3 : AP NG PD |  | moyen | C59 |
| 990 | SendIt | Messagerie, chat, visio | clé/jeton | — | décl. AP 3, PD 3 | 3 : AP MK PD |  | moyen | C59 |
| 991 | Aidbase | Support client | clé/jeton | — | décl. AP 8, PD 3 | 3 : AP MK PD |  | moyen | C59 |
| 992 | Sentry | Analytique, BI | OAuth2 / clé/jeton | — | décl. PD 1 ; webhooks (NG) | 3 : MK NG PD |  | moyen | C59 |
| 993 | Sperse | Paiement, encaissement | personnalisée | — | décl. AP 3, PD 2 | 3 : AP MK PD |  | moyen | C59 |
| 994 | ChargeKeep | Paiement, encaissement | personnalisée | — | décl. AP 3, PD 2 | 3 : AP MK PD |  | moyen | C59 |
| 995 | Convert Kit | Marketing, e-mailing, SMS | clé/jeton | — | décl. N8, AP 12, PD 3 | 3 : AP N8 PD |  | moyen | C59 |
| 996 | Dappier | Analytique, BI | clé/jeton | — | — | 3 : AP MK PD |  | moyen | C59 |
| 997 | Findymail | CRM, ventes, prospection | clé/jeton | — | décl. PD 1 | 3 : MK NG PD |  | moyen | C59 |
| 998 | High Level | CRM, ventes, prospection | OAuth2 / clé/jeton | — | décl. PD 2 ; webhooks (NG) | 3 : N8 NG PD |  | moyen | C59 |
| 999 | Mixmax | Messagerie, chat, visio | clé/jeton | — | décl. PD 2 | 3 : AP MK PD |  | moyen | C59 |
| 1000 | Navan | ERP, gestion commerciale | OAuth2 client_credentials | — | — | 3 : MK NG PD |  | moyen | C59 |
| 1001 | Splunk | Analytique, BI | clé/jeton | — | décl. PD 3 | 3 : N8 NG PD |  | moyen | C59 |
| 1002 | Upgrade.chat | CRM, ventes, prospection | personnalisée | — | décl. AP 3, PD 4 | 3 : AP MK PD |  | moyen | C59 |
| 1003 | Adyen | Paiement, encaissement | OAuth2 | — | — | 3 : MK NG PD |  | moyen | C60 |
| 1004 | All-Images.ai | Fichiers, documents, GED | clé/jeton | — | décl. PD 1 | 3 : MK NG PD |  | moyen | C60 |
| 1005 | Altoviz | Comptabilité, trésorerie, dépenses | clé/jeton | — | décl. PD 3 | 3 : MK NG PD |  | moyen | C60 |
| 1006 | Clientary | Facturation, devis, facturation électronique | Basic | — | décl. PD 9 | 3 : MK NG PD |  | moyen | C60 |
| 1007 | Dify | Analytique, BI | clé/jeton | — | — | 3 : MK NG PD |  | moyen | C60 |
| 1008 | Rocketchat | Messagerie, chat, visio | clé/jeton | — | décl. PD 3 | 3 : MK N8 PD |  | moyen | C60 |
| 1009 | Trust | Marketing, e-mailing, SMS | personnalisée | — | décl. AP 1, PD 1 | 3 : AP MK PD |  | moyen | C60 |
| 1010 | Twitter | Messagerie, chat, visio | OAuth1 / OAuth2 / OAuth2 client_credentials / personnalisée | [APIs.guru : twitter.com:current](https://api.apis.guru/v2/specs/twitter.com/current/2.61/openapi.json) | — | 3 : AP N8 NG |  | moyen | C60 |
| 1011 | kvCORE | CRM, ventes, prospection | — | — | — | 2 : MK ZP | 135 | moyen | C60 |
| 1012 | BotPenguin | Messagerie, chat, visio | clé/jeton | — | décl. PD 2 | 3 : MK NG PD |  | moyen | C60 |
| 1013 | Breeze | Bureautique, notes, tableurs, bases | Basic | — | décl. PD 3 | 3 : MK NG PD |  | moyen | C60 |
| 1014 | Bright Data | Analytique, BI | clé/jeton | — | — | 3 : MK NG PD |  | moyen | C60 |
| 1015 | Checkvist | Bureautique, notes, tableurs, bases | Basic | — | décl. PD 2 | 3 : MK NG PD |  | moyen | C60 |
| 1016 | Cloudpress | Sites web, CMS | clé/jeton | — | décl. PD 2 | 3 : MK NG PD |  | moyen | C60 |
| 1017 | Cody | Bureautique, notes, tableurs, bases | clé/jeton | — | — | 3 : AP NG PD |  | moyen | C60 |
| 1018 | CoinMarketCap | Commerce en ligne, caisse, places de marché | clé/jeton | — | — | 3 : MK NG PD |  | moyen | C61 |
| 1019 | Filestack | Fichiers, documents, GED | clé/jeton | — | — | 3 : MK NG PD |  | moyen | C61 |
| 1020 | GettyImages | Fichiers, documents, GED | OAuth2 | [APIs.guru : gettyimages.com](https://api.apis.guru/v2/specs/gettyimages.com/3/openapi.json) | décl. PD 3 | 3 : MK NG PD |  | moyen | C61 |
| 1021 | Printful | Commerce en ligne, caisse, places de marché | OAuth2 | — | décl. PD 3 | 3 : MK NG PD |  | moyen | C61 |
| 1022 | Profit Well | Commerce en ligne, caisse, places de marché | clé/jeton | — | — | 3 : MK N8 PD |  | moyen | C61 |
| 1023 | Rippling | Paie, RH, temps, recrutement | clé/jeton | — | décl. PD 1 | 3 : MK NG PD |  | moyen | C61 |
| 1024 | Squarespace | Sites web, CMS | OAuth2 | — | décl. PD 5 | 3 : MK NG PD |  | moyen | C61 |
| 1025 | Ahrefs | Analytique, BI | OAuth2 | — | — | 3 : MK NG PD |  | moyen | C61 |
| 1026 | BigML | Analytique, BI | clé/jeton | — | décl. PD 2 | 3 : MK NG PD |  | moyen | C61 |
| 1027 | Chat Data | Messagerie, chat, visio | clé/jeton | — | — | 3 : AP MK PD |  | moyen | C61 |
| 1028 | Cuttly | Marketing, e-mailing, SMS | clé/jeton | — | décl. PD 1 | 3 : MK NG PD |  | moyen | C61 |
| 1029 | Gem | Paie, RH, temps, recrutement | clé/jeton | — | décl. PD 1 | 3 : MK NG PD |  | moyen | C61 |
| 1030 | Icypeas | CRM, ventes, prospection | clé/jeton | — | décl. PD 1 | 3 : MK NG PD |  | moyen | C61 |
| 1031 | LastPass | Bureautique, notes, tableurs, bases | Basic | — | décl. PD 1 | 3 : MK NG PD |  | moyen | C61 |
| 1032 | Next Cloud | Marketing, e-mailing, SMS | OAuth2 / clé/jeton | — | décl. PD 1 | 3 : MK N8 PD |  | moyen | C61 |
| 1033 | Pivotal Tracker | Bureautique, notes, tableurs, bases | clé/jeton | — | décl. PD 3 | 3 : MK NG PD |  | moyen | C62 |
| 1034 | Retable | Bureautique, notes, tableurs, bases | clé/jeton | — | — | 3 : AP MK PD |  | moyen | C62 |
| 1035 | Shotstack | Messagerie, chat, visio | clé/jeton | [APIs.guru : shotstack.io](https://api.apis.guru/v2/specs/shotstack.io/v1/openapi.json) | décl. PD 1 | 3 : MK NG PD |  | moyen | C62 |
| 1036 | UniOne | Messagerie, chat, visio | clé/jeton | — | — | 3 : MK NG PD |  | moyen | C62 |
| 1037 | Affinda | Paie, RH, temps, recrutement | clé/jeton | — | décl. PD 2 | 3 : MK NG PD |  | moyen | C62 |
| 1038 | Anymail Finder | CRM, ventes, prospection | clé/jeton | — | — | 3 : MK NG PD |  | moyen | C62 |
| 1039 | BotStar | Messagerie, chat, visio | clé/jeton | — | décl. PD 3 | 3 : MK NG PD |  | moyen | C62 |
| 1040 | Campaign Cleaner | Marketing, e-mailing, SMS | clé/jeton | — | — | 3 : MK NG PD |  | moyen | C62 |
| 1041 | Diffbot | Analytique, BI | clé/jeton | — | — | 3 : MK NG PD |  | moyen | C62 |
| 1042 | eSignatures.io | Fichiers, documents, GED | Basic | — | — | 3 : MK NG PD |  | moyen | C62 |
| 1043 | FraudLabs Pro | Commerce en ligne, caisse, places de marché | clé/jeton | [APIs.guru : fraudlabspro.com:fraud-detection](https://api.apis.guru/v2/specs/fraudlabspro.com/fraud-detection/1.1/openapi.json) | décl. PD 1 | 3 : MK NG PD |  | moyen | C62 |
| 1044 | Mocean | Messagerie, chat, visio | clé/jeton | — | décl. PD 1 | 3 : MK N8 PD |  | moyen | C62 |
| 1045 | New Relic | Analytique, BI | clé/jeton | — | décl. PD 2 | 3 : MK NG PD |  | moyen | C62 |
| 1046 | Shorten.Rest | Marketing, e-mailing, SMS | clé/jeton | [APIs.guru : shorten.rest](https://api.apis.guru/v2/specs/shorten.rest/1.0.0/openapi.json) | — | 3 : MK NG PD |  | moyen | C62 |
| 1047 | SMTP2GO | Messagerie, chat, visio | clé/jeton | — | — | 3 : MK NG PD |  | moyen | C62 |
| 1048 | ClickFunnels Classic | Marketing, e-mailing, SMS | — | — | — | 2 : MK ZP | 142 | moyen | C63 |
| 1049 | Bandwidth | Messagerie, chat, visio | OAuth2 client_credentials | — | décl. PD 2 | 3 : MK NG PD |  | moyen | C63 |
| 1050 | Dhl | ERP, gestion commerciale | clé/jeton | — | — | 3 : MK N8 PD |  | moyen | C63 |
| 1051 | ntfy | Messagerie, chat, visio | clé/jeton / personnalisée | — | décl. AP 1 | 3 : AP NG PD |  | moyen | C63 |
| 1052 | Poper | Sites web, CMS | — | — | décl. AP 1, PD 1 | 3 : AP MK PD |  | moyen | C63 |
| 1053 | Short Menu | Marketing, e-mailing, SMS | clé/jeton | — | — | 3 : MK NG PD |  | moyen | C63 |
| 1054 | Wappalyzer | Analytique, BI | clé/jeton | — | — | 3 : MK NG PD |  | moyen | C63 |
| 1055 | apaleo | ERP, gestion commerciale | OAuth2 | — | — | 3 : MK NG PD |  | moyen | C63 |
| 1056 | Benchmark Email | Marketing, e-mailing, SMS | clé/jeton | — | — | 3 : MK NG PD |  | moyen | C63 |
| 1057 | BetterContact | CRM, ventes, prospection | clé/jeton | — | — | 3 : MK NG PD |  | moyen | C63 |
| 1058 | Bidsketch | CRM, ventes, prospection | clé/jeton | — | — | 3 : MK NG PD |  | moyen | C63 |
| 1059 | Bika.ai | Bureautique, notes, tableurs, bases | clé/jeton / personnalisée | — | — | 3 : AP NG PD |  | moyen | C63 |
| 1060 | Bill | Paiement, encaissement | personnalisée | — | — | 3 : MK NG PD |  | moyen | C63 |
| 1061 | Billplz | Commerce en ligne, caisse, places de marché | clé/jeton | — | décl. AP 1 | 3 : AP MK PD |  | moyen | C63 |
| 1062 | Bird | Messagerie, chat, visio | clé/jeton / personnalisée | — | — | 3 : AP MK NG |  | moyen | C63 |
| 1063 | bitwarden | Bureautique, notes, tableurs, bases | clé/jeton | — | — | 3 : MK N8 PD |  | moyen | C64 |
| 1064 | Braze | Messagerie, chat, visio | OAuth2 / clé/jeton | — | — | 3 : MK NG PD |  | moyen | C64 |
| 1065 | Chartly | Fichiers, documents, GED | clé/jeton | — | — | 3 : AP NG PD |  | moyen | C64 |
| 1066 | Chatwoot | Support client | personnalisée | — | décl. AP 1 | 3 : AP MK PD |  | moyen | C64 |
| 1067 | Checkout.com | Paiement, encaissement | OAuth2 client_credentials / clé/jeton | — | décl. AP 2 | 3 : AP NG PD |  | moyen | C64 |
| 1068 | Clockodo | Bureautique, notes, tableurs, bases | personnalisée | — | décl. AP 2 | 3 : AP MK PD |  | moyen | C64 |
| 1069 | Cloudflare | Sites web, CMS | OAuth2 / clé/jeton | — | — | 3 : MK N8 NG |  | moyen | C64 |
| 1070 | Datagma | Analytique, BI | clé/jeton | — | — | 3 : MK NG PD |  | moyen | C64 |
| 1071 | DataRobot | Analytique, BI | clé/jeton | — | — | 3 : MK NG PD |  | moyen | C64 |
| 1072 | EasyPost | Commerce en ligne, caisse, places de marché | Basic | — | — | 3 : MK NG PD |  | moyen | C64 |
| 1073 | ERPNext | ERP, gestion commerciale | Basic / clé/jeton | — | — | 3 : N8 NG PD |  | moyen | C64 |
| 1074 | FaceUp | Paie, RH, temps, recrutement | clé/jeton | — | décl. PD 3 | 3 : MK NG PD |  | moyen | C64 |
| 1075 | Feedier | Support client | clé/jeton | — | — | 3 : MK NG PD |  | moyen | C64 |
| 1076 | Fiserv | Banque, agrégation bancaire | OAuth2 client_credentials / clé/jeton | — | — | 3 : MK NG PD |  | moyen | C64 |
| 1077 | Gusto | Paie, RH, temps, recrutement | OAuth2 | — | — | 3 : MK NG PD |  | moyen | C64 |
| 1078 | Instasent | Messagerie, chat, visio | personnalisée | — | — | 3 : AP MK PD |  | moyen | C65 |
| 1079 | JumpCloud | Identité, sécurité | clé/jeton / personnalisée | — | décl. AP 1 | 3 : AP NG PD |  | moyen | C65 |
| 1080 | JustInvoice | Commerce en ligne, caisse, places de marché | clé/jeton | — | — | 3 : AP MK PD |  | moyen | C65 |
| 1081 | KnowBe4 | Support client | clé/jeton | — | — | 3 : MK NG PD |  | moyen | C65 |
| 1082 | Lattice | Paie, RH, temps, recrutement | clé/jeton | — | — | 3 : MK NG PD |  | moyen | C65 |
| 1083 | Maileroo | Messagerie, chat, visio | personnalisée | — | — | 3 : AP MK PD |  | moyen | C65 |
| 1084 | Mailtrap | Messagerie, chat, visio | clé/jeton | — | — | 3 : MK NG PD |  | moyen | C65 |
| 1085 | Outline | Fichiers, documents, GED | OAuth2 | — | — | 3 : MK NG PD |  | moyen | C65 |
| 1086 | Paylocity | Paie, RH, temps, recrutement | OAuth2 client_credentials | — | — | 3 : MK NG PD |  | moyen | C65 |
| 1087 | PDF Vector | Fichiers, documents, GED | clé/jeton | — | — | 3 : MK NG PD |  | moyen | C65 |
| 1088 | Postiz | Marketing, e-mailing, SMS | personnalisée | — | décl. AP 1 | 3 : AP MK PD |  | moyen | C65 |
| 1089 | ProvenExpert | Formulaires, sondages | Basic / personnalisée | — | — | 3 : AP MK NG |  | moyen | C65 |
| 1090 | Runway | Fichiers, documents, GED | clé/jeton | — | — | 3 : AP MK PD |  | moyen | C65 |
| 1091 | Socialkit | Fichiers, documents, GED | clé/jeton | — | — | 3 : AP MK PD |  | moyen | C65 |
| 1092 | StackExchange | Support client | OAuth2 | [APIs.guru : stackexchange.com](https://api.apis.guru/v2/specs/stackexchange.com/2.0/openapi.json) | décl. PD 3 | 3 : MK NG PD |  | moyen | C65 |
| 1093 | UProc | Analytique, BI | clé/jeton | — | — | 3 : MK N8 PD |  | moyen | C66 |
| 1094 | VLM Run | Fichiers, documents, GED | clé/jeton | — | — | 3 : AP MK PD |  | moyen | C66 |
| 1095 | Vonage | Messagerie, chat, visio | clé/jeton | — | — | 3 : MK N8 PD |  | moyen | C66 |
| 1096 | VTEX | Commerce en ligne, caisse, places de marché | clé/jeton / personnalisée | — | — | 3 : AP MK NG |  | moyen | C66 |
| 1097 | WebinarJam | Marketing, e-mailing, SMS | clé/jeton | — | — | 3 : MK NG PD |  | moyen | C66 |
| 1098 | Yourls | Marketing, e-mailing, SMS | clé/jeton | — | — | 3 : MK N8 PD |  | moyen | C66 |
| 1099 | Zammad | Support client | clé/jeton | — | — | 3 : MK N8 PD |  | moyen | C66 |
| 1100 | Perspective | Marketing, e-mailing, SMS | — | — | — | 2 : MK ZP | 173 | moyen | C66 |
| 1101 | Ninja Forms | Formulaires, sondages | — | — | — | 2 : MK ZP | 183 | moyen | C66 |
| 1102 | PostgreSQL | Bureautique, notes, tableurs, bases | — | — | décl. PD 5 | 2 : PD ZP | 227 | moyen | C66 |
| 1103 | JobTread | Projets, tâches, temps | — | — | — | 2 : MK ZP | 197 | moyen | C66 |
| 1104 | Setmore Appointments | Agenda, rendez-vous, réservation | — | — | décl. PD 1 | 2 : PD ZP | 219 | moyen | C66 |
| 1105 | Luxury Presence | CRM, ventes, prospection | clé/jeton | — | décl. AP 1 | 2 : AP ZP | 209 | moyen | C66 |
| 1106 | iClosed | Agenda, rendez-vous, réservation | — | — | — | 2 : MK ZP | 210 | moyen | C66 |
| 1107 | MailerLite Classic | Marketing, e-mailing, SMS | — | — | — | 2 : MK ZP | 218 | moyen | C66 |
| 1108 | Plug & Pay | Commerce en ligne, caisse, places de marché | — | — | — | 2 : MK ZP | 226 | moyen | C67 |
| 1109 | Planning Center | Paiement, encaissement | — | — | décl. PD 3 | 2 : PD ZP | 243 | moyen | C67 |
| 1110 | BookingKoala | Agenda, rendez-vous, réservation | — | — | — | 2 : MK ZP | 239 | moyen | C67 |
| 1111 | Little Green Light | CRM, ventes, prospection | — | — | décl. PD 2 | 2 : PD ZP | 310 | moyen | C67 |
| 1112 | Boulevard | Agenda, rendez-vous, réservation | — | — | — | 2 : MK ZP | 280 | moyen | C67 |
| 1113 | Acculynx | CRM, ventes, prospection | — | — | — | 2 : MK ZP | 281 | moyen | C67 |
| 1114 | MemberPress | Sites web, CMS | — | — | — | 2 : MK ZP | 283 | moyen | C67 |
| 1115 | OneSignal | Messagerie, chat, visio | — | — | — | 2 : MK ZP | 290 | moyen | C67 |
| 1116 | Redtail CRM | CRM, ventes, prospection | deux étapes | — | — | 2 : NG ZP | 292 | moyen | C67 |
| 1117 | ablefy | Commerce en ligne, caisse, places de marché | — | — | — | 2 : MK ZP | 294 | moyen | C67 |
| 1118 | Lexware Office | Comptabilité, trésorerie, dépenses | — | — | — | 2 : MK ZP | 295 | moyen | C67 |
| 1119 | Superchat | CRM, ventes, prospection | — | — | — | 2 : MK ZP | 308 | moyen | C67 |
| 1120 | Duda | Sites web, CMS | — | — | — | 2 : MK ZP | 311 | moyen | C67 |
| 1121 | Quotient | Facturation, devis, facturation électronique | — | — | — | 2 : MK ZP | 325 | moyen | C67 |
| 1122 | Feedly | Réseaux sociaux, publicité | — | — | — | 2 : MK ZP | 328 | moyen | C67 |
| 1123 | Interact | Formulaires, sondages | — | — | — | 2 : MK ZP | 330 | moyen | C68 |
| 1124 | FareHarbor | Agenda, rendez-vous, réservation | — | — | — | 2 : MK ZP | 331 | moyen | C68 |
| 1125 | Tidio | Support client | — | — | — | 2 : MK ZP | 352 | moyen | C68 |
| 1126 | SOLAPI | Téléphonie, SMS, centre d'appels | — | — | — | 2 : MK ZP | 355 | moyen | C68 |
| 1127 | TikTok Conversions | Réseaux sociaux, publicité | — | — | — | 2 : MK ZP | 363 | moyen | C68 |
| 1128 | Mews | Projets, tâches, temps | — | — | décl. PD 9 | 2 : PD ZP | 579 | moyen | C68 |
| 1129 | Popl | CRM, ventes, prospection | — | — | — | 2 : MK ZP | 387 | moyen | C68 |
| 1130 | Raindrop.io | Bureautique, notes, tableurs, bases | — | — | — | 2 : MK ZP | 392 | moyen | C68 |
| 1131 | EZ Texting | Téléphonie, SMS, centre d'appels | — | — | — | 2 : PD ZP | 396 | moyen | C68 |
| 1132 | Credit Repair Cloud | CRM, ventes, prospection | — | — | — | 2 : PD ZP | 432 | moyen | C68 |
| 1133 | Sierra Interactive | CRM, ventes, prospection | — | — | — | 2 : PD ZP | 405 | moyen | C68 |
| 1134 | Smith.ai | Téléphonie, SMS, centre d'appels | — | — | — | 2 : MK ZP | 415 | moyen | C68 |
| 1135 | CINC | CRM, ventes, prospection | — | — | décl. PD 2 | 2 : PD ZP | 460 | moyen | C68 |
| 1136 | Formspark | Formulaires, sondages | — | — | décl. AP 1 | 2 : AP ZP | 425 | moyen | C68 |
| 1137 | Instapage | Formulaires, sondages | — | — | — | 2 : MK ZP | 427 | moyen | C68 |
| 1138 | TimelinesAI | Marketing, e-mailing, SMS | clé/jeton | — | décl. AP 7 | 2 : AP ZP | 428 | moyen | C69 |
| 1139 | Toodledo | Projets, tâches, temps | — | — | — | 2 : MK ZP | 434 | moyen | C69 |
| 1140 | Membership.io | Messagerie, chat, visio | — | — | — | 2 : PD ZP | 435 | moyen | C69 |
| 1141 | Autotask | CRM, ventes, prospection | clé/jeton | — | — ; webhooks (NG) | 2 : NG ZP | 438 | moyen | C69 |
| 1142 | 123FormBuilder | Formulaires, sondages | — | — | — | 2 : MK ZP | 442 | moyen | C69 |
| 1143 | Workflowy | Bureautique, notes, tableurs, bases | — | — | — | 2 : PD ZP | 486 | moyen | C69 |
| 1144 | Real Geeks | CRM, ventes, prospection | — | — | — | 2 : PD ZP | 470 | moyen | C69 |
| 1145 | Guesty | CRM, ventes, prospection | — | — | — | 2 : MK ZP | 471 | moyen | C69 |
| 1146 | CallTrackingMetrics | Téléphonie, SMS, centre d'appels | — | — | — | 2 : MK ZP | 475 | moyen | C69 |
| 1147 | Book Like A Boss | Agenda, rendez-vous, réservation | — | — | — | 2 : MK ZP | 482 | moyen | C69 |
| 1148 | Zenoti | Marketing, e-mailing, SMS | — | [APIs.guru : zenoti.com](https://api.apis.guru/v2/specs/zenoti.com/1.0.0/openapi.json) | — | 2 : MK ZP | 491 | moyen | C69 |
| 1149 | Youform | Formulaires, sondages | clé/jeton | — | décl. AP 1 | 2 : AP ZP | 495 | moyen | C69 |
| 1150 | Aryeo | CRM, ventes, prospection | — | — | — | 2 : MK ZP | 506 | moyen | C69 |
| 1151 | Frame.io V4 | Fichiers, documents, GED | — | [APIs.guru : adobe.com:aem](https://api.apis.guru/v2/specs/adobe.com/aem/3.7.1-pre.0/openapi.json) | — | 2 : MK ZP | 512 | moyen | C69 |
| 1152 | OrbisX | CRM, ventes, prospection | — | — | — | 2 : PD ZP | 525 | moyen | C69 |
| 1153 | Daylite | CRM, ventes, prospection | — | — | — | 2 : MK ZP | 527 | moyen | C70 |
| 1154 | Mercury | Comptabilité, trésorerie, dépenses | OAuth2 | — | — | 2 : NG ZP | 536 | moyen | C70 |
| 1155 | Birdeye | Marketing, e-mailing, SMS | — | — | — | 2 : MK ZP | 538 | moyen | C70 |
| 1156 | involve.me | Formulaires, sondages | — | — | — | 2 : MK ZP | 539 | moyen | C70 |
| 1157 | Karbon | Projets, tâches, temps | — | — | — | 2 : PD ZP | 540 | moyen | C70 |
| 1158 | Raisely | Paiement, encaissement | — | — | décl. PD 3 | 2 : PD ZP | 577 | moyen | C70 |
| 1159 | Leadinfo | Analytique, BI | — | — | — | 2 : MK ZP | 561 | moyen | C70 |
| 1160 | Launch27 | Agenda, rendez-vous, réservation | — | — | — | 2 : PD ZP | 638 | moyen | C70 |
| 1161 | Ninety | Bureautique, notes, tableurs, bases | clé/jeton | — | décl. AP 3 | 2 : AP ZP | 567 | moyen | C70 |
| 1162 | Trengo | Support client | — | — | décl. PD 10 | 2 : PD ZP | 1122 | moyen | C70 |
| 1163 | Uplisting | Agenda, rendez-vous, réservation | — | — | décl. PD 3 | 2 : PD ZP | 599 | moyen | C70 |
| 1164 | Dotdigital | Marketing, e-mailing, SMS | — | — | — | 2 : MK ZP | 572 | moyen | C70 |
| 1165 | CraftMyPDF.com | Fichiers, documents, GED | — | — | — | 2 : MK ZP | 583 | moyen | C70 |
| 1166 | Canopy | Comptabilité, trésorerie, dépenses | — | — | — | 2 : MK ZP | 589 | moyen | C70 |
| 1167 | vCita | CRM, ventes, prospection | — | — | — | 2 : MK ZP | 597 | moyen | C70 |
| 1168 | iHomefinder | CRM, ventes, prospection | — | — | — | 2 : PD ZP | 608 | moyen | C71 |
| 1169 | Landingi | Sites web, CMS | — | — | — | 2 : MK ZP | 618 | moyen | C71 |
| 1170 | Anchor | Facturation, devis, facturation électronique | — | — | — | 2 : MK ZP | 626 | moyen | C71 |
| 1171 | Woodpecker.co | Marketing, e-mailing, SMS | — | — | décl. PD 12 | 2 : PD ZP | 704 | moyen | C71 |
| 1172 | Poptin | Réseaux sociaux, publicité | — | — | — | 2 : MK ZP | 659 | moyen | C71 |
| 1173 | Rex | CRM, ventes, prospection | — | — | décl. PD 2 | 2 : PD ZP | 805 | moyen | C71 |
| 1174 | BotConversa | Marketing, e-mailing, SMS | — | — | — | 2 : PD ZP | 729 | moyen | C71 |
| 1175 | Beacon | CRM, ventes, prospection | — | — | — | 2 : MK ZP | 692 | moyen | C71 |
| 1176 | LassoCRM | CRM, ventes, prospection | — | — | — | 2 : MK ZP | 695 | moyen | C71 |
| 1177 | Productive.io | Projets, tâches, temps | — | — | décl. PD 3 | 2 : PD ZP | 838 | moyen | C71 |
| 1178 | NetHunt CRM | CRM, ventes, prospection | — | — | décl. PD 3 | 2 : PD ZP | 824 | moyen | C71 |
| 1179 | FastField Mobile Forms | Formulaires, sondages | — | — | — | 2 : PD ZP | 730 | moyen | C71 |
| 1180 | Chili Piper | CRM, ventes, prospection | OAuth2 / clé/jeton | — | — | 2 : NG ZP | 735 | moyen | C71 |
| 1181 | LeadSquared | CRM, ventes, prospection | — | — | — | 2 : MK ZP | 736 | moyen | C71 |
| 1182 | Scoro | Projets, tâches, temps | — | — | — | 2 : PD ZP | 749 | moyen | C71 |
| 1183 | Customer Fields | Commerce en ligne, caisse, places de marché | — | — | décl. PD 2 | 2 : PD ZP | 820 | moyen | C72 |
| 1184 | Checkfront | CRM, ventes, prospection | — | — | — | 2 : MK ZP | 758 | moyen | C72 |
| 1185 | FieldPulse | CRM, ventes, prospection | — | — | — | 2 : MK ZP | 755 | moyen | C72 |
| 1186 | Homeworks | CRM, ventes, prospection | OAuth2 | — | — | 2 : NG ZP | 760 | moyen | C72 |
| 1187 | Heymarket SMS | Commerce en ligne, caisse, places de marché | clé/jeton | — | décl. AP 2 | 2 : AP ZP | 770 | moyen | C72 |
| 1188 | Senja | Marketing, e-mailing, SMS | clé/jeton | — | décl. AP 1 | 2 : AP ZP | 768 | moyen | C72 |
| 1189 | Arbox | CRM, ventes, prospection | — | — | — | 2 : MK ZP | 771 | moyen | C72 |
| 1190 | YNAB | Comptabilité, trésorerie, dépenses | — | — | — | 2 : MK ZP | 774 | moyen | C72 |
| 1191 | Pipeline CRM | CRM, ventes, prospection | clé/jeton | — | — | 2 : NG ZP | 793 | moyen | C72 |
| 1192 | BookFunnel | Sites web, CMS | — | — | — | 2 : MK ZP | 797 | moyen | C72 |
| 1193 | iContact | Marketing, e-mailing, SMS | — | — | décl. PD 3 | 2 : PD ZP | 875 | moyen | C72 |
| 1194 | Reply | Marketing, e-mailing, SMS | — | — | — | 2 : PD ZP | 809 | moyen | C72 |
| 1195 | ShareFile | Fichiers, documents, GED | OAuth2 | — | — | 2 : NG ZP | 808 | moyen | C72 |
| 1196 | Project Broadcast | Téléphonie, SMS, centre d'appels | — | — | — | 2 : PD ZP | 887 | moyen | C72 |
| 1197 | eWebinar | Événements, webinaires, billetterie | — | — | décl. PD 2 | 2 : PD ZP | 812 | moyen | C72 |
| 1198 | Rocketlane | Projets, tâches, temps | clé/jeton | — | — | 2 : NG ZP | 810 | moyen | C73 |
| 1199 | Sortlist | Marketing, e-mailing, SMS | — | — | — | 2 : MK ZP | 813 | moyen | C73 |
| 1200 | Appointlet | Agenda, rendez-vous, réservation | — | — | — | 2 : MK ZP | 817 | moyen | C73 |
| 1201 | Bokun | Agenda, rendez-vous, réservation | — | — | — | 2 : PD ZP | 826 | moyen | C73 |
| 1202 | Buy Me a Coffee | Sites web, CMS | — | — | décl. PD 3 | 2 : PD ZP | 836 | moyen | C73 |
| 1203 | Alchemer | Formulaires, sondages | — | — | — | 2 : PD ZP | 842 | moyen | C73 |
| 1204 | WaiverForever | Fichiers, documents, GED | — | — | décl. PD 1 | 2 : PD ZP | 881 | moyen | C73 |
| 1205 | Reflect | Bureautique, notes, tableurs, bases | — | — | décl. PD 1 | 2 : PD ZP | 935 | moyen | C73 |
| 1206 | Bluedot | Messagerie, chat, visio | — | — | — | 2 : MK ZP | 860 | moyen | C73 |
| 1207 | PartnerStack | Marketing, e-mailing, SMS | — | — | — | 2 : PD ZP | 865 | moyen | C73 |
| 1208 | Emma | Marketing, e-mailing, SMS | — | — | — | 2 : MK ZP | 867 | moyen | C73 |
| 1209 | Beekeeper | Bureautique, notes, tableurs, bases | — | — | décl. PD 3 | 2 : PD ZP | 962 | moyen | C73 |
| 1210 | Chargify | Paiement, encaissement | — | — | décl. PD 3 | 2 : PD ZP | 980 | moyen | C73 |
| 1211 | Event Tickets | Événements, webinaires, billetterie | — | — | — | 2 : PD ZP | 879 | moyen | C73 |
| 1212 | WebinarFuel | Événements, webinaires, billetterie | — | — | — | 2 : PD ZP | 930 | moyen | C73 |
| 1213 | Nextdoor | Réseaux sociaux, publicité | — | — | — | 2 : PD ZP | 1006 | moyen | C74 |
| 1214 | Xodo Sign | Signature électronique | — | — | — | 2 : MK ZP | 911 | moyen | C74 |
| 1215 | Mobile Text Alerts | Téléphonie, SMS, centre d'appels | — | — | — | 2 : PD ZP | 921 | moyen | C74 |
| 1216 | Livespace | CRM, ventes, prospection | — | — | — | 2 : PD ZP | 923 | moyen | C74 |
| 1217 | BigMarker | Événements, webinaires, billetterie | — | — | — | 2 : MK ZP | 940 | moyen | C74 |
| 1218 | Opinion Stage | Formulaires, sondages | — | — | décl. PD 1 | 2 : PD ZP | 963 | moyen | C74 |
| 1219 | WS Form | Formulaires, sondages | — | — | — | 2 : MK ZP | 953 | moyen | C74 |
| 1220 | Wayfront | Projets, tâches, temps | personnalisée | — | — | 2 : AP ZP | 964 | moyen | C74 |
| 1221 | AppSheet | Bureautique, notes, tableurs, bases | — | — | — | 2 : MK ZP | 969 | moyen | C74 |
| 1222 | Steady | Facturation, devis, facturation électronique | — | — | — | 2 : MK ZP | 968 | moyen | C74 |
| 1223 | SOS Inventory | ERP, gestion commerciale | — | — | — | 2 : MK ZP | 975 | moyen | C74 |
| 1224 | Kixie | Téléphonie, SMS, centre d'appels | — | — | — | 2 : MK ZP | 983 | moyen | C74 |
| 1225 | Referral Rock | CRM, ventes, prospection | — | — | — | 2 : PD ZP | 979 | moyen | C74 |
| 1226 | LEAP (Legal) | CRM, ventes, prospection | — | — | décl. PD 3 | 2 : PD ZP | 1061 | moyen | C74 |
| 1227 | Adobe Acrobat Sign | Signature électronique | — | [APIs.guru : adobe.com:aem](https://api.apis.guru/v2/specs/adobe.com/aem/3.7.1-pre.0/openapi.json) | — | 2 : MK ZP | 1004 | moyen | C74 |
| 1228 | RunSignup | Événements, webinaires, billetterie | — | — | — | 2 : PD ZP | 1019 | moyen | C75 |
| 1229 | AskNicely | Formulaires, sondages | — | — | décl. PD 1 | 2 : PD ZP | 1080 | moyen | C75 |
| 1230 | GatherUp | Formulaires, sondages | — | — | décl. PD 3 | 2 : PD ZP | 1051 | moyen | C75 |
| 1231 | Payfunnels | Paiement, encaissement | — | — | — | 2 : MK ZP | 1027 | moyen | C75 |
| 1232 | Enormail | Marketing, e-mailing, SMS | — | — | — | 2 : PD ZP | 1034 | moyen | C75 |
| 1233 | Simpletix | Événements, webinaires, billetterie | — | — | — | 2 : MK ZP | 1039 | moyen | C75 |
| 1234 | BatchDialer | CRM, ventes, prospection | — | — | — | 2 : MK ZP | 1043 | moyen | C75 |
| 1235 | The Events Calendar | Événements, webinaires, billetterie | — | — | — | 2 : PD ZP | 1045 | moyen | C75 |
| 1236 | Referrizer | Marketing, e-mailing, SMS | — | — | décl. PD 2 | 2 : PD ZP | 1131 | moyen | C75 |
| 1237 | EasyBroker | CRM, ventes, prospection | — | — | décl. PD 2 | 2 : PD ZP | 1193 | moyen | C75 |
| 1238 | Wootric | Formulaires, sondages | OAuth2 | — | — | 2 : AP ZP | 1049 | moyen | C75 |
| 1239 | Zadarma | Téléphonie, SMS, centre d'appels | — | — | — | 2 : MK ZP | 1055 | moyen | C75 |
| 1240 | Cometly | Réseaux sociaux, publicité | — | — | — | 2 : PD ZP | 1074 | moyen | C75 |
| 1241 | Simplicate | Paie, RH, temps, recrutement | — | — | — | 2 : MK ZP | 1066 | moyen | C75 |
| 1242 | Wisepops | Formulaires, sondages | — | — | décl. PD 3 | 2 : PD ZP | 1085 | moyen | C75 |
| 1243 | UpKeep | Projets, tâches, temps | — | — | décl. PD 7 | 2 : PD ZP | 1407 | moyen | C76 |
| 1244 | RepairDesk | CRM, ventes, prospection | — | — | — | 2 : MK ZP | 1079 | moyen | C76 |
| 1245 | Starshipit | Commerce en ligne, caisse, places de marché | — | — | — | 2 : PD ZP | 1171 | moyen | C76 |
| 1246 | Giftbit | Commerce en ligne, caisse, places de marché | clé/jeton | — | — | 2 : AP ZP | 1096 | moyen | C76 |
| 1247 | Spotio | CRM, ventes, prospection | — | — | — | 2 : MK ZP | 1098 | moyen | C76 |
| 1248 | Responder Live (רב מסר) | Sites web, CMS | — | — | — | 2 : MK ZP | 1105 | moyen | C76 |
| 1249 | Shift4Shop | Commerce en ligne, caisse, places de marché | — | — | — | 2 : MK ZP | 1103 | moyen | C76 |
| 1250 | Glean | Bureautique, notes, tableurs, bases | OAuth2 / clé/jeton | [APIs.guru : zapier.com:nla](https://api.apis.guru/v2/specs/zapier.com/nla/1.0.0/openapi.json) | — | 2 : NG ZP | 1112 | moyen | C76 |
| 1251 | PagePixels Screenshots | Paie, RH, temps, recrutement | — | — | — | 2 : MK ZP | 1110 | moyen | C76 |
| 1252 | Element451 | CRM, ventes, prospection | — | — | — | 2 : MK ZP | 1116 | moyen | C76 |
| 1253 | FireText | Téléphonie, SMS, centre d'appels | — | — | — | 2 : MK ZP | 1120 | moyen | C76 |
| 1254 | Forminit | Formulaires, sondages | — | — | — | 2 : MK ZP | 1125 | moyen | C76 |
| 1255 | Oneflow | Signature électronique | — | — | — | 2 : PD ZP | 1129 | moyen | C76 |
| 1256 | Xola | Commerce en ligne, caisse, places de marché | — | — | décl. PD 9 | 2 : PD ZP | 1270 | moyen | C76 |
| 1257 | SmartEmailing | Marketing, e-mailing, SMS | — | — | — | 2 : MK ZP | 1133 | moyen | C76 |
| 1258 | GivingFuel | Paiement, encaissement | — | — | — | 2 : PD ZP | 1137 | moyen | C77 |
| 1259 | Vybit Notifications | Messagerie, chat, visio | — | — | — | 2 : MK ZP | 1150 | moyen | C77 |
| 1260 | incident.io | Projets, tâches, temps | clé/jeton | — | — | 2 : NG ZP | 1167 | moyen | C77 |
| 1261 | Timely Time Tracking | Projets, tâches, temps | — | — | — | 2 : PD ZP | 1166 | moyen | C77 |
| 1262 | VoiceDrop | Marketing, e-mailing, SMS | — | — | — | 2 : MK ZP | 1169 | moyen | C77 |
| 1263 | ArtiBot.ai | Support client | — | — | — | 2 : MK ZP | 1180 | moyen | C77 |
| 1264 | WorkflowMax | Projets, tâches, temps | — | — | — | 2 : PD ZP | 1245 | moyen | C77 |
| 1265 | Amilia | Commerce en ligne, caisse, places de marché | — | — | décl. PD 4 | 2 : PD ZP | 1227 | moyen | C77 |
| 1266 | Phone.com | Téléphonie, SMS, centre d'appels | — | — | — | 2 : PD ZP | 1185 | moyen | C77 |
| 1267 | Product Fruits | Projets, tâches, temps | — | — | — | 2 : PD ZP | 1203 | moyen | C77 |
| 1268 | SleekFlow | CRM, ventes, prospection | — | — | — | 2 : MK ZP | 1207 | moyen | C77 |
| 1269 | Roam Research | Bureautique, notes, tableurs, bases | — | — | décl. PD 1 | 2 : PD ZP | 1418 | moyen | C77 |
| 1270 | Snov.io | CRM, ventes, prospection | — | — | — | 2 : MK ZP | 1219 | moyen | C77 |
| 1271 | Vincere | Paie, RH, temps, recrutement | OAuth2 | — | — | 2 : NG ZP | 1221 | moyen | C77 |
| 1272 | MRPeasy | Projets, tâches, temps | — | — | — | 2 : MK ZP | 1230 | moyen | C77 |
| 1273 | Formcrafts | Formulaires, sondages | — | — | — | 2 : MK ZP | 1235 | moyen | C78 |
| 1274 | Fattura24 | Comptabilité, trésorerie, dépenses | — | — | — | 2 : MK ZP | 1248 | moyen | C78 |
| 1275 | Plumsail Documents | Fichiers, documents, GED | — | — | — | 2 : MK ZP | 1256 | moyen | C78 |
| 1276 | Push by Techulus | Messagerie, chat, visio | clé/jeton | — | — | 2 : NG ZP | 1251 | moyen | C78 |
| 1277 | Bookeo | CRM, ventes, prospection | — | — | — | 2 : MK ZP | 1268 | moyen | C78 |
| 1278 | Gift Up! | Commerce en ligne, caisse, places de marché | — | — | — | 2 : PD ZP | 1266 | moyen | C78 |
| 1279 | Halo Service Solutions | Projets, tâches, temps | — | — | — | 2 : PD ZP | 1264 | moyen | C78 |
| 1280 | Trustmary | Réseaux sociaux, publicité | — | — | — | 2 : MK ZP | 1276 | moyen | C78 |
| 1281 | ISN | CRM, ventes, prospection | — | — | — | 2 : PD ZP | 1287 | moyen | C78 |
| 1282 | PDF Export | Fichiers, documents, GED | — | — | — | 2 : MK ZP | 1285 | moyen | C78 |
| 1283 | Convenia | Paie, RH, temps, recrutement | — | — | décl. PD 2 | 2 : PD ZP | 1396 | moyen | C78 |
| 1284 | Veeqo | Commerce en ligne, caisse, places de marché | — | — | — | 2 : MK ZP | 1297 | moyen | C78 |
| 1285 | Sympla | Événements, webinaires, billetterie | — | — | décl. PD 3 | 2 : PD ZP | 1320 | moyen | C78 |
| 1286 | PeopleForce | Paie, RH, temps, recrutement | — | — | — | 2 : MK ZP | 1310 | moyen | C78 |
| 1287 | SMSFactor | Téléphonie, SMS, centre d'appels | — | — | — | 2 : MK ZP | 1324 | moyen | C78 |
| 1288 | Vidalytics | Messagerie, chat, visio | — | — | — | 2 : MK ZP | 1328 | moyen | C79 |
| 1289 | Dispatch | Agenda, rendez-vous, réservation | — | — | — | 2 : PD ZP | 1405 | moyen | C79 |
| 1290 | Groove | Support client | — | — | — | 2 : MK ZP | 1337 | moyen | C79 |
| 1291 | mallabe Currencies | Comptabilité, trésorerie, dépenses | — | — | — | 2 : MK ZP | 1341 | moyen | C79 |
| 1292 | DNSFilter | Identité, sécurité | — | — | décl. PD 2 | 2 : PD ZP | 1387 | moyen | C79 |
| 1293 | Bind ERP | Comptabilité, trésorerie, dépenses | — | — | — | 2 : MK ZP | 1349 | moyen | C79 |
| 1294 | Any.do Workspace | Projets, tâches, temps | — | — | — | 2 : MK ZP | 1357 | moyen | C79 |
| 1295 | InforUMobile | Marketing, e-mailing, SMS | — | — | — | 2 : MK ZP | 1360 | moyen | C79 |
| 1296 | Morgen | Agenda, rendez-vous, réservation | — | — | — | 2 : PD ZP | 1372 | moyen | C79 |
| 1297 | SocialBee | Réseaux sociaux, publicité | — | — | — | 2 : MK ZP | 1356 | moyen | C79 |
| 1298 | Senta | Comptabilité, trésorerie, dépenses | — | — | décl. PD 2 | 2 : PD ZP | 1422 | moyen | C79 |
| 1299 | RentCast | Analytique, BI | — | — | — | 2 : PD ZP | 1459 | moyen | C79 |
| 1300 | Small Improvements | Paie, RH, temps, recrutement | — | — | — | 2 : PD ZP | 1464 | moyen | C79 |
| 1301 | Chorus by ZoomInfo | Analytique, BI | clé/jeton | — | — | 2 : NG ZP | 1382 | moyen | C79 |
| 1302 | Loopy Loyalty | Marketing, e-mailing, SMS | — | — | — | 2 : MK ZP | 1375 | moyen | C79 |
| 1303 | Roam | Bureautique, notes, tableurs, bases | clé/jeton | — | — | 2 : NG ZP | 1373 | moyen | C80 |
| 1304 | shopVOX | Comptabilité, trésorerie, dépenses | deux étapes | — | — | 2 : NG ZP | 1381 | moyen | C80 |
| 1305 | Hireflix | Paie, RH, temps, recrutement | — | — | — | 2 : MK ZP | 1385 | moyen | C80 |
| 1306 | Userback | Support client | — | — | — | 2 : MK ZP | 1393 | moyen | C80 |
| 1307 | Visma eAccounting | Comptabilité, trésorerie, dépenses | — | — | — | 2 : MK ZP | 1388 | moyen | C80 |
| 1308 | Badger Maps | CRM, ventes, prospection | — | — | décl. PD 1 | 2 : PD ZP | 1581 | moyen | C80 |
| 1309 | BenchmarkONE | CRM, ventes, prospection | — | — | décl. PD 1 | 2 : PD ZP | 1557 | moyen | C80 |
| 1310 | PayKickstart | Commerce en ligne, caisse, places de marché | — | — | — | 2 : PD ZP | 1399 | moyen | C80 |
| 1311 | Pike13 | CRM, ventes, prospection | — | — | — | 2 : MK ZP | 1410 | moyen | C80 |
| 1312 | Dreamdata | Marketing, e-mailing, SMS | — | — | — | 2 : PD ZP | 1582 | moyen | C80 |
| 1313 | HappyForms | Formulaires, sondages | — | — | — | 2 : MK ZP | 1425 | moyen | C80 |
| 1314 | IPQualityScore | Identité, sécurité | — | [APIs.guru : ipqualityscore.com](https://api.apis.guru/v2/specs/ipqualityscore.com/1.0.0/openapi.json) | — | 2 : MK ZP | 1430 | moyen | C80 |
| 1315 | VaultRE | CRM, ventes, prospection | — | — | — | 2 : MK ZP | 1419 | moyen | C80 |
| 1316 | BirdSend | Marketing, e-mailing, SMS | — | — | — | 2 : MK ZP | 1442 | moyen | C80 |
| 1317 | Force24 | Marketing, e-mailing, SMS | — | — | — | 2 : MK ZP | 1451 | moyen | C80 |
| 1318 | JVZoo | Marketing, e-mailing, SMS | — | — | décl. PD 1 | 2 : PD ZP | 1457 | moyen | C81 |
| 1319 | PayPro | Paiement, encaissement | — | — | — | 2 : PD ZP | 1466 | moyen | C81 |
| 1320 | YoPrint | Transport, expédition, flotte | — | — | — | 2 : PD ZP | 1456 | moyen | C81 |
| 1321 | WorkRamp | Paie, RH, temps, recrutement | clé/jeton | — | — | 2 : NG ZP | 1482 | moyen | C81 |
| 1322 | FastBill | Comptabilité, trésorerie, dépenses | — | — | — | 2 : MK ZP | 1503 | moyen | C81 |
| 1323 | Gripp | Projets, tâches, temps | — | — | — | 2 : MK ZP | 1504 | moyen | C81 |
| 1324 | Onoff Business | Messagerie, chat, visio | — | — | — | 2 : MK ZP | 1496 | moyen | C81 |
| 1325 | Refersion | Commerce en ligne, caisse, places de marché | — | — | — | 2 : PD ZP | 1596 | moyen | C81 |
| 1326 | Award Force | Commerce en ligne, caisse, places de marché | — | — | — | 2 : MK ZP | 1520 | moyen | C81 |
| 1327 | Flickr | Fichiers, documents, GED | — | [APIs.guru : flickr.com](https://api.apis.guru/v2/specs/flickr.com/1.0.0/openapi.json) | — | 2 : MK ZP | 1527 | moyen | C81 |
| 1328 | Funnelforms Legacy | CRM, ventes, prospection | — | — | — | 2 : MK ZP | 1538 | moyen | C81 |
| 1329 | Real Phone Validation | Téléphonie, SMS, centre d'appels | — | — | — | 2 : PD ZP | 1536 | moyen | C81 |
| 1330 | Riddle Quiz Maker | Formulaires, sondages | — | — | — | 2 : PD ZP | 1519 | moyen | C81 |
| 1331 | Chatfuel | Messagerie, chat, visio | — | — | — | 2 : MK ZP | 1554 | moyen | C81 |
| 1332 | Vista Social | Réseaux sociaux, publicité | — | — | — | 2 : MK ZP | 1551 | moyen | C81 |
| 1333 | AttractWell | CRM, ventes, prospection | — | — | décl. PD 3 | 2 : PD ZP | 1814 | moyen | C82 |
| 1334 | Perfex CRM | CRM, ventes, prospection | — | — | — | 2 : MK ZP | 1563 | moyen | C82 |
| 1335 | Stibee | Marketing, e-mailing, SMS | — | — | — | 2 : MK ZP | 1558 | moyen | C82 |
| 1336 | HigherGov | CRM, ventes, prospection | — | — | décl. PD 1 | 2 : PD ZP | 1572 | moyen | C82 |
| 1337 | Device Magic | Formulaires, sondages | — | — | — | 2 : PD ZP | 1588 | moyen | C82 |
| 1338 | Nusii Proposals | Facturation, devis, facturation électronique | — | — | — | 2 : PD ZP | 1602 | moyen | C82 |
| 1339 | RoundPie | Bureautique, notes, tableurs, bases | — | — | — | 2 : MK ZP | 1595 | moyen | C82 |
| 1340 | Polar | Commerce en ligne, caisse, places de marché | — | — | décl. PD 5 | 2 : PD ZP | 1761 | moyen | C82 |
| 1341 | EARLY | Bureautique, notes, tableurs, bases | — | — | — | 2 : MK ZP | 1606 | moyen | C82 |
| 1342 | Easy2 | Commerce en ligne, caisse, places de marché | — | — | — | 2 : MK ZP | 1619 | moyen | C82 |
| 1343 | Snapchat Conversions | Réseaux sociaux, publicité | — | — | — | 2 : MK ZP | 1607 | moyen | C82 |
| 1344 | SproutVideo | Messagerie, chat, visio | — | — | — | 2 : MK ZP | 1616 | moyen | C82 |
| 1345 | ClubPlanner | CRM, ventes, prospection | — | — | — | 2 : MK ZP | 1628 | moyen | C82 |
| 1346 | SetSmart | Messagerie, chat, visio | — | — | — | 2 : MK ZP | 1646 | moyen | C82 |
| 1347 | Planyo Online Booking | Agenda, rendez-vous, réservation | — | — | — | 2 : PD ZP | 1787 | moyen | C82 |
| 1348 | Dex | CRM, ventes, prospection | — | — | — | 2 : PD ZP | 1768 | moyen | C83 |
| 1349 | AdRoll | Réseaux sociaux, publicité | — | — | — | 2 : PD ZP | 1713 | moyen | C83 |
| 1350 | Callbell | CRM, ventes, prospection | — | — | — | 2 : MK ZP | 1653 | moyen | C83 |
| 1351 | Moskit | CRM, ventes, prospection | — | — | — | 2 : PD ZP | 1678 | moyen | C83 |
| 1352 | Plutio | Projets, tâches, temps | — | — | — | 2 : MK ZP | 1649 | moyen | C83 |
| 1353 | Social Snowball | Marketing, e-mailing, SMS | — | — | — | 2 : MK ZP | 1671 | moyen | C83 |
| 1354 | Wisernotify | Messagerie, chat, visio | — | — | — | 2 : MK ZP | 1660 | moyen | C83 |
| 1355 | Plecto | Analytique, BI | — | — | — | 2 : PD ZP | 1753 | moyen | C83 |
| 1356 | Habitify | Projets, tâches, temps | — | — | décl. PD 3 | 2 : PD ZP | 1720 | moyen | C83 |
| 1357 | CallFire | Téléphonie, SMS, centre d'appels | — | [APIs.guru : callfire.com](https://api.apis.guru/v2/specs/callfire.com/V2/openapi.json) | — | 2 : PD ZP | 1699 | moyen | C83 |
| 1358 | Custify | Analytique, BI | — | — | — | 2 : MK ZP | 1690 | moyen | C83 |
| 1359 | Doppler | Marketing, e-mailing, SMS | clé/jeton | — | — | 2 : NG ZP | 1701 | moyen | C83 |
| 1360 | Socket | Comptabilité, trésorerie, dépenses | — | — | — | 2 : PD ZP | 1688 | moyen | C83 |
| 1361 | Zernio | Réseaux sociaux, publicité | — | — | — | 2 : MK ZP | 1695 | moyen | C83 |
| 1362 | Goody | Commerce en ligne, caisse, places de marché | — | — | décl. PD 2 | 2 : PD ZP | 1843 | moyen | C83 |
| 1363 | Workbooks CRM | CRM, ventes, prospection | — | — | décl. PD 4 | 2 : PD ZP | 1846 | moyen | C84 |
| 1364 | LeadDyno | Marketing, e-mailing, SMS | — | — | décl. PD 3 | 2 : PD ZP | 1893 | moyen | C84 |
| 1365 | cituro | Agenda, rendez-vous, réservation | — | — | — | 2 : MK ZP | 1706 | moyen | C84 |
| 1366 | Mailshake | Marketing, e-mailing, SMS | — | — | — | 2 : MK ZP | 1705 | moyen | C84 |
| 1367 | TestGorilla | Paie, RH, temps, recrutement | — | — | — | 2 : MK ZP | 1727 | moyen | C84 |
| 1368 | TrackVia | Bureautique, notes, tableurs, bases | — | — | — | 2 : PD ZP | 1717 | moyen | C84 |
| 1369 | Umso | Sites web, CMS | — | — | — | 2 : MK ZP | 1718 | moyen | C84 |
| 1370 | Niceboard | Sites web, CMS | — | — | décl. PD 3 | 2 : PD ZP | 1797 | moyen | C84 |
| 1371 | Hover | Projets, tâches, temps | OAuth2 | — | — | 2 : NG ZP | 1750 | moyen | C84 |
| 1372 | Phone Validator | Téléphonie, SMS, centre d'appels | clé/jeton | — | — | 2 : AP ZP | 1749 | moyen | C84 |
| 1373 | Roll | Projets, tâches, temps | — | — | décl. PD 4 | 2 : PD ZP | 2111 | moyen | C84 |
| 1374 | TicketSource | Événements, webinaires, billetterie | — | — | — | 2 : PD ZP | 1940 | moyen | C84 |
| 1375 | Katana | Commerce en ligne, caisse, places de marché | clé/jeton | — | — | 2 : AP ZP | 1763 | moyen | C84 |
| 1376 | MEETOVO | Marketing, e-mailing, SMS | — | — | — | 2 : MK ZP | 1771 | moyen | C84 |
| 1377 | Popupsmart | Commerce en ligne, caisse, places de marché | — | — | décl. PD 1 | 2 : PD ZP | 1769 | moyen | C84 |
| 1378 | When I Work | Paie, RH, temps, recrutement | — | — | — | 2 : MK ZP | 1754 | moyen | C85 |
| 1379 | Wicked Reports | Marketing, e-mailing, SMS | — | — | — | 2 : PD ZP | 1757 | moyen | C85 |
| 1380 | Fulcrum | Formulaires, sondages | — | — | — | 2 : MK ZP | 1780 | moyen | C85 |
| 1381 | NeetoCal | Agenda, rendez-vous, réservation | — | — | — | 2 : PD ZP | 1788 | moyen | C85 |
| 1382 | Padlet | Messagerie, chat, visio | — | — | — | 2 : MK ZP | 1774 | moyen | C85 |
| 1383 | CATS | CRM, ventes, prospection | — | — | décl. PD 3 | 2 : PD ZP | 2026 | moyen | C85 |
| 1384 | Businessmap | Projets, tâches, temps | — | — | — | 2 : MK ZP | 1808 | moyen | C85 |
| 1385 | mfr - field service management | Agenda, rendez-vous, réservation | — | — | — | 2 : MK ZP | 1820 | moyen | C85 |
| 1386 | HelloLeads | CRM, ventes, prospection | — | — | décl. PD 1 | 2 : PD ZP | 1880 | moyen | C85 |
| 1387 | SMSGlobal | Téléphonie, SMS, centre d'appels | — | — | — | 2 : MK ZP | 1840 | moyen | C85 |
| 1388 | TIMIFY | Agenda, rendez-vous, réservation | deux étapes | — | — | 2 : NG ZP | 1829 | moyen | C85 |
| 1389 | Totango | CRM, ventes, prospection | — | — | décl. PD 3 | 2 : PD ZP | 1830 | moyen | C85 |
| 1390 | VoIPstudio | Téléphonie, SMS, centre d'appels | clé/jeton | — | décl. AP 7 | 2 : AP ZP | 1838 | moyen | C85 |
| 1391 | Memento Database | Bureautique, notes, tableurs, bases | — | — | décl. PD 2 | 2 : PD ZP | 1939 | moyen | C85 |
| 1392 | Allo | Messagerie, chat, visio | — | — | — | 2 : MK ZP | 1857 | moyen | C85 |
| 1393 | inMobile - SMS gateway | Téléphonie, SMS, centre d'appels | — | — | — | 2 : MK ZP | 1850 | moyen | C86 |
| 1394 | Solve CRM | CRM, ventes, prospection | — | — | décl. PD 4 | 2 : PD ZP | 1901 | moyen | C86 |
| 1395 | Boomerangme | Marketing, e-mailing, SMS | — | — | — | 2 : MK ZP | 1871 | moyen | C86 |
| 1396 | 46elks | Téléphonie, SMS, centre d'appels | — | — | décl. PD 2 | 2 : PD ZP | 1942 | moyen | C86 |
| 1397 | Storeganise | CRM, ventes, prospection | — | — | décl. PD 3 | 2 : PD ZP | 1974 | moyen | C86 |
| 1398 | GoFormz | Formulaires, sondages | — | — | décl. PD 1 | 2 : PD ZP | 1984 | moyen | C86 |
| 1399 | Brillium | Paie, RH, temps, recrutement | — | — | décl. PD 5 | 2 : PD ZP | 2062 | moyen | C86 |
| 1400 | mallabe Images | Fichiers, documents, GED | — | — | — | 2 : MK ZP | 1894 | moyen | C86 |
| 1401 | Voodoo SMS | Téléphonie, SMS, centre d'appels | — | — | — | 2 : PD ZP | 1895 | moyen | C86 |
| 1402 | CS-Cart | Commerce en ligne, caisse, places de marché | — | — | — | 2 : MK ZP | 1949 | moyen | C86 |
| 1403 | Humanity | Paie, RH, temps, recrutement | — | — | — | 2 : MK ZP | 1931 | moyen | C86 |
| 1404 | JivoChat | CRM, ventes, prospection | — | — | — | 2 : MK ZP | 1951 | moyen | C86 |
| 1405 | QuickFile | Comptabilité, trésorerie, dépenses | — | — | — | 2 : MK ZP | 1944 | moyen | C86 |
| 1406 | Relatel | Messagerie, chat, visio | — | — | — | 2 : MK ZP | 1928 | moyen | C86 |
| 1407 | Sage Sales Management | CRM, ventes, prospection | — | — | — | 2 : MK ZP | 1947 | moyen | C86 |
| 1408 | Schedule It | Agenda, rendez-vous, réservation | — | — | — | 2 : PD ZP | 1948 | moyen | C87 |
| 1409 | Street.co.uk | CRM, ventes, prospection | — | — | — | 2 : MK ZP | 1921 | moyen | C87 |
| 1410 | GoSquared | Marketing, e-mailing, SMS | — | — | décl. PD 3 | 2 : PD ZP | 2020 | moyen | C87 |
| 1411 | TeamGantt | Projets, tâches, temps | — | — | décl. PD 1 | 2 : PD ZP | 2063 | moyen | C87 |
| 1412 | ActiveDEMAND | Marketing, e-mailing, SMS | — | — | — | 2 : MK ZP | 1967 | moyen | C87 |
| 1413 | Social Intents | Support client | — | — | décl. PD 2 | 2 : PD ZP | 1962 | moyen | C87 |
| 1414 | Woobox | Formulaires, sondages | — | — | — | 2 : MK ZP | 1966 | moyen | C87 |
| 1415 | SwagUp | Commerce en ligne, caisse, places de marché | — | — | — | 2 : PD ZP | 1983 | moyen | C87 |
| 1416 | Proposify | Facturation, devis, facturation électronique | — | — | — | 2 : PD ZP | 1994 | moyen | C87 |
| 1417 | Rize | Projets, tâches, temps | — | — | — | 2 : PD ZP | 1997 | moyen | C87 |
| 1418 | Veriff | Identité, sécurité | — | — | — | 2 : PD ZP | 1985 | moyen | C87 |
| 1419 | AITable.ai | Bureautique, notes, tableurs, bases | — | — | — | 2 : PD ZP | 2146 | moyen | C87 |
| 1420 | NiftyImages | Marketing, e-mailing, SMS | — | — | — | 2 : PD ZP | 2068 | moyen | C87 |
| 1421 | DropInBlog | Sites web, CMS | — | — | décl. PD 1 | 2 : PD ZP | 2106 | moyen | C87 |
| 1422 | BoldDesk | Support client | — | — | — | 2 : MK ZP | 2027 | moyen | C87 |
| 1423 | GatewayAPI SMS | Téléphonie, SMS, centre d'appels | — | — | — | 2 : MK ZP | 2041 | moyen | C88 |
| 1424 | Instabot: Chatbot Platform | Marketing, e-mailing, SMS | — | — | — | 2 : PD ZP | 2038 | moyen | C88 |
| 1425 | inwink | Événements, webinaires, billetterie | — | — | — | 2 : MK ZP | 2030 | moyen | C88 |
| 1426 | Meetime | CRM, ventes, prospection | — | — | — | 2 : MK ZP | 2047 | moyen | C88 |
| 1427 | PlatoForms | Formulaires, sondages | — | — | — | 2 : MK ZP | 2024 | moyen | C88 |
| 1428 | Anvil | Signature électronique | Basic | — | — | 2 : NG ZP | 2091 | moyen | C88 |
| 1429 | Appointedd | Agenda, rendez-vous, réservation | — | — | décl. PD 3 | 2 : PD ZP | 2084 | moyen | C88 |
| 1430 | LeadMetrics | Réseaux sociaux, publicité | — | — | — | 2 : MK ZP | 2086 | moyen | C88 |
| 1431 | Nozbe | Projets, tâches, temps | — | — | — | 2 : MK ZP | 2070 | moyen | C88 |
| 1432 | SerwerSMS | Téléphonie, SMS, centre d'appels | — | — | — | 2 : MK ZP | 2073 | moyen | C88 |
| 1433 | Toky | Téléphonie, SMS, centre d'appels | — | — | — | 2 : MK ZP | 2066 | moyen | C88 |
| 1434 | Uniqode | Commerce en ligne, caisse, places de marché | — | — | — | 2 : MK ZP | 2094 | moyen | C88 |
| 1435 | DeBounce | Marketing, e-mailing, SMS | — | — | — | 2 : MK ZP | 2107 | moyen | C88 |
| 1436 | FileInvite | Fichiers, documents, GED | — | — | — | 2 : MK ZP | 2129 | moyen | C88 |
| 1437 | FluidForms | Formulaires, sondages | — | — | — | 2 : PD ZP | 2098 | moyen | C88 |
| 1438 | Gmelius | Bureautique, notes, tableurs, bases | — | — | — | 2 : MK ZP | 2124 | moyen | C89 |
| 1439 | Maileon | Marketing, e-mailing, SMS | — | — | — | 2 : MK ZP | 2127 | moyen | C89 |
| 1440 | Olark | Support client | — | — | — | 2 : MK ZP | 2101 | moyen | C89 |
| 1441 | VideoGen | Messagerie, chat, visio | — | — | — | 2 : MK ZP | 2118 | moyen | C89 |
| 1442 | Overloop | CRM, ventes, prospection | — | — | décl. PD 13 | 2 : PD ZP | 2830 | moyen | C89 |
| 1443 | RiskAdvisor | CRM, ventes, prospection | — | — | décl. PD 2 | 2 : PD ZP | 2225 | moyen | C89 |
| 1444 | Chaport | Support client | — | — | — | 2 : PD ZP | 2143 | moyen | C89 |
| 1445 | WhatChimp | Marketing, e-mailing, SMS | — | — | — | 2 : MK ZP | 2147 | moyen | C89 |
| 1446 | SuperPhone | Téléphonie, SMS, centre d'appels | — | — | décl. PD 2 | 2 : PD ZP | 2258 | moyen | C89 |
| 1447 | Clientjoy | CRM, ventes, prospection | — | — | — | 2 : MK ZP | 2174 | moyen | C89 |
| 1448 | Flashyapp | Marketing, e-mailing, SMS | — | — | — | 2 : MK ZP | 2164 | moyen | C89 |
| 1449 | ikas | Commerce en ligne, caisse, places de marché | — | — | décl. PD 3 | 2 : PD ZP | 2173 | moyen | C89 |
| 1450 | Nicereply | Formulaires, sondages | — | — | décl. PD 7 | 2 : PD ZP | 2157 | moyen | C89 |
| 1451 | Pinpoint | Paie, RH, temps, recrutement | — | — | — | 2 : PD ZP | 2185 | moyen | C89 |
| 1452 | vPlan | Projets, tâches, temps | — | — | — | 2 : MK ZP | 2176 | moyen | C89 |
| 1453 | WANotifier | Marketing, e-mailing, SMS | — | — | — | 2 : MK ZP | 2178 | moyen | C90 |
| 1454 | MailWizz | Marketing, e-mailing, SMS | — | — | décl. PD 2 | 2 : PD ZP | 2380 | moyen | C90 |
| 1455 | HelpCrunch | Support client | — | — | décl. PD 3 | 2 : PD ZP | 2270 | moyen | C90 |
| 1456 | 7shifts | Paie, RH, temps, recrutement | — | — | — | 2 : MK ZP | 2246 | moyen | C90 |
| 1457 | Contractbook | Signature électronique | — | — | — | 2 : MK ZP | 2239 | moyen | C90 |
| 1458 | Crmble | CRM, ventes, prospection | — | — | — | 2 : MK ZP | 2229 | moyen | C90 |
| 1459 | Dubb | CRM, ventes, prospection | — | — | — | 2 : MK ZP | 2249 | moyen | C90 |
| 1460 | Gallabox | Marketing, e-mailing, SMS | — | — | — | 2 : MK ZP | 2202 | moyen | C90 |
| 1461 | Membrain | CRM, ventes, prospection | — | — | — | 2 : MK ZP | 2213 | moyen | C90 |
| 1462 | SimplyMeet.me | Agenda, rendez-vous, réservation | — | — | — | 2 : MK ZP | 2204 | moyen | C90 |
| 1463 | Yay! Forms | Formulaires, sondages | — | — | — | 2 : MK ZP | 2254 | moyen | C90 |
| 1464 | Outscraper | Bureautique, notes, tableurs, bases | — | — | décl. PD 1 | 2 : PD ZP | 2324 | moyen | C90 |
| 1465 | Iterate | Formulaires, sondages | — | — | décl. PD 2 | 2 : PD ZP | 2288 | moyen | C90 |
| 1466 | Mamo Business | Paiement, encaissement | — | — | décl. PD 2 | 2 : PD ZP | 2272 | moyen | C90 |
| 1467 | 800.com | Téléphonie, SMS, centre d'appels | — | — | — | 2 : MK ZP | 2287 | moyen | C90 |
| 1468 | Digital Influencers | Messagerie, chat, visio | — | — | — | 2 : MK ZP | 2286 | moyen | C91 |
| 1469 | Jiminny | Messagerie, chat, visio | clé/jeton | — | — | 2 : NG ZP | 2274 | moyen | C91 |
| 1470 | LiveWebinar | Messagerie, chat, visio | — | — | — | 2 : MK ZP | 2263 | moyen | C91 |
| 1471 | Partnero | Marketing, e-mailing, SMS | — | — | — | 2 : MK ZP | 2271 | moyen | C91 |
| 1472 | TRAFFIT | Paie, RH, temps, recrutement | — | — | — | 2 : PD ZP | 2268 | moyen | C91 |
| 1473 | Esendex | Téléphonie, SMS, centre d'appels | — | — | décl. PD 1 | 2 : PD ZP | 2375 | moyen | C91 |
| 1474 | CleverTap | Marketing, e-mailing, SMS | — | — | — | 2 : PD ZP | 2501 | moyen | C91 |
| 1475 | Quill Forms | Formulaires, sondages | — | — | — | 2 : MK ZP | 2323 | moyen | C91 |
| 1476 | Swipe One | CRM, ventes, prospection | — | — | — | 2 : MK ZP | 2322 | moyen | C91 |
| 1477 | Noticeable | Projets, tâches, temps | — | — | décl. PD 5 | 2 : PD ZP | 2526 | moyen | C91 |
| 1478 | HelpSpot | Support client | — | — | décl. PD 2 | 2 : PD ZP | 2705 | moyen | C91 |
| 1479 | Workamajig | Projets, tâches, temps | — | — | décl. PD 3 | 2 : PD ZP | 2495 | moyen | C91 |
| 1480 | Verifalia | Marketing, e-mailing, SMS | — | — | — | 2 : PD ZP | 2463 | moyen | C91 |
| 1481 | Byteplant Phone Validator | CRM, ventes, prospection | — | — | — | 2 : MK ZP | 2383 | moyen | C91 |
| 1482 | Fliki | Messagerie, chat, visio | — | — | — | 2 : MK ZP | 2364 | moyen | C91 |
| 1483 | Manifestly Checklists | Projets, tâches, temps | — | — | — | 2 : PD ZP | 2363 | moyen | C92 |
| 1484 | ManyContacts | CRM, ventes, prospection | — | — | — | 2 : MK ZP | 2389 | moyen | C92 |
| 1485 | Qobrix | CRM, ventes, prospection | — | — | — | 2 : MK ZP | 2374 | moyen | C92 |
| 1486 | TidyHQ | CRM, ventes, prospection | — | — | — | 2 : PD ZP | 2393 | moyen | C92 |
| 1487 | Ziflow | Fichiers, documents, GED | — | — | — | 2 : MK ZP | 2398 | moyen | C92 |
| 1488 | airfocus | Projets, tâches, temps | — | — | décl. PD 3 | 2 : PD ZP | 2570 | moyen | C92 |
| 1489 | Swell | CRM, ventes, prospection | — | — | — | 2 : PD ZP | 2589 | moyen | C92 |
| 1490 | Auphonic | Messagerie, chat, visio | — | — | — | 2 : MK ZP | 2424 | moyen | C92 |
| 1491 | Builderall Mailingboss | Marketing, e-mailing, SMS | — | — | — | 2 : PD ZP | 2422 | moyen | C92 |
| 1492 | Clickatell | Téléphonie, SMS, centre d'appels | — | — | — | 2 : MK ZP | 2416 | moyen | C92 |
| 1493 | Clust | Fichiers, documents, GED | — | — | — | 2 : MK ZP | 2432 | moyen | C92 |
| 1494 | WHMCS | CRM, ventes, prospection | — | — | — | 2 : MK ZP | 2451 | moyen | C92 |
| 1495 | Trestle | Téléphonie, SMS, centre d'appels | — | — | — | 2 : PD ZP | 2597 | moyen | C92 |
| 1496 | Moaform | Formulaires, sondages | — | — | décl. PD 1 | 2 : PD ZP | 2465 | moyen | C92 |
| 1497 | Smstools | Téléphonie, SMS, centre d'appels | — | — | décl. PD 1 | 2 : PD ZP | 2721 | moyen | C92 |
| 1498 | Reform | Formulaires, sondages | — | — | — | 2 : PD ZP | 2581 | moyen | C93 |
| 1499 | Apex27 | CRM, ventes, prospection | — | — | — | 2 : PD ZP | 2528 | moyen | C93 |
| 1500 | Byteplant Address Validator | Commerce en ligne, caisse, places de marché | — | — | — | 2 : MK ZP | 2468 | moyen | C93 |
| 1501 | Convo | Bureautique, notes, tableurs, bases | — | — | — | 2 : MK ZP | 2524 | moyen | C93 |
| 1502 | EnforcedFlow | Marketing, e-mailing, SMS | — | — | — | 2 : MK ZP | 2537 | moyen | C93 |
| 1503 | Fax Plus | Téléphonie, SMS, centre d'appels | — | — | — | 2 : MK ZP | 2498 | moyen | C93 |
| 1504 | Filestage | ERP, gestion commerciale | — | — | — | 2 : MK ZP | 2504 | moyen | C93 |
| 1505 | FreeScout | Support client | — | — | — | 2 : MK ZP | 2482 | moyen | C93 |
| 1506 | Gather | Messagerie, chat, visio | — | — | — | 2 : PD ZP | 2536 | moyen | C93 |
| 1507 | HireTrack NX | CRM, ventes, prospection | — | — | — | 2 : MK ZP | 2478 | moyen | C93 |
| 1508 | Notifications for Mercado Pago | Messagerie, chat, visio | — | — | — | 2 : MK ZP | 2477 | moyen | C93 |
| 1509 | SHOPLINE | Commerce en ligne, caisse, places de marché | OAuth2 / clé/jeton | — | — | 2 : NG ZP | 2506 | moyen | C93 |
| 1510 | Firmao | CRM, ventes, prospection | — | — | décl. PD 3 | 2 : PD ZP | 2678 | moyen | C93 |
| 1511 | KickoffLabs | Formulaires, sondages | — | — | — | 2 : PD ZP | 2658 | moyen | C93 |
| 1512 | Cloud BOT | ERP, gestion commerciale | — | — | — | 2 : MK ZP | 2601 | moyen | C93 |
| 1513 | e-Boekhouden.nl | Comptabilité, trésorerie, dépenses | — | — | — | 2 : MK ZP | 2542 | moyen | C94 |
| 1514 | Formlets | Formulaires, sondages | — | — | — | 2 : MK ZP | 2575 | moyen | C94 |
| 1515 | Listrak | CRM, ventes, prospection | OAuth2 client_credentials | — | — | 2 : NG ZP | 2567 | moyen | C94 |
| 1516 | Mindee OCR | Comptabilité, trésorerie, dépenses | — | — | — | 2 : MK ZP | 2566 | moyen | C94 |
| 1517 | MyTime | CRM, ventes, prospection | — | — | — | 2 : MK ZP | 2545 | moyen | C94 |
| 1518 | Occasion | Agenda, rendez-vous, réservation | — | — | — | 2 : PD ZP | 2578 | moyen | C94 |
| 1519 | SUMIT | Projets, tâches, temps | — | — | — | 2 : MK ZP | 2579 | moyen | C94 |
| 1520 | Mojo Helpdesk | Support client | — | — | décl. PD 4 | 2 : PD ZP | 2673 | moyen | C94 |
| 1521 | ProcessPlan | Projets, tâches, temps | — | — | décl. PD 1 | 2 : PD ZP | 2706 | moyen | C94 |
| 1522 | EditionGuard | Commerce en ligne, caisse, places de marché | clé/jeton | — | — | 2 : AP ZP | 2651 | moyen | C94 |
| 1523 | GetMyInvoices | Comptabilité, trésorerie, dépenses | — | — | — | 2 : MK ZP | 2615 | moyen | C94 |
| 1524 | Inbox | Messagerie, chat, visio | Basic | — | décl. AP 6 | 2 : AP ZP | 2629 | moyen | C94 |
| 1525 | Ometria | Marketing, e-mailing, SMS | — | — | — | 2 : PD ZP | 2660 | moyen | C94 |
| 1526 | Pleo | Comptabilité, trésorerie, dépenses | OAuth2 / clé/jeton | — | — | 2 : NG ZP | 2634 | moyen | C94 |
| 1527 | Valuecase | Bureautique, notes, tableurs, bases | — | — | — | 2 : MK ZP | 2640 | moyen | C94 |
| 1528 | Print Autopilot | Transport, expédition, flotte | — | — | — | 2 : PD ZP | 2686 | moyen | C95 |
| 1529 | SurveyCTO | Formulaires, sondages | — | — | décl. PD 1 | 2 : PD ZP | 2694 | moyen | C95 |
| 1530 | Chargeblast | Paiement, encaissement | — | — | décl. PD 1 | 2 : PD ZP | 2669 | moyen | C95 |
| 1531 | Dash | Fichiers, documents, GED | OAuth2 | — | — | 2 : NG ZP | 2696 | moyen | C95 |
| 1532 | Joblogic | CRM, ventes, prospection | — | — | — | 2 : MK ZP | 2675 | moyen | C95 |
| 1533 | Kayako | Support client | — | — | — | 2 : MK ZP | 2691 | moyen | C95 |
| 1534 | Quizell | Commerce en ligne, caisse, places de marché | clé/jeton | — | — | 2 : AP ZP | 2716 | moyen | C95 |
| 1535 | Papersign | Signature électronique | — | — | décl. PD 3 | 2 : PD ZP | 2922 | moyen | C95 |
| 1536 | allmysms | Téléphonie, SMS, centre d'appels | — | — | — | 2 : MK ZP | 2755 | moyen | C95 |
| 1537 | Amplifier | Commerce en ligne, caisse, places de marché | — | — | — | 2 : PD ZP | 2798 | moyen | C95 |
| 1538 | CalendarLink | Agenda, rendez-vous, réservation | — | — | — | 2 : MK ZP | 2726 | moyen | C95 |
| 1539 | CallHub | Téléphonie, SMS, centre d'appels | — | — | décl. PD 1 | 2 : PD ZP | 2778 | moyen | C95 |
| 1540 | EventSquare | Commerce en ligne, caisse, places de marché | — | — | — | 2 : MK ZP | 2742 | moyen | C95 |
| 1541 | Let's Calendar | Messagerie, chat, visio | personnalisée | — | décl. AP 1 | 2 : AP ZP | 2737 | moyen | C95 |
| 1542 | Magentrix | CRM, ventes, prospection | — | — | — | 2 : MK ZP | 2799 | moyen | C95 |
| 1543 | PlanOK GCI | CRM, ventes, prospection | — | — | — | 2 : MK ZP | 2782 | moyen | C96 |
| 1544 | Spoke Phone | Téléphonie, SMS, centre d'appels | — | — | — | 2 : PD ZP | 2740 | moyen | C96 |
| 1545 | Cliento | Agenda, rendez-vous, réservation | — | — | — | 2 : PD ZP | 2987 | moyen | C96 |
| 1546 | Craftboxx | Bureautique, notes, tableurs, bases | — | — | décl. PD 3 | 2 : PD ZP | 2934 | moyen | C96 |
| 1547 | DropFunnels | Sites web, CMS | — | — | — | 2 : MK ZP | 2842 | moyen | C96 |
| 1548 | Formdesk | Formulaires, sondages | — | — | — | 2 : PD ZP | 2861 | moyen | C96 |
| 1549 | Netgsm | Téléphonie, SMS, centre d'appels | — | — | — | 2 : MK ZP | 2867 | moyen | C96 |
| 1550 | Notify | Messagerie, chat, visio | — | — | — | 2 : MK ZP | 2833 | moyen | C96 |
| 1551 | Prospero | Facturation, devis, facturation électronique | — | — | — | 2 : MK ZP | 2838 | moyen | C96 |
| 1552 | Pulseem | Marketing, e-mailing, SMS | — | — | — | 2 : MK ZP | 2822 | moyen | C96 |
| 1553 | SMS.dk | Téléphonie, SMS, centre d'appels | — | — | — | 2 : MK ZP | 2890 | moyen | C96 |
| 1554 | smsmode | Téléphonie, SMS, centre d'appels | clé/jeton | — | — | 2 : AP ZP | 2884 | moyen | C96 |
| 1555 | Truss | Fichiers, documents, GED | — | — | — | 2 : PD ZP | 2901 | moyen | C96 |
| 1556 | Fullstory | Analytique, BI | — | — | décl. PD 5 | 2 : PD ZP | 2919 | moyen | C96 |
| 1557 | Vida | Téléphonie, SMS, centre d'appels | — | — | décl. PD 2 | 2 : PD ZP | 2932 | moyen | C96 |
| 1558 | BrandMentions | Marketing, e-mailing, SMS | — | — | — | 2 : PD ZP | 2912 | moyen | C97 |
| 1559 | Formitable | CRM, ventes, prospection | clé/jeton | — | décl. AP 16 | 2 : AP ZP | 2924 | moyen | C97 |
| 1560 | Parallel | Formulaires, sondages | clé/jeton | — | — | 2 : AP ZP | 2925 | moyen | C97 |
| 1561 | Pembee | Agenda, rendez-vous, réservation | — | — | — | 2 : PD ZP | 2930 | moyen | C97 |
| 1562 | Salescaptain | CRM, ventes, prospection | clé/jeton | — | — | 2 : NG ZP | 2994 | moyen | C97 |
| 1563 | SmartReach | Marketing, e-mailing, SMS | — | — | — | 2 : PD ZP | 2928 | moyen | C97 |
| 1564 | Stylish Cost Calculator | Sites web, CMS | — | — | — | 2 : MK ZP | 2947 | moyen | C97 |
| 1565 | Tanda | Paie, RH, temps, recrutement | — | — | — | 2 : MK ZP | 2966 | moyen | C97 |
| 1566 | Picqer (debesis) | Commerce en ligne, caisse, places de marché | — | — | décl. PD 1 | 2 : MK PD |  | moyen | C97 |
| 1567 | connectwise-psa | Support client | Basic | — | décl. PD 3 ; webhooks (NG) | 2 : NG PD |  | moyen | C97 |
| 1568 | ramp | Banque, agrégation bancaire | OAuth2 | — | décl. PD 3 | 2 : NG PD |  | moyen | C97 |
| 1569 | rydoo | Comptabilité, trésorerie, dépenses | OAuth2 client_credentials | — | — | 2 : NG PD |  | moyen | C97 |
| 1570 | snipe-it | Bureautique, notes, tableurs, bases | clé/jeton | — | — | 2 : NG PD |  | moyen | C97 |
| 1571 | amara | Messagerie, chat, visio | clé/jeton | — | décl. PD 6 | 2 : NG PD |  | moyen | C97 |
| 1572 | fireflies | Messagerie, chat, visio | clé/jeton | — | décl. PD 1 | 2 : NG PD |  | moyen | C97 |
| 1573 | LinkupAPI | CRM, ventes, prospection | clé/jeton | — | décl. AP 2 | 2 : AP PD |  | moyen | C98 |
| 1574 | bol-com | Commerce en ligne, caisse, places de marché | OAuth2 client_credentials | — | — | 2 : NG PD |  | moyen | C98 |
| 1575 | Rendex | Fichiers, documents, GED | clé/jeton | — | décl. AP 1, PD 1 | 2 : AP PD |  | moyen | C98 |
| 1576 | WhoisFreaks | Analytique, BI | — | — | — | 2 : MK PD |  | moyen | C98 |
| 1577 | Freshchat | Messagerie, chat, visio | — | — | décl. PD 2 | 2 : MK PD |  | moyen | C98 |
| 1578 | hex | Analytique, BI | OAuth2 / clé/jeton | — | — | 2 : NG PD |  | moyen | C98 |
| 1579 | sevDesk | Commerce en ligne, caisse, places de marché | — | — | décl. PD 3 | 2 : MK PD |  | moyen | C98 |
| 1580 | shopware | Commerce en ligne, caisse, places de marché | OAuth2 client_credentials | — | — | 2 : NG PD |  | moyen | C98 |
| 1581 | AmeriCommerce | Commerce en ligne, caisse, places de marché | — | — | décl. PD 3 | 2 : MK PD |  | moyen | C98 |
| 1582 | OnlineCheckWriter | Commerce en ligne, caisse, places de marché | — | — | — | 2 : MK PD |  | moyen | C98 |
| 1583 | slab | Bureautique, notes, tableurs, bases | clé/jeton | — | — | 2 : NG PD |  | moyen | C98 |
| 1584 | Bonusly | Paie, RH, temps, recrutement | — | — | — | 2 : MK PD |  | moyen | C98 |
| 1585 | smugmug | Fichiers, documents, GED | OAuth1 | — | — | 2 : NG PD |  | moyen | C98 |
| 1586 | loops-so | Messagerie, chat, visio | clé/jeton | — | — | 2 : NG PD |  | moyen | C98 |
| 1587 | QR Api | Marketing, e-mailing, SMS | — | — | — | 2 : MK PD |  | moyen | C98 |
| 1588 | Redmine | Bureautique, notes, tableurs, bases | — | — | décl. PD 2 | 2 : MK PD |  | moyen | C99 |
| 1589 | Xquik | Analytique, BI | clé/jeton | — | — | 2 : AP PD |  | moyen | C99 |
| 1590 | agiled | Facturation, devis, facturation électronique | clé/jeton | — | décl. PD 3 | 2 : NG PD |  | moyen | C99 |
| 1591 | contentstack | Sites web, CMS | OAuth2 | — | décl. PD 3 | 2 : NG PD |  | moyen | C99 |
| 1592 | DataForB2B | CRM, ventes, prospection | clé/jeton | — | — | 2 : AP PD |  | moyen | C99 |
| 1593 | Freshmarketer | Marketing, e-mailing, SMS | — | — | décl. PD 2 | 2 : MK PD |  | moyen | C99 |
| 1594 | Fynk | Fichiers, documents, GED | — | — | — | 2 : MK PD |  | moyen | C99 |
| 1595 | klazify | Analytique, BI | clé/jeton | — | — | 2 : NG PD |  | moyen | C99 |
| 1596 | langfuse | Analytique, BI | Basic | — | décl. PD 2 | 2 : NG PD |  | moyen | C99 |
| 1597 | Payrexx | Commerce en ligne, caisse, places de marché | — | — | — | 2 : MK PD |  | moyen | C99 |
| 1598 | Ultramsg | Messagerie, chat, visio | — | — | — | 2 : MK PD |  | moyen | C99 |
| 1599 | WICS | ERP, gestion commerciale | — | — | — | 2 : MK PD |  | moyen | C99 |
| 1600 | Zixflow | CRM, ventes, prospection | — | — | — | 2 : MK PD |  | moyen | C99 |
| 1601 | Blogger | Sites web, CMS | — | — | — | 2 : MK PD |  | moyen | C99 |
| 1602 | commerce-tools | Commerce en ligne, caisse, places de marché | OAuth2 client_credentials | — | — | 2 : NG PD |  | moyen | C99 |
| 1603 | Insighto.ai | Messagerie, chat, visio | clé/jeton | — | décl. AP 3, PD 1 | 2 : AP PD |  | moyen | C100 |
| 1604 | Klipy | Fichiers, documents, GED | clé/jeton | — | — | 2 : AP PD |  | moyen | C100 |
| 1605 | Merge | CRM, ventes, prospection | — | — | — | 2 : MK PD |  | moyen | C100 |
| 1606 | Nexweave | Marketing, e-mailing, SMS | — | — | — | 2 : MK PD |  | moyen | C100 |
| 1607 | PicDefense | Analytique, BI | — | — | — | 2 : MK PD |  | moyen | C100 |
| 1608 | The Official Board | Analytique, BI | — | — | — | 2 : MK PD |  | moyen | C100 |
| 1609 | Barcode Lookup | Commerce en ligne, caisse, places de marché | clé/jeton | — | — | 2 : AP PD |  | moyen | C100 |
| 1610 | Baremetrics | Commerce en ligne, caisse, places de marché | OAuth2 / clé/jeton | — | — | 2 : AP PD |  | moyen | C100 |
| 1611 | Blotato | Marketing, e-mailing, SMS | — | — | — | 2 : MK PD |  | moyen | C100 |
| 1612 | Botcake | Messagerie, chat, visio | — | — | — | 2 : MK PD |  | moyen | C100 |
| 1613 | chattermill | Support client | clé/jeton | — | décl. PD 1 | 2 : NG PD |  | moyen | C100 |
| 1614 | clicksend | Messagerie, chat, visio | Basic | [APIs.guru : clicksend.com](https://api.apis.guru/v2/specs/clicksend.com/1.0.0/openapi.json) | décl. PD 3 | 2 : NG PD |  | moyen | C100 |
| 1615 | ClickTime | Bureautique, notes, tableurs, bases | — | — | — | 2 : MK PD |  | moyen | C100 |
| 1616 | CompanyHub | CRM, ventes, prospection | — | — | décl. PD 3 | 2 : MK PD |  | moyen | C100 |
| 1617 | craftmypdf | Bureautique, notes, tableurs, bases | clé/jeton | — | — | 2 : NG PD |  | moyen | C100 |
| 1618 | doppler-marketing-automation | Marketing, e-mailing, SMS | clé/jeton | — | — | 2 : NG PD |  | moyen | C101 |
| 1619 | DotSimple | Marketing, e-mailing, SMS | — | — | décl. PD 3 | 2 : MK PD |  | moyen | C101 |
| 1620 | elevio | Support client | clé/jeton | — | décl. PD 2 | 2 : NG PD |  | moyen | C101 |
| 1621 | elorus | Comptabilité, trésorerie, dépenses | clé/jeton | — | — | 2 : NG PD |  | moyen | C101 |
| 1622 | Engage | Marketing, e-mailing, SMS | — | — | — | 2 : MK PD |  | moyen | C101 |
| 1623 | filepost | Fichiers, documents, GED | clé/jeton | — | — | 2 : NG PD |  | moyen | C101 |
| 1624 | Frame | Marketing, e-mailing, SMS | clé/jeton | — | décl. AP 3, PD 4 | 2 : AP PD |  | moyen | C101 |
| 1625 | gtmetrix | Analytique, BI | Basic | — | décl. PD 1 | 2 : NG PD |  | moyen | C101 |
| 1626 | Heyy | Messagerie, chat, visio | — | — | décl. PD 1 | 2 : MK PD |  | moyen | C101 |
| 1627 | Letmepost | Marketing, e-mailing, SMS | personnalisée | — | décl. AP 2, PD 1 | 2 : AP PD |  | moyen | C101 |
| 1628 | listmonk | Marketing, e-mailing, SMS | Basic | — | décl. PD 1 | 2 : NG PD |  | moyen | C101 |
| 1629 | MailBluster | Marketing, e-mailing, SMS | — | — | décl. PD 2 | 2 : MK PD |  | moyen | C101 |
| 1630 | Mumble | Messagerie, chat, visio | — | — | — | 2 : MK PD |  | moyen | C101 |
| 1631 | onelogin | Identité, sécurité | OAuth2 client_credentials | — | décl. PD 3 | 2 : NG PD |  | moyen | C101 |
| 1632 | Orbit | Marketing, e-mailing, SMS | — | — | — | 2 : MK PD |  | moyen | C101 |
| 1633 | Orshot | Fichiers, documents, GED | — | — | — | 2 : MK PD |  | moyen | C102 |
| 1634 | Papyrs | Bureautique, notes, tableurs, bases | — | — | — | 2 : MK PD |  | moyen | C102 |
| 1635 | Post Grid | Messagerie, chat, visio | — | — | — | 2 : MK PD |  | moyen | C102 |
| 1636 | Printify | ERP, gestion commerciale | — | — | décl. PD 1 | 2 : MK PD |  | moyen | C102 |
| 1637 | Remote Retrieval | ERP, gestion commerciale | — | — | — | 2 : MK PD |  | moyen | C102 |
| 1638 | RichPanel | Support client | — | — | décl. PD 2 | 2 : MK PD |  | moyen | C102 |
| 1639 | sendSMS | Marketing, e-mailing, SMS | — | — | — | 2 : MK PD |  | moyen | C102 |
| 1640 | TemplateDocs | Fichiers, documents, GED | — | — | — | 2 : MK PD |  | moyen | C102 |
| 1641 | wakatime | Analytique, BI | OAuth2 | — | décl. PD 3 | 2 : NG PD |  | moyen | C102 |
| 1642 | adrapid | Marketing, e-mailing, SMS | clé/jeton | — | décl. PD 1 | 2 : NG PD |  | moyen | C102 |
| 1643 | AfterShip | ERP, gestion commerciale | — | — | décl. PD 1 | 2 : MK PD |  | moyen | C102 |
| 1644 | algodocs | Bureautique, notes, tableurs, bases | clé/jeton | — | décl. PD 2 | 2 : NG PD |  | moyen | C102 |
| 1645 | asin-data-api | Commerce en ligne, caisse, places de marché | clé/jeton | — | — | 2 : NG PD |  | moyen | C102 |
| 1646 | ayrshare | Réseaux sociaux, publicité | clé/jeton | — | — | 2 : NG PD |  | moyen | C102 |
| 1647 | beaconchain | Analytique, BI | clé/jeton | — | — | 2 : NG PD |  | moyen | C102 |
| 1648 | campayn | Marketing, e-mailing, SMS | clé/jeton | — | décl. PD 2 | 2 : NG PD |  | moyen | C103 |
| 1649 | cincopa | Messagerie, chat, visio | clé/jeton | — | décl. PD 2 | 2 : NG PD |  | moyen | C103 |
| 1650 | CommPeak | Messagerie, chat, visio | — | — | — | 2 : MK PD |  | moyen | C103 |
| 1651 | dailybot | Messagerie, chat, visio | clé/jeton | — | décl. PD 3 | 2 : NG PD |  | moyen | C103 |
| 1652 | Decision Journal | Bureautique, notes, tableurs, bases | — | — | décl. PD 1 | 2 : MK PD |  | moyen | C103 |
| 1653 | DocuMerge | Fichiers, documents, GED | clé/jeton | — | décl. AP 2, PD 2 | 2 : AP PD |  | moyen | C103 |
| 1654 | Fakturoid | Commerce en ligne, caisse, places de marché | — | — | décl. PD 3 | 2 : MK PD |  | moyen | C103 |
| 1655 | finnhub | Analytique, BI | clé/jeton | — | — | 2 : NG PD |  | moyen | C103 |
| 1656 | Flutterwave | Commerce en ligne, caisse, places de marché | — | — | décl. PD 3 | 2 : MK PD |  | moyen | C103 |
| 1657 | GPT-trainer | Messagerie, chat, visio | — | — | — | 2 : MK PD |  | moyen | C103 |
| 1658 | Habitica | Bureautique, notes, tableurs, bases | — | — | — | 2 : MK PD |  | moyen | C103 |
| 1659 | KiyOh | Support client | — | — | — | 2 : MK PD |  | moyen | C103 |
| 1660 | NewsMAN | Marketing, e-mailing, SMS | — | — | — | 2 : MK PD |  | moyen | C103 |
| 1661 | Néctar CRM | CRM, ventes, prospection | — | — | — | 2 : MK PD |  | moyen | C103 |
| 1662 | Omise | Commerce en ligne, caisse, places de marché | — | — | décl. PD 2 | 2 : MK PD |  | moyen | C103 |
| 1663 | PDF Munk | Fichiers, documents, GED | — | — | — | 2 : MK PD |  | moyen | C104 |
| 1664 | PHP Point of Sale | CRM, ventes, prospection | — | — | — | 2 : MK PD |  | moyen | C104 |
| 1665 | plain | Support client | clé/jeton | — | décl. PD 11 | 2 : NG PD |  | moyen | C104 |
| 1666 | Pointagram | Marketing, e-mailing, SMS | — | — | — | 2 : MK PD |  | moyen | C104 |
| 1667 | PolyDoc | Fichiers, documents, GED | personnalisée | — | — | 2 : AP PD |  | moyen | C104 |
| 1668 | Snipcart | Commerce en ligne, caisse, places de marché | — | — | — | 2 : MK PD |  | moyen | C104 |
| 1669 | Surveybot | Formulaires, sondages | — | — | décl. PD 1 | 2 : MK PD |  | moyen | C104 |
| 1670 | TMetric | Bureautique, notes, tableurs, bases | — | — | décl. PD 1 | 2 : MK PD |  | moyen | C104 |
| 1671 | Trint | Fichiers, documents, GED | — | — | décl. PD 3 | 2 : MK PD |  | moyen | C104 |
| 1672 | V7 Go | Fichiers, documents, GED | — | — | décl. PD 3 | 2 : MK PD |  | moyen | C104 |
| 1673 | wordpress-com | Sites web, CMS | OAuth2 | — | décl. PD 3 | 2 : NG PD |  | moyen | C104 |
| 1674 | Yelp | Marketing, e-mailing, SMS | — | — | — | 2 : MK PD |  | moyen | C104 |
| 1675 | adyntel | Marketing, e-mailing, SMS | clé/jeton | — | — | 2 : NG PD |  | moyen | C104 |
| 1676 | agility-cms | Sites web, CMS | clé/jeton | — | — | 2 : NG PD |  | moyen | C104 |
| 1677 | Beebole | Paie, RH, temps, recrutement | clé/jeton | — | — | 2 : AP PD |  | moyen | C104 |
| 1678 | builtwith | CRM, ventes, prospection | clé/jeton | — | — | 2 : NG PD |  | moyen | C105 |
| 1679 | chaser | Comptabilité, trésorerie, dépenses | Basic | — | — | 2 : NG PD |  | moyen | C105 |
| 1680 | Chatforma | Messagerie, chat, visio | — | — | décl. PD 1 | 2 : MK PD |  | moyen | C105 |
| 1681 | ChatPDF | Fichiers, documents, GED | — | — | — | 2 : MK PD |  | moyen | C105 |
| 1682 | countdown-api | Commerce en ligne, caisse, places de marché | clé/jeton | — | — | 2 : NG PD |  | moyen | C105 |
| 1683 | CrowdPower | Marketing, e-mailing, SMS | — | — | — | 2 : MK PD |  | moyen | C105 |
| 1684 | currencyscoop | Paiement, encaissement | clé/jeton | — | décl. PD 1 | 2 : NG PD |  | moyen | C105 |
| 1685 | desktime | Paie, RH, temps, recrutement | clé/jeton | — | — | 2 : NG PD |  | moyen | C105 |
| 1686 | discogs | Commerce en ligne, caisse, places de marché | OAuth1 / clé/jeton | — | décl. PD 2 | 2 : NG PD |  | moyen | C105 |
| 1687 | dock-certs | Identité, sécurité | clé/jeton | — | décl. PD 1 | 2 : NG PD |  | moyen | C105 |
| 1688 | Dynalist | Bureautique, notes, tableurs, bases | — | — | — | 2 : MK PD |  | moyen | C105 |
| 1689 | envoy | Bureautique, notes, tableurs, bases | OAuth2 | — | décl. PD 2 | 2 : NG PD |  | moyen | C105 |
| 1690 | fidel-api | Paiement, encaissement | clé/jeton | — | décl. PD 2 | 2 : NG PD |  | moyen | C105 |
| 1691 | GetProspect | CRM, ventes, prospection | — | — | décl. PD 2 | 2 : MK PD |  | moyen | C105 |
| 1692 | Interseller | Paie, RH, temps, recrutement | — | — | décl. PD 2 | 2 : MK PD |  | moyen | C105 |
| 1693 | Letterdrop | Marketing, e-mailing, SMS | — | — | décl. PD 2 | 2 : MK PD |  | moyen | C106 |
| 1694 | Loopify | Marketing, e-mailing, SMS | — | — | — | 2 : MK PD |  | moyen | C106 |
| 1695 | MonkeyLearn | Analytique, BI | — | — | — | 2 : MK PD |  | moyen | C106 |
| 1696 | namely | Paie, RH, temps, recrutement | OAuth2 / clé/jeton | — | décl. PD 2 | 2 : NG PD |  | moyen | C106 |
| 1697 | PDF-app.net | Fichiers, documents, GED | — | — | — | 2 : MK PD |  | moyen | C106 |
| 1698 | PersistIQ | Marketing, e-mailing, SMS | — | — | décl. PD 1 | 2 : MK PD |  | moyen | C106 |
| 1699 | polygon | Banque, agrégation bancaire | clé/jeton | — | décl. PD 3 | 2 : NG PD |  | moyen | C106 |
| 1700 | Poof | Commerce en ligne, caisse, places de marché | — | — | décl. PD 1 | 2 : MK PD |  | moyen | C106 |
| 1701 | Proofly | Marketing, e-mailing, SMS | — | — | décl. PD 1 | 2 : MK PD |  | moyen | C106 |
| 1702 | Proxycurl | CRM, ventes, prospection | clé/jeton | — | — | 2 : AP PD |  | moyen | C106 |
| 1703 | RepliQ | Marketing, e-mailing, SMS | — | — | — | 2 : MK PD |  | moyen | C106 |
| 1704 | sanity | Sites web, CMS | OAuth2 | — | décl. PD 1 | 2 : NG PD |  | moyen | C106 |
| 1705 | Shipcloud | ERP, gestion commerciale | — | — | décl. PD 1 | 2 : MK PD |  | moyen | C106 |
| 1706 | Shiphero | ERP, gestion commerciale | — | — | décl. PD 3 | 2 : MK PD |  | moyen | C106 |
| 1707 | spotlightr | Messagerie, chat, visio | clé/jeton | — | décl. PD 1 | 2 : NG PD |  | moyen | C106 |
| 1708 | Status Hero | Bureautique, notes, tableurs, bases | — | — | décl. PD 3 | 2 : MK PD |  | moyen | C107 |
| 1709 | TinyPNG | Marketing, e-mailing, SMS | — | — | — | 2 : MK PD |  | moyen | C107 |
| 1710 | tinyurl | Marketing, e-mailing, SMS | clé/jeton | — | décl. PD 1 | 2 : NG PD |  | moyen | C107 |
| 1711 | Unsplash | Fichiers, documents, GED | — | — | — | 2 : MK PD |  | moyen | C107 |
| 1712 | VivoMeetings | Messagerie, chat, visio | — | — | décl. PD 1 | 2 : MK PD |  | moyen | C107 |
| 1713 | Voluum | Marketing, e-mailing, SMS | — | — | décl. PD 2 | 2 : MK PD |  | moyen | C107 |
| 1714 | Workiom | Bureautique, notes, tableurs, bases | — | — | décl. PD 2 | 2 : MK PD |  | moyen | C107 |
| 1715 | xendit | Paiement, encaissement | Basic | — | décl. PD 1 | 2 : NG PD |  | moyen | C107 |
| 1716 | Z-API | Messagerie, chat, visio | — | — | — | 2 : MK PD |  | moyen | C107 |
| 1717 | Zamzar | Fichiers, documents, GED | — | — | décl. PD 3 | 2 : MK PD |  | moyen | C107 |
| 1718 | Zenventory | ERP, gestion commerciale | — | — | décl. PD 3 | 2 : MK PD |  | moyen | C107 |
| 1719 | Flowlu | CRM, ventes, prospection | personnalisée | — | décl. AP 4 | 2 : AP MK |  | moyen | C107 |
| 1720 | Reoon Email Verifier | Messagerie, chat, visio | clé/jeton | — | — | 2 : AP MK |  | moyen | C107 |
| 1721 | btcpay-server | Paiement, encaissement | clé/jeton | — | — | 2 : NG PD |  | moyen | C107 |
| 1722 | callerapi | Messagerie, chat, visio | clé/jeton | — | — | 2 : NG PD |  | moyen | C107 |
| 1723 | ChatBot | Messagerie, chat, visio | — | — | décl. PD 1 | 2 : MK PD |  | moyen | C108 |
| 1724 | Coinbase | Commerce en ligne, caisse, places de marché | — | — | décl. PD 1 | 2 : MK PD |  | moyen | C108 |
| 1725 | daffy | Paiement, encaissement | OAuth2 | — | décl. PD 1 | 2 : NG PD |  | moyen | C108 |
| 1726 | docmosis | Bureautique, notes, tableurs, bases | clé/jeton | — | — | 2 : NG PD |  | moyen | C108 |
| 1727 | docsumo | Bureautique, notes, tableurs, bases | clé/jeton | — | décl. PD 1 | 2 : NG PD |  | moyen | C108 |
| 1728 | docupost | Messagerie, chat, visio | clé/jeton | — | — | 2 : NG PD |  | moyen | C108 |
| 1729 | dynapictures | Marketing, e-mailing, SMS | clé/jeton | — | décl. PD 1 | 2 : NG PD |  | moyen | C108 |
| 1730 | Expedy | Fichiers, documents, GED | — | — | — | 2 : MK PD |  | moyen | C108 |
| 1731 | faktoora | Facturation, devis, facturation électronique | clé/jeton | — | — | 2 : NG PD |  | moyen | C108 |
| 1732 | feedbin | Bureautique, notes, tableurs, bases | Basic | — | décl. PD 3 | 2 : NG PD |  | moyen | C108 |
| 1733 | flexisign | Juridique | clé/jeton | — | — | 2 : NG PD |  | moyen | C108 |
| 1734 | Foursquare | Voyage, mobilité | — | — | décl. PD 2 | 2 : MK PD |  | moyen | C108 |
| 1735 | IFTTT | ERP, gestion commerciale | — | — | — | 2 : MK PD |  | moyen | C108 |
| 1736 | Joomla | Sites web, CMS | — | — | — | 2 : MK PD |  | moyen | C108 |
| 1737 | JW Player | Marketing, e-mailing, SMS | — | — | décl. PD 1 | 2 : MK PD |  | moyen | C108 |
| 1738 | kwtSMS | Messagerie, chat, visio | — | — | — | 2 : MK PD |  | moyen | C109 |
| 1739 | Pdfless | Fichiers, documents, GED | — | — | — | 2 : MK PD |  | moyen | C109 |
| 1740 | Pdforge | Fichiers, documents, GED | — | — | — | 2 : MK PD |  | moyen | C109 |
| 1741 | PingBell | Analytique, BI | — | — | — | 2 : MK PD |  | moyen | C109 |
| 1742 | QuestionPro | Formulaires, sondages | — | — | décl. PD 1 | 2 : MK PD |  | moyen | C109 |
| 1743 | sendspark | Messagerie, chat, visio | Basic | — | — | 2 : NG PD |  | moyen | C109 |
| 1744 | siteleaf | Sites web, CMS | Basic | — | décl. PD 4 | 2 : NG PD |  | moyen | C109 |
| 1745 | Snappy | Marketing, e-mailing, SMS | — | — | décl. PD 4 | 2 : MK PD |  | moyen | C109 |
| 1746 | SnatchBot | Messagerie, chat, visio | — | — | décl. PD 1 | 2 : MK PD |  | moyen | C109 |
| 1747 | SupportBee | Support client | — | — | décl. PD 4 | 2 : MK PD |  | moyen | C109 |
| 1748 | TemplateFox | Fichiers, documents, GED | — | — | — | 2 : MK PD |  | moyen | C109 |
| 1749 | theMarketer | Marketing, e-mailing, SMS | — | — | — | 2 : MK PD |  | moyen | C109 |
| 1750 | autobound | Marketing, e-mailing, SMS | clé/jeton | — | — | 2 : NG PD |  | moyen | C109 |
| 1751 | Brosix | Messagerie, chat, visio | — | — | — | 2 : MK PD |  | moyen | C109 |
| 1752 | byteforms | Formulaires, sondages | clé/jeton | — | décl. PD 1 | 2 : NG PD |  | moyen | C109 |
| 1753 | Cliniko | CRM, ventes, prospection | — | — | décl. PD 3 | 2 : MK PD |  | moyen | C110 |
| 1754 | Cyfe | Analytique, BI | — | — | — | 2 : MK PD |  | moyen | C110 |
| 1755 | Delighted | Support client | — | — | — | 2 : MK PD |  | moyen | C110 |
| 1756 | DitLead | Marketing, e-mailing, SMS | — | — | décl. PD 1 | 2 : MK PD |  | moyen | C110 |
| 1757 | Drimify | Marketing, e-mailing, SMS | — | — | décl. PD 1 | 2 : MK PD |  | moyen | C110 |
| 1758 | eventee | Bureautique, notes, tableurs, bases | clé/jeton | — | décl. PD 2 | 2 : NG PD |  | moyen | C110 |
| 1759 | fillout | Formulaires, sondages | OAuth2 / clé/jeton | — | décl. PD 1 ; webhooks (NG) | 2 : NG PD |  | moyen | C110 |
| 1760 | finmei | Facturation, devis, facturation électronique | clé/jeton | — | — | 2 : NG PD |  | moyen | C110 |
| 1761 | firefish | CRM, ventes, prospection | OAuth2 client_credentials | — | décl. PD 2 | 2 : NG PD |  | moyen | C110 |
| 1762 | GrowSurf | Marketing, e-mailing, SMS | — | — | décl. PD 3 | 2 : MK PD |  | moyen | C110 |
| 1763 | HTML 2 PDF | Fichiers, documents, GED | — | — | — | 2 : MK PD |  | moyen | C110 |
| 1764 | ImgBB | Fichiers, documents, GED | — | — | — | 2 : MK PD |  | moyen | C110 |
| 1765 | IP2WHOIS | Analytique, BI | — | — | — | 2 : MK PD |  | moyen | C110 |
| 1766 | listclean | Marketing, e-mailing, SMS | clé/jeton | — | — | 2 : NG PD |  | moyen | C110 |
| 1767 | Melo | Analytique, BI | — | — | décl. PD 1 | 2 : MK PD |  | moyen | C110 |
| 1768 | Notiff | Messagerie, chat, visio | — | — | — | 2 : MK PD |  | moyen | C111 |
| 1769 | Pdfcrowd | Fichiers, documents, GED | Basic | — | — | 2 : AP PD |  | moyen | C111 |
| 1770 | Product Hunt | Marketing, e-mailing, SMS | — | — | décl. PD 3 | 2 : MK PD |  | moyen | C111 |
| 1771 | Screenshotbase | Fichiers, documents, GED | — | — | — | 2 : MK PD |  | moyen | C111 |
| 1772 | Sessions | Bureautique, notes, tableurs, bases | — | — | décl. PD 2 | 2 : MK PD |  | moyen | C111 |
| 1773 | Shoprocket | Commerce en ligne, caisse, places de marché | — | — | décl. PD 3 | 2 : MK PD |  | moyen | C111 |
| 1774 | statuscake | Analytique, BI | clé/jeton | — | décl. PD 2 | 2 : NG PD |  | moyen | C111 |
| 1775 | TopMessage | Messagerie, chat, visio | — | — | — | 2 : MK PD |  | moyen | C111 |
| 1776 | VIES API | Analytique, BI | — | — | — | 2 : MK PD |  | moyen | C111 |
| 1777 | WeSupply | ERP, gestion commerciale | — | — | — | 2 : MK PD |  | moyen | C111 |
| 1778 | 8x8 | Messagerie, chat, visio | OAuth2 client_credentials | — | — | 2 : MK NG |  | moyen | C111 |
| 1779 | Adobe Commerce | Commerce en ligne, caisse, places de marché | clé/jeton | — | — | 2 : MK NG |  | moyen | C111 |
| 1780 | adp | Paie, RH, temps, recrutement | OAuth2 client_credentials | — | — | 2 : NG PD |  | moyen | C111 |
| 1781 | ADP Workforce Now | Paie, RH, temps, recrutement | — | — | — | 2 : MK NG |  | moyen | C111 |
| 1782 | adtraction | Marketing, e-mailing, SMS | clé/jeton | — | — | 2 : NG PD |  | moyen | C111 |
| 1783 | aeroleads | CRM, ventes, prospection | clé/jeton | — | — | 2 : NG PD |  | moyen | C112 |
| 1784 | AI Chatbot Hub | Messagerie, chat, visio | — | — | — | 2 : MK PD |  | moyen | C112 |
| 1785 | aimtell | Messagerie, chat, visio | clé/jeton | — | — | 2 : NG PD |  | moyen | C112 |
| 1786 | AITable | Bureautique, notes, tableurs, bases | personnalisée | — | décl. AP 1 | 2 : AP MK |  | moyen | C112 |
| 1787 | Alai | Fichiers, documents, GED | personnalisée | — | — | 2 : AP MK |  | moyen | C112 |
| 1788 | ambee | Analytique, BI | clé/jeton | — | — | 2 : NG PD |  | moyen | C112 |
| 1789 | api2pdf | Bureautique, notes, tableurs, bases | clé/jeton | [APIs.guru : api2pdf.com](https://api.apis.guru/v2/specs/api2pdf.com/1.0.0/openapi.json) | — | 2 : NG PD |  | moyen | C112 |
| 1790 | Arpoone | Messagerie, chat, visio | — | — | — | 2 : MK PD |  | moyen | C112 |
| 1791 | Aspire | CRM, ventes, prospection | deux étapes | — | — | 2 : MK NG |  | moyen | C112 |
| 1792 | ASPSMS | Messagerie, chat, visio | — | — | — | 2 : MK PD |  | moyen | C112 |
| 1793 | Auth0 | Identité, sécurité | OAuth2 / OAuth2 client_credentials | — | — | 2 : MK NG |  | moyen | C112 |
| 1794 | Automizy | Marketing, e-mailing, SMS | — | — | — | 2 : MK PD |  | moyen | C112 |
| 1795 | Axiom | Analytique, BI | clé/jeton | — | — | 2 : MK NG |  | moyen | C112 |
| 1796 | benzinga | Analytique, BI | clé/jeton | — | — | 2 : NG PD |  | moyen | C112 |
| 1797 | Binance | Commerce en ligne, caisse, places de marché | — | — | — | 2 : AP MK |  | moyen | C112 |
| 1798 | Blackbaud | CRM, ventes, prospection | Basic / OAuth2 | — | — | 2 : AP NG |  | moyen | C113 |
| 1799 | Bling | CRM, ventes, prospection | OAuth2 | — | — | 2 : MK NG |  | moyen | C113 |
| 1800 | BoondManager | ERP, gestion commerciale | OAuth2 | — | — | 2 : MK NG |  | moyen | C113 |
| 1801 | Breathe HR | Paie, RH, temps, recrutement | clé/jeton | — | — | 2 : MK NG |  | moyen | C113 |
| 1802 | builder-io | Sites web, CMS | clé/jeton | — | — | 2 : NG PD |  | moyen | C113 |
| 1803 | Bullhorn API | Paie, RH, temps, recrutement | OAuth2 | — | — | 2 : MK NG |  | moyen | C113 |
| 1804 | cabinpanda | Formulaires, sondages | clé/jeton | — | — | 2 : NG PD |  | moyen | C113 |
| 1805 | CallHippo | Messagerie, chat, visio | — | — | — | 2 : MK PD |  | moyen | C113 |
| 1806 | castingwords | Bureautique, notes, tableurs, bases | clé/jeton | — | — | 2 : NG PD |  | moyen | C113 |
| 1807 | Charlie HR | Paie, RH, temps, recrutement | Basic | — | — | 2 : MK NG |  | moyen | C113 |
| 1808 | ChatNode | Messagerie, chat, visio | clé/jeton | — | — | 2 : AP MK |  | moyen | C113 |
| 1809 | Cin7 Core | Commerce en ligne, caisse, places de marché | clé/jeton | — | — | 2 : MK NG |  | moyen | C113 |
| 1810 | CommerceHQ | Commerce en ligne, caisse, places de marché | — | — | — | 2 : MK PD |  | moyen | C113 |
| 1811 | contentdrips | Marketing, e-mailing, SMS | clé/jeton | — | — | 2 : NG PD |  | moyen | C113 |
| 1812 | conversion-tools | Bureautique, notes, tableurs, bases | clé/jeton | — | — | 2 : NG PD |  | moyen | C113 |
| 1813 | Copicake | Fichiers, documents, GED | — | — | — | 2 : MK PD |  | moyen | C114 |
| 1814 | Coupa | Comptabilité, trésorerie, dépenses | personnalisée | — | décl. AP 1 | 2 : AP MK |  | moyen | C114 |
| 1815 | crustdata | CRM, ventes, prospection | OAuth2 / clé/jeton | — | — | 2 : NG PD |  | moyen | C114 |
| 1816 | D4Sign | Fichiers, documents, GED | — | — | — | 2 : MK PD |  | moyen | C114 |
| 1817 | daily | Messagerie, chat, visio | clé/jeton | — | — | 2 : NG PD |  | moyen | C114 |
| 1818 | Daktela | Messagerie, chat, visio | — | — | — | 2 : MK PD |  | moyen | C114 |
| 1819 | datascope | Bureautique, notes, tableurs, bases | clé/jeton | — | — | 2 : NG PD |  | moyen | C114 |
| 1820 | Dayforce | Paie, RH, temps, recrutement | deux étapes | — | — | 2 : MK NG |  | moyen | C114 |
| 1821 | Deftform | Formulaires, sondages | clé/jeton | — | décl. AP 1 | 2 : AP MK |  | moyen | C114 |
| 1822 | Demodesk | Messagerie, chat, visio | clé/jeton | — | — | 2 : MK NG |  | moyen | C114 |
| 1823 | DigitalPilot | Marketing, e-mailing, SMS | clé/jeton | — | décl. AP 2 | 2 : AP MK |  | moyen | C114 |
| 1824 | docraptor | Bureautique, notes, tableurs, bases | Basic | — | — | 2 : NG PD |  | moyen | C114 |
| 1825 | DocsGenFlow | Fichiers, documents, GED | — | — | — | 2 : MK PD |  | moyen | C114 |
| 1826 | DocuWare | Fichiers, documents, GED | deux étapes | — | — | 2 : MK NG |  | moyen | C114 |
| 1827 | Dokan | Sites web, CMS | — | — | — | 2 : MK PD |  | moyen | C114 |
| 1828 | domo | Bureautique, notes, tableurs, bases | OAuth2 client_credentials | — | — | 2 : NG PD |  | moyen | C115 |
| 1829 | draftable | Bureautique, notes, tableurs, bases | clé/jeton | — | — | 2 : NG PD |  | moyen | C115 |
| 1830 | Dribbble | Marketing, e-mailing, SMS | — | — | décl. PD 1 | 2 : MK PD |  | moyen | C115 |
| 1831 | dripcel | Messagerie, chat, visio | clé/jeton | — | — | 2 : NG PD |  | moyen | C115 |
| 1832 | Dynamic Mockups | Marketing, e-mailing, SMS | clé/jeton | — | — | 2 : MK NG |  | moyen | C115 |
| 1833 | dynatrace-api | Analytique, BI | OAuth2 client_credentials / clé/jeton | — | — | 2 : NG PD |  | moyen | C115 |
| 1834 | eagle-doc | Bureautique, notes, tableurs, bases | clé/jeton | — | — | 2 : NG PD |  | moyen | C115 |
| 1835 | Emailchaser | Marketing, e-mailing, SMS | — | — | — | 2 : MK PD |  | moyen | C115 |
| 1836 | Emarsys | Analytique, BI | OAuth2 client_credentials | — | — | 2 : MK NG |  | moyen | C115 |
| 1837 | Employment Hero | Paie, RH, temps, recrutement | OAuth2 | — | — | 2 : MK NG |  | moyen | C115 |
| 1838 | EngageBay | CRM, ventes, prospection | — | — | — | 2 : MK PD |  | moyen | C115 |
| 1839 | Etsy | Commerce en ligne, caisse, places de marché | OAuth2 | — | — | 2 : MK NG |  | moyen | C115 |
| 1840 | EverWebinar | Marketing, e-mailing, SMS | — | — | — | 2 : MK PD |  | moyen | C115 |
| 1841 | eWay-CRM | CRM, ventes, prospection | OAuth2 | — | — | 2 : MK NG |  | moyen | C115 |
| 1842 | Extensiv | Commerce en ligne, caisse, places de marché | Basic | — | — | 2 : MK NG |  | moyen | C115 |
| 1843 | fashn | Bureautique, notes, tableurs, bases | clé/jeton | — | — | 2 : NG PD |  | moyen | C116 |
| 1844 | FeedHive | Marketing, e-mailing, SMS | clé/jeton | — | décl. AP 2 | 2 : AP MK |  | moyen | C116 |
| 1845 | financial-modeling-prep | Analytique, BI | clé/jeton | — | — | 2 : NG PD |  | moyen | C116 |
| 1846 | finlight | Analytique, BI | clé/jeton | — | — | 2 : MK NG |  | moyen | C116 |
| 1847 | fivetran | Analytique, BI | Basic | — | — | 2 : NG PD |  | moyen | C116 |
| 1848 | flotiq | Sites web, CMS | clé/jeton | — | — | 2 : NG PD |  | moyen | C116 |
| 1849 | FLOWii | ERP, gestion commerciale | — | — | — | 2 : MK PD |  | moyen | C116 |
| 1850 | fluxguard | Analytique, BI | clé/jeton | — | décl. PD 1 | 2 : NG PD |  | moyen | C116 |
| 1851 | Form.taxi | Formulaires, sondages | — | — | décl. PD 1 | 2 : MK PD |  | moyen | C116 |
| 1852 | FormCan | Formulaires, sondages | — | — | — | 2 : MK PD |  | moyen | C116 |
| 1853 | Formspree | Formulaires, sondages | — | — | — | 2 : MK PD |  | moyen | C116 |
| 1854 | Freepik | Fichiers, documents, GED | clé/jeton | — | — | 2 : MK NG |  | moyen | C116 |
| 1855 | Freshteam | Paie, RH, temps, recrutement | clé/jeton | — | — | 2 : MK NG |  | moyen | C116 |
| 1856 | Global Exchange Rates | Commerce en ligne, caisse, places de marché | — | — | — | 2 : MK PD |  | moyen | C116 |
| 1857 | hailey-hr | Paie, RH, temps, recrutement | clé/jeton | — | — | 2 : NG PD |  | moyen | C116 |
| 1858 | Halo PSA | Support client | OAuth2 client_credentials / clé/jeton | — | — ; webhooks (NG) | 2 : N8 NG |  | moyen | C117 |
| 1859 | Happyfox Chat | Messagerie, chat, visio | — | — | — | 2 : MK PD |  | moyen | C117 |
| 1860 | Hiveage | CRM, ventes, prospection | — | — | — | 2 : MK PD |  | moyen | C117 |
| 1861 | honeyhive | Analytique, BI | clé/jeton | — | — | 2 : NG PD |  | moyen | C117 |
| 1862 | imgix | Fichiers, documents, GED | clé/jeton | — | — | 2 : NG PD |  | moyen | C117 |
| 1863 | Imgur | Fichiers, documents, GED | — | — | — | 2 : MK PD |  | moyen | C117 |
| 1864 | Invoicing.plus | Commerce en ligne, caisse, places de marché | — | — | — | 2 : MK PD |  | moyen | C117 |
| 1865 | iplocate | Analytique, BI | clé/jeton | — | — | 2 : NG PD |  | moyen | C117 |
| 1866 | JobVite | Paie, RH, temps, recrutement | clé/jeton | — | — | 2 : MK NG |  | moyen | C117 |
| 1867 | Kissflow | Bureautique, notes, tableurs, bases | personnalisée | — | — | 2 : AP MK |  | moyen | C117 |
| 1868 | knocommerce | Commerce en ligne, caisse, places de marché | OAuth2 client_credentials | — | décl. PD 1 | 2 : NG PD |  | moyen | C117 |
| 1869 | Kraken.io | Fichiers, documents, GED | — | — | — | 2 : MK PD |  | moyen | C117 |
| 1870 | Line | Messagerie, chat, visio | OAuth2 / clé/jeton | — | — | 2 : MK N8 |  | moyen | C117 |
| 1871 | LionDesk | CRM, ventes, prospection | — | — | — | 2 : MK PD |  | moyen | C117 |
| 1872 | loyaltylion | Commerce en ligne, caisse, places de marché | OAuth2 | — | — | 2 : NG PD |  | moyen | C117 |
| 1873 | lucid | Bureautique, notes, tableurs, bases | clé/jeton | — | — | 2 : NG PD |  | moyen | C118 |
| 1874 | Magileads | Marketing, e-mailing, SMS | — | — | — | 2 : MK PD |  | moyen | C118 |
| 1875 | Mailrelay | Marketing, e-mailing, SMS | — | — | — | 2 : MK PD |  | moyen | C118 |
| 1876 | Maxio | Paiement, encaissement | Basic | — | — | 2 : MK NG |  | moyen | C118 |
| 1877 | Medium | Sites web, CMS | OAuth2 / clé/jeton | — | — | 2 : MK N8 |  | moyen | C118 |
| 1878 | Meetgeek | Messagerie, chat, visio | clé/jeton | — | décl. AP 1 | 2 : AP PD |  | moyen | C118 |
| 1879 | mezmo | Analytique, BI | clé/jeton | — | — | 2 : NG PD |  | moyen | C118 |
| 1880 | minerstat | Analytique, BI | clé/jeton | — | — | 2 : NG PD |  | moyen | C118 |
| 1881 | Moon Invoice | Commerce en ligne, caisse, places de marché | personnalisée | — | — | 2 : AP MK |  | moyen | C118 |
| 1882 | Mumara | Marketing, e-mailing, SMS | — | — | — | 2 : MK PD |  | moyen | C118 |
| 1883 | Nuelink | Fichiers, documents, GED | clé/jeton / personnalisée | — | décl. AP 1 | 2 : AP MK |  | moyen | C118 |
| 1884 | Nvoip | Messagerie, chat, visio | — | — | — | 2 : MK PD |  | moyen | C118 |
| 1885 | Ocean.io | CRM, ventes, prospection | clé/jeton | — | — | 2 : MK NG |  | moyen | C118 |
| 1886 | Open Weather Map | Voyage, mobilité | clé/jeton | — | — | 2 : MK N8 |  | moyen | C118 |
| 1887 | Oracle Fusion Cloud ERP | Comptabilité, trésorerie, dépenses | personnalisée | — | — | 2 : AP MK |  | moyen | C118 |
| 1888 | ory | Identité, sécurité | OAuth2 client_credentials | — | — | 2 : NG PD |  | moyen | C119 |
| 1889 | Oyster | Paie, RH, temps, recrutement | — | — | décl. PD 3 | 2 : MK PD |  | moyen | C119 |
| 1890 | Parser Expert | Fichiers, documents, GED | clé/jeton | — | — | 2 : AP PD |  | moyen | C119 |
| 1891 | Pastebin | Fichiers, documents, GED | personnalisée | — | — | 2 : AP MK |  | moyen | C119 |
| 1892 | Paychex | Paie, RH, temps, recrutement | OAuth2 client_credentials | — | — | 2 : MK NG |  | moyen | C119 |
| 1893 | Paycor | Paie, RH, temps, recrutement | OAuth2 | — | — | 2 : MK NG |  | moyen | C119 |
| 1894 | perigon | Analytique, BI | clé/jeton | — | — | 2 : NG PD |  | moyen | C119 |
| 1895 | Pigment | Analytique, BI | clé/jeton | — | — | 2 : MK NG |  | moyen | C119 |
| 1896 | pinata | Fichiers, documents, GED | clé/jeton | — | — | 2 : NG PD |  | moyen | C119 |
| 1897 | pingone | Identité, sécurité | OAuth2 / OAuth2 client_credentials | — | — | 2 : NG PD |  | moyen | C119 |
| 1898 | Pipeliner CRM | CRM, ventes, prospection | — | — | — | 2 : MK PD |  | moyen | C119 |
| 1899 | Planday | Paie, RH, temps, recrutement | — | — | — | 2 : MK PD |  | moyen | C119 |
| 1900 | Platformly | Marketing, e-mailing, SMS | — | — | — | 2 : MK PD |  | moyen | C119 |
| 1901 | Pocket | Bureautique, notes, tableurs, bases | clé/jeton | — | — | 2 : MK NG |  | moyen | C119 |
| 1902 | ProxiedMail | Messagerie, chat, visio | — | — | — | 2 : MK PD |  | moyen | C119 |
| 1903 | PushEngage | Messagerie, chat, visio | — | — | — | 2 : MK PD |  | moyen | C120 |
| 1904 | RD Station CRM | Marketing, e-mailing, SMS | — | — | — | 2 : MK PD |  | moyen | C120 |
| 1905 | RelationCity | Marketing, e-mailing, SMS | — | — | — | 2 : MK PD |  | moyen | C120 |
| 1906 | Reportei | Analytique, BI | — | — | — | 2 : MK PD |  | moyen | C120 |
| 1907 | Ringg AI | Messagerie, chat, visio | — | — | — | 2 : MK PD |  | moyen | C120 |
| 1908 | Robocorp | ERP, gestion commerciale | — | — | — | 2 : MK PD |  | moyen | C120 |
| 1909 | Roller | Commerce en ligne, caisse, places de marché | OAuth2 client_credentials | — | — | 2 : MK NG |  | moyen | C120 |
| 1910 | SalesBlink | Marketing, e-mailing, SMS | — | — | — | 2 : MK PD |  | moyen | C120 |
| 1911 | SAP Ariba | Commerce en ligne, caisse, places de marché | OAuth2 client_credentials / personnalisée | — | — | 2 : AP NG |  | moyen | C120 |
| 1912 | sap-s-4hana-cloud | ERP, gestion commerciale | Basic / OAuth2 client_credentials | — | — | 2 : NG PD |  | moyen | C120 |
| 1913 | Savvy Folders | Formulaires, sondages | — | — | — | 2 : MK PD |  | moyen | C120 |
| 1914 | Seamless AI | CRM, ventes, prospection | clé/jeton | — | — | 2 : MK NG |  | moyen | C120 |
| 1915 | SeekTable | Analytique, BI | clé/jeton | — | décl. AP 2 | 2 : AP MK |  | moyen | C120 |
| 1916 | SEEN | Fichiers, documents, GED | — | — | — | 2 : MK PD |  | moyen | C120 |
| 1917 | Sendle | Voyage, mobilité | — | — | — | 2 : MK PD |  | moyen | C120 |
| 1918 | Sendr | Marketing, e-mailing, SMS | clé/jeton | — | décl. AP 4 | 2 : AP MK |  | moyen | C121 |
| 1919 | ShipBob | Commerce en ligne, caisse, places de marché | clé/jeton | — | — | 2 : MK NG |  | moyen | C121 |
| 1920 | ShortPen | Marketing, e-mailing, SMS | — | — | — | 2 : MK PD |  | moyen | C121 |
| 1921 | Simvoly | Sites web, CMS | — | — | — | 2 : MK PD |  | moyen | C121 |
| 1922 | SlideSpeak | Fichiers, documents, GED | clé/jeton | — | décl. AP 1 | 2 : AP MK |  | moyen | C121 |
| 1923 | Smart Lead AI | Messagerie, chat, visio | clé/jeton | — | — | 2 : MK NG |  | moyen | C121 |
| 1924 | SmartLead | CRM, ventes, prospection | clé/jeton | — | décl. AP 1 | 2 : AP PD |  | moyen | C121 |
| 1925 | SmartRecruiters | Paie, RH, temps, recrutement | clé/jeton | — | — | 2 : MK NG |  | moyen | C121 |
| 1926 | Sonar | Support client | — | — | — | 2 : MK PD |  | moyen | C121 |
| 1927 | Stay AI | Commerce en ligne, caisse, places de marché | clé/jeton | — | — | 2 : MK NG |  | moyen | C121 |
| 1928 | StealthGPT | Fichiers, documents, GED | — | — | — | 2 : MK PD |  | moyen | C121 |
| 1929 | StoreLeads | Commerce en ligne, caisse, places de marché | clé/jeton | — | — | 2 : MK NG |  | moyen | C121 |
| 1930 | SugarCRM | CRM, ventes, prospection | — | — | — | 2 : MK PD |  | moyen | C121 |
| 1931 | Superhuman | Messagerie, chat, visio | OAuth2 | — | — | 2 : MK NG |  | moyen | C121 |
| 1932 | SurveyTale | Formulaires, sondages | clé/jeton | — | décl. AP 3 | 2 : AP MK |  | moyen | C121 |
| 1933 | swiDOC | Fichiers, documents, GED | — | — | — | 2 : MK PD |  | moyen | C122 |
| 1934 | Tarvent | Formulaires, sondages | personnalisée | — | décl. AP 17 | 2 : AP MK |  | moyen | C122 |
| 1935 | Teamleader | CRM, ventes, prospection | OAuth2 | — | décl. AP 5 | 2 : AP MK |  | moyen | C122 |
| 1936 | TeamViewer | Support client | OAuth2 | — | — | 2 : MK NG |  | moyen | C122 |
| 1937 | TeamWave | CRM, ventes, prospection | — | — | — | 2 : MK PD |  | moyen | C122 |
| 1938 | textrazor | Analytique, BI | clé/jeton | — | — | 2 : NG PD |  | moyen | C122 |
| 1939 | Tilda | Sites web, CMS | — | — | — | 2 : MK PD |  | moyen | C122 |
| 1940 | Time Doctor | Bureautique, notes, tableurs, bases | — | — | — | 2 : MK PD |  | moyen | C122 |
| 1941 | Toast | Commerce en ligne, caisse, places de marché | deux étapes | — | — | 2 : MK NG |  | moyen | C122 |
| 1942 | Trackabi | Paie, RH, temps, recrutement | — | — | — | 2 : MK PD |  | moyen | C122 |
| 1943 | Trakstar Hire | Paie, RH, temps, recrutement | Basic | — | — | 2 : MK NG |  | moyen | C122 |
| 1944 | Tripletex | Comptabilité, trésorerie, dépenses | deux étapes | — | — | 2 : MK NG |  | moyen | C122 |
| 1945 | TSheets | Paie, RH, temps, recrutement | OAuth2 | — | — | 2 : MK NG |  | moyen | C122 |
| 1946 | Tuesday | Paie, RH, temps, recrutement | — | — | — | 2 : MK PD |  | moyen | C122 |
| 1947 | Turtlink | Marketing, e-mailing, SMS | — | — | — | 2 : MK PD |  | moyen | C122 |
| 1948 | Twin Web Agent | Messagerie, chat, visio | clé/jeton | — | — | 2 : AP MK |  | moyen | C123 |
| 1949 | UiPath | ERP, gestion commerciale | — | — | — | 2 : MK PD |  | moyen | C123 |
| 1950 | Unipile | CRM, ventes, prospection | clé/jeton | — | — | 2 : MK NG |  | moyen | C123 |
| 1951 | Vend | ERP, gestion commerciale | — | — | décl. PD 1 | 2 : MK PD |  | moyen | C123 |
| 1952 | Webex | Messagerie, chat, visio | OAuth2 | — | — | 2 : MK NG |  | moyen | C123 |
| 1953 | Weekdone | Paie, RH, temps, recrutement | OAuth2 | — | décl. AP 2 | 2 : AP MK |  | moyen | C123 |
| 1954 | Woodpecker | CRM, ventes, prospection | clé/jeton | — | décl. AP 20 | 2 : AP MK |  | moyen | C123 |
| 1955 | Workstack | Bureautique, notes, tableurs, bases | — | — | — | 2 : MK PD |  | moyen | C123 |
| 1956 | Writesonic | Fichiers, documents, GED | clé/jeton | — | — | 2 : AP PD |  | moyen | C123 |
| 1957 | Yodiz | Bureautique, notes, tableurs, bases | — | — | — | 2 : MK PD |  | moyen | C123 |
| 1958 | yotpo | Commerce en ligne, caisse, places de marché | deux étapes | — | — | 2 : NG PD |  | moyen | C123 |
| 1959 | Zagomail | Marketing, e-mailing, SMS | — | — | — | 2 : MK PD |  | moyen | C123 |
| 1960 | Zapier | ERP, gestion commerciale | OAuth2 / clé/jeton | [APIs.guru : zapier.com:nla](https://api.apis.guru/v2/specs/zapier.com/nla/1.0.0/openapi.json) | — | 2 : MK NG |  | moyen | C123 |
| 1961 | Spotify | Autre | OAuth2 / OAuth2 client_credentials | [APIs.guru : spotify.com](https://api.apis.guru/v2/specs/spotify.com/1.0.0/openapi.json) | décl. AP 4, PD 4 | 6 : AP MK N8 NG PD ZP | 333 | faible | C123 |
| 1962 | Reddit | Réseaux sociaux, publicité | OAuth2 | — | décl. PD 7 | 6 : AP MK N8 NG PD ZP | 1853 | faible | C123 |
| 1963 | Twitch | Réseaux sociaux, publicité | OAuth2 | — | décl. AP 1, PD 8 | 5 : AP MK NG PD ZP | 348 | faible | C124 |
| 1964 | tl;dv | IA | clé/jeton | — | décl. AP 2 | 4 : AP MK NG ZP | 160 | faible | C124 |
| 1965 | Kintone | Développement, hébergement, supervision | OAuth2 / clé/jeton | — | décl. PD 1 | 4 : MK NG PD ZP | 364 | faible | C124 |
| 1966 | Adalo | Développement, hébergement, supervision | clé/jeton | — | décl. PD 1 | 4 : MK N8 PD ZP | 401 | faible | C124 |
| 1967 | Perplexity | Développement, hébergement, supervision | clé/jeton | — | — | 4 : N8 NG PD ZP | 449 | faible | C124 |
| 1968 | Certifier | Formation, éducation | clé/jeton | — | — | 4 : MK NG PD ZP | 466 | faible | C124 |
| 1969 | TalentLMS | Formation, éducation | clé/jeton | — | — | 4 : MK NG PD ZP | 474 | faible | C124 |
| 1970 | Fellow | IA | clé/jeton | — | — | 4 : MK NG PD ZP | 500 | faible | C124 |
| 1971 | Glide | Développement, hébergement, supervision | clé/jeton | — | — | 4 : AP MK PD ZP | 603 | faible | C124 |
| 1972 | PrintNode | Objets connectés | Basic | — | décl. PD 1 | 4 : MK NG PD ZP | 684 | faible | C124 |
| 1973 | Chatbase | IA | clé/jeton | — | — | 4 : AP MK PD ZP | 850 | faible | C124 |
| 1974 | Avoma | IA | clé/jeton | — | décl. AP 4 | 4 : AP MK NG ZP | 1077 | faible | C124 |
| 1975 | Dust | IA | personnalisée | — | — | 4 : AP MK PD ZP | 1281 | faible | C124 |
| 1976 | ScreenshotOne | Développement, hébergement, supervision | clé/jeton | — | — | 4 : MK NG PD ZP | 1366 | faible | C124 |
| 1977 | Browserless | Développement, hébergement, supervision | clé/jeton / personnalisée | — | — | 4 : AP NG PD ZP | 1879 | faible | C124 |
| 1978 | Cursor | Développement, hébergement, supervision | clé/jeton | — | décl. AP 5 | 4 : AP NG PD ZP | 2377 | faible | C125 |
| 1979 | Jenkins | Développement, hébergement, supervision | clé/jeton | — | décl. PD 1 | 4 : MK N8 PD ZP | 2165 | faible | C125 |
| 1980 | ZenRows | Développement, hébergement, supervision | clé/jeton | — | — | 4 : MK NG PD ZP | 2266 | faible | C125 |
| 1981 | AirOps | IA | clé/jeton | — | — | 4 : AP MK PD ZP | 2396 | faible | C125 |
| 1982 | Pinecone | IA | personnalisée | [APIs.guru : pinecone.io](https://api.apis.guru/v2/specs/pinecone.io/20230401.1/openapi.json) | — | 4 : AP MK PD ZP | 2617 | faible | C125 |
| 1983 | MindStudio | Développement, hébergement, supervision | clé/jeton | — | — | 4 : AP MK PD ZP | 2670 | faible | C125 |
| 1984 | WebScraping.AI | IA | clé/jeton | [APIs.guru : webscraping.ai](https://api.apis.guru/v2/specs/webscraping.ai/2.0.7/openapi.json) | — | 4 : AP NG PD ZP | 2993 | faible | C125 |
| 1985 | Thinkific | Formation, éducation | — | — | décl. PD 4 | 3 : MK PD ZP | 112 | faible | C125 |
| 1986 | Algolia | Développement, hébergement, supervision | clé/jeton / personnalisée | — | — | 4 : AP MK NG PD |  | faible | C125 |
| 1987 | Eden AI | Développement, hébergement, supervision | clé/jeton | — | — | 4 : AP MK NG PD |  | faible | C125 |
| 1988 | AltText.ai | IA | clé/jeton | — | — | 4 : AP MK NG PD |  | faible | C125 |
| 1989 | Linkup | IA | clé/jeton | — | — | 4 : AP MK NG PD |  | faible | C125 |
| 1990 | Brandfetch | Développement, hébergement, supervision | clé/jeton | — | — | 4 : MK N8 NG PD |  | faible | C125 |
| 1991 | CometAPI | Développement, hébergement, supervision | clé/jeton | — | — | 4 : AP MK NG PD |  | faible | C125 |
| 1992 | Extracta.ai | IA | clé/jeton | — | décl. AP 2 | 4 : AP MK NG PD |  | faible | C125 |
| 1993 | Gender API | Développement, hébergement, supervision | clé/jeton | — | — | 4 : AP MK NG PD |  | faible | C126 |
| 1994 | Jina Ai | IA | clé/jeton | — | — | 4 : AP MK N8 PD |  | faible | C126 |
| 1995 | Mindee | IA | clé/jeton | — | — | 4 : AP MK N8 PD |  | faible | C126 |
| 1996 | Teachable | Formation, éducation | — | — | — | 3 : MK PD ZP | 163 | faible | C126 |
| 1997 | Fireflies.ai | IA | clé/jeton | — | décl. AP 2 | 3 : AP MK ZP | 155 | faible | C126 |
| 1998 | Hotmart | Formation, éducation | — | — | — | 3 : MK PD ZP | 273 | faible | C126 |
| 1999 | LearnDash | Formation, éducation | — | — | — | 3 : MK PD ZP | 266 | faible | C126 |
| 2000 | Groq | IA | clé/jeton | — | — | 3 : AP MK ZP | 663 | faible | C126 |
| 2001 | Memberspot | Formation, éducation | — | — | — | 3 : MK PD ZP | 414 | faible | C126 |
| 2002 | Simplero | Formation, éducation | — | — | décl. PD 3 | 3 : MK PD ZP | 543 | faible | C126 |
| 2003 | Circleback | IA | OAuth2 / clé/jeton | — | — | 3 : MK NG ZP | 594 | faible | C126 |
| 2004 | Zenler | Formation, éducation | — | — | décl. PD 6 | 3 : MK PD ZP | 700 | faible | C126 |
| 2005 | MemberVault | Formation, éducation | — | — | — | 3 : MK PD ZP | 675 | faible | C126 |
| 2006 | Hedy | IA | personnalisée | — | décl. AP 5 | 3 : AP PD ZP | 1005 | faible | C126 |
| 2007 | Adafruit IO | Objets connectés | clé/jeton | [APIs.guru : adafruit.com](https://api.apis.guru/v2/specs/adafruit.com/2.0.0/swagger.json) | — | 3 : NG PD ZP | 906 | faible | C126 |
| 2008 | Caspio | Développement, hébergement, supervision | — | — | décl. PD 3 | 3 : MK PD ZP | 966 | faible | C127 |
| 2009 | Ragic | Développement, hébergement, supervision | — | — | décl. PD 2 | 3 : MK PD ZP | 998 | faible | C127 |
| 2010 | Moodle | Formation, éducation | — | — | — | 3 : MK PD ZP | 2001 | faible | C127 |
| 2011 | Castmagic | IA | — | — | — | 3 : MK PD ZP | 1461 | faible | C127 |
| 2012 | HappyScribe | IA | — | — | décl. PD 1 | 3 : MK PD ZP | 1535 | faible | C127 |
| 2013 | Samsara | Objets connectés | OAuth2 | — | décl. PD 3 | 3 : NG PD ZP | 1679 | faible | C127 |
| 2014 | Whatsable | Autre | clé/jeton | — | — | 3 : AP PD ZP | 1514 | faible | C127 |
| 2015 | IP2Location IO | Autre | clé/jeton | [APIs.guru : ip2location.io](https://api.apis.guru/v2/specs/ip2location.io/1.0/openapi.json) | — | 3 : NG PD ZP | 1723 | faible | C127 |
| 2016 | CustomGPT.ai | IA | clé/jeton | — | — | 3 : MK NG ZP | 1721 | faible | C127 |
| 2017 | Pingdom | Développement, hébergement, supervision | — | — | décl. PD 2 | 3 : MK PD ZP | 2265 | faible | C127 |
| 2018 | TRIGGERcmd | Développement, hébergement, supervision | — | — | — | 3 : MK PD ZP | 2194 | faible | C127 |
| 2019 | Leexi | IA | Basic | — | décl. AP 1, PD 1 | 3 : AP PD ZP | 2356 | faible | C127 |
| 2020 | Skyvern | IA | clé/jeton | — | décl. PD 1 | 3 : AP PD ZP | 2458 | faible | C127 |
| 2021 | currencyapi | Autre | clé/jeton | — | — | 3 : NG PD ZP | 2338 | faible | C127 |
| 2022 | Synthesia | IA | clé/jeton | — | décl. AP 1 | 3 : AP MK ZP | 2532 | faible | C127 |
| 2023 | Botsonic | IA | — | — | — | 3 : MK PD ZP | 2668 | faible | C128 |
| 2024 | Scraptio | Développement, hébergement, supervision | — | — | — | 3 : MK PD ZP | 2758 | faible | C128 |
| 2025 | HasData | Développement, hébergement, supervision | — | — | — | 3 : MK PD ZP | 2747 | faible | C128 |
| 2026 | Wonderchat | IA | clé/jeton | — | décl. AP 1 | 3 : AP PD ZP | 2852 | faible | C128 |
| 2027 | Msg91 | Autre | clé/jeton | — | — | 3 : N8 PD ZP | 2949 | faible | C128 |
| 2028 | Copy.ai | IA | clé/jeton | — | décl. AP 1 | 3 : AP MK ZP | 2886 | faible | C128 |
| 2029 | Rootly | Développement, hébergement, supervision | clé/jeton | — | — | 3 : NG PD ZP | 2975 | faible | C128 |
| 2030 | Skool | Formation, éducation | — | — | — | 2 : MK ZP | 81 | faible | C128 |
| 2031 | APIVerve | Développement, hébergement, supervision | clé/jeton | — | — | 3 : MK NG PD |  | faible | C128 |
| 2032 | Grafana | Développement, hébergement, supervision | clé/jeton | — | — | 3 : N8 NG PD |  | faible | C128 |
| 2033 | Hugging Face | IA | clé/jeton | — | — | 3 : AP MK PD |  | faible | C128 |
| 2034 | ParseHub | Développement, hébergement, supervision | clé/jeton | — | — | 3 : MK NG PD |  | faible | C128 |
| 2035 | JoggAI | IA | clé/jeton | — | décl. AP 2, PD 1 | 3 : AP MK PD |  | faible | C128 |
| 2036 | Qdrant | Développement, hébergement, supervision | personnalisée | — | — | 3 : AP MK PD |  | faible | C128 |
| 2037 | xAI | Développement, hébergement, supervision | clé/jeton | — | — | 3 : MK NG PD |  | faible | C128 |
| 2038 | AltTextify | IA | clé/jeton | — | décl. PD 1 | 3 : AP MK PD |  | faible | C129 |
| 2039 | Mailcheck | Développement, hébergement, supervision | clé/jeton | — | — | 3 : MK N8 PD |  | faible | C129 |
| 2040 | Replicate | Développement, hébergement, supervision | clé/jeton | — | — | 3 : MK NG PD |  | faible | C129 |
| 2041 | Scrapeless | Développement, hébergement, supervision | clé/jeton | — | — | 3 : AP MK PD |  | faible | C129 |
| 2042 | Circle Ci | Développement, hébergement, supervision | clé/jeton | [APIs.guru : circleci.com](https://api.apis.guru/v2/specs/circleci.com/v1/openapi.json) | décl. PD 2 | 3 : N8 NG PD |  | faible | C129 |
| 2043 | Claid.AI | IA | clé/jeton | — | — | 3 : MK NG PD |  | faible | C129 |
| 2044 | Coassemble | Formation, éducation | clé/jeton | — | décl. PD 2 | 3 : MK NG PD |  | faible | C129 |
| 2045 | Easy-Peasy.AI | IA | clé/jeton | — | — | 3 : AP MK PD |  | faible | C129 |
| 2046 | Fal.ai | Développement, hébergement, supervision | clé/jeton | — | — | 3 : MK NG PD |  | faible | C129 |
| 2047 | OpenGraph.io | Développement, hébergement, supervision | clé/jeton | — | — | 3 : MK NG PD |  | faible | C129 |
| 2048 | ScrapeGraphAI | Développement, hébergement, supervision | clé/jeton | — | — | 3 : AP MK PD |  | faible | C129 |
| 2049 | ScrapFly | Développement, hébergement, supervision | clé/jeton | — | — | 3 : MK NG PD |  | faible | C129 |
| 2050 | Botpress | Développement, hébergement, supervision | clé/jeton | — | décl. PD 1 | 3 : MK NG PD |  | faible | C129 |
| 2051 | Rev AI | IA | clé/jeton | — | — | 3 : MK NG PD |  | faible | C129 |
| 2052 | AltTextLab | IA | clé/jeton | — | — | 3 : MK NG PD |  | faible | C129 |
| 2053 | BurstyAI | IA | clé/jeton | — | — | 3 : AP MK PD |  | faible | C130 |
| 2054 | MailboxValidator | Développement, hébergement, supervision | clé/jeton | [APIs.guru : mailboxvalidator.com:checker](https://api.apis.guru/v2/specs/mailboxvalidator.com/checker/1.0.0/openapi.json) | — | 3 : MK NG PD |  | faible | C130 |
| 2055 | AgentX | IA | clé/jeton | — | décl. AP 2 | 3 : AP MK PD |  | faible | C130 |
| 2056 | AI/ML API | Développement, hébergement, supervision | clé/jeton | — | — | 3 : MK NG PD |  | faible | C130 |
| 2057 | AnyDB | Développement, hébergement, supervision | clé/jeton | — | — | 3 : MK NG PD |  | faible | C130 |
| 2058 | Apiframe | Développement, hébergement, supervision | clé/jeton | — | — | 3 : MK NG PD |  | faible | C130 |
| 2059 | Bolt IoT | Objets connectés | clé/jeton | — | — | 3 : MK NG PD |  | faible | C130 |
| 2060 | BrowserAct | IA | clé/jeton | — | — | 3 : MK NG PD |  | faible | C130 |
| 2061 | Captain-data | Développement, hébergement, supervision | personnalisée | — | — | 3 : AP MK PD |  | faible | C130 |
| 2062 | Chatsistant | IA | clé/jeton | — | décl. AP 1 | 3 : AP MK PD |  | faible | C130 |
| 2063 | Clarifai | Développement, hébergement, supervision | clé/jeton | — | — | 3 : AP MK PD |  | faible | C130 |
| 2064 | Cohere | Développement, hébergement, supervision | clé/jeton | — | — | 3 : AP MK NG |  | faible | C130 |
| 2065 | Currents | Autre | clé/jeton | — | décl. N8 | 3 : N8 NG PD |  | faible | C130 |
| 2066 | Data24-7 | Développement, hébergement, supervision | clé/jeton | — | — | 3 : MK NG PD |  | faible | C130 |
| 2067 | Dumpling AI | IA | clé/jeton | — | — | 3 : AP MK PD |  | faible | C130 |
| 2068 | Gotify | Autre | clé/jeton / personnalisée | — | — | 3 : AP N8 PD |  | faible | C131 |
| 2069 | Hacker News | Autre | — | — | décl. PD 2 | 3 : AP N8 PD |  | faible | C131 |
| 2070 | Home Assistant | Objets connectés | clé/jeton | — | — | 3 : MK N8 PD |  | faible | C131 |
| 2071 | Marketstack | Autre | clé/jeton | — | — | 3 : N8 NG PD |  | faible | C131 |
| 2072 | Nanonets | Développement, hébergement, supervision | Basic | — | — | 3 : MK NG PD |  | faible | C131 |
| 2073 | Olostep | Développement, hébergement, supervision | clé/jeton | — | — | 3 : MK NG PD |  | faible | C131 |
| 2074 | ScrapingBee | Développement, hébergement, supervision | clé/jeton | — | — | 3 : MK NG PD |  | faible | C131 |
| 2075 | Signl4 | Développement, hébergement, supervision | clé/jeton | — | — | 3 : MK N8 PD |  | faible | C131 |
| 2076 | SwarmNode | IA | clé/jeton | — | — | 3 : AP MK PD |  | faible | C131 |
| 2077 | Human in the Loop | IA | — | [APIs.guru : zapier.com:nla](https://api.apis.guru/v2/specs/zapier.com/nla/1.0.0/openapi.json) | — | 2 : MK ZP | 177 | faible | C131 |
| 2078 | Wati | Autre | — | — | décl. PD 2 | 2 : PD ZP | 336 | faible | C131 |
| 2079 | Runkeeper | Autre | — | — | — | 2 : MK ZP | 408 | faible | C131 |
| 2080 | Sendblue | IA | — | — | décl. PD 2 | 2 : PD ZP | 446 | faible | C131 |
| 2081 | Base44 | IA | personnalisée | — | décl. AP 1 | 2 : AP ZP | 441 | faible | C131 |
| 2082 | LearningSuite | Formation, éducation | — | — | — | 2 : MK ZP | 504 | faible | C131 |
| 2083 | Opus Clip | IA | — | — | — | 2 : MK ZP | 610 | faible | C132 |
| 2084 | Ortto | Autre | — | — | décl. PD 1 | 2 : PD ZP | 682 | faible | C132 |
| 2085 | Atera | Développement, hébergement, supervision | — | — | — | 2 : MK ZP | 635 | faible | C132 |
| 2086 | ProveSource | Autre | — | — | — | 2 : PD ZP | 658 | faible | C132 |
| 2087 | Zip Archive API | Autre | — | — | — | 2 : PD ZP | 706 | faible | C132 |
| 2088 | WebinarKit | Autre | — | — | décl. PD 1 | 2 : PD ZP | 840 | faible | C132 |
| 2089 | Grok by xAI | IA | clé/jeton | — | — | 2 : AP ZP | 884 | faible | C132 |
| 2090 | Bloom Growth | Autre | — | — | décl. PD 3 | 2 : PD ZP | 874 | faible | C132 |
| 2091 | Luxafor | Objets connectés | — | — | — | 2 : MK ZP | 847 | faible | C132 |
| 2092 | Smiirl | Autre | — | — | — | 2 : PD ZP | 901 | faible | C132 |
| 2093 | MCP Client by Zapier | IA | — | [APIs.guru : zapier.com:nla](https://api.apis.guru/v2/specs/zapier.com/nla/1.0.0/openapi.json) | — | 2 : MK ZP | 854 | faible | C132 |
| 2094 | Teachery | Formation, éducation | — | — | — | 2 : MK ZP | 856 | faible | C132 |
| 2095 | Xperiencify | Formation, éducation | — | — | décl. PD 1 | 2 : PD ZP | 943 | faible | C132 |
| 2096 | Transkriptor | IA | — | — | — | 2 : MK ZP | 882 | faible | C132 |
| 2097 | Teachworks | Formation, éducation | — | — | — | 2 : MK ZP | 897 | faible | C132 |
| 2098 | leadPops | Autre | — | — | — | 2 : PD ZP | 990 | faible | C133 |
| 2099 | Reclaim AI | IA | — | — | — | 2 : MK ZP | 1010 | faible | C133 |
| 2100 | Relevance AI | IA | — | — | — | 2 : PD ZP | 1158 | faible | C133 |
| 2101 | GoodBarber | Développement, hébergement, supervision | — | — | — | 2 : MK ZP | 1181 | faible | C133 |
| 2102 | SchoolMaker | Formation, éducation | — | — | — | 2 : MK ZP | 1191 | faible | C133 |
| 2103 | Keygen | Autre | — | — | — | 2 : PD ZP | 1198 | faible | C133 |
| 2104 | Manus | IA | clé/jeton | — | décl. AP 2 | 2 : AP ZP | 1313 | faible | C133 |
| 2105 | Rev | Autre | — | — | décl. PD 1 | 2 : PD ZP | 1283 | faible | C133 |
| 2106 | magicplan | IA | — | — | — | 2 : MK ZP | 1218 | faible | C133 |
| 2107 | Visualping | IA | — | — | décl. PD 3 | 2 : PD ZP | 1358 | faible | C133 |
| 2108 | Sonix | Autre | — | — | décl. PD 1 | 2 : PD ZP | 1353 | faible | C133 |
| 2109 | FreshLearn | Formation, éducation | — | — | — | 2 : PD ZP | 1321 | faible | C133 |
| 2110 | Vestaboard | Autre | — | — | décl. PD 1 | 2 : PD ZP | 1370 | faible | C133 |
| 2111 | TOPdesk | Autre | — | — | décl. PD 7 | 2 : PD ZP | 1861 | faible | C133 |
| 2112 | DealMachine | Autre | — | — | décl. PD 1 | 2 : PD ZP | 1448 | faible | C133 |
| 2113 | LightSpeed VT | Formation, éducation | — | — | décl. PD 1 | 2 : PD ZP | 1432 | faible | C134 |
| 2114 | Mentortools | Formation, éducation | — | — | — | 2 : MK ZP | 1318 | faible | C134 |
| 2115 | LaunchDarkly | Autre | — | [APIs.guru : launchdarkly.com](https://api.apis.guru/v2/specs/launchdarkly.com/5.3.0/swagger.json) | décl. PD 3 | 2 : PD ZP | 1642 | faible | C134 |
| 2116 | Noloco | Développement, hébergement, supervision | — | — | — | 2 : MK ZP | 1532 | faible | C134 |
| 2117 | Heyzine | Autre | — | — | — | 2 : PD ZP | 1573 | faible | C134 |
| 2118 | KingSumo | Autre | — | — | — | 2 : PD ZP | 1681 | faible | C134 |
| 2119 | Nudgify | Autre | — | — | — | 2 : PD ZP | 1674 | faible | C134 |
| 2120 | Chatling | IA | clé/jeton | — | décl. AP 2 | 2 : AP ZP | 1617 | faible | C134 |
| 2121 | Meetgeek.ai | IA | — | — | — | 2 : MK ZP | 1636 | faible | C134 |
| 2122 | Wbiztool | Autre | — | — | — | 2 : PD ZP | 1637 | faible | C134 |
| 2123 | Gleap | Autre | — | — | décl. PD 2 | 2 : PD ZP | 1759 | faible | C134 |
| 2124 | Site24x7 | Développement, hébergement, supervision | — | — | — | 2 : MK ZP | 1863 | faible | C134 |
| 2125 | IP2Location | Autre | — | [APIs.guru : ip2location.com:geolocation](https://api.apis.guru/v2/specs/ip2location.com/geolocation/1.0/openapi.json) | — | 2 : PD ZP | 1896 | faible | C134 |
| 2126 | Sendoso | Autre | — | — | décl. PD 2 | 2 : PD ZP | 2379 | faible | C134 |
| 2127 | Rise | Formation, éducation | — | — | — | 2 : PD ZP | 2010 | faible | C134 |
| 2128 | Pickaxe | IA | — | — | — | 2 : MK ZP | 1979 | faible | C135 |
| 2129 | Passcreator | Autre | — | — | décl. PD 3 | 2 : PD ZP | 2007 | faible | C135 |
| 2130 | LIME Go | Autre | — | — | — | 2 : PD ZP | 2056 | faible | C135 |
| 2131 | Orca Scan | Autre | — | — | décl. PD 2 | 2 : PD ZP | 2180 | faible | C135 |
| 2132 | OCR Web Service | Autre | — | — | — | 2 : PD ZP | 2097 | faible | C135 |
| 2133 | Motive | Objets connectés | — | — | décl. PD 2 | 2 : PD ZP | 2214 | faible | C135 |
| 2134 | Urlbox | Développement, hébergement, supervision | — | — | — | 2 : MK ZP | 2159 | faible | C135 |
| 2135 | Remote | Autre | — | — | décl. PD 3 | 2 : PD ZP | 2330 | faible | C135 |
| 2136 | AEvent | Autre | — | — | décl. PD 1 | 2 : PD ZP | 2221 | faible | C135 |
| 2137 | SalesHandy | IA | — | — | — | 2 : MK ZP | 2260 | faible | C135 |
| 2138 | Pitchlane | Autre | — | — | décl. PD 3 | 2 : PD ZP | 2399 | faible | C135 |
| 2139 | Alpaca | Autre | — | — | — | 2 : PD ZP | 2622 | faible | C135 |
| 2140 | Grade.us | Autre | — | — | — | 2 : PD ZP | 2390 | faible | C135 |
| 2141 | Switchy.io | IA | — | — | — | 2 : MK ZP | 2402 | faible | C135 |
| 2142 | Teach 'n Go | Formation, éducation | — | — | décl. PD 2 | 2 : PD ZP | 2496 | faible | C135 |
| 2143 | LifterLMS | Formation, éducation | — | — | — | 2 : PD ZP | 2418 | faible | C136 |
| 2144 | Tadabase | Développement, hébergement, supervision | — | — | — | 2 : MK ZP | 2404 | faible | C136 |
| 2145 | Abstract | Autre | — | [APIs.guru : abstractapi.com:geolocation](https://api.apis.guru/v2/specs/abstractapi.com/geolocation/1.0.0/openapi.json) | — | 2 : PD ZP | 2475 | faible | C136 |
| 2146 | Planpoint | Autre | — | — | — | 2 : PD ZP | 2515 | faible | C136 |
| 2147 | Screenshot API | Autre | — | — | — | 2 : PD ZP | 2513 | faible | C136 |
| 2148 | TellScale | Développement, hébergement, supervision | — | — | — | 2 : MK ZP | 2474 | faible | C136 |
| 2149 | SourceForge | Autre | — | — | décl. PD 1 | 2 : PD ZP | 2604 | faible | C136 |
| 2150 | Hippo Video | Autre | — | — | décl. PD 1 | 2 : PD ZP | 2692 | faible | C136 |
| 2151 | Flenski | Développement, hébergement, supervision | — | — | — | 2 : MK ZP | 2595 | faible | C136 |
| 2152 | Flixcheck | Développement, hébergement, supervision | — | — | — | 2 : MK ZP | 2557 | faible | C136 |
| 2153 | Action1 | Autre | — | — | — | 2 : PD ZP | 2648 | faible | C136 |
| 2154 | Leverly | Autre | — | — | — | 2 : PD ZP | 2620 | faible | C136 |
| 2155 | SpamCheck.ai | Autre | — | — | — | 2 : PD ZP | 2764 | faible | C136 |
| 2156 | AISA - AI Sales Assistant | IA | — | — | — | 2 : MK ZP | 2757 | faible | C136 |
| 2157 | Devolens | Autre | — | — | — | 2 : PD ZP | 2783 | faible | C136 |
| 2158 | Mini Course Generator | Formation, éducation | — | — | — | 2 : MK ZP | 2811 | faible | C137 |
| 2159 | Retriever | Autre | — | — | décl. PD 1 | 2 : PD ZP | 2846 | faible | C137 |
| 2160 | HR Partner | Autre | — | — | — | 2 : PD ZP | 2856 | faible | C137 |
| 2161 | Orsay | Développement, hébergement, supervision | — | — | — | 2 : MK ZP | 2834 | faible | C137 |
| 2162 | Uteach | Formation, éducation | — | — | — | 2 : MK ZP | 2964 | faible | C137 |
| 2163 | Pubrio | Autre | clé/jeton | — | décl. AP 1, PD 1 | 2 : AP PD |  | faible | C137 |
| 2164 | browser-use | Développement, hébergement, supervision | clé/jeton | — | — | 2 : NG PD |  | faible | C137 |
| 2165 | buildkite | Développement, hébergement, supervision | clé/jeton / deux étapes | — | — | 2 : NG PD |  | faible | C137 |
| 2166 | drata | Développement, hébergement, supervision | clé/jeton | — | décl. PD 8 | 2 : NG PD |  | faible | C137 |
| 2167 | devin | Développement, hébergement, supervision | clé/jeton | — | — | 2 : NG PD |  | faible | C137 |
| 2168 | pCloud | Développement, hébergement, supervision | — | — | décl. PD 1 | 2 : MK PD |  | faible | C137 |
| 2169 | Rhombus  | Objets connectés | — | — | décl. PD 7 | 2 : MK PD |  | faible | C137 |
| 2170 | Elastic Security | Autre | clé/jeton | — | — | 2 : N8 PD |  | faible | C137 |
| 2171 | FogBugz | Développement, hébergement, supervision | — | — | décl. PD 3 | 2 : MK PD |  | faible | C137 |
| 2172 | ollama | Autre | clé/jeton | — | — | 2 : NG PD |  | faible | C137 |
| 2173 | Zep | IA | — | — | décl. PD 3 | 2 : MK PD |  | faible | C138 |
| 2174 | chatbotkit | Autre | clé/jeton | — | — | 2 : NG PD |  | faible | C138 |
| 2175 | Crowdin | Développement, hébergement, supervision | — | — | décl. PD 3 | 2 : MK PD |  | faible | C138 |
| 2176 | expofp | Autre | clé/jeton | — | — | 2 : NG PD |  | faible | C138 |
| 2177 | anchor-browser | Développement, hébergement, supervision | clé/jeton | — | — | 2 : NG PD |  | faible | C138 |
| 2178 | control-d | Autre | clé/jeton | — | — | 2 : NG PD |  | faible | C138 |
| 2179 | DigitalOcean Spaces | Développement, hébergement, supervision | — | — | décl. PD 2 | 2 : MK PD |  | faible | C138 |
| 2180 | Keboola | Développement, hébergement, supervision | — | — | — | 2 : MK PD |  | faible | C138 |
| 2181 | Qualiobee | Formation, éducation | — | — | décl. PD 3 | 2 : MK PD |  | faible | C138 |
| 2182 | Runware | IA | clé/jeton | — | — | 2 : AP PD |  | faible | C138 |
| 2183 | accuweather | Autre | clé/jeton | — | — | 2 : NG PD |  | faible | C138 |
| 2184 | Custom JS | Développement, hébergement, supervision | — | — | — | 2 : MK PD |  | faible | C138 |
| 2185 | GoDaddy | Développement, hébergement, supervision | — | — | décl. PD 1 | 2 : MK PD |  | faible | C138 |
| 2186 | Issue Badge | Développement, hébergement, supervision | — | — | — | 2 : MK PD |  | faible | C138 |
| 2187 | Leonardo.Ai | IA | — | — | — | 2 : MK PD |  | faible | C138 |
| 2188 | Oxylabs | Développement, hébergement, supervision | — | — | décl. PD 1 | 2 : MK PD |  | faible | C139 |
| 2189 | postman | Développement, hébergement, supervision | clé/jeton | — | décl. PD 1 | 2 : NG PD |  | faible | C139 |
| 2190 | svix | Développement, hébergement, supervision | clé/jeton | — | décl. PD 1 | 2 : NG PD |  | faible | C139 |
| 2191 | Xata | Développement, hébergement, supervision | — | — | — | 2 : MK PD |  | faible | C139 |
| 2192 | 1CRM | Formation, éducation | — | — | — | 2 : MK PD |  | faible | C139 |
| 2193 | cloudflare-browser-rendering | Développement, hébergement, supervision | clé/jeton | — | — | 2 : NG PD |  | faible | C139 |
| 2194 | codacy | Développement, hébergement, supervision | clé/jeton | — | — | 2 : NG PD |  | faible | C139 |
| 2195 | CustomGPT | IA | clé/jeton | — | décl. AP 1, PD 2 | 2 : AP PD |  | faible | C139 |
| 2196 | eodhd-apis | Autre | clé/jeton | — | décl. PD 2 | 2 : NG PD |  | faible | C139 |
| 2197 | ESPY | Développement, hébergement, supervision | — | — | — | 2 : MK PD |  | faible | C139 |
| 2198 | FaunaDB | Développement, hébergement, supervision | — | — | décl. PD 1 | 2 : MK PD |  | faible | C139 |
| 2199 | filetopdf-dev | Développement, hébergement, supervision | clé/jeton | — | — | 2 : NG PD |  | faible | C139 |
| 2200 | finage | Autre | clé/jeton | — | — | 2 : NG PD |  | faible | C139 |
| 2201 | hookdeck | Développement, hébergement, supervision | clé/jeton | — | décl. PD 1 | 2 : NG PD |  | faible | C139 |
| 2202 | klipfolio | Développement, hébergement, supervision | clé/jeton | — | — | 2 : NG PD |  | faible | C139 |
| 2203 | Lighthouse | Développement, hébergement, supervision | — | — | décl. PD 4 | 2 : MK PD |  | faible | C140 |
| 2204 | llmwhisperer | Autre | clé/jeton | — | — | 2 : NG PD |  | faible | C140 |
| 2205 | ngrok | Développement, hébergement, supervision | clé/jeton | — | — | 2 : NG PD |  | faible | C140 |
| 2206 | openweather-api | Autre | clé/jeton | — | — | 2 : NG PD |  | faible | C140 |
| 2207 | Overledger | Développement, hébergement, supervision | — | — | décl. PD 2 | 2 : MK PD |  | faible | C140 |
| 2208 | roboflow | Développement, hébergement, supervision | clé/jeton | — | — | 2 : NG PD |  | faible | C140 |
| 2209 | Supabase Management | Développement, hébergement, supervision | — | — | décl. PD 1 | 2 : MK PD |  | faible | C140 |
| 2210 | addressfinder | Autre | clé/jeton | — | — | 2 : NG PD |  | faible | C140 |
| 2211 | addresszen | Autre | clé/jeton | — | — | 2 : NG PD |  | faible | C140 |
| 2212 | api-ninjas | Développement, hébergement, supervision | clé/jeton | — | — | 2 : NG PD |  | faible | C140 |
| 2213 | astica-ai | Développement, hébergement, supervision | clé/jeton | — | — | 2 : NG PD |  | faible | C140 |
| 2214 | autom | Autre | clé/jeton | — | — | 2 : NG PD |  | faible | C140 |
| 2215 | big-data-cloud | Autre | clé/jeton | — | — | 2 : NG PD |  | faible | C140 |
| 2216 | Bot9 | IA | — | — | — | 2 : MK PD |  | faible | C140 |
| 2217 | browserbase | Développement, hébergement, supervision | clé/jeton | — | décl. PD 1 | 2 : NG PD |  | faible | C140 |
| 2218 | bugsnag | Développement, hébergement, supervision | clé/jeton | — | décl. PD 3 | 2 : NG PD |  | faible | C141 |
| 2219 | Chaindesk | IA | clé/jeton | — | décl. PD 1 | 2 : AP PD |  | faible | C141 |
| 2220 | Cisco Webex | Autre | OAuth2 | — | décl. N8, PD 1 | 2 : N8 PD |  | faible | C141 |
| 2221 | Cloudmersive | Développement, hébergement, supervision | — | — | — | 2 : MK PD |  | faible | C141 |
| 2222 | code-climate | Développement, hébergement, supervision | clé/jeton | — | — | 2 : NG PD |  | faible | C141 |
| 2223 | codemagic | Développement, hébergement, supervision | clé/jeton | — | — | 2 : NG PD |  | faible | C141 |
| 2224 | coinmarketcal | Autre | clé/jeton | — | décl. PD 1 | 2 : NG PD |  | faible | C141 |
| 2225 | evenium | Autre | clé/jeton | — | décl. PD 2 | 2 : NG PD |  | faible | C141 |
| 2226 | featherless | Développement, hébergement, supervision | clé/jeton | — | — | 2 : NG PD |  | faible | C141 |
| 2227 | geoapify | Autre | clé/jeton | — | — | 2 : NG PD |  | faible | C141 |
| 2228 | ideal-postcodes | Autre | clé/jeton | [APIs.guru : ideal-postcodes.co.uk](https://api.apis.guru/v2/specs/ideal-postcodes.co.uk/3.7.0/openapi.json) | — | 2 : NG PD |  | faible | C141 |
| 2229 | jigsawstack | Développement, hébergement, supervision | clé/jeton | — | — | 2 : NG PD |  | faible | C141 |
| 2230 | parsera | Développement, hébergement, supervision | clé/jeton | — | — | 2 : NG PD |  | faible | C141 |
| 2231 | Peaka | Développement, hébergement, supervision | — | — | — | 2 : MK PD |  | faible | C141 |
| 2232 | Pexels | IA | — | — | décl. PD 2 | 2 : MK PD |  | faible | C141 |
| 2233 | Philips Hue | Autre | OAuth2 | — | décl. PD 3 | 2 : N8 PD |  | faible | C142 |
| 2234 | piloterr | Autre | clé/jeton | — | — | 2 : NG PD |  | faible | C142 |
| 2235 | rollbar | Développement, hébergement, supervision | clé/jeton | — | — | 2 : NG PD |  | faible | C142 |
| 2236 | serply | Autre | clé/jeton | — | — | 2 : NG PD |  | faible | C142 |
| 2237 | Strale | IA | clé/jeton | — | — | 2 : AP PD |  | faible | C142 |
| 2238 | terraform | Développement, hébergement, supervision | clé/jeton | — | décl. PD 1 | 2 : NG PD |  | faible | C142 |
| 2239 | the-odds-api | Autre | clé/jeton | — | décl. PD 2 | 2 : NG PD |  | faible | C142 |
| 2240 | tomtom | Autre | clé/jeton | [APIs.guru : tomtom.com:maps](https://api.apis.guru/v2/specs/tomtom.com/maps/1.0.0/openapi.json) | — | 2 : NG PD |  | faible | C142 |
| 2241 | Tuya | Objets connectés | — | — | décl. PD 1 | 2 : MK PD |  | faible | C142 |
| 2242 | Undetectable AI | IA | — | — | — | 2 : MK PD |  | faible | C142 |
| 2243 | Perplexity AI | IA | clé/jeton | — | — | 2 : AP MK |  | faible | C142 |
| 2244 | bugbug | Développement, hébergement, supervision | clé/jeton | — | décl. PD 3 | 2 : NG PD |  | faible | C142 |
| 2245 | capturekit | Développement, hébergement, supervision | clé/jeton | — | — | 2 : NG PD |  | faible | C142 |
| 2246 | Chatfly | IA | clé/jeton | — | — | 2 : AP PD |  | faible | C142 |
| 2247 | Confection | Développement, hébergement, supervision | — | — | décl. PD 3 | 2 : MK PD |  | faible | C142 |
| 2248 | csvbox | Développement, hébergement, supervision | Basic | — | décl. PD 2 | 2 : NG PD |  | faible | C143 |
| 2249 | DocumentPro | IA | clé/jeton | — | décl. AP 1, PD 1 | 2 : AP PD |  | faible | C143 |
| 2250 | Genderize | Développement, hébergement, supervision | — | — | — | 2 : MK PD |  | faible | C143 |
| 2251 | geokeo | Autre | clé/jeton | — | — | 2 : NG PD |  | faible | C143 |
| 2252 | groqcloud | Autre | clé/jeton | — | — | 2 : NG PD |  | faible | C143 |
| 2253 | NioLeads | Développement, hébergement, supervision | — | — | décl. PD 1 | 2 : MK PD |  | faible | C143 |
| 2254 | ocrspace | Autre | clé/jeton | — | — | 2 : NG PD |  | faible | C143 |
| 2255 | ScrapeNinja | Développement, hébergement, supervision | — | — | — | 2 : MK PD |  | faible | C143 |
| 2256 | SiteSpeakAI | IA | clé/jeton | — | décl. AP 1, PD 1 | 2 : AP PD |  | faible | C143 |
| 2257 | aivoov | Autre | clé/jeton | — | — | 2 : NG PD |  | faible | C143 |
| 2258 | apexverify | Autre | clé/jeton | — | — | 2 : NG PD |  | faible | C143 |
| 2259 | BippyBox | Objets connectés | — | — | — | 2 : MK PD |  | faible | C143 |
| 2260 | Brave Search | Autre | clé/jeton | — | — | 2 : AP PD |  | faible | C143 |
| 2261 | ChainAware.AI | IA | clé/jeton | — | — | 2 : AP PD |  | faible | C143 |
| 2262 | crawlbase | Développement, hébergement, supervision | clé/jeton | — | — | 2 : NG PD |  | faible | C143 |
| 2263 | e2b | Développement, hébergement, supervision | clé/jeton | — | — | 2 : NG PD |  | faible | C144 |
| 2264 | honeybadger | Développement, hébergement, supervision | Basic | — | — | 2 : NG PD |  | faible | C144 |
| 2265 | IdentityCheck | Développement, hébergement, supervision | — | — | — | 2 : MK PD |  | faible | C144 |
| 2266 | IP2Proxy | Développement, hébergement, supervision | — | — | — | 2 : MK PD |  | faible | C144 |
| 2267 | ipstack | Autre | clé/jeton | — | — | 2 : NG PD |  | faible | C144 |
| 2268 | Llama AI | IA | — | — | — | 2 : MK PD |  | faible | C144 |
| 2269 | mails.so | Développement, hébergement, supervision | — | — | — | 2 : MK PD |  | faible | C144 |
| 2270 | Muna | IA | clé/jeton | — | — | 2 : AP PD |  | faible | C144 |
| 2271 | Needle | IA | — | — | — | 2 : MK PD |  | faible | C144 |
| 2272 | Orimon | Autre | clé/jeton | — | décl. AP 1 | 2 : AP PD |  | faible | C144 |
| 2273 | phrase | Développement, hébergement, supervision | clé/jeton | — | décl. PD 3 | 2 : NG PD |  | faible | C144 |
| 2274 | Reverse Contact | Développement, hébergement, supervision | — | — | — | 2 : MK PD |  | faible | C144 |
| 2275 | scrapingant | Développement, hébergement, supervision | clé/jeton | — | — | 2 : NG PD |  | faible | C144 |
| 2276 | Temi | Autre | — | — | décl. PD 1 | 2 : MK PD |  | faible | C144 |
| 2277 | Verifi.Email | Développement, hébergement, supervision | — | — | — | 2 : MK PD |  | faible | C144 |
| 2278 | Adobe Workfront | Développement, hébergement, supervision | OAuth2 | — | — | 2 : MK NG |  | faible | C145 |
| 2279 | agentql | Développement, hébergement, supervision | clé/jeton | — | — | 2 : NG PD |  | faible | C145 |
| 2280 | agenty | Autre | clé/jeton | — | — | 2 : NG PD |  | faible | C145 |
| 2281 | alchemy | Développement, hébergement, supervision | clé/jeton | — | décl. PD 1 | 2 : NG PD |  | faible | C145 |
| 2282 | alpha-vantage | Autre | clé/jeton | — | — | 2 : NG PD |  | faible | C145 |
| 2283 | ambient-weather | Autre | clé/jeton | — | — | 2 : NG PD |  | faible | C145 |
| 2284 | API Labz | IA | — | — | — | 2 : MK PD |  | faible | C145 |
| 2285 | api-bible | Autre | clé/jeton | — | — | 2 : NG PD |  | faible | C145 |
| 2286 | api-sports | Autre | clé/jeton | — | — | 2 : NG PD |  | faible | C145 |
| 2287 | apiflash | Développement, hébergement, supervision | clé/jeton | — | — | 2 : NG PD |  | faible | C145 |
| 2288 | apilio | Autre | Basic | — | — | 2 : NG PD |  | faible | C145 |
| 2289 | apipie-ai | Développement, hébergement, supervision | clé/jeton | — | — | 2 : NG PD |  | faible | C145 |
| 2290 | appveyor | Développement, hébergement, supervision | clé/jeton | [APIs.guru : appveyor.com](https://api.apis.guru/v2/specs/appveyor.com/1.0.0/swagger.json) | — | 2 : NG PD |  | faible | C145 |
| 2291 | Autocalls | Autre | clé/jeton | — | décl. AP 3 | 2 : AP PD |  | faible | C145 |
| 2292 | Backblaze | Autre | personnalisée | — | décl. AP 1 | 2 : AP PD |  | faible | C145 |
| 2293 | Backendless | Développement, hébergement, supervision | — | — | — | 2 : MK PD |  | faible | C146 |
| 2294 | bart | Autre | clé/jeton | — | — | 2 : NG PD |  | faible | C146 |
| 2295 | battle-net | Autre | OAuth2 | — | — | 2 : NG PD |  | faible | C146 |
| 2296 | bookingmood | Autre | clé/jeton | — | — | 2 : NG PD |  | faible | C146 |
| 2297 | Brand.dev | Développement, hébergement, supervision | — | — | — | 2 : MK PD |  | faible | C146 |
| 2298 | Bumpups | IA | clé/jeton | — | — | 2 : AP MK |  | faible | C146 |
| 2299 | Camb.AI | IA | clé/jeton | — | — | 2 : AP MK |  | faible | C146 |
| 2300 | Canvas LMS | Formation, éducation | OAuth2 | — | — | 2 : MK NG |  | faible | C146 |
| 2301 | census-bureau | Autre | clé/jeton | — | — | 2 : NG PD |  | faible | C146 |
| 2302 | Cflow | Développement, hébergement, supervision | — | — | — | 2 : MK PD |  | faible | C146 |
| 2303 | ChatSonic | Développement, hébergement, supervision | — | — | — | 2 : MK PD |  | faible | C146 |
| 2304 | Chess.com | Autre | — | — | — | 2 : AP MK |  | faible | C146 |
| 2305 | Cockpit | Autre | clé/jeton | — | — | 2 : N8 PD |  | faible | C146 |
| 2306 | coinranking | Autre | clé/jeton | — | — | 2 : NG PD |  | faible | C146 |
| 2307 | college-football-data | Autre | clé/jeton | [APIs.guru : collegefootballdata.com](https://api.apis.guru/v2/specs/collegefootballdata.com/4.4.12/openapi.json) | — | 2 : NG PD |  | faible | C146 |
| 2308 | configcat | Développement, hébergement, supervision | Basic | [APIs.guru : configcat.com](https://api.apis.guru/v2/specs/configcat.com/v1/openapi.json) | — | 2 : NG PD |  | faible | C147 |
| 2309 | conveyor | Autre | clé/jeton | — | — | 2 : NG PD |  | faible | C147 |
| 2310 | corrently | Autre | clé/jeton | [APIs.guru : corrently.io](https://api.apis.guru/v2/specs/corrently.io/2.0.0/openapi.json) | — | 2 : NG PD |  | faible | C147 |
| 2311 | Cortex | Autre | clé/jeton | — | — | 2 : N8 PD |  | faible | C147 |
| 2312 | cronly | Développement, hébergement, supervision | clé/jeton | — | — | 2 : NG PD |  | faible | C147 |
| 2313 | dadata-ru | Autre | Basic | — | — | 2 : NG PD |  | faible | C147 |
| 2314 | Denser.ai | IA | personnalisée | — | — | 2 : AP MK |  | faible | C147 |
| 2315 | DeutschlandGPT | IA | — | — | — | 2 : MK PD |  | faible | C147 |
| 2316 | digicert | Autre | clé/jeton | — | — | 2 : NG PD |  | faible | C147 |
| 2317 | drchrono | Autre | OAuth2 | [APIs.guru : drchrono.com](https://api.apis.guru/v2/specs/drchrono.com/v4 (Hunt Valley)/openapi.json) | — | 2 : NG PD |  | faible | C147 |
| 2318 | dungeon-fighter-online | Autre | clé/jeton | — | — | 2 : NG PD |  | faible | C147 |
| 2319 | Echowin | IA | clé/jeton | — | décl. AP 1 | 2 : AP PD |  | faible | C147 |
| 2320 | enigma | Autre | clé/jeton | — | — | 2 : NG PD |  | faible | C147 |
| 2321 | epic-games | Autre | OAuth2 | — | — | 2 : NG PD |  | faible | C147 |
| 2322 | exist | Autre | OAuth2 | — | — | 2 : NG PD |  | faible | C147 |
| 2323 | felt | Autre | clé/jeton | — | — | 2 : NG PD |  | faible | C148 |
| 2324 | filescan | Développement, hébergement, supervision | clé/jeton | — | — | 2 : NG PD |  | faible | C148 |
| 2325 | financial-data | Autre | clé/jeton | — | — | 2 : NG PD |  | faible | C148 |
| 2326 | Fingertip | Développement, hébergement, supervision | — | — | — | 2 : MK PD |  | faible | C148 |
| 2327 | Fish Audio | IA | clé/jeton | — | — | 2 : MK NG |  | faible | C148 |
| 2328 | fleetbase | Autre | clé/jeton | — | — | 2 : NG PD |  | faible | C148 |
| 2329 | Freshping | Développement, hébergement, supervision | — | — | — | 2 : MK PD |  | faible | C148 |
| 2330 | geocodio | Autre | clé/jeton | — | — | 2 : NG PD |  | faible | C148 |
| 2331 | Gitea | Autre | OAuth2 | — | décl. AP 4 | 2 : AP PD |  | faible | C148 |
| 2332 | globalping | Développement, hébergement, supervision | clé/jeton | — | — | 2 : NG PD |  | faible | C148 |
| 2333 | graphhopper | Autre | clé/jeton | [APIs.guru : graphhopper.com](https://api.apis.guru/v2/specs/graphhopper.com/1.0.0/openapi.json) | — | 2 : NG PD |  | faible | C148 |
| 2334 | Greip | Autre | clé/jeton | — | décl. AP 5 | 2 : AP PD |  | faible | C148 |
| 2335 | heap | Autre | deux étapes | — | — | 2 : NG PD |  | faible | C148 |
| 2336 | here | Autre | clé/jeton | — | décl. PD 1 | 2 : NG PD |  | faible | C148 |
| 2337 | Humantic Ai | Autre | clé/jeton | — | — | 2 : N8 PD |  | faible | C148 |
| 2338 | huntress | Autre | Basic | — | — | 2 : NG PD |  | faible | C149 |
| 2339 | hyperbrowser | Développement, hébergement, supervision | clé/jeton | — | — | 2 : NG PD |  | faible | C149 |
| 2340 | Hystruct | IA | clé/jeton | — | décl. AP 1 | 2 : AP PD |  | faible | C149 |
| 2341 | Instabase | IA | personnalisée | — | décl. AP 1 | 2 : AP MK |  | faible | C149 |
| 2342 | InstaCharts | IA | OAuth2 | — | — | 2 : AP MK |  | faible | C149 |
| 2343 | IPGeolocation.io | Développement, hébergement, supervision | clé/jeton | — | — | 2 : MK NG |  | faible | C149 |
| 2344 | Ko Bo Toolbox | Autre | clé/jeton | — | décl. N8 | 2 : N8 PD |  | faible | C149 |
| 2345 | Levity | Développement, hébergement, supervision | — | — | — | 2 : MK PD |  | faible | C149 |
| 2346 | LIFX | Objets connectés | — | — | — | 2 : MK PD |  | faible | C149 |
| 2347 | LiveSession | IA | clé/jeton | — | décl. AP 1, PD 1 | 2 : AP PD |  | faible | C149 |
| 2348 | logo-dev | Autre | clé/jeton | — | — | 2 : NG PD |  | faible | C149 |
| 2349 | LogSnag | Autre | clé/jeton | — | décl. AP 1 | 2 : AP PD |  | faible | C149 |
| 2350 | Loqate | Développement, hébergement, supervision | — | — | — | 2 : MK PD |  | faible | C149 |
| 2351 | mailboxlayer | Autre | clé/jeton | — | — | 2 : NG PD |  | faible | C149 |
| 2352 | Make | Développement, hébergement, supervision | clé/jeton | — | — | 2 : MK NG |  | faible | C149 |
| 2353 | Minimax | Développement, hébergement, supervision | clé/jeton | — | — | 2 : MK NG |  | faible | C150 |
| 2354 | Misp | Autre | clé/jeton | — | — | 2 : N8 PD |  | faible | C150 |
| 2355 | Monica Crm | Autre | clé/jeton | — | — | 2 : N8 PD |  | faible | C150 |
| 2356 | Murf AI | IA | clé/jeton | — | — | 2 : AP MK |  | faible | C150 |
| 2357 | mx-toolbox | Développement, hébergement, supervision | clé/jeton | — | — | 2 : NG PD |  | faible | C150 |
| 2358 | nele.ai | IA | — | — | — | 2 : MK PD |  | faible | C150 |
| 2359 | nextdns | Autre | clé/jeton | — | — | 2 : NG PD |  | faible | C150 |
| 2360 | Octave | Développement, hébergement, supervision | — | — | — | 2 : MK PD |  | faible | C150 |
| 2361 | OneSimpleApi | Développement, hébergement, supervision | — | — | — | 2 : MK PD |  | faible | C150 |
| 2362 | Open Thesaurus | Autre | — | — | — | 2 : N8 PD |  | faible | C150 |
| 2363 | opencage | Autre | clé/jeton | [APIs.guru : opencagedata.com](https://api.apis.guru/v2/specs/opencagedata.com/1/swagger.json) | — | 2 : NG PD |  | faible | C150 |
| 2364 | osu | Autre | OAuth2 | — | — | 2 : NG PD |  | faible | C150 |
| 2365 | Oura | Autre | OAuth2 / clé/jeton | — | — | 2 : N8 NG |  | faible | C150 |
| 2366 | PDF API Hub | Développement, hébergement, supervision | — | — | — | 2 : MK PD |  | faible | C150 |
| 2367 | Peekalink | Autre | clé/jeton | — | — | 2 : N8 PD |  | faible | C150 |
| 2368 | Peliqan | Développement, hébergement, supervision | — | — | — | 2 : MK PD |  | faible | C151 |
| 2369 | Personal AI | IA | clé/jeton | — | — | 2 : AP MK |  | faible | C151 |
| 2370 | Pod AI | IA | — | — | — | 2 : MK PD |  | faible | C151 |
| 2371 | Post Bin | Autre | — | — | — | 2 : N8 PD |  | faible | C151 |
| 2372 | Predis.ai | Autre | clé/jeton | — | décl. AP 1 | 2 : AP PD |  | faible | C151 |
| 2373 | Productify.ai | IA | — | — | — | 2 : MK PD |  | faible | C151 |
| 2374 | PromptHub | Autre | clé/jeton | — | — | 2 : AP PD |  | faible | C151 |
| 2375 | PromptLayer | IA | — | — | — | 2 : MK PD |  | faible | C151 |
| 2376 | QuintaDB | Développement, hébergement, supervision | — | — | — | 2 : MK PD |  | faible | C151 |
| 2377 | radar | Autre | clé/jeton | — | — | 2 : NG PD |  | faible | C151 |
| 2378 | rapidapi | Développement, hébergement, supervision | clé/jeton | — | — | 2 : NG PD |  | faible | C151 |
| 2379 | rawg-video-games-database | Autre | clé/jeton | [APIs.guru : rawg.io](https://api.apis.guru/v2/specs/rawg.io/v1.0/openapi.json) | — | 2 : NG PD |  | faible | C151 |
| 2380 | Recall.ai | Développement, hébergement, supervision | clé/jeton / personnalisée | — | — | 2 : AP NG |  | faible | C151 |
| 2381 | render | Développement, hébergement, supervision | clé/jeton | — | — | 2 : NG PD |  | faible | C151 |
| 2382 | Roe AI | IA | personnalisée | — | — | 2 : AP MK |  | faible | C151 |
| 2383 | Rudderstack | Développement, hébergement, supervision | — | — | — | 2 : MK PD |  | faible | C152 |
| 2384 | Rundeck | Autre | clé/jeton | — | — | 2 : N8 PD |  | faible | C152 |
| 2385 | Security Scorecard | Autre | clé/jeton | — | — | 2 : N8 PD |  | faible | C152 |
| 2386 | Setmore | IA | deux étapes | — | — | 2 : MK NG |  | faible | C152 |
| 2387 | SmartThings | Objets connectés | — | — | — | 2 : MK PD |  | faible | C152 |
| 2388 | Stability AI | IA | personnalisée | — | — | 2 : AP MK |  | faible | C152 |
| 2389 | Storyblok | Autre | clé/jeton | — | — | 2 : N8 PD |  | faible | C152 |
| 2390 | Strapi | Autre | clé/jeton | — | — | 2 : N8 PD |  | faible | C152 |
| 2391 | tailscale | Développement, hébergement, supervision | clé/jeton / deux étapes | — | — | 2 : NG PD |  | faible | C152 |
| 2392 | TextCortex AI | IA | clé/jeton | — | — | 2 : AP MK |  | faible | C152 |
| 2393 | The Hive | Autre | clé/jeton | — | décl. N8 | 2 : N8 PD |  | faible | C152 |
| 2394 | Travis Ci | Autre | clé/jeton | — | — | 2 : N8 PD |  | faible | C152 |
| 2395 | Twake | Autre | clé/jeton | — | — | 2 : N8 PD |  | faible | C152 |
| 2396 | twelve-data | Autre | clé/jeton | — | — | 2 : NG PD |  | faible | C152 |
| 2397 | Upload to URL | Développement, hébergement, supervision | — | — | — | 2 : MK PD |  | faible | C152 |
| 2398 | Vadoo AI | IA | clé/jeton | — | — | 2 : AP MK |  | faible | C153 |
| 2399 | Vercel | Développement, hébergement, supervision | OAuth2 / clé/jeton / personnalisée | [APIs.guru : vercel.com](https://api.apis.guru/v2/specs/vercel.com/0.0.1/openapi.json) | — | 2 : AP NG |  | faible | C153 |
| 2400 | VirusTotal | Développement, hébergement, supervision | — | — | — | 2 : MK PD |  | faible | C153 |
| 2401 | watsonx.ai | IA | — | — | — | 2 : MK PD |  | faible | C153 |
| 2402 | Wekan | Autre | clé/jeton | — | — | 2 : N8 PD |  | faible | C153 |
| 2403 | YouTrack | Développement, hébergement, supervision | personnalisée | — | décl. AP 2 | 2 : AP MK |  | faible | C153 |
| 2404 | Zeplin | Autre | clé/jeton | — | décl. AP 2 | 2 : AP PD |  | faible | C153 |
| 2405 | Indy | Comptabilité, trésorerie, dépenses | — | — | — | 1 : ZP | 2523 | très fort | sans API publique |
| 2406 | API Entreprise | Administration, données publiques, entreprises | jeton (habilitation) | OpenAPI publiée | — | 0 : — |  | très fort | hors cible (administrations) |
| 2407 | API Particulier | Administration, données publiques, entreprises | jeton (habilitation) | OpenAPI publiée | — | 0 : — |  | très fort | hors cible (administrations) |
| 2408 | EBICS (banques françaises) | Banque, agrégation bancaire | certificats X.509 (protocole EBICS) | protocole XML, hors HTTP REST | — | 0 : — |  | très fort | hors modèle HTTP |
| 2409 | Net-entreprises (DSN) | Administration, données publiques, entreprises | certificat / compte | — | — | 0 : — |  | très fort | hors modèle HTTP |
| 2410 | ACD Groupe | Comptabilité, trésorerie, dépenses | — | — | — | 0 : — |  | très fort | sans API publique |
| 2411 | Alan | Paie, RH, temps, recrutement | — | — | — | 0 : — |  | très fort | sans API publique |
| 2412 | Archipad | BTP, chantier, terrain | — | — | — | 0 : — |  | très fort | sans API publique |
| 2413 | Batappli | BTP, chantier, terrain | — | — | — | 0 : — |  | très fort | sans API publique |
| 2414 | Batiprix | BTP, chantier, terrain | — | — | — | 0 : — |  | très fort | sans API publique |
| 2415 | Doctolib | Santé | — | — | — | 0 : — |  | très fort | sans API publique |
| 2416 | Dougs | Comptabilité, trésorerie, dépenses | — | — | — | 0 : — |  | très fort | sans API publique |
| 2417 | Eurecia | Paie, RH, temps, recrutement | — | — | — | 0 : — |  | très fort | sans API publique |
| 2418 | Extrabat | BTP, chantier, terrain | clé (sur demande) | — | — | 0 : — |  | très fort | sans API publique |
| 2419 | Fygr | Comptabilité, trésorerie, dépenses | — | — | — | 0 : — |  | très fort | sans API publique |
| 2420 | Graneet | BTP, chantier, terrain | — | — | — | 0 : — |  | très fort | sans API publique |
| 2421 | HelloWork | Paie, RH, temps, recrutement | — | — | — | 0 : — |  | très fort | sans API publique |
| 2422 | Henrri | Facturation, devis, facturation électronique | — | — | — | 0 : — |  | très fort | sans API publique |
| 2423 | Infogreffe | Administration, données publiques, entreprises | — | — | — | 0 : — |  | très fort | sans API publique |
| 2424 | Legalstart | Juridique | — | — | — | 0 : — |  | très fort | sans API publique |
| 2425 | Maiia | Santé | — | — | — | 0 : — |  | très fort | sans API publique |
| 2426 | Malt | Paie, RH, temps, recrutement | — | — | — | 0 : — |  | très fort | sans API publique |
| 2427 | Mooncard | Comptabilité, trésorerie, dépenses | — | — | — | 0 : — |  | très fort | sans API publique |
| 2428 | Obat | BTP, chantier, terrain | — | — | — | 0 : — |  | très fort | sans API publique |
| 2429 | Onaya | BTP, chantier, terrain | — | — | — | 0 : — |  | très fort | sans API publique |
| 2430 | OpenPaye | Paie, RH, temps, recrutement | — | — | — | 0 : — |  | très fort | sans API publique |
| 2431 | Planity | Agenda, rendez-vous, réservation | — | — | — | 0 : — |  | très fort | sans API publique |
| 2432 | Sage Batigest | BTP, chantier, terrain | — | — | — | 0 : — |  | très fort | sans API publique |
| 2433 | Tolteck | BTP, chantier, terrain | — | — | — | 0 : — |  | très fort | sans API publique |
| 2434 | WaveSoft | ERP, gestion commerciale | — | — | — | 0 : — |  | très fort | sans API publique |
| 2435 | Zervant | Facturation, devis, facturation électronique | — | — | — | 0 : — |  | très fort | sans API publique |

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
