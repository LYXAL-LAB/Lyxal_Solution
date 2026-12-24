# Couverture du connecteur `test_openapi`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : Atelier d'essai, version `2026.12.1` (OpenAPI 3.1.0)
* Empreinte de la spécification : `sha256:e820d93a201e5a1196d94d4ef8cac7becaf893e3c7410d88aeb1ecdbc0427cd8`
* Source : crates/lyxal_connect/tests/fixtures/openapi/test_openapi.json (écrite pour les essais)
* Licence de la spécification : écrite pour Lyxal (essais), MIT OR Apache-2.0
* Version du connecteur : `0.1.2`
* Opérations : 23 générées, 4 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `account` | `account_get` | `GET /v1/account` | read | — | json_pointer |
| `account` | `document_list` | `GET /v1/documents` | read | next_url | json_pointer |
| `account` | `event_list` | `GET /v1/events` | read | page_token | json_pointer |
| `account` | `ledger_list` | `GET /v1/ledgers` | read | offset_limit | json_pointer |
| `account` | `organization_list` | `GET /v1/organizations` | read | cursor_param | json_pointer |
| `account` | `statement_list` | `GET /v1/statements` | read | — | success_code |
| `account` | `supplier_list` | `GET /v1/suppliers` | read | page_number | json_pointer |
| `account` | `transfer_list` | `GET /v1/transfers` | read | next_url | json_pointer |
| `billing` | `invoice_line_list` | `GET /v1/invoices/{invoice_id}/lines` | read | offset_limit | json_pointer |
| `billing` | `invoice_list` | `GET /v1/invoices` | read | page_number | json_pointer |
| `billing` | `invoice_send` | `POST /v1/invoices/{invoice_id}/send` | write | — | json_pointer |
| `billing` | `payment_list` | `GET /v1/payments` | read | link_header | json_pointer |
| `billing` | `payment_refund` | `POST /v1/payments/{payment_id}/refund` | write | — | json_pointer |
| `clients` | `client_create` | `POST /v1/clients` | write | — | json_pointer |
| `clients` | `client_delete` | `DELETE /v1/clients/{client_id}` | write | — | json_pointer |
| `clients` | `client_get` | `GET /v1/clients/{client_id}` | read | — | json_pointer |
| `clients` | `client_list` | `GET /v1/clients` | read | cursor_param | json_pointer |
| `clients` | `client_update` | `PATCH /v1/clients/{client_id}` | write | — | json_pointer |
| `workshops` | `workshop_create` | `POST /v1/workshops` | write | — | json_pointer |
| `workshops` | `workshop_list` | `GET /v1/workshops` | read | next_url | json_pointer |
| `workshops` | `workshop_places` | `POST /v1/workshops/{workshop_id}/places` | write | — | json_pointer |
| `workshops` | `workshop_publish` | `PATCH /v1/published-workshops/{workshop_id}` | write | — | json_pointer |
| `workshops` | `workshop_update` | `PATCH /v1/workshops/{workshop_id}` | write | — | json_pointer |

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `DELETE /v1/admin/purge` | purge de toutes les données : jamais offerte aux automatisations | réglages |
| `GET /v1/legacy/clients` | dépréciée par la spécification | automatique |
| `HEAD /v1/clients` | méthode HEAD non prise en charge par le transport | automatique |
| `POST /v1/documents` | corps multipart/form-data : fonction propre ou encodeur à écrire à la main | automatique |

## Écarts depuis la génération précédente

Version `0.1.2` (spécification `2026.12.1`) : ajouts ou modifications compatibles.
* Ajoutées : `workshop_create`, `workshop_list`, `workshop_places`, `workshop_publish`, `workshop_update`
* En-tête modifié (`connector.json`).

## Points à relire

- [x] `auth` : moyens bearer, oauth2_code : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai account_get ; « qui suis-je » account_get
- [x] `core` : règle manquante du Core (signalée au CTO, non ajoutée) : uuid en texte (la règle uuid du Core n'accepte qu'un UUID natif) : remplacé par regex
- [x] `excluded` : exclusions automatiques à confirmer (ou opérations à écrire à la main) : GET /v1/legacy/clients, HEAD /v1/clients, POST /v1/documents
- [x] `i18n` : clés lyxal_i18n connect.test_openapi.name, connect.test_openapi.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : POST /v1/workshops/{workshop_id}/places : corps JSON:API gardé avec son enveloppe (liste, union ou membres hors de type, id, attributes, relationships) ; client_create.address.country : règle country_code_iso2 déduite du nom ; client_create.phone : règle phone déduite du nom ; client_create.siret : règle luhn déduite du nom ; client_update.address.country : règle country_code_iso2 déduite du nom ; client_update.phone : règle phone déduite du nom ; client_update.siret : règle luhn déduite du nom ; supplier_list.page_size : valeur par défaut 20 (réglages [inputs.defaults])
- [x] `license` : licence de la spécification : écrite pour Lyxal (essais), MIT OR Apache-2.0
- [x] `polling` : déclencheurs polling proposés (opération de liste à réponse propre { items, cursor }, CONNECTORS.md §15) : client_list (created[gte]); invoice_list (updated_since)
- [x] `rate_limit` : débit déclaré : {"level": "connection", "per_second": 10} (documentation du service) et limites des réponses (4 Mio)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : client_delete, payment_refund
- [x] `webhooks` : webhooks lus (vérification, poignée de main et cycle de vie à écrire à la main, CONNECTORS.md §14) : invoice.paid
