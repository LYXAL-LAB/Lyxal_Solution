# `lyxal_connect` — feuille de route

Évolutions à venir, d'après le plan validé ([`implementation_plan.md`](implementation_plan.md),
§17). Ce qui existe est décrit par le [`README.md`](README.md).

## PR 3 — exécution et connecteurs de la V1

* `Catalog`, `ConnectClient::execute` (préparation, fonctions du connecteur, transport par
  `lyxal_outbound`, jeton par `TokenSource`, classes, pagination par `next`), route
  `POST /api/v1/connect/definitions`.
* Opération d'essai et route `POST /api/v1/connect/connections/{id}/test` : activation d'une
  connexion par clé (`fn::connect_connection_activate`) ; compte extérieur lu par une opération
  `whoami` quand la réponse du point de jeton ne le porte pas.
* `client_credentials` et compte de service : jeton en mémoire seulement (`lyxal_outbound`).
* Recherche plein texte du catalogue (libellés `fr` et `en`).
* Mesure des allers-retours SurrealDB d'un appel (plan §4).
* Connecteurs HTTP générique, Google, Microsoft Graph, Slack, Stripe (`connectors/*.surql`), cas
  enregistrés SurrealQL et Rust, `scripts/connect/openapi_draft.py` ; `CONNECTORS.md` complété.

## PR 4 — webhooks entrants

Réception (`POST /api/v1/connect/webhooks/<clé>`), schémas de vérification et poignées de main,
abonnements Google et Microsoft, tâche `connect.webhook_renew`, webhook générique.

## PR 5 — déclencheurs par interrogation

`connect_poll_state`, tâche `connect.poll`, Gmail et Agenda ; `CONNECTORS.md` complété.

## PR 6 — essais réels

Comptes d'essai fournis par le CTO ; retrait du plan et de la recherche (ce qui reste vrai repris
dans le `README.md` et `CONNECTORS.md`).

## Points soumis au CTO

* Destruction immédiate d'un secret **ordinaire** (clé d'API, mot de passe) à la suppression
  d'une connexion : aujourd'hui suppression douce, la protection contre la purge s'applique
  (plan §8.6, §21).
