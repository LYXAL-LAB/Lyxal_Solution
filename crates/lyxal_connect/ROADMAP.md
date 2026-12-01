# `lyxal_connect` — feuille de route

Évolutions à venir, d'après le plan du programme « catalogue complet »
([`implementation_plan.md`](implementation_plan.md), validé par le CTO) et l'inventaire des
services ([`CATALOGUE_INVENTAIRE.md`](CATALOGUE_INVENTAIRE.md)). Ce qui existe est décrit par le
[`README.md`](README.md).

Décision du CTO (2026-12-01) : les essais réels attendent que **tout le catalogue soit terminé** ;
chaque connecteur couvre **son service complet** ; le catalogue vise **tous les connecteurs
possibles**.

## Lot A — finir le socle (validé par le CTO)

A1 (format à grande échelle) est fait : voir le `README.md`. Mesures faites sur le moteur
embarqué (README, « Mesure à l'échelle ») : paquet de 1 500 opérations enregistré en 11,6 s et
installé en 23,8 s, recherche sur 51 000 opérations en plus d'une seconde. Reste à mesurer : limite
de taille d'un message WebSocket du SDK pour une installation, serveur distant.

* **A1 bis (à décider par le CTO, avant le lot B)** : enregistrement et installation par lots
  (une instruction `INSERT` des lignes d'opérations, contrôle par le moteur du Core une fois par
  paquet plutôt qu'une fois par opération), recherche sur un seul champ indexé (textes `fr` et
  `en` réunis, sans `OR` de deux index), puis mesure refaite.

* **A2** : adresses paramétrées (sous-domaine, région, locataire, adresse rendue par le jeton) ;
  Microsoft `client_credentials` à point de jeton propre au locataire ; connecteur HTTP générique
  avec OAuth 2.0 (code et `client_credentials`) à adresses saisies et nom de l'en-tête de la clé
  choisi par la connexion.
* **A3** : compte de service Google (assertion JWT, délégation à l'échelle du domaine).
* **A4** : réafficher l'adresse d'un point d'arrivée (route au nom de l'appelant,
  `connect.webhook.manage`, lecture tracée) ; faire tourner son secret sans coupure (deux secrets
  acceptés pendant un délai, puis l'ancien détruit) ; vérification HMAC paramétrée et poignées de
  main `GET` ; abonnements chez le fournisseur du lot B.
* **A5** : interrogation de Microsoft Graph (requête delta), de Stripe (événements) et de Drive
  (`changes`) ; intervalle modifiable d'un abonnement ; reprise par `connect.purge` des
  suppressions chez le fournisseur restées en échec.
* **A6** : compteurs d'utilisation (mesures de l'hôte ; cumuls par organisation et par jour en base,
  écrits par lots).
* **A7** : authentifications du catalogue (application GitHub, clé composée, AWS SigV4).

## Chaîne de génération

* **G1** : `scripts/connect/generate.py` (issu de `openapi_draft.py`) : paquet conforme au contrôle
  depuis OpenAPI, services complets, entrées au format de `lyxal_core`, pagination, erreurs,
  déclencheurs `polling`, cas enregistrés générés, rapport de couverture, relecture outillée.
* **G2** : GraphQL, Google Discovery, Dropbox Stone.
* **G3** : suivi des spécifications publiées, documentation (`CONNECTORS.md`).

## Lot B — nouveaux connecteurs (validé par le CTO)

Qonto, Pennylane, HubSpot, Brevo, Notion, GitHub, Shopify, WhatsApp Business, Dropbox : services
complets (plan §7), en trois PR.

## Complétion des connecteurs de la V1

Stripe (toute l'API), Slack (Web API), Google (35 services), Microsoft (29 services de Graph).

## Lots C

153 lots de ≈ 15 connecteurs, par intérêt pour la France puis par demande (inventaire, colonne
« Lot ») : C1 à C7 services français (facturation électronique et Chorus Pro, paie, compta,
signature, banque, logistique, BTP, administration) ; C7 à C29 intérêt fort ; C30 à C122 moyen ;
C123 à C153 faible ; puis la longue traîne à la demande.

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
* Débit des webhooks partagé entre les nœuds.
* OAuth 1.0a et certificat client TLS (besoins `lyxal_crypto`, plan §10.4) ; protocoles hors HTTP
  (EBICS, DSN) dans un plan propre.
* Écran de la console et éditeur de connecteurs (charte §15).

## Points soumis au CTO

* Décisions prises en PR A1, absentes du plan (README, « Décisions prises en PR A1 ») : cas
  enregistrés hors du paquet, lignes d'opérations par version avec `listed`, recherche sans tri
  par pertinence (`search::score` échoue sur un `OR` en 3.3.4), littéral `{ "$value" }`, clés de
  la page suivante, publication à chaud en JSON `{ files }` enregistrée après installation,
  installation par les routes de l'hôte, tâche `connect.catalog_install` nocturne, sonde limitée
  aux tables du module, codes `CONNECT_PACKAGE_INVALID` et `CONNECT_DEFINITION_FORBIDDEN_STATEMENT`.
* Réinstallation d'un paquet changé par une release au moment d'une exécution (aujourd'hui : tâche
  nocturne et lancement après l'enregistrement de la release) : à décider.
* Hors du module : `lyxal_runtime` lit `(INFO FOR DB).functions` à chaque démarrage (2,4 s mesurées
  avec 40 000 fonctions) ; remède proposé au plan §3.4.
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
