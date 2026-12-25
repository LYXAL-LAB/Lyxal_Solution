# Couverture du connecteur `spendesk`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : Spendesk Public API, version `1.0` (OpenAPI 3.1.0)
* Empreinte de la spécification : `sha256:13861b31d1244b39ea6ad66ad1fedf9865223f10a7836a0caa7cfccd905139ea`
* Source : https://developer.spendesk.com/openapi/spendesk-public-api.json (téléchargée le 2026-12-22, non recopiée)
* Licence de la spécification : aucune licence déclarée par la description : non recopiée dans le dépôt, lue pour les noms, chemins et schémas
* Version du connecteur : `0.1.1`
* Opérations : 105 générées, 19 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `accounting_exports` | `export_result_create` | `POST /v1/experimental/export-results` | write | — | http_status |
| `accounting_exports` | `export_status_get` | `GET /v1/experimental/integrations/export-status` | read | — | http_status |
| `accounting_exports` | `external_reference_list` | `GET /v1/experimental/external-references` | read | — | http_status |
| `accounting_exports` | `external_reference_upsert` | `POST /v1/experimental/external-references` | write | — | http_status |
| `accounting_exports` | `journal_create` | `POST /v1/experimental/journals` | write | — | http_status |
| `accounting_exports` | `journal_get` | `GET /v1/experimental/journals/{key}` | read | — | http_status |
| `accounting_exports` | `journal_template_list` | `GET /v1/experimental/journals/templates` | read | — | http_status |
| `analytical` | `analytical_field_create` | `POST /v2/analytical-fields` | write | — | http_status |
| `analytical` | `analytical_field_delete` | `DELETE /v2/analytical-fields/{fieldId}` | write | — | http_status |
| `analytical` | `analytical_field_get` | `GET /v2/analytical-fields/{fieldId}` | read | — | http_status |
| `analytical` | `analytical_field_list` | `GET /v1/analytical-fields` | read | page_number | http_status |
| `analytical` | `analytical_field_update` | `PATCH /v2/analytical-fields/{fieldId}` | write | — | http_status |
| `analytical` | `analytical_field_v2_list` | `GET /v2/analytical-fields` | read | page_number | http_status |
| `analytical` | `analytical_field_value_create` | `POST /v2/analytical-fields/{fieldId}/values` | write | — | http_status |
| `analytical` | `analytical_field_value_delete` | `DELETE /v2/analytical-fields/{fieldId}/values/{valueId}` | write | — | http_status |
| `analytical` | `analytical_field_value_get` | `GET /v2/analytical-fields/{fieldId}/values/{valueId}` | read | — | http_status |
| `analytical` | `analytical_field_value_list` | `GET /v1/analytical-fields/{fieldId}/values` | read | page_number | http_status |
| `analytical` | `analytical_field_value_update` | `PATCH /v2/analytical-fields/{fieldId}/values/{valueId}` | write | — | http_status |
| `analytical` | `analytical_field_value_v2_list` | `GET /v2/analytical-fields/{fieldId}/values` | read | cursor_param | http_status |
| `analytical` | `cost_center_create` | `POST /v1/cost-centers` | write | — | http_status |
| `analytical` | `cost_center_delete` | `DELETE /v1/cost-centers/{costCenterId}` | write | — | http_status |
| `analytical` | `cost_center_list` | `GET /v1/cost-centers` | read | — | http_status |
| `analytical` | `cost_center_update` | `PUT /v1/cost-centers/{costCenterId}` | write | — | http_status |
| `cards` | `card_blocking_history_get` | `GET /v1/cards/{cardId}/blocking-history` | read | — | http_status |
| `cards` | `card_get` | `GET /v1/cards/{cardId}` | read | — | http_status |
| `cards` | `card_list` | `GET /v1/cards` | read | page_number | http_status |
| `cards` | `card_order_get` | `GET /v1/cards/{cardId}/order` | read | — | http_status |
| `chart_of_accounts` | `account_archive` | `DELETE /v1/experimental/accounts/{accountId}` | write | — | http_status |
| `chart_of_accounts` | `account_bulk_patch` | `PATCH /v1/experimental/accounts` | write | — | http_status |
| `chart_of_accounts` | `account_bulk_update` | `PUT /v1/experimental/accounts` | write | — | http_status |
| `chart_of_accounts` | `account_create` | `POST /v1/experimental/accounts` | write | — | http_status |
| `chart_of_accounts` | `account_creditor_assign` | `PUT /v1/experimental/accounts/creditors` | write | — | http_status |
| `chart_of_accounts` | `account_creditor_remove` | `PUT /v1/experimental/accounts/creditors/remove-from-accounts` | write | — | http_status |
| `chart_of_accounts` | `account_creditor_search` | `POST /v1/experimental/accounts/creditors/search` | read | — | http_status |
| `chart_of_accounts` | `account_get` | `GET /v1/experimental/accounts/{accountId}` | read | — | http_status |
| `chart_of_accounts` | `account_list` | `GET /v1/experimental/accounts` | read | offset_limit | http_status |
| `chart_of_accounts` | `account_purpose_set` | `PUT /v1/experimental/accounts/set-purpose` | write | — | http_status |
| `chart_of_accounts` | `accounting_settings_refresh` | `POST /v1/experimental/integrations/refresh-settings` | write | — | http_status |
| `contracts` | `contract_get` | `GET /v2/companies/{companyId}/procurement/contracts/{id}` | read | — | http_status |
| `contracts` | `contract_list` | `GET /v2/companies/{companyId}/procurement/contracts` | read | cursor_param | http_status |
| `expense_categories` | `expense_category_create` | `POST /v2/expense-category-fields/{fieldId}/categories` | write | — | http_status |
| `expense_categories` | `expense_category_delete` | `DELETE /v2/expense-category-fields/{fieldId}/categories/{categoryId}` | write | — | http_status |
| `expense_categories` | `expense_category_field_create` | `POST /v2/expense-category-fields` | write | — | http_status |
| `expense_categories` | `expense_category_field_delete` | `DELETE /v2/expense-category-fields/{fieldId}` | write | — | http_status |
| `expense_categories` | `expense_category_field_get` | `GET /v2/expense-category-fields/{fieldId}` | read | — | http_status |
| `expense_categories` | `expense_category_field_list` | `GET /v2/expense-category-fields` | read | — | http_status |
| `expense_categories` | `expense_category_field_update` | `PATCH /v2/expense-category-fields/{fieldId}` | write | — | http_status |
| `expense_categories` | `expense_category_get` | `GET /v2/expense-category-fields/{fieldId}/categories/{categoryId}` | read | — | http_status |
| `expense_categories` | `expense_category_list` | `GET /v1/expense-categories` | read | — | http_status |
| `expense_categories` | `expense_category_update` | `PATCH /v2/expense-category-fields/{fieldId}/categories/{categoryId}` | write | — | http_status |
| `expense_categories` | `expense_category_v2_list` | `GET /v2/expense-category-fields/{fieldId}/categories` | read | cursor_param | http_status |
| `invoices` | `intake_get` | `GET /v2/companies/{companyId}/intakes/{id}` | read | — | http_status |
| `invoices` | `intake_list` | `GET /v2/companies/{companyId}/intakes` | read | cursor_param | http_status |
| `invoices` | `invoice_get` | `GET /v2/companies/{companyId}/invoices/{id}` | read | — | http_status |
| `invoices` | `invoice_list` | `GET /v2/companies/{companyId}/invoices` | read | cursor_param | http_status |
| `invoices` | `invoice_summary_get` | `GET /v2/companies/{companyId}/invoices/summary` | read | — | http_status |
| `payables` | `payable_attachment_list` | `GET /v1/payables/{payableId}/attachments` | read | — | http_status |
| `payables` | `payable_bookkeeping_status_update` | `PUT /v1/payables/bookkeeping-status` | write | — | http_status |
| `payables` | `payable_get` | `GET /v1/payables/{id}` | read | — | http_status |
| `payables` | `payable_mark_as_ready` | `POST /v1/payables/{id}/mark-as-ready` | write | — | http_status |
| `payables` | `payable_search` | `POST /v1/payables/search` | read | body_cursor | http_status |
| `payables` | `payable_snapshot_create` | `POST /v1/snapshots/payables` | write | — | http_status |
| `payables` | `payable_snapshot_get` | `GET /v1/snapshots/payables/{key}` | read | — | http_status |
| `payables` | `payable_update` | `PATCH /v1/payables/{id}` | write | — | http_status |
| `purchase_orders` | `purchase_order_cancel` | `POST /v1/purchase-orders/{purchaseOrderId}/cancel` | write | — | http_status |
| `purchase_orders` | `purchase_order_close` | `POST /v1/purchase-orders/{purchaseOrderId}/close` | write | — | http_status |
| `purchase_orders` | `purchase_order_create` | `POST /v1/purchase-orders` | write | — | http_status |
| `purchase_orders` | `purchase_order_get` | `GET /v1/purchase-orders/{purchaseOrderId}` | read | — | http_status |
| `purchase_orders` | `purchase_order_list` | `GET /v1/purchase-orders` | read | page_number | http_status |
| `requests` | `request_get` | `GET /v1/requests/{requestId}` | read | — | http_status |
| `requests` | `request_list` | `GET /v1/requests` | read | page_number | http_status |
| `requests` | `transaction_failed_list` | `GET /v1/transactions/failed` | read | — | http_status |
| `requests` | `transaction_successful_list` | `GET /v1/transactions/successful` | read | page_number | http_status |
| `settlements` | `bank_fee_list` | `GET /v1/bank-fees` | read | page_number | http_status |
| `settlements` | `settlement_list` | `GET /v1/settlements` | read | page_number | http_status |
| `settlements` | `settlement_state_update` | `PUT /v1/settlements/state` | write | — | http_status |
| `settlements` | `wallet_load_list` | `GET /v1/wallet-loads` | read | — | http_status |
| `settlements` | `wallet_summary_get` | `GET /v1/wallet-summary` | read | — | http_status |
| `suppliers` | `supplier_bulk_update` | `PATCH /v1/suppliers` | write | — | http_status |
| `suppliers` | `supplier_create` | `POST /v1/suppliers` | write | — | http_status |
| `suppliers` | `supplier_get` | `GET /v1/suppliers/{id}` | read | — | http_status |
| `suppliers` | `supplier_list` | `GET /v1/suppliers` | read | page_number | http_status |
| `suppliers` | `supplier_status_bulk_update` | `PATCH /v1/experimental/suppliers/status` | write | — | http_status |
| `suppliers` | `supplier_status_update` | `PATCH /v1/experimental/suppliers/{id}/status` | write | — | http_status |
| `suppliers` | `supplier_update` | `PATCH /v1/suppliers/{id}` | write | — | http_status |
| `users` | `company_list` | `GET /v2/companies` | read | page_number | http_status |
| `users` | `company_user_list` | `GET /v2/companies/{companyId}/users` | read | page_number | http_status |
| `users` | `user_cost_center_update` | `PUT /v2/users/{userId}/cost-center` | write | — | http_status |
| `users` | `user_create` | `POST /v2/users` | write | — | http_status |
| `users` | `user_deactivate` | `DELETE /v2/users/{userId}` | write | — | http_status |
| `users` | `user_get` | `GET /v1/users/{id}` | read | — | http_status |
| `users` | `user_list` | `GET /v1/users` | read | page_number | http_status |
| `users` | `user_manager_update` | `PUT /v2/users/{userId}/manager` | write | — | http_status |
| `users` | `user_role_update` | `PUT /v2/users/{userId}/role` | write | — | http_status |
| `users` | `user_update` | `PATCH /v2/users/{userId}` | write | — | http_status |
| `webhooks` | `webhook_delete` | `DELETE /v2/webhooks/{id}` | write | — | http_status |
| `webhooks` | `webhook_disable` | `POST /v2/webhooks/{id}/disable` | write | — | http_status |
| `webhooks` | `webhook_enable` | `POST /v2/webhooks/{id}/enable` | write | — | http_status |
| `webhooks` | `webhook_get` | `GET /v2/webhooks/{id}` | read | — | http_status |
| `webhooks` | `webhook_instance_delete` | `DELETE /v1/experimental/webhooks/{id}` | write | — | http_status |
| `webhooks` | `webhook_instance_get` | `GET /v1/experimental/webhooks/{id}` | read | — | http_status |
| `webhooks` | `webhook_instance_list` | `GET /v1/experimental/webhooks` | read | — | http_status |
| `webhooks` | `webhook_instance_update` | `PUT /v1/experimental/webhooks/{id}` | write | — | http_status |
| `webhooks` | `webhook_list` | `GET /v2/webhooks` | read | — | http_status |
| `webhooks` | `webhook_update` | `PATCH /v2/webhooks/{id}` | write | — | http_status |

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `DELETE /v1/mcp` | serveur MCP de Spendesk (session et flux d'événements) : un autre protocole, hors du périmètre d'un connecteur | réglages |
| `GET /.well-known/oauth-authorization-server` | métadonnées du serveur d'autorisation : parcours d'autorisation, tenu par lyxal_connect | réglages |
| `GET /.well-known/oauth-protected-resource/v1/mcp` | métadonnées du serveur MCP : hors du périmètre d'un connecteur | réglages |
| `GET /v1/mcp` | serveur MCP de Spendesk (session et flux d'événements) : un autre protocole, hors du périmètre d'un connecteur | réglages |
| `GET /v1/oauth2/authorize` | mire d'autorisation OAuth 2.0 : parcours d'autorisation, tenu par lyxal_connect | réglages |
| `GET /v1/purchase-orders/{purchaseOrderId}/document` | adresse signée à durée courte, seul contenu utile de la réponse : un secret ne passe jamais par une opération déclarée (téléchargement ou téléversement par Rust à venir) | réglages |
| `GET /v1/transactions` | dépréciée par la description : remplacée par transaction_successful_list et transaction_failed_list | réglages |
| `GET /v2/companies/{companyId}/intakes/files/upload/{uploadId}` | suivi d'un téléversement par adresse signée, exclu avec lui | réglages |
| `GET /v2/companies/{companyId}/procurement/contracts/{id}/files/{fileId}/download-url` | adresse signée à durée courte, seul contenu utile de la réponse : un secret ne passe jamais par une opération déclarée (téléchargement ou téléversement par Rust à venir) | réglages |
| `POST /v1/auth/token` | point de jeton de la clé d'API : appelé par le moyen d'authentification, jamais comme opération (une opération ne rend jamais de secret) | réglages |
| `POST /v1/experimental/webhooks` | la réponse porte le secret de signature des webhooks créés (une opération ne rend jamais de secret) ; réception des webhooks reportée (ROADMAP) | réglages |
| `POST /v1/mcp` | serveur MCP de Spendesk (session et flux d'événements) : un autre protocole, hors du périmètre d'un connecteur | réglages |
| `POST /v1/oauth2/register` | enregistrement dynamique d'un client OAuth : la réponse porte le secret du client (une opération ne rend jamais de secret) | réglages |
| `POST /v1/oauth2/token/create` | point de jeton OAuth 2.0 : appelé par le moyen d'authentification, jamais comme opération (une opération ne rend jamais de secret) | réglages |
| `POST /v1/oauth2/token/refresh` | dépréciée par la description ; point de renouvellement du jeton (une opération ne rend jamais de secret) | réglages |
| `POST /v1/payables/{payableId}/attachments` | téléversement par adresse signée : le fichier est envoyé à un autre hôte avec les champs rendus, hors des hôtes déclarés du connecteur | réglages |
| `POST /v2/companies/{companyId}/intakes` | exige le document d'un téléversement par adresse signée, exclu | réglages |
| `POST /v2/companies/{companyId}/intakes/files/upload` | téléversement par adresse signée : le fichier est envoyé à un autre hôte avec les champs rendus, hors des hôtes déclarés du connecteur | réglages |
| `POST /v2/webhooks` | la réponse porte le secret de signature de l'abonnement quand il n'est pas fourni (une opération ne rend jamais de secret) ; réception des webhooks reportée (ROADMAP) | réglages |

## Écarts depuis la génération précédente

Version `0.1.1` (spécification `1.0`) : ajouts ou modifications compatibles.
* Modifiées : `account_list`, `analytical_field_list`, `analytical_field_v2_list`, `analytical_field_value_list`, `bank_fee_list`, `card_list`, `company_list`, `company_user_list`, `purchase_order_list`, `request_list`, `settlement_list`, `supplier_list`, `transaction_successful_list`, `user_list`

## Points à relire

- [x] `auth` : moyens oauth2_client_credentials, oauth2_code : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai wallet_summary_get ; « qui suis-je » absent
- [x] `cases` : payable_bookkeeping_status_update : entrées du cas fixées par les réglages (payables) ; settlement_state_update : entrées du cas fixées par les réglages (settlements)
- [x] `core` : règle manquante du Core (signalée au CTO, non ajoutée) : uuid en texte (la règle uuid du Core n'accepte qu'un UUID natif) : remplacé par regex
- [x] `effects` : POST /v1/experimental/accounts/creditors/search : effet read imposé par les réglages ; POST /v1/payables/search : effet read imposé par les réglages
- [x] `i18n` : clés lyxal_i18n connect.spendesk.name, connect.spendesk.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : account_bulk_patch.accounts[].currency : règle currency_code déduite du nom ; account_bulk_update.accounts[].currency : règle currency_code déduite du nom ; account_create.currency : règle currency_code déduite du nom ; account_list.purpose : anyOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; account_list.type : anyOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; analytical_field_list.page_size : valeur par défaut 30 (réglages [inputs.defaults]) ; analytical_field_v2_list.page_size : valeur par défaut 30 (réglages [inputs.defaults]) ; analytical_field_value_list.page_size : valeur par défaut 30 (réglages [inputs.defaults]) ; bank_fee_list.page_size : valeur par défaut 30 (réglages [inputs.defaults]) ; card_list.page_size : valeur par défaut 30 (réglages [inputs.defaults]) ; company_list.page_size : valeur par défaut 30 (réglages [inputs.defaults]) ; company_user_list.page_size : valeur par défaut 30 (réglages [inputs.defaults]) ; external_reference_list.entity_ids : anyOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; external_reference_list.external_ids : anyOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; invoice_list.currency : règle currency_code déduite du nom ; invoice_summary_get.currency : règle currency_code déduite du nom ; paramètre after non repris (réglages [inputs] query_omitted) ; payable_search.filters : anyOf : forme la plus large (taille sérialisée bornée) ; purchase_order_create.amount.currency : règle currency_code déduite du nom ; purchase_order_create.analytical_splits[].amount.currency : règle currency_code déduite du nom ; purchase_order_create.analytical_splits[].customFields[].value : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; purchase_order_create.custom_field_associations[].value : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; purchase_order_create.items[].unitPrice.currency : règle currency_code déduite du nom ; purchase_order_create.net_amount.currency : règle currency_code déduite du nom ; purchase_order_list.company_ids : anyOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; purchase_order_list.page_size : valeur par défaut 30 (réglages [inputs.defaults]) ; purchase_order_list.status : anyOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; purchase_order_list.supplier_ids : anyOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; request_list.page_size : valeur par défaut 30 (réglages [inputs.defaults]) ; settlement_list.cleared_from : format date écarté (réglages [inputs] plain) ; settlement_list.cleared_from : oneOf : première forme retenue ; settlement_list.cleared_to : format date écarté (réglages [inputs] plain) ; settlement_list.cleared_to : oneOf : première forme retenue ; settlement_list.page_size : valeur par défaut 30 (réglages [inputs.defaults]) ; supplier_bulk_update.body[].bankInfo.bic : règle bic déduite du nom ; supplier_bulk_update.body[].bankInfo.iban : règle iban déduite du nom ; supplier_bulk_update.body[].supplierDetails.country : règle country_code_iso2 déduite du nom ; supplier_create.body[].bankInfo.bic : règle bic déduite du nom ; supplier_create.body[].bankInfo.iban : règle iban déduite du nom ; supplier_create.body[].supplierDetails.country : règle country_code_iso2 déduite du nom ; supplier_list.bank_country : règle country_code_iso2 déduite du nom ; supplier_list.iban : règle iban déduite du nom ; supplier_list.page_size : valeur par défaut 30 (réglages [inputs.defaults]) ; supplier_update.bank_info.bic : règle bic déduite du nom ; supplier_update.bank_info.iban : règle iban déduite du nom ; supplier_update.supplier_details.country : règle country_code_iso2 déduite du nom ; transaction_successful_list.page_size : valeur par défaut 30 (réglages [inputs.defaults]) ; user_list.page_size : valeur par défaut 30 (réglages [inputs.defaults])
- [x] `license` : licence de la spécification : aucune licence déclarée par la description : non recopiée dans le dépôt, lue pour les noms, chemins et schémas
- [x] `pagination` : card_blocking_history_get : liste sans pagination reconnue (none) ; cost_center_list : liste sans pagination reconnue (none) ; expense_category_field_list : liste sans pagination reconnue (none) ; expense_category_list : liste sans pagination reconnue (none) ; external_reference_list : liste sans pagination reconnue (none) ; invoice_summary_get : liste sans pagination reconnue (none) ; payable_attachment_list : liste sans pagination reconnue (none) ; transaction_failed_list : liste sans pagination reconnue (none) ; webhook_instance_list : liste sans pagination reconnue (none) ; webhook_list : liste sans pagination reconnue (none)
- [x] `polling` : déclencheurs polling proposés (opération de liste à réponse propre { items, cursor }, CONNECTORS.md §15) : card_list (createdAfter); request_list (createdAfter); supplier_list (updatedAfter, createdAfter); intake_list (createdAfter, updatedAfter); invoice_list (createdAfter, updatedAfter); invoice_summary_get (createdAfter, updatedAfter); contract_list (updatedAfter)
- [x] `rate_limit` : débit déclaré : {"burst": 50, "level": "connection", "per_second": 15} (documentation du service) et limites des réponses (4 Mio)
- [x] `scopes` : POST /v1/experimental/journals : 2 exigences alternatives, portées communes seules exigées
- [x] `secrets` : champs secrets retirés des réponses (output.redact) : /data/*/url (1), downloadUrl (2)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : account_archive, analytical_field_delete, analytical_field_value_delete, cost_center_delete, expense_category_delete, expense_category_field_delete, payable_bookkeeping_status_update, payable_mark_as_ready, payable_snapshot_create, payable_update, settlement_state_update, user_create, user_deactivate, user_role_update, webhook_delete, webhook_instance_delete
- [x] `webhooks` : webhooks lus (vérification, poignée de main et cycle de vie à écrire à la main, CONNECTORS.md §14) : payables-created, payables-prepared, settlement-created
