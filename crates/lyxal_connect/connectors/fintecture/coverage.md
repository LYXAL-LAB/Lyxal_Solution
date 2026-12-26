# Couverture du connecteur `fintecture`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : 73 descriptions OpenAPI, version `3.0.0` (OpenAPI en 73 fichiers)
* Empreinte de la spécification : `sha256:b02ec4ce03c57fc4ffa12af10c5664a3ecb031004c01573a689f0cc753698e16`
* Source : https://doc.fintecture.com/reference (blocs OpenAPI des pages de la référence, extraits le 2026-12-23 ; non recopiés)
* Licence de la spécification : aucune licence déclarée par la référence : non recopiée dans le dépôt, lue pour les noms, chemins et schémas
* Version du connecteur : `0.1.0`
* Opérations : 11 générées, 62 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `payments` | `pis_connect_create` | `POST /pis/v2/connect` | write | — | json_pointer |
| `payments` | `pis_payment_get` | `GET /pis/v2/payments/{session_id}` | read | — | json_pointer |
| `payments` | `pis_payment_list` | `GET /pis/v2/payments` | read | next_url | json_pointer |
| `payments` | `pis_payment_refund_list` | `GET /pis/v2/payments/{session_id}/refunds` | read | — | json_pointer |
| `payments` | `pis_payment_update` | `PATCH /pis/v2/payments/{session_id}` | write | — | json_pointer |
| `payments` | `pis_refund_create` | `POST /pis/v2/refund` | write | — | json_pointer |
| `payments` | `pis_request_to_pay_create` | `POST /pis/v2/request-to-pay` | write | — | json_pointer |
| `settlements` | `pis_settlement_get` | `GET /pis/v2/settlements/{settlement_id}` | read | — | json_pointer |
| `settlements` | `pis_settlement_list` | `GET /pis/v2/settlements` | read | next_url | json_pointer |
| `transactions` | `pis_transaction_get` | `GET /pis/v2/transactions/{transaction_id}` | read | — | json_pointer |
| `transactions` | `pis_transaction_list` | `GET /pis/v2/transactions` | read | next_url | json_pointer |

## Opérations exclues

Hors du périmètre retenu (`[scope]` des réglages), par raison :

| Raison | Opérations |
| :--- | ---: |
| administration du compte (API OAC, bêta) : autre client OAuth (identifiant oac_) et autres portées ; la création d'une application rend son secret (ROADMAP.md) | 30 |
| clients et vérifications : portée customers, absente du jeton de portée pis du moyen (ROADMAP.md) | 9 |
| information sur les comptes (AIS) : jeton d'un utilisateur par un parcours d'autorisation propre à chaque banque (code rendu par /ais/v1/provider/{provider_id}/authorize, hors OAuth 2.0 standard) ou en-tête app_id seul (ROADMAP.md) | 9 |
| ressources (banques, application, comptes de test) : authentifiées par l'en-tête app_id seul, sans jeton — autre moyen, non signé (ROADMAP.md) | 5 |
| mandats électroniques : portée e-mandates, absente du jeton de portée pis du moyen (ROADMAP.md) | 4 |
| demande et renouvellement de jeton : reçoit le secret de l'application et rend un jeton (un secret ne passe jamais par une opération déclarée ; la demande de jeton est faite par le moyen) | 2 |
| simulation d'événements du bac à sable (sans objet en production) | 2 |
| virement sortant : portée payout d'une application de paiement sortant inscrite à part ; le moyen demande la seule portée pis (ROADMAP.md) | 1 |

## Écarts depuis la génération précédente

Première génération (version `0.1.0`, spécification `3.0.0`).

## Points à relire

- [x] `auth` : moyens oauth2_client_credentials : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai pis_payment_list ; « qui suis-je » absent
- [x] `cases` : pis_payment_list : entrées du cas fixées par les réglages (filter_date_from, filter_date_to, filter_execution_date) ; pis_transaction_list : entrées du cas fixées par les réglages (filter_date_from, filter_date_to) ; textes d'exemple remplacés par des textes fictifs ([cases.replace]) : 5
- [x] `i18n` : clés lyxal_i18n connect.fintecture.name, connect.fintecture.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : en-tête date non repris (réglages [inputs] headers_omitted) ; en-tête digest non repris (réglages [inputs] headers_omitted) ; en-tête signature non repris (réglages [inputs] headers_omitted) ; en-tête x-request-id non repris (réglages [inputs] headers_omitted) ; pis_connect_create.data.attributes.beneficiary : oneOf : forme la plus large (taille sérialisée bornée) ; pis_connect_create.data.attributes.currency : règle currency_code déduite du nom ; pis_connect_create.data.attributes.execution_date : format date contredit par l'exemple, écarté ; pis_connect_create.meta.delivery_address.country : règle country_code_iso2 déduite du nom ; pis_connect_create.meta.psu_address.country : règle country_code_iso2 déduite du nom ; pis_connect_create.x_country : règle country_code_iso2 déduite du nom ; pis_payment_list.filter_date_from : format date contredit par l'exemple, écarté ; pis_payment_list.filter_date_to : format date contredit par l'exemple, écarté ; pis_payment_list.filter_execution_date : format date contredit par l'exemple, écarté ; pis_payment_update.meta : anyOf : forme la plus large (taille sérialisée bornée) ; pis_request_to_pay_create.data.attributes.beneficiary : oneOf : forme la plus large (taille sérialisée bornée) ; pis_request_to_pay_create.data.attributes.currency : règle currency_code déduite du nom ; pis_request_to_pay_create.data.attributes.execution_date : format date contredit par l'exemple, écarté ; pis_request_to_pay_create.meta.created_by : motif remplacé par les réglages ([inputs.body_patterns]) ; pis_request_to_pay_create.meta.delivery_address.country : règle country_code_iso2 déduite du nom ; pis_request_to_pay_create.meta.psu_address.country : règle country_code_iso2 déduite du nom ; pis_request_to_pay_create.x_country : règle country_code_iso2 déduite du nom ; pis_transaction_list.filter_date_from : format date contredit par l'exemple, écarté ; pis_transaction_list.filter_date_to : format date contredit par l'exemple, écarté
- [x] `license` : licence de la spécification : aucune licence déclarée par la référence : non recopiée dans le dépôt, lue pour les noms, chemins et schémas
- [x] `pagination` : pis_payment_refund_list : liste sans pagination reconnue (none)
- [x] `rate_limit` : débit non déclaré (documentation du service) et limites des réponses (4 Mio)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : pis_connect_create, pis_payment_update, pis_refund_create, pis_request_to_pay_create
