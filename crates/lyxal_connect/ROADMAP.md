# `lyxal_connect` — feuille de route

Évolutions à venir, d'après le plan validé ([`implementation_plan.md`](implementation_plan.md),
§17). Ce qui existe est décrit par le [`README.md`](README.md).

## PR 6 — essais réels

Comptes d'essai fournis par le CTO (Google Cloud en mode « test », Microsoft Entra, espace
Slack d'essai, Stripe en mode test) : un parcours complet par connecteur, renouvellement,
révocation, webhook réel (signature Slack et Stripe, défi `url_verification`, poignée de main
`validationToken` et cycle de vie de Microsoft, message `sync` d'un canal Google, création d'un
point Stripe par l'API) ; confirmation des règles des fournisseurs écrites de mémoire (forme
des portées rendues par Microsoft, erreurs de Google, débit, durées maximales des canaux et
abonnements) ; interrogation réelle de Gmail (`historyId`, `404` d'un historique trop ancien) et
de l'Agenda (`syncToken`, conditions de la synchronisation complète, `410 Gone`) ; suppression
réelle des abonnements d'une connexion supprimée (arrêt d'un canal Google, suppression d'un
abonnement Graph et d'un point Stripe) ; retrait du plan et de la recherche
(ce qui reste vrai repris dans le `README.md` et `CONNECTORS.md`).

Décisions du CTO pour la PR 6 (points d'arrivée des webhooks) :

* **réafficher l'adresse d'un point d'arrivée** existant (aujourd'hui rendue une seule fois à la
  création) : la clé de l'adresse est gardée avec le secret de signature dans `lyxal_secrets`
  (`{ secret, key }`) ; route au nom de l'appelant (`connect.webhook.manage`), lecture tracée ;
* **faire tourner le secret de signature** d'un point d'arrivée (point manuel : nouveau secret
  tiré par Lyxal et rendu une fois ; abonnement : canal ou abonnement recréé avec le nouveau
  jeton), sans coupure : deux secrets acceptés pendant un délai, puis l'ancien détruit.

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
* Webhooks : notifications « riches » chiffrées de Microsoft (plan §19) ; GitHub (signature
  `sha256=` sans horodatage, déjà permise par `hmac_sha256_hex`) ; débit partagé entre les nœuds ;
  reprise par la tâche `connect.purge` de la suppression chez le fournisseur des abonnements d'une
  connexion supprimée (aujourd'hui faite au mieux une fois, à la suppression ou à son rejeu).
* Interrogation : autres déclencheurs `polling` (Microsoft Graph par requête delta, Stripe par
  `starting_after` en complément des webhooks, Drive par `changes.getStartPageToken`) ; poussée
  Gmail par Pub/Sub (demande `RsaPublicKey::from_jwk` dans `lyxal_crypto`, décision L26) ;
  intervalle modifiable d'un abonnement existant (aujourd'hui : désabonner puis réabonner) ;
  compteurs des passes exportés vers les mesures de l'hôte (aujourd'hui : résultat de chaque
  exécution de `connect.poll` et sonde).

## Points soumis au CTO

* Décisions prises en PR 5, absentes du plan (README, « Décisions prises en PR 5 ») : droit
  `connect.webhook.manage` pour les abonnements d'interrogation, passe au nom de l'auteur, une page
  par appel et par écriture (10 pages par passe), curseur gardé en fin de passe, contrat
  `{ items, cursor }` et code `CONNECT_POLL_CURSOR_INVALID` ajouté à la liste fermée, un événement
  par lot, boîte d'arrivée à source (`webhook` ou `poll`), intervalle doublé à chaque échec
  (6 h au plus), seuils de la sonde (15 minutes de retard, 5 échecs de suite), contexte
  `teardown` de la suppression d'une connexion.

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
