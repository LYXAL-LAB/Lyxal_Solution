# Couverture du connecteur `bridge`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : 43 descriptions OpenAPI, version `2025-01-15` (OpenAPI en 43 fichiers)
* Empreinte de la spécification : `sha256:909e70b5099d8c67b8245338c84c0c8a92b222031f3ef290b5ef88fd3c3e6342`
* Source : https://docs.bridgeapi.io/reference (blocs OpenAPI des pages de la référence, version 2025-01-15 de l'API, extraits le 2026-12-23 ; non recopiés)
* Licence de la spécification : licence « Proprietary » déclarée par les blocs : non recopiés dans le dépôt, lus pour les noms, chemins et schémas
* Version du connecteur : `0.1.1`
* Opérations : 41 générées, 2 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `accounts` | `account_get` | `GET /v3/aggregation/accounts/{id}` | read | — | json_pointer |
| `accounts` | `account_information_list` | `GET /v3/aggregation/accounts-information` | read | — | json_pointer |
| `accounts` | `account_list` | `GET /v3/aggregation/accounts` | read | next_url | json_pointer |
| `applications` | `application_create` | `POST /v3/applications` | write | — | json_pointer |
| `categories` | `category_get` | `GET /v3/aggregation/categories/{id}` | read | — | json_pointer |
| `categories` | `category_list` | `GET /v3/aggregation/categories` | read | next_url | json_pointer |
| `categories` | `insight_get` | `GET /v3/aggregation/insights/category` | read | — | json_pointer |
| `guidance` | `guidance_consent_create` | `POST /v3/guidance/consents` | write | — | json_pointer |
| `guidance` | `guidance_consent_delete` | `DELETE /v3/guidance/consents/{user_uuid}` | write | — | json_pointer |
| `guidance` | `guidance_report_get` | `GET /v3/guidance/reports/latest` | read | — | json_pointer |
| `guidance` | `guidance_session_create` | `POST /v3/guidance/guidance-sessions` | write | — | json_pointer |
| `items` | `item_delete` | `DELETE /v3/aggregation/items/{id}` | write | — | json_pointer |
| `items` | `item_get` | `GET /v3/aggregation/items/{id}` | read | — | json_pointer |
| `items` | `item_list` | `GET /v3/aggregation/items` | read | next_url | json_pointer |
| `payment_account` | `beneficiary_list` | `GET /v3/payment/payment-account/beneficiaries` | read | next_url | json_pointer |
| `payment_account` | `payout_create` | `POST /v3/payment/payment-account/payouts` | write | — | json_pointer |
| `payment_account` | `payout_get` | `GET /v3/payment/payment-account/payouts/{id}` | read | — | json_pointer |
| `payment_account` | `payout_list` | `GET /v3/payment/payment-account/payouts` | read | next_url | json_pointer |
| `payment_account` | `refund_create` | `POST /v3/payment/payment-account/refunds` | write | — | json_pointer |
| `payment_account` | `refund_get` | `GET /v3/payment/payment-account/refunds/{id}` | read | — | json_pointer |
| `payment_account` | `refund_list` | `GET /v3/payment/payment-account/refunds` | read | next_url | json_pointer |
| `payment_links` | `payment_link_create` | `POST /v3/payment/payment-links` | write | — | json_pointer |
| `payment_links` | `payment_link_get` | `GET /v3/payment/payment-links/{id}` | read | — | json_pointer |
| `payment_links` | `payment_link_list` | `GET /v3/payment/payment-links` | read | next_url | json_pointer |
| `payment_links` | `payment_link_revoke` | `POST /v3/payment/payment-links/{id}/revoke` | write | — | json_pointer |
| `payment_requests` | `payment_consent_create` | `POST /v3/payment/consents` | write | — | json_pointer |
| `payment_requests` | `payment_request_create` | `POST /v3/payment/payment-requests` | write | — | json_pointer |
| `payment_requests` | `payment_request_get` | `GET /v3/payment/payment-requests/{id}` | read | — | json_pointer |
| `payment_requests` | `payment_request_list` | `GET /v3/payment/payment-requests` | read | next_url | json_pointer |
| `providers` | `provider_get` | `GET /v3/providers/{id}` | read | — | json_pointer |
| `providers` | `provider_list` | `GET /v3/providers` | read | next_url | json_pointer |
| `sessions` | `connect_session_create` | `POST /v3/aggregation/connect-sessions` | write | — | json_pointer |
| `sessions` | `user_management_session_create` | `POST /v3/aggregation/user-management-sessions` | write | — | json_pointer |
| `stocks` | `stock_get` | `GET /v3/aggregation/stocks/{id}` | read | — | json_pointer |
| `stocks` | `stock_list` | `GET /v3/aggregation/stocks` | read | next_url | json_pointer |
| `transactions` | `transaction_get` | `GET /v3/aggregation/transactions/{id}` | read | — | json_pointer |
| `transactions` | `transaction_list` | `GET /v3/aggregation/transactions` | read | next_url | json_pointer |
| `users` | `user_create` | `POST /v3/aggregation/users` | write | — | json_pointer |
| `users` | `user_delete` | `DELETE /v3/aggregation/users/{uuid}` | write | — | json_pointer |
| `users` | `user_get` | `GET /v3/aggregation/users/{uuid}` | read | — | json_pointer |
| `users` | `user_list` | `GET /v3/aggregation/users` | read | next_url | json_pointer |

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `GET /v3/aggregation/transactions/{transactionId}/attachments/{attachmentId}` | la réponse porte une adresse de téléchargement qui donne le fichier sans autre authentification (une opération ne rend jamais de secret) ; téléchargement d'un autre hôte, non déclaré | réglages |
| `POST /v3/aggregation/authorization/token` | appel de connexion du moyen « session » (jeton d'un utilisateur), tenu par lyxal_connect (jeton gardé en mémoire par nœud), jamais une opération : une opération ne rend jamais de jeton | réglages |

## Écarts depuis la génération précédente

Version `0.1.1` (spécification `2025-01-15`) : ajouts ou modifications compatibles.
* Modifiées : `account_list`, `beneficiary_list`, `category_list`, `item_list`, `payment_link_list`, `payment_request_list`, `payout_list`, `provider_list`, `refund_list`, `stock_list`, `transaction_list`, `user_list`

## Points à relire

- [x] `auth` : moyens session, composite_key : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai provider_list ; « qui suis-je » absent
- [x] `cases` : textes d'exemple remplacés par des textes fictifs ([cases.replace]) : 17
- [x] `core` : règle manquante du Core (signalée au CTO, non ajoutée) : uuid en texte (la règle uuid du Core n'accepte qu'un UUID natif) : remplacé par regex
- [x] `i18n` : clés lyxal_i18n connect.bridge.name, connect.bridge.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : guidance_consent_create.contact_phone_number : règle phone déduite du nom ; guidance_consent_create.country_code : règle country_code_iso2 déduite du nom ; guidance_session_create.contact_phone_number : règle phone déduite du nom ; guidance_session_create.country_code : règle country_code_iso2 déduite du nom
- [x] `license` : licence de la spécification : licence « Proprietary » déclarée par les blocs : non recopiés dans le dépôt, lus pour les noms, chemins et schémas
- [x] `pagination` : account_information_list : liste sans pagination reconnue (none)
- [x] `polling` : déclencheurs polling proposés (opération de liste à réponse propre { items, cursor }, CONNECTORS.md §15) : stock_list (since); transaction_list (since); payment_link_list (since); payment_request_list (since)
- [x] `rate_limit` : débit déclaré : {"burst": 60, "per_second": 1} (documentation du service) et limites des réponses (4 Mio)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : application_create, connect_session_create, guidance_consent_create, guidance_consent_delete, guidance_session_create, item_delete, payment_consent_create, payment_link_create, payment_link_revoke, payment_request_create, payout_create, refund_create, user_create, user_delete, user_management_session_create
