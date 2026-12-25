# Couverture du connecteur `qonto`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : 215 descriptions OpenAPI, version `v2` (OpenAPI en 215 fichiers)
* Empreinte de la spécification : `sha256:6925e56b7b17b957dd133c9f51fc052e9fb1ce16754e866c5adb87d453493c72`
* Source : https://docs.qonto.com/api-reference/business-api (blocs OpenAPI des pages de la référence, extraits le 2026-12-06 ; non recopiés)
* Licence de la spécification : aucune licence déclarée par la référence (conditions d'utilisation de Qonto seulement) : non recopiée dans le dépôt, lue pour les noms, chemins et schémas ; exemple de secret de signature whsec_… (deux occurrences, création d'un abonnement de webhook) remplacé par « jeton-exemple » dans les cas ; adresse présignée d'une pièce jointe (identifiant de clé d'accès AWS AKIA…, deux occurrences, lecture d'une transaction) remplacée par « jeton-exemple » dans les cas
* Version du connecteur : `0.1.0`
* Opérations : 183 générées, 15 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `attachments` | `attachment_create` | `POST /v2/attachments` | write | — | json_pointer |
| `attachments` | `attachment_get` | `GET /v2/attachments/{id}` | read | — | json_pointer |
| `attachments` | `transaction_attachment_delete` | `DELETE /v2/transactions/{transaction_id}/attachments/{attachment_id}` | write | — | json_pointer |
| `attachments` | `transaction_attachment_delete_all` | `DELETE /v2/transactions/{id}/attachments` | write | — | json_pointer |
| `attachments` | `transaction_attachment_list` | `GET /v2/transactions/{id}/attachments` | read | page_number | json_pointer |
| `business_accounts` | `bank_account_close` | `POST /v2/bank_accounts/{id}/close` | write | — | json_pointer |
| `business_accounts` | `bank_account_create` | `POST /v2/bank_accounts` | write | — | json_pointer |
| `business_accounts` | `bank_account_get` | `GET /v2/bank_accounts/{id}` | read | — | json_pointer |
| `business_accounts` | `bank_account_iban_certificate_get` | `GET /v2/bank_accounts/{id}/iban_certificate` | read | — | json_pointer |
| `business_accounts` | `bank_account_list` | `GET /v2/bank_accounts` | read | page_number | json_pointer |
| `business_accounts` | `bank_account_update` | `PATCH /v2/bank_accounts/{id}` | write | — | json_pointer |
| `cards` | `card_appearance_list` | `GET /v2/cards/appearances` | read | — | json_pointer |
| `cards` | `card_bulk_create` | `POST /v2/cards_bulk` | write | — | json_pointer |
| `cards` | `card_create` | `POST /v2/cards` | write | — | json_pointer |
| `cards` | `card_discard` | `PUT /v2/cards/{id}/discard` | write | — | json_pointer |
| `cards` | `card_limit_update` | `PATCH /v2/cards/{id}/limits` | write | — | json_pointer |
| `cards` | `card_list` | `GET /v2/cards` | read | page_number | json_pointer |
| `cards` | `card_lock` | `PUT /v2/cards/{id}/lock` | write | — | json_pointer |
| `cards` | `card_nickname_update` | `PATCH /v2/cards/{id}/nickname` | write | — | json_pointer |
| `cards` | `card_option_update` | `PATCH /v2/cards/{id}/options` | write | — | json_pointer |
| `cards` | `card_report_lost` | `PUT /v2/cards/{id}/lost` | write | — | json_pointer |
| `cards` | `card_report_stolen` | `PUT /v2/cards/{id}/stolen` | write | — | json_pointer |
| `cards` | `card_restriction_update` | `PATCH /v2/cards/{id}/restrictions` | write | — | json_pointer |
| `cards` | `card_unlock` | `PUT /v2/cards/{id}/unlock` | write | — | json_pointer |
| `cash_flow_categories` | `cash_flow_category_assign` | `POST /v2/cash_flow_categories/assignments` | write | — | json_pointer |
| `cash_flow_categories` | `cash_flow_category_create` | `POST /v2/cash_flow_categories` | write | — | json_pointer |
| `cash_flow_categories` | `cash_flow_category_delete` | `DELETE /v2/cash_flow_categories/{id}` | write | — | json_pointer |
| `cash_flow_categories` | `cash_flow_category_list` | `GET /v2/cash_flow_categories` | read | — | json_pointer |
| `cash_flow_categories` | `cash_flow_category_unassign` | `POST /v2/cash_flow_categories/unassignments` | write | — | json_pointer |
| `cash_flow_categories` | `cash_flow_category_update` | `PATCH /v2/cash_flow_categories/{id}` | write | — | json_pointer |
| `cash_flow_categories` | `cash_flow_subcategory_create` | `POST /v2/cash_flow_categories/{category_id}/subcategories` | write | — | json_pointer |
| `cash_flow_scenarios` | `cash_flow_scenario_create` | `POST /v2/cash_flow_scenarios` | write | — | json_pointer |
| `cash_flow_scenarios` | `cash_flow_scenario_delete` | `DELETE /v2/cash_flow_scenarios/{id}` | write | — | json_pointer |
| `cash_flow_scenarios` | `cash_flow_scenario_list` | `GET /v2/cash_flow_scenarios` | read | — | json_pointer |
| `cash_flow_scenarios` | `cash_flow_scenario_update` | `PATCH /v2/cash_flow_scenarios/{id}` | write | — | json_pointer |
| `cash_flow_targets` | `cash_flow_target_delete` | `DELETE /v2/cash_flow_targets` | write | — | json_pointer |
| `cash_flow_targets` | `cash_flow_target_list` | `GET /v2/cash_flow_targets` | read | page_number | json_pointer |
| `cash_flow_targets` | `cash_flow_target_update` | `PUT /v2/cash_flow_targets` | write | — | json_pointer |
| `client_invoices` | `client_invoice_cancel` | `POST /v2/client_invoices/{id}/mark_as_canceled` | write | — | json_pointer |
| `client_invoices` | `client_invoice_create` | `POST /v2/client_invoices` | write | — | json_pointer |
| `client_invoices` | `client_invoice_delete` | `DELETE /v2/client_invoices/{id}` | write | — | json_pointer |
| `client_invoices` | `client_invoice_finalize` | `POST /v2/client_invoices/{id}/finalize` | write | — | json_pointer |
| `client_invoices` | `client_invoice_get` | `GET /v2/client_invoices/{id}` | read | — | json_pointer |
| `client_invoices` | `client_invoice_list` | `GET /v2/client_invoices` | read | page_number | json_pointer |
| `client_invoices` | `client_invoice_mark_as_paid` | `POST /v2/client_invoices/{id}/mark_as_paid` | write | — | json_pointer |
| `client_invoices` | `client_invoice_send` | `POST /v2/client_invoices/{id}/send` | write | — | json_pointer |
| `client_invoices` | `client_invoice_send_einvoice` | `POST /v2/client_invoices/{id}/send_by_einvoice` | write | — | json_pointer |
| `client_invoices` | `client_invoice_unmark_as_paid` | `POST /v2/client_invoices/{id}/unmark_as_paid` | write | — | json_pointer |
| `client_invoices` | `client_invoice_update` | `PATCH /v2/client_invoices/{id}` | write | — | json_pointer |
| `client_invoices` | `client_invoice_upload_get` | `GET /v2/client_invoices/uploads/{id}` | read | — | json_pointer |
| `clients` | `client_create` | `POST /v2/clients` | write | — | json_pointer |
| `clients` | `client_delete` | `DELETE /v2/clients/{id}` | write | — | json_pointer |
| `clients` | `client_get` | `GET /v2/clients/{id}` | read | — | json_pointer |
| `clients` | `client_list` | `GET /v2/clients` | read | page_number | json_pointer |
| `clients` | `client_update` | `PATCH /v2/clients/{id}` | write | — | json_pointer |
| `consents` | `consent_revoke` | `DELETE /v2/oauth2/consents` | write | — | json_pointer |
| `credit_notes` | `credit_note_create` | `POST /v2/credit_notes` | write | — | json_pointer |
| `credit_notes` | `credit_note_file_get` | `GET /v2/credit_notes/{credit_note_id}/file` | read | — | json_pointer |
| `credit_notes` | `credit_note_get` | `GET /v2/credit_notes/{id}` | read | — | json_pointer |
| `credit_notes` | `credit_note_list` | `GET /v2/credit_notes` | read | page_number | json_pointer |
| `credit_notes` | `credit_note_send` | `POST /v2/credit_notes/{id}/send` | write | — | json_pointer |
| `einvoicing` | `einvoicing_setting_get` | `GET /v2/einvoicing/settings` | read | — | json_pointer |
| `encoded_requests` | `encoded_request_dispatch` | `POST /v1/encoded_requests/dispatch` | write | — | json_pointer |
| `insurance_contracts` | `insurance_contract_attachment_delete` | `DELETE /v2/insurance_contracts/{id}/attachments/{attachment_id}` | write | — | json_pointer |
| `insurance_contracts` | `insurance_contract_create` | `POST /v2/insurance_contracts` | write | — | json_pointer |
| `insurance_contracts` | `insurance_contract_get` | `GET /v2/insurance_contracts/{id}` | read | — | json_pointer |
| `insurance_contracts` | `insurance_contract_update` | `PATCH /v2/insurance_contracts/{id}` | write | — | json_pointer |
| `internal_transfers` | `internal_transfer_create` | `POST /v2/internal_transfers` | write | — | json_pointer |
| `international_transfers` | `international_beneficiary_create` | `POST /v2/international/beneficiaries` | write | — | json_pointer |
| `international_transfers` | `international_beneficiary_delete` | `DELETE /v2/international/beneficiaries/{id}` | write | — | json_pointer |
| `international_transfers` | `international_beneficiary_list` | `GET /v2/international/beneficiaries` | read | page_number | json_pointer |
| `international_transfers` | `international_beneficiary_requirement_list` | `POST /v2/international/beneficiaries/requirements` | read | — | json_pointer |
| `international_transfers` | `international_beneficiary_update` | `PUT /v2/international/beneficiaries/{id}` | write | — | json_pointer |
| `international_transfers` | `international_currency_list` | `GET /v2/international/currencies` | read | — | json_pointer |
| `international_transfers` | `international_eligibility_get` | `GET /v2/international/eligibility` | read | — | json_pointer |
| `international_transfers` | `international_quote_create` | `POST /v2/international/quotes` | write | — | json_pointer |
| `international_transfers` | `international_transfer_create` | `POST /v2/international/transfers` | write | — | json_pointer |
| `international_transfers` | `international_transfer_get` | `GET /v2/international/transfers/{id}` | read | — | json_pointer |
| `international_transfers` | `international_transfer_list` | `GET /v2/international/transfers` | read | page_number | json_pointer |
| `international_transfers` | `international_transfer_requirement_list` | `POST /v2/international/transfers/requirements` | read | — | json_pointer |
| `labels` | `label_get` | `GET /v2/labels/{id}` | read | — | json_pointer |
| `labels` | `label_list` | `GET /v2/labels` | read | page_number | json_pointer |
| `memberships` | `membership_get` | `GET /v2/membership` | read | — | json_pointer |
| `memberships` | `membership_invite` | `POST /v2/memberships/invite_employee_or_accountant` | write | — | json_pointer |
| `memberships` | `membership_list` | `GET /v2/memberships` | read | page_number | json_pointer |
| `organizations` | `organization_get` | `GET /v2/organization` | read | — | json_pointer |
| `organizations` | `user_organization_list` | `GET /v2/user_organizations` | read | — | json_pointer |
| `payment_links` | `payment_link_connection_create` | `POST /v2/payment_links/connections` | write | — | json_pointer |
| `payment_links` | `payment_link_connection_get` | `GET /v2/payment_links/connections` | read | — | json_pointer |
| `payment_links` | `payment_link_create` | `POST /v2/payment_links` | write | — | json_pointer |
| `payment_links` | `payment_link_deactivate` | `PATCH /v2/payment_links/{id}/deactivate` | write | — | json_pointer |
| `payment_links` | `payment_link_get` | `GET /v2/payment_links/{id}` | read | — | json_pointer |
| `payment_links` | `payment_link_list` | `GET /v2/payment_links` | read | page_number | json_pointer |
| `payment_links` | `payment_link_payment_list` | `GET /v2/payment_links/{id}/payments` | read | page_number | json_pointer |
| `payment_links` | `payment_link_payment_method_list` | `GET /v2/payment_links/payment_methods` | read | — | json_pointer |
| `products` | `product_create` | `POST /v2/products` | write | — | json_pointer |
| `products` | `product_delete` | `DELETE /v2/products/{id}` | write | — | json_pointer |
| `products` | `product_get` | `GET /v2/products/{id}` | read | — | json_pointer |
| `products` | `product_list` | `GET /v2/products` | read | page_number | json_pointer |
| `quotes` | `quote_create` | `POST /v2/quotes` | write | — | json_pointer |
| `quotes` | `quote_delete` | `DELETE /v2/quotes/{id}` | write | — | json_pointer |
| `quotes` | `quote_get` | `GET /v2/quotes/{id}` | read | — | json_pointer |
| `quotes` | `quote_list` | `GET /v2/quotes` | read | page_number | json_pointer |
| `quotes` | `quote_send` | `POST /v2/quotes/{id}/send` | write | — | json_pointer |
| `quotes` | `quote_update` | `PATCH /v2/quotes/{id}` | write | — | json_pointer |
| `recurring_invoices` | `recurring_invoice_cancel` | `POST /v2/recurring_invoices/{id}/cancel` | write | — | json_pointer |
| `recurring_invoices` | `recurring_invoice_create` | `POST /v2/recurring_invoices` | write | — | json_pointer |
| `recurring_invoices` | `recurring_invoice_get` | `GET /v2/recurring_invoices/{id}` | read | — | json_pointer |
| `recurring_invoices` | `recurring_invoice_list` | `GET /v2/recurring_invoices` | read | page_number | json_pointer |
| `recurring_invoices` | `recurring_invoice_reactivate` | `POST /v2/recurring_invoices/{id}/reactivate` | write | — | json_pointer |
| `recurring_invoices` | `recurring_invoice_suspend` | `POST /v2/recurring_invoices/{id}/suspend` | write | — | json_pointer |
| `recurring_invoices` | `recurring_invoice_update` | `PUT /v2/recurring_invoices/{id}` | write | — | json_pointer |
| `recurring_invoices` | `recurring_invoice_validate` | `POST /v2/recurring_invoices/validate` | read | — | json_pointer |
| `reminders` | `reminder_create` | `POST /v2/reminders` | write | — | json_pointer |
| `reminders` | `reminder_delete` | `DELETE /v2/reminders/{id}` | write | — | json_pointer |
| `reminders` | `reminder_get` | `GET /v2/reminders/{id}` | read | — | json_pointer |
| `reminders` | `reminder_list` | `GET /v2/reminders` | read | page_number | json_pointer |
| `reminders` | `reminder_update` | `PUT /v2/reminders/{id}` | write | — | json_pointer |
| `requests` | `request_approve` | `POST /v2/requests/{request_type}/{id}/approve` | write | — | json_pointer |
| `requests` | `request_decline` | `POST /v2/requests/{request_type}/{id}/decline` | write | — | json_pointer |
| `requests` | `request_flash_card_create` | `POST /v2/requests/flash_cards` | write | — | json_pointer |
| `requests` | `request_list` | `GET /v2/requests` | read | page_number | json_pointer |
| `requests` | `request_multi_transfer_create` | `POST /v2/requests/multi_transfers` | write | — | json_pointer |
| `requests` | `request_transfer_create` | `POST /v2/requests/transfers` | write | — | json_pointer |
| `requests` | `request_virtual_card_create` | `POST /v2/requests/virtual_cards` | write | — | json_pointer |
| `sepa_direct_debit` | `sepa_direct_debit_collection_get` | `GET /v2/sepa/direct_debit_collections/{direct_debit_collection_id}` | read | — | json_pointer |
| `sepa_direct_debit` | `sepa_direct_debit_collection_list` | `GET /v2/sepa/direct_debit_collections` | read | page_number | json_pointer |
| `sepa_direct_debit` | `sepa_direct_debit_mandate_cancel` | `POST /v2/sepa/direct_debit_mandates/{direct_debit_mandate_id}/cancel` | write | — | json_pointer |
| `sepa_direct_debit` | `sepa_direct_debit_mandate_create` | `POST /v2/sepa/direct_debit_mandates` | write | — | json_pointer |
| `sepa_direct_debit` | `sepa_direct_debit_mandate_get` | `GET /v2/sepa/direct_debit_mandates/{direct_debit_mandate_id}` | read | — | json_pointer |
| `sepa_direct_debit` | `sepa_direct_debit_mandate_list` | `GET /v2/sepa/direct_debit_mandates` | read | page_number | json_pointer |
| `sepa_direct_debit` | `sepa_direct_debit_subscription_cancel` | `POST /v2/sepa/direct_debit_subscriptions/{direct_debit_subscription_id}/cancel` | write | — | json_pointer |
| `sepa_direct_debit` | `sepa_direct_debit_subscription_create` | `POST /v2/sepa/direct_debit_subscriptions` | write | — | json_pointer |
| `sepa_direct_debit` | `sepa_direct_debit_subscription_get` | `GET /v2/sepa/direct_debit_subscriptions/{direct_debit_subscription_id}` | read | — | json_pointer |
| `sepa_direct_debit` | `sepa_direct_debit_subscription_list` | `GET /v2/sepa/direct_debit_subscriptions` | read | page_number | json_pointer |
| `sepa_transfers` | `sepa_beneficiary_create` | `POST /v2/sepa/beneficiaries` | write | — | json_pointer |
| `sepa_transfers` | `sepa_beneficiary_delete` | `DELETE /v2/sepa/beneficiaries/{id}` | write | — | json_pointer |
| `sepa_transfers` | `sepa_beneficiary_get` | `GET /v2/sepa/beneficiaries/{id}` | read | — | json_pointer |
| `sepa_transfers` | `sepa_beneficiary_list` | `GET /v2/sepa/beneficiaries` | read | page_number | json_pointer |
| `sepa_transfers` | `sepa_beneficiary_trust` | `PATCH /v2/sepa/beneficiaries/trust` | write | — | json_pointer |
| `sepa_transfers` | `sepa_beneficiary_untrust` | `PATCH /v2/sepa/beneficiaries/untrust` | write | — | json_pointer |
| `sepa_transfers` | `sepa_beneficiary_update` | `PATCH /v2/sepa/beneficiaries/{id}` | write | — | json_pointer |
| `sepa_transfers` | `sepa_bulk_transfer_create` | `POST /v2/sepa/bulk_transfers` | write | — | json_pointer |
| `sepa_transfers` | `sepa_bulk_transfer_get` | `GET /v2/sepa/bulk_transfers/{id}` | read | — | json_pointer |
| `sepa_transfers` | `sepa_bulk_transfer_list` | `GET /v2/sepa/bulk_transfers` | read | page_number | json_pointer |
| `sepa_transfers` | `sepa_payee_bulk_verify` | `POST /v2/sepa/bulk_verify_payee` | read | — | json_pointer |
| `sepa_transfers` | `sepa_payee_verify` | `POST /v2/sepa/verify_payee` | read | — | json_pointer |
| `sepa_transfers` | `sepa_recurring_transfer_cancel` | `POST /v2/sepa/recurring_transfers/{id}/cancel` | write | — | json_pointer |
| `sepa_transfers` | `sepa_recurring_transfer_create` | `POST /v2/sepa/recurring_transfers` | write | — | json_pointer |
| `sepa_transfers` | `sepa_recurring_transfer_get` | `GET /v2/sepa/recurring_transfers/{id}` | read | — | json_pointer |
| `sepa_transfers` | `sepa_recurring_transfer_list` | `GET /v2/sepa/recurring_transfers` | read | page_number | json_pointer |
| `sepa_transfers` | `sepa_transfer_cancel` | `POST /v2/sepa/transfers/{id}/cancel` | write | — | json_pointer |
| `sepa_transfers` | `sepa_transfer_create` | `POST /v2/sepa/transfers` | write | — | json_pointer |
| `sepa_transfers` | `sepa_transfer_get` | `GET /v2/sepa/transfers/{id}` | read | — | json_pointer |
| `sepa_transfers` | `sepa_transfer_list` | `GET /v2/sepa/transfers` | read | page_number | json_pointer |
| `sepa_transfers` | `sepa_transfer_proof_download` | `POST /v2/sepa/transfers/{id}/download_proof` | read | — | json_pointer |
| `settings` | `setting_list` | `GET /v2/settings` | read | — | json_pointer |
| `settings` | `setting_update` | `PUT /v2/settings` | write | — | json_pointer |
| `statements` | `statement_get` | `GET /v2/statements/{id}` | read | — | json_pointer |
| `statements` | `statement_list` | `GET /v2/statements` | read | page_number | json_pointer |
| `subscription` | `subscription_get` | `GET /v2/subscription` | read | — | json_pointer |
| `supplier_invoices` | `supplier_invoice_get` | `GET /v2/supplier_invoices/{id}` | read | — | json_pointer |
| `supplier_invoices` | `supplier_invoice_list` | `GET /v2/supplier_invoices` | read | page_number | json_pointer |
| `supplier_invoices` | `supplier_invoice_mark_as_paid` | `POST /v2/supplier_invoices/{id}/mark_as_paid` | write | — | json_pointer |
| `supplier_invoices` | `supplier_invoice_reject` | `POST /v2/supplier_invoices/{id}/reject` | write | — | json_pointer |
| `supplier_invoices` | `supplier_invoice_unmark_as_paid` | `POST /v2/supplier_invoices/{id}/unmark_as_paid` | write | — | json_pointer |
| `suppliers` | `supplier_create` | `POST /v2/suppliers` | write | — | json_pointer |
| `suppliers` | `supplier_get` | `GET /v2/suppliers/{id}` | read | — | json_pointer |
| `suppliers` | `supplier_search` | `POST /v2/suppliers/search` | read | — | json_pointer |
| `suppliers` | `supplier_update` | `PUT /v2/suppliers/{id}` | write | — | json_pointer |
| `teams` | `team_create` | `POST /v2/teams` | write | — | json_pointer |
| `teams` | `team_list` | `GET /v2/teams` | read | page_number | json_pointer |
| `teams` | `team_update` | `PATCH /v2/teams/{id}` | write | — | json_pointer |
| `terminals` | `terminal_list` | `GET /v2/terminals` | read | page_number | json_pointer |
| `terminals` | `terminal_payment_create` | `POST /v2/terminals/{id}/payment` | write | — | json_pointer |
| `terminals` | `terminal_payment_get` | `GET /v2/terminal_payments/{id}` | read | — | json_pointer |
| `transactions` | `transaction_child_transaction_link_list` | `GET /v2/transactions/{id}/child_transaction_links` | read | page_number | json_pointer |
| `transactions` | `transaction_get` | `GET /v2/transactions/{id}` | read | — | json_pointer |
| `transactions` | `transaction_list` | `GET /v2/transactions` | read | page_number | json_pointer |
| `webhooks` | `webhook_subscription_delete` | `DELETE /v2/webhook_subscriptions/{id}` | write | — | json_pointer |
| `webhooks` | `webhook_subscription_get` | `GET /v2/webhook_subscriptions/{id}` | read | — | json_pointer |
| `webhooks` | `webhook_subscription_list` | `GET /v2/webhook_subscriptions` | read | page_number | json_pointer |
| `webhooks` | `webhook_subscription_update` | `PUT /v2/webhook_subscriptions/{id}` | write | — | json_pointer |

Écrites à la main et gardées : `organization_whoami`, `transaction_changes`.

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `GET /oauth2/auth` | parcours d'autorisation OAuth 2.0 tenu par lyxal_connect (fn::connect_oauth_begin), jamais une opération | réglages |
| `GET /v1/organizations/{slug}` | dépréciée par la spécification | automatique |
| `GET /v2/cards/{id}/data_view` | rend l'adresse à usage unique qui affiche le numéro et le code de la carte, seul objet de l'opération : jamais par la sortie d'une opération | réglages |
| `GET /v2/mocked_sca_sessions/{sca-session-token}` | session d'authentification forte simulée du bac à sable, jamais en production | réglages |
| `GET /v2/organizations/{slug}` | dépréciée par la spécification | automatique |
| `GET /v2/sca_sessions/{sca-session-token}` | authentification forte (SCA) hors du connecteur : validée par la personne dans l'application Qonto (plan §7.1, §15 point 10) | réglages |
| `POST /oauth2/token` | échange et renouvellement du jeton OAuth 2.0 tenus par lyxal_connect (lyxal_outbound), jamais une opération | réglages |
| `POST /v1/embed_auth_links` | rend une adresse qui ouvre une session sans connexion, seul objet de l'opération : jamais par la sortie d'une opération | réglages |
| `POST /v2/client_invoices/bulk` | corps multipart/form-data : fonction propre ou encodeur à écrire à la main | automatique |
| `POST /v2/client_invoices/uploads` | corps multipart/form-data : fonction propre ou encodeur à écrire à la main | automatique |
| `POST /v2/insurance_contracts/{id}/attachments` | corps multipart/form-data : fonction propre ou encodeur à écrire à la main | automatique |
| `POST /v2/mocked_sca_sessions/{sca-session-token}/{decision}` | session d'authentification forte simulée du bac à sable, jamais en production | réglages |
| `POST /v2/supplier_invoices/bulk` | corps multipart/form-data : fonction propre ou encodeur à écrire à la main | automatique |
| `POST /v2/transactions/{id}/attachments` | corps multipart/form-data : fonction propre ou encodeur à écrire à la main | automatique |
| `POST /v2/webhook_subscriptions` | rend le secret de signature de l'abonnement : l'abonnement est créé par Rust (qonto_webhook_subscription) | réglages |

## Écarts depuis la génération précédente

Première génération (version `0.1.0`, spécification `v2`).

## Points à relire

- [x] `auth` : moyens oauth2_code, composite_key : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai organization_whoami ; « qui suis-je » organization_whoami
- [x] `cases` : card_list : exemple du paramètre bank_account_ids[] contraire à son schéma, écarté ; card_list : exemple du paramètre card_levels[] contraire à son schéma, écarté ; card_list : exemple du paramètre ids[] contraire à son schéma, écarté ; card_list : exemple du paramètre statuses[] contraire à son schéma, écarté ; internal_transfer_create : entrées du cas fixées par les réglages (internal_transfer) ; payment_link_list : exemple du paramètre sort_by contraire à son schéma, écarté ; payment_link_list : exemple du paramètre status contraire à son schéma, écarté ; payment_link_payment_list : exemple du paramètre sort_by contraire à son schéma, écarté ; payment_link_payment_list : exemple du paramètre status contraire à son schéma, écarté ; request_list : exemple du paramètre request_type[] contraire à son schéma, écarté ; request_list : exemple du paramètre status[] contraire à son schéma, écarté ; request_multi_transfer_create : entrées du cas fixées par les réglages (request_multi_transfer) ; request_transfer_create : entrées du cas fixées par les réglages (request_transfer) ; sepa_direct_debit_collection_list : exemple du paramètre sort_by contraire à son schéma, écarté ; sepa_direct_debit_subscription_list : exemple du paramètre sort_by contraire à son schéma, écarté ; sepa_direct_debit_subscription_list : exemple du paramètre status contraire à son schéma, écarté ; sepa_transfer_list : exemple du paramètre status contraire à son schéma, écarté ; statement_list : exemple du paramètre bank_account_ids[] contraire à son schéma, écarté ; statement_list : exemple du paramètre ibans[] contraire à son schéma, écarté ; supplier_invoice_list : exemple du paramètre filter[due_date] contraire à son schéma, écarté ; transaction_list : exemple du paramètre operation_type[] contraire à son schéma, écarté
- [x] `core` : règle manquante du Core (signalée au CTO, non ajoutée) : uuid en texte (la règle uuid du Core n'accepte qu'un UUID natif) : remplacé par regex
- [x] `effects` : POST /v2/international/beneficiaries/requirements : effet read imposé par les réglages ; POST /v2/international/transfers/requirements : effet read imposé par les réglages ; POST /v2/recurring_invoices/validate : effet read imposé par les réglages ; POST /v2/sepa/bulk_verify_payee : effet read imposé par les réglages ; POST /v2/sepa/transfers/{id}/download_proof : effet read imposé par les réglages ; POST /v2/sepa/verify_payee : effet read imposé par les réglages ; POST /v2/suppliers/search : effet read imposé par les réglages
- [x] `excluded` : exclusions automatiques à confirmer (ou opérations à écrire à la main) : GET /v1/organizations/{slug}, GET /v2/organizations/{slug}, POST /v2/client_invoices/bulk, POST /v2/client_invoices/uploads, POST /v2/insurance_contracts/{id}/attachments, POST /v2/supplier_invoices/bulk, POST /v2/transactions/{id}/attachments
- [x] `i18n` : clés lyxal_i18n connect.qonto.name, connect.qonto.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : cash_flow_target_update.targets[].amount.currency : règle currency_code déduite du nom ; client_invoice_create.items[].unit_price.currency : règle currency_code déduite du nom ; client_invoice_create.payment_methods.iban : règle iban déduite du nom ; client_invoice_update.items[].unit_price.currency : règle currency_code déduite du nom ; client_invoice_update.payment_methods.iban : règle iban déduite du nom ; client_list : paramètre objet filter[] (deepObject) non repris ; client_update.billing_address.country_code : règle country_code_iso2 déduite du nom ; client_update.country_code : règle country_code_iso2 déduite du nom ; client_update.currency : règle currency_code déduite du nom ; client_update.delivery_address.country_code : règle country_code_iso2 déduite du nom ; credit_note_create.currency : règle currency_code déduite du nom ; credit_note_create.items[].unit_price.currency : règle currency_code déduite du nom ; en-tête X-Qonto-2fa-Preference non repris (réglages [inputs] headers_omitted) ; en-tête X-Qonto-MFA non repris (réglages [inputs] headers_omitted) ; en-tête X-Qonto-Sca-Session-Token non repris (réglages [inputs] headers_omitted) ; en-tête X-Qonto-Staging-Token non repris (réglages [inputs] headers_omitted) ; insurance_contract_create.insurance_contract.price.currency : règle currency_code déduite du nom ; insurance_contract_update.insurance_contract.price.currency : règle currency_code déduite du nom ; internal_transfer_create.internal_transfer.credit_iban : règle iban déduite du nom ; internal_transfer_create.internal_transfer.currency : règle currency_code déduite du nom ; internal_transfer_create.internal_transfer.debit_iban : règle iban déduite du nom ; international_beneficiary_create.payload.currency : règle currency_code déduite du nom ; international_beneficiary_list.currency : règle currency_code déduite du nom ; international_beneficiary_list.page : texte de la spécification lu comme un entier (réglages [inputs] integers) ; international_beneficiary_list.per_page : texte de la spécification lu comme un entier (réglages [inputs] integers) ; international_beneficiary_requirement_list.payload.currency : règle currency_code déduite du nom ; international_beneficiary_update.payload.currency : règle currency_code déduite du nom ; international_quote_create.source_currency : règle currency_code déduite du nom ; international_quote_create.target_currency : règle currency_code déduite du nom ; international_transfer_create.source_amount.currency : règle currency_code déduite du nom ; international_transfer_create.target_amount.currency : règle currency_code déduite du nom ; label_list.page : texte de la spécification lu comme un entier (réglages [inputs] integers) ; label_list.per_page : texte de la spécification lu comme un entier (réglages [inputs] integers) ; membership_list.page : texte de la spécification lu comme un entier (réglages [inputs] integers) ; membership_list.per_page : texte de la spécification lu comme un entier (réglages [inputs] integers) ; payment_link_connection_create.user_phone_number : règle phone déduite du nom ; product_create.unit_price.currency : règle currency_code déduite du nom ; quote_create.currency : règle currency_code déduite du nom ; quote_create.items[].currency : règle currency_code déduite du nom ; quote_create.items[].unit_price.currency : règle currency_code déduite du nom ; quote_update.currency : règle currency_code déduite du nom ; quote_update.items[].currency : règle currency_code déduite du nom ; quote_update.items[].unit_price.currency : règle currency_code déduite du nom ; recurring_invoice_create.bank_account.iban : règle iban déduite du nom ; recurring_invoice_create.currency : règle currency_code déduite du nom ; recurring_invoice_create.items[].unit_price.currency : règle currency_code déduite du nom ; recurring_invoice_update.bank_account.iban : règle iban déduite du nom ; recurring_invoice_update.currency : règle currency_code déduite du nom ; recurring_invoice_update.items[].unit_price.currency : règle currency_code déduite du nom ; recurring_invoice_validate.bank_account.iban : règle iban déduite du nom ; recurring_invoice_validate.currency : règle currency_code déduite du nom ; recurring_invoice_validate.items[].unit_price.currency : règle currency_code déduite du nom ; request_approve.debit_iban : format uuid contredit par l'exemple, écarté ; request_approve.debit_iban : règle iban déduite du nom ; request_list.page : texte de la spécification lu comme un entier (réglages [inputs] integers) ; request_list.per_page : texte de la spécification lu comme un entier (réglages [inputs] integers) ; request_multi_transfer_create.request_multi_transfer.debit_iban : règle iban déduite du nom ; request_multi_transfer_create.request_multi_transfer.transfers[].credit_account_currency : règle currency_code déduite du nom ; request_multi_transfer_create.request_multi_transfer.transfers[].credit_iban : règle iban déduite du nom ; request_multi_transfer_create.request_multi_transfer.transfers[].currency : règle currency_code déduite du nom ; request_transfer_create.request_transfer.credit_account_currency : règle currency_code déduite du nom ; request_transfer_create.request_transfer.credit_iban : règle iban déduite du nom ; request_transfer_create.request_transfer.currency : règle currency_code déduite du nom ; request_transfer_create.request_transfer.debit_iban : règle iban déduite du nom ; sepa_beneficiary_create.beneficiary.bic : règle bic déduite du nom ; sepa_beneficiary_create.beneficiary.iban : règle iban déduite du nom ; sepa_beneficiary_list.iban[] : règle iban déduite du nom ; sepa_bulk_transfer_create.bulk_transfers[].beneficiary.bic : règle bic déduite du nom ; sepa_bulk_transfer_create.bulk_transfers[].beneficiary.iban : règle iban déduite du nom ; sepa_direct_debit_collection_list.direct_debit_subscription_id : format uuid contredit par l'exemple, écarté ; sepa_direct_debit_mandate_create.direct_debit_mandate.payment_info.first_payment.amount.currency : règle currency_code déduite du nom ; sepa_direct_debit_subscription_create.direct_debit_subscription.amount.currency : règle currency_code déduite du nom ; sepa_payee_bulk_verify.requests[].iban : règle iban déduite du nom ; sepa_payee_verify.iban : règle iban déduite du nom ; sepa_recurring_transfer_create.recurring_transfer.beneficiary.bic : règle bic déduite du nom ; sepa_recurring_transfer_create.recurring_transfer.beneficiary.iban : règle iban déduite du nom ; sepa_transfer_create.transfer.beneficiary.bic : règle bic déduite du nom ; sepa_transfer_create.transfer.beneficiary.iban : règle iban déduite du nom ; statement_list.period_from : format date contredit par l'exemple, écarté ; statement_list.period_to : format date contredit par l'exemple, écarté ; supplier_create.supplier.address.country_code : règle country_code_iso2 déduite du nom ; supplier_create.supplier.contact_info.phone_number : règle phone déduite du nom ; supplier_create.supplier.currency : règle currency_code déduite du nom ; supplier_create.supplier.payment_details.iban : règle iban déduite du nom ; supplier_invoice_list.filter_currency : règle currency_code déduite du nom ; supplier_update.supplier.address.country_code : règle country_code_iso2 déduite du nom ; supplier_update.supplier.contact_info.phone_number : règle phone déduite du nom ; supplier_update.supplier.currency : règle currency_code déduite du nom ; supplier_update.supplier.payment_details.iban : règle iban déduite du nom ; terminal_payment_create.amount.currency : règle currency_code déduite du nom ; transaction_attachment_list.page : texte de la spécification lu comme un entier (réglages [inputs] integers) ; transaction_attachment_list.per_page : texte de la spécification lu comme un entier (réglages [inputs] integers) ; transaction_child_transaction_link_list.page : texte de la spécification lu comme un entier (réglages [inputs] integers) ; transaction_child_transaction_link_list.per_page : texte de la spécification lu comme un entier (réglages [inputs] integers) ; transaction_list.iban : règle iban déduite du nom ; corrigé à la main au lot C9 a (paquet non régénérable à l'identique) : longueur admise du corps des courriels 200000 (réglages [inputs.text_lengths])
- [x] `license` : licence de la spécification : aucune licence déclarée par la référence (conditions d'utilisation de Qonto seulement) : non recopiée dans le dépôt, lue pour les noms, chemins et schémas ; exemple de secret de signature whsec_… (deux occurrences, création d'un abonnement de webhook) remplacé par « jeton-exemple » dans les cas ; adresse présignée d'une pièce jointe (identifiant de clé d'accès AWS AKIA…, deux occurrences, lecture d'une transaction) remplacée par « jeton-exemple » dans les cas
- [x] `pagination` : card_appearance_list : liste sans pagination reconnue (none) ; cash_flow_category_list : liste sans pagination reconnue (none) ; cash_flow_scenario_list : liste sans pagination reconnue (none) ; international_beneficiary_requirement_list : liste sans pagination reconnue (none) ; international_currency_list : liste sans pagination reconnue (none) ; international_transfer_requirement_list : liste sans pagination reconnue (none) ; payment_link_payment_method_list : liste sans pagination reconnue (none) ; sepa_payee_bulk_verify : liste sans pagination reconnue (none) ; supplier_search : liste sans pagination reconnue (none) ; user_organization_list : liste sans pagination reconnue (none)
- [x] `rate_limit` : débit déclaré : {"burst": 100, "per_second": 15} (documentation du service) et limites des réponses (4 Mio)
- [x] `scopes` : GET /v2/attachments/{id} : 2 exigences alternatives, portées communes seules exigées ; GET /v2/transactions/{id}/attachments : 2 exigences alternatives, portées communes seules exigées ; moyen oauth2_code : 1 portées offertes à l'autorisation (offered_scopes), exigées par aucune opération
- [x] `secrets` : champs au nom secret acceptés avec leur raison ([secrets.exceptions]) : electronic_signature_url, sepa_payee_*:token ; champs secrets retirés des réponses (output.redact) : /attachment/probative_attachment/url (1), /attachment/url (1), /attachments/*/probative_attachment/url (1), /attachments/*/url (1), /data/attributes/url (1), /transaction/attachments/*/probative_attachment/url (1), /transaction/attachments/*/url (1), file_url (2)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : cash_flow_category_delete, cash_flow_scenario_delete, cash_flow_target_delete, client_delete, client_invoice_delete, consent_revoke, insurance_contract_attachment_delete, internal_transfer_create, international_beneficiary_delete, international_quote_create, international_transfer_create, payment_link_connection_create, payment_link_create, payment_link_deactivate, product_delete, quote_delete, reminder_delete, request_multi_transfer_create, request_transfer_create, sepa_beneficiary_delete, sepa_bulk_transfer_create, sepa_recurring_transfer_cancel, sepa_recurring_transfer_create, sepa_transfer_cancel, sepa_transfer_create, terminal_payment_create, transaction_attachment_delete, transaction_attachment_delete_all, webhook_subscription_delete
