# `lyxal_connect` — feuille de route

Évolutions à venir, d'après le plan validé ([`implementation_plan.md`](implementation_plan.md),
§17). Ce qui existe est décrit par le [`README.md`](README.md).

## PR 2 — autorisation, jetons, hébergement

* Sous-plan `lyxal_secrets` : sorte `managed_token` (plan §8.8, décision L30).
* `OAuthFlow` (début, retour, échange du code par `lyxal_outbound`, réautorisation), `TokenSource`
  (cache, renouvellement réservé), connexions par clé avec opération d'essai, révocation.
* Hébergement par `lyxal-server` : `ConnectModule`, section `[connect]` (`public_base_url` =
  domaine de la console, clé de l'accès `lyxal_connect_runner`), `ConnectorRunner::install_access`
  au démarrage, routes `/api/v1/connect/oauth/*`, `/connections`, tâches `connect.refresh` et
  `connect.purge`, sonde `ConnectHealthCheck`.
* Sonde : comparaison des tables de la base aux tables déclarées par les manifestes (repli du
  mode strict, voir le `README.md`) ; connecteurs dont la version en service ne vient pas du
  binaire.
* `apps/lyxal-server/README.md` et `docs/PRODUCTION-CHECKLIST.md` : réseau sortant de SurrealDB
  fermé, clé de l'accès des connecteurs, qui détient `connect.definition.publish`.

## PR 3 — exécution et connecteurs de la V1

* `Catalog`, `ConnectClient::execute` (préparation, fonctions du connecteur, transport par
  `lyxal_outbound`, classes, pagination par `next`), route `POST /api/v1/connect/definitions`.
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

* Mode strict de la base : possible si `lyxal_error` définit `error_definition` avant que
  `lyxal_core` écrive ses définitions d'erreurs (ordre du socle, `lyxal_runtime`).
* Calcul des fonctions de connecteurs : le `TIMEOUT` d'instruction ne l'interrompt pas (README) ;
  bornes possibles à décider (règles supplémentaires du contrôle, relecture obligatoire).
