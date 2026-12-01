# `lyxal_connect` — feuille de route

Évolutions à venir, d'après le plan validé ([`implementation_plan.md`](implementation_plan.md),
§17). Ce qui existe est décrit par le [`README.md`](README.md).

## PR 5 — déclencheurs par interrogation

`connect_poll_state`, tâche `connect.poll`, Gmail (`historyId`) et Agenda (`syncToken`) ;
`CONNECTORS.md` complété.

## PR 6 — essais réels

Comptes d'essai fournis par le CTO (Google Cloud en mode « test », Microsoft Entra, espace
Slack d'essai, Stripe en mode test) : un parcours complet par connecteur, renouvellement,
révocation, webhook réel (signature Slack et Stripe, défi `url_verification`, poignée de main
`validationToken` et cycle de vie de Microsoft, message `sync` d'un canal Google, création d'un
point Stripe par l'API) ; confirmation des règles des fournisseurs écrites de mémoire (forme
des portées rendues par Microsoft, erreurs de Google, débit, durées maximales des canaux et
abonnements) ; retrait du plan et de la recherche
(ce qui reste vrai repris dans le `README.md` et `CONNECTORS.md`).

## Plus tard (plan §19)

* Compte de service Google (assertion JWT, délégation à l'échelle du domaine) : V1.1.
* `client_credentials` des connecteurs du catalogue (Microsoft Graph en permissions d'application) :
  l'exécution le sait faire (`ConnectClient`, jeton en mémoire), mais l'adresse de jeton propre
  au locataire (`https://login.microsoftonline.com/<locataire>/…`) demande une adresse déclarée
  paramétrée par l'application, à décider.
* Connecteur HTTP générique : OAuth 2.0 (code et `client_credentials`) à adresses saisies, nom
  de l'en-tête de la clé choisi par la connexion (aujourd'hui `X-API-Key` ou le paramètre
  `api_key`).
* `ConnectMetrics` (compteurs d'appels par connecteur, version et classe ; durées) : les durées
  sont rendues par chaque appel (`CallTimings`) et journalisées ; les compteurs exportés restent à
  brancher sur les mesures de l'hôte.
* Étiquette de sous-domaine déclarée (`{tenant}.zendesk.com`, plan §5.1) : aucun connecteur de la
  V1 n'en a besoin.
* Webhooks : rotation du secret d'un point d'arrivée sans coupure (deux secrets acceptés un
  temps) ; affichage de l'adresse d'un point existant (aujourd'hui rendue une seule fois) ;
  suppression chez le fournisseur des abonnements d'une connexion supprimée (aujourd'hui : jeton
  révoqué, notifications en `404` jusqu'à l'échéance ; point Stripe désactivé par Stripe) ;
  notifications « riches » chiffrées de Microsoft (plan §19) ; GitHub (signature `sha256=` sans
  horodatage, déjà permise par `hmac_sha256_hex`) ; débit partagé entre les nœuds.

## Points soumis au CTO

* Décisions prises en PR 4, absentes du plan (README, « Décisions prises en PR 4 ») : routes
  `/api/v1/connect/endpoints`, connecteur `webhook` de réception seule, vérification `none`
  retirée, cycle de vie des abonnements écrit en Rust (schéma `stripe_webhook_endpoint` ajouté),
  clé de l'adresse gardée avec le secret de signature, abonnements tenus au nom de l'auteur du
  point, message d'un espace Slack sans connexion accepté sans être rangé.
* Coût mesuré d'un appel (README, « Mesure des allers-retours ») : les deux fonctions du
  connecteur coûtent moins de 5 ms ; la préparation (≈ 20 à 30 ms, moteur de validation du Core)
  et la lecture d'une valeur saisie dans `lyxal_secrets` (≈ 33 à 50 ms : ticket de lecture et
  entrée de journal à chaque lecture) dominent. Remèdes possibles, non appliqués : cache court en
  mémoire des valeurs saisies (clés d'API) sur le modèle du jeton OAuth, ou lecture sans ticket
  pour le consommateur annoncé comme pour `managed_token` ; regroupement de la préparation et de
  la fonction de requête en une instruction. Mesure à refaire en compilation optimisée et sur un
  serveur distant.
* Encodeur `multipart_related` ajouté à la liste fermée (téléversement Google Drive) : SurrealQL
  n'a pas de sérialisation JSON pour fabriquer la partie des métadonnées.
