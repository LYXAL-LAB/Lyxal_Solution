# Couverture du connecteur `sage_accounting`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : Sage Accounting, version `3.1` (OpenAPI 3.0.0)
* Empreinte de la spécification : `sha256:53b1d13ecc1c8a172acfdfd841d66c83e65a5e0971b103bc47513797510add36`
* Source : https://developer.sage.com/accounting/apis/sagebusinesscloudaccounting/3.1.0/accounting (fragments OpenAPI des 288 pages d'opération, version 3.1, lus en décembre 2026 puis réunis ; non recopiés)
* Licence de la spécification : aucune licence déclarée : description non recopiée, empreinte et adresse notées
* Version du connecteur : `0.1.0`
* Opérations : 283 générées, 1 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `attachments` | `attachment_context_type_get` | `GET /attachment_context_types/{key}` | read | — | json_pointer |
| `attachments` | `attachment_context_type_list` | `GET /attachment_context_types` | read | page_number | json_pointer |
| `attachments` | `attachment_create` | `POST /attachments` | write | — | json_pointer |
| `attachments` | `attachment_delete` | `DELETE /attachments/{key}` | write | — | json_pointer |
| `attachments` | `attachment_get` | `GET /attachments/{key}` | read | — | json_pointer |
| `attachments` | `attachment_list` | `GET /attachments` | read | page_number | json_pointer |
| `attachments` | `attachment_update` | `PUT /attachments/{key}` | write | — | json_pointer |
| `banking` | `bank_account_bank_feed_get` | `GET /bank_accounts/{key}/bank_feed` | read | — | json_pointer |
| `banking` | `bank_account_create` | `POST /bank_accounts` | write | — | json_pointer |
| `banking` | `bank_account_delete` | `DELETE /bank_accounts/{key}` | write | — | json_pointer |
| `banking` | `bank_account_get` | `GET /bank_accounts/{key}` | read | — | json_pointer |
| `banking` | `bank_account_list` | `GET /bank_accounts` | read | page_number | json_pointer |
| `banking` | `bank_account_type_get` | `GET /bank_account_types/{key}` | read | — | json_pointer |
| `banking` | `bank_account_type_list` | `GET /bank_account_types` | read | page_number | json_pointer |
| `banking` | `bank_account_update` | `PUT /bank_accounts/{key}` | write | — | json_pointer |
| `banking` | `bank_deposit_create` | `POST /bank_deposits` | write | — | json_pointer |
| `banking` | `bank_deposit_delete` | `DELETE /bank_deposits/{key}` | write | — | json_pointer |
| `banking` | `bank_deposit_get` | `GET /bank_deposits/{key}` | read | — | json_pointer |
| `banking` | `bank_deposit_list` | `GET /bank_deposits` | read | page_number | json_pointer |
| `banking` | `bank_opening_balance_create` | `POST /bank_opening_balances` | write | — | json_pointer |
| `banking` | `bank_opening_balance_delete` | `DELETE /bank_opening_balances/{key}` | write | — | json_pointer |
| `banking` | `bank_opening_balance_get` | `GET /bank_opening_balances/{key}` | read | — | json_pointer |
| `banking` | `bank_opening_balance_list` | `GET /bank_opening_balances` | read | page_number | json_pointer |
| `banking` | `bank_opening_balance_update` | `PUT /bank_opening_balances/{key}` | write | — | json_pointer |
| `banking` | `bank_reconciliation_create` | `POST /bank_reconciliations` | write | — | json_pointer |
| `banking` | `bank_reconciliation_get` | `GET /bank_reconciliations/{key}` | read | — | json_pointer |
| `banking` | `bank_reconciliation_list` | `GET /bank_reconciliations` | read | page_number | json_pointer |
| `banking` | `bank_reconciliation_update` | `PUT /bank_reconciliations/{key}` | write | — | json_pointer |
| `banking` | `bank_transfer_create` | `POST /bank_transfers` | write | — | json_pointer |
| `banking` | `bank_transfer_delete` | `DELETE /bank_transfers/{key}` | write | — | json_pointer |
| `banking` | `bank_transfer_get` | `GET /bank_transfers/{key}` | read | — | json_pointer |
| `banking` | `bank_transfer_list` | `GET /bank_transfers` | read | page_number | json_pointer |
| `banking` | `bank_transfer_update` | `PUT /bank_transfers/{key}` | write | — | json_pointer |
| `contacts` | `address_create` | `POST /addresses` | write | — | json_pointer |
| `contacts` | `address_delete` | `DELETE /addresses/{key}` | write | — | json_pointer |
| `contacts` | `address_get` | `GET /addresses/{key}` | read | — | json_pointer |
| `contacts` | `address_list` | `GET /addresses` | read | page_number | json_pointer |
| `contacts` | `address_region_get` | `GET /address_regions/{key}` | read | — | json_pointer |
| `contacts` | `address_region_list` | `GET /address_regions` | read | page_number | json_pointer |
| `contacts` | `address_type_get` | `GET /address_types/{key}` | read | — | json_pointer |
| `contacts` | `address_type_list` | `GET /address_types` | read | page_number | json_pointer |
| `contacts` | `address_update` | `PUT /addresses/{key}` | write | — | json_pointer |
| `contacts` | `contact_create` | `POST /contacts` | write | — | json_pointer |
| `contacts` | `contact_delete` | `DELETE /contacts/{key}` | write | — | json_pointer |
| `contacts` | `contact_get` | `GET /contacts/{key}` | read | — | json_pointer |
| `contacts` | `contact_list` | `GET /contacts` | read | page_number | json_pointer |
| `contacts` | `contact_person_create` | `POST /contact_persons` | write | — | json_pointer |
| `contacts` | `contact_person_delete` | `DELETE /contact_persons/{key}` | write | — | json_pointer |
| `contacts` | `contact_person_get` | `GET /contact_persons/{key}` | read | — | json_pointer |
| `contacts` | `contact_person_list` | `GET /contact_persons` | read | page_number | json_pointer |
| `contacts` | `contact_person_type_get` | `GET /contact_person_types/{key}` | read | — | json_pointer |
| `contacts` | `contact_person_type_list` | `GET /contact_person_types` | read | page_number | json_pointer |
| `contacts` | `contact_person_update` | `PUT /contact_persons/{key}` | write | — | json_pointer |
| `contacts` | `contact_type_get` | `GET /contact_types/{key}` | read | — | json_pointer |
| `contacts` | `contact_type_list` | `GET /contact_types` | read | page_number | json_pointer |
| `contacts` | `contact_update` | `PUT /contacts/{key}` | write | — | json_pointer |
| `contacts` | `country_get` | `GET /countries/{key}` | read | — | json_pointer |
| `contacts` | `country_group_get` | `GET /country_groups/{key}` | read | — | json_pointer |
| `contacts` | `country_group_list` | `GET /country_groups` | read | page_number | json_pointer |
| `contacts` | `country_list` | `GET /countries` | read | page_number | json_pointer |
| `currencies` | `business_exchange_rate_create` | `POST /business_exchange_rates` | write | — | json_pointer |
| `currencies` | `business_exchange_rate_delete` | `DELETE /business_exchange_rates/{key}` | write | — | json_pointer |
| `currencies` | `business_exchange_rate_get` | `GET /business_exchange_rates/{key}` | read | — | json_pointer |
| `currencies` | `business_exchange_rate_list` | `GET /business_exchange_rates` | read | page_number | json_pointer |
| `currencies` | `business_exchange_rate_update` | `PUT /business_exchange_rates/{key}` | write | — | json_pointer |
| `currencies` | `currency_get` | `GET /currencies/{key}` | read | — | json_pointer |
| `currencies` | `currency_list` | `GET /currencies` | read | page_number | json_pointer |
| `currencies` | `exchange_rate_get` | `GET /exchange_rates/{key}` | read | — | json_pointer |
| `currencies` | `exchange_rate_list` | `GET /exchange_rates` | read | page_number | json_pointer |
| `currencies` | `live_exchange_rate_get` | `GET /live_exchange_rates/{key}` | read | — | json_pointer |
| `currencies` | `live_exchange_rate_list` | `GET /live_exchange_rates` | read | page_number | json_pointer |
| `ledger_accounts` | `coa_account_get` | `GET /coa_accounts/{key}` | read | — | json_pointer |
| `ledger_accounts` | `coa_account_list` | `GET /coa_accounts` | read | page_number | json_pointer |
| `ledger_accounts` | `coa_template_get` | `GET /coa_templates/{key}` | read | — | json_pointer |
| `ledger_accounts` | `coa_template_list` | `GET /coa_templates` | read | page_number | json_pointer |
| `ledger_accounts` | `ledger_account_classification_get` | `GET /ledger_account_classifications/{key}` | read | — | json_pointer |
| `ledger_accounts` | `ledger_account_classification_list` | `GET /ledger_account_classifications` | read | page_number | json_pointer |
| `ledger_accounts` | `ledger_account_create` | `POST /ledger_accounts` | write | — | json_pointer |
| `ledger_accounts` | `ledger_account_get` | `GET /ledger_accounts/{key}` | read | — | json_pointer |
| `ledger_accounts` | `ledger_account_list` | `GET /ledger_accounts` | read | page_number | json_pointer |
| `ledger_accounts` | `ledger_account_type_get` | `GET /ledger_account_types/{key}` | read | — | json_pointer |
| `ledger_accounts` | `ledger_account_type_list` | `GET /ledger_account_types` | read | page_number | json_pointer |
| `ledger_accounts` | `ledger_account_update` | `PUT /ledger_accounts/{key}` | write | — | json_pointer |
| `opening_balances` | `contact_opening_balance_create` | `POST /contact_opening_balances` | write | — | json_pointer |
| `opening_balances` | `contact_opening_balance_delete` | `DELETE /contact_opening_balances/{key}` | write | — | json_pointer |
| `opening_balances` | `contact_opening_balance_get` | `GET /contact_opening_balances/{key}` | read | — | json_pointer |
| `opening_balances` | `contact_opening_balance_list` | `GET /contact_opening_balances` | read | page_number | json_pointer |
| `opening_balances` | `contact_opening_balance_type_get` | `GET /contact_opening_balance_types/{key}` | read | — | json_pointer |
| `opening_balances` | `contact_opening_balance_type_list` | `GET /contact_opening_balance_types` | read | page_number | json_pointer |
| `opening_balances` | `contact_opening_balance_update` | `PUT /contact_opening_balances/{key}` | write | — | json_pointer |
| `opening_balances` | `ledger_account_opening_balance_create` | `POST /ledger_account_opening_balances` | write | — | json_pointer |
| `opening_balances` | `ledger_account_opening_balance_delete` | `DELETE /ledger_account_opening_balances/{key}` | write | — | json_pointer |
| `opening_balances` | `ledger_account_opening_balance_get` | `GET /ledger_account_opening_balances/{key}` | read | — | json_pointer |
| `opening_balances` | `ledger_account_opening_balance_list` | `GET /ledger_account_opening_balances` | read | page_number | json_pointer |
| `opening_balances` | `ledger_account_opening_balance_update` | `PUT /ledger_account_opening_balances/{key}` | write | — | json_pointer |
| `opening_balances` | `opening_balance_journal_create` | `POST /opening_balance_journals` | write | — | json_pointer |
| `opening_balances` | `opening_balance_journal_delete` | `DELETE /opening_balance_journals/{key}` | write | — | json_pointer |
| `opening_balances` | `opening_balance_journal_get` | `GET /opening_balance_journals/{key}` | read | — | json_pointer |
| `opening_balances` | `opening_balance_journal_list` | `GET /opening_balance_journals` | read | page_number | json_pointer |
| `payments_and_receipts` | `contact_allocation_create` | `POST /contact_allocations` | write | — | json_pointer |
| `payments_and_receipts` | `contact_allocation_delete` | `DELETE /contact_allocations/{key}` | write | — | json_pointer |
| `payments_and_receipts` | `contact_allocation_get` | `GET /contact_allocations/{key}` | read | — | json_pointer |
| `payments_and_receipts` | `contact_allocation_list` | `GET /contact_allocations` | read | page_number | json_pointer |
| `payments_and_receipts` | `contact_allocation_update` | `PUT /contact_allocations/{key}` | write | — | json_pointer |
| `payments_and_receipts` | `contact_payment_create` | `POST /contact_payments` | write | — | json_pointer |
| `payments_and_receipts` | `contact_payment_delete` | `DELETE /contact_payments/{key}` | write | — | json_pointer |
| `payments_and_receipts` | `contact_payment_get` | `GET /contact_payments/{key}` | read | — | json_pointer |
| `payments_and_receipts` | `contact_payment_list` | `GET /contact_payments` | read | page_number | json_pointer |
| `payments_and_receipts` | `contact_payment_update` | `PUT /contact_payments/{key}` | write | — | json_pointer |
| `payments_and_receipts` | `other_payment_create` | `POST /other_payments` | write | — | json_pointer |
| `payments_and_receipts` | `other_payment_delete` | `DELETE /other_payments/{key}` | write | — | json_pointer |
| `payments_and_receipts` | `other_payment_get` | `GET /other_payments/{key}` | read | — | json_pointer |
| `payments_and_receipts` | `other_payment_list` | `GET /other_payments` | read | page_number | json_pointer |
| `payments_and_receipts` | `other_payment_update` | `PUT /other_payments/{key}` | write | — | json_pointer |
| `payments_and_receipts` | `payment_method_get` | `GET /payment_methods/{key}` | read | — | json_pointer |
| `payments_and_receipts` | `payment_method_list` | `GET /payment_methods` | read | page_number | json_pointer |
| `payments_and_receipts` | `unallocated_artefact_get` | `GET /unallocated_artefacts/{key}` | read | — | json_pointer |
| `payments_and_receipts` | `unallocated_artefact_list` | `GET /unallocated_artefacts` | read | page_number | json_pointer |
| `products_and_services` | `catalog_item_type_get` | `GET /catalog_item_types/{key}` | read | — | json_pointer |
| `products_and_services` | `catalog_item_type_list` | `GET /catalog_item_types` | read | page_number | json_pointer |
| `products_and_services` | `product_create` | `POST /products` | write | — | json_pointer |
| `products_and_services` | `product_delete` | `DELETE /products/{key}` | write | — | json_pointer |
| `products_and_services` | `product_get` | `GET /products/{key}` | read | — | json_pointer |
| `products_and_services` | `product_list` | `GET /products` | read | page_number | json_pointer |
| `products_and_services` | `product_sales_price_type_create` | `POST /product_sales_price_types` | write | — | json_pointer |
| `products_and_services` | `product_sales_price_type_delete` | `DELETE /product_sales_price_types/{key}` | write | — | json_pointer |
| `products_and_services` | `product_sales_price_type_get` | `GET /product_sales_price_types/{key}` | read | — | json_pointer |
| `products_and_services` | `product_sales_price_type_list` | `GET /product_sales_price_types` | read | page_number | json_pointer |
| `products_and_services` | `product_sales_price_type_update` | `PUT /product_sales_price_types/{key}` | write | — | json_pointer |
| `products_and_services` | `product_update` | `PUT /products/{key}` | write | — | json_pointer |
| `products_and_services` | `service_create` | `POST /services` | write | — | json_pointer |
| `products_and_services` | `service_delete` | `DELETE /services/{key}` | write | — | json_pointer |
| `products_and_services` | `service_get` | `GET /services/{key}` | read | — | json_pointer |
| `products_and_services` | `service_list` | `GET /services` | read | page_number | json_pointer |
| `products_and_services` | `service_rate_type_create` | `POST /service_rate_types` | write | — | json_pointer |
| `products_and_services` | `service_rate_type_delete` | `DELETE /service_rate_types/{key}` | write | — | json_pointer |
| `products_and_services` | `service_rate_type_get` | `GET /service_rate_types/{key}` | read | — | json_pointer |
| `products_and_services` | `service_rate_type_list` | `GET /service_rate_types` | read | page_number | json_pointer |
| `products_and_services` | `service_rate_type_update` | `PUT /service_rate_types/{key}` | write | — | json_pointer |
| `products_and_services` | `service_update` | `PUT /services/{key}` | write | — | json_pointer |
| `products_and_services` | `stock_item_create` | `POST /stock_items` | write | — | json_pointer |
| `products_and_services` | `stock_item_delete` | `DELETE /stock_items/{key}` | write | — | json_pointer |
| `products_and_services` | `stock_item_get` | `GET /stock_items/{key}` | read | — | json_pointer |
| `products_and_services` | `stock_item_list` | `GET /stock_items` | read | page_number | json_pointer |
| `products_and_services` | `stock_item_update` | `PUT /stock_items/{key}` | write | — | json_pointer |
| `products_and_services` | `stock_movement_create` | `POST /stock_movements` | write | — | json_pointer |
| `products_and_services` | `stock_movement_delete` | `DELETE /stock_movements/{key}` | write | — | json_pointer |
| `products_and_services` | `stock_movement_get` | `GET /stock_movements/{key}` | read | — | json_pointer |
| `products_and_services` | `stock_movement_list` | `GET /stock_movements` | read | page_number | json_pointer |
| `products_and_services` | `stock_movement_type_get` | `GET /stock_movement_types/{key}` | read | — | json_pointer |
| `products_and_services` | `stock_movement_type_list` | `GET /stock_movement_types` | read | page_number | json_pointer |
| `products_and_services` | `stock_movement_update` | `PUT /stock_movements/{key}` | write | — | json_pointer |
| `purchase_transactions` | `purchase_credit_note_create` | `POST /purchase_credit_notes` | write | — | json_pointer |
| `purchase_transactions` | `purchase_credit_note_delete` | `DELETE /purchase_credit_notes/{key}` | write | — | json_pointer |
| `purchase_transactions` | `purchase_credit_note_get` | `GET /purchase_credit_notes/{key}` | read | — | json_pointer |
| `purchase_transactions` | `purchase_credit_note_list` | `GET /purchase_credit_notes` | read | page_number | json_pointer |
| `purchase_transactions` | `purchase_credit_note_release` | `POST /purchase_credit_notes/{key}/release` | write | — | json_pointer |
| `purchase_transactions` | `purchase_credit_note_update` | `PUT /purchase_credit_notes/{key}` | write | — | json_pointer |
| `purchase_transactions` | `purchase_invoice_create` | `POST /purchase_invoices` | write | — | json_pointer |
| `purchase_transactions` | `purchase_invoice_delete` | `DELETE /purchase_invoices/{key}` | write | — | json_pointer |
| `purchase_transactions` | `purchase_invoice_get` | `GET /purchase_invoices/{key}` | read | — | json_pointer |
| `purchase_transactions` | `purchase_invoice_list` | `GET /purchase_invoices` | read | page_number | json_pointer |
| `purchase_transactions` | `purchase_invoice_release` | `POST /purchase_invoices/{key}/release` | write | — | json_pointer |
| `purchase_transactions` | `purchase_invoice_update` | `PUT /purchase_invoices/{key}` | write | — | json_pointer |
| `purchase_transactions` | `purchase_quick_entry_create` | `POST /purchase_quick_entries` | write | — | json_pointer |
| `purchase_transactions` | `purchase_quick_entry_delete` | `DELETE /purchase_quick_entries/{key}` | write | — | json_pointer |
| `purchase_transactions` | `purchase_quick_entry_get` | `GET /purchase_quick_entries/{key}` | read | — | json_pointer |
| `purchase_transactions` | `purchase_quick_entry_list` | `GET /purchase_quick_entries` | read | page_number | json_pointer |
| `purchase_transactions` | `purchase_quick_entry_update` | `PUT /purchase_quick_entries/{key}` | write | — | json_pointer |
| `reporting` | `trial_balance_get` | `GET /trial_balance` | read | — | json_pointer |
| `sales_transactions` | `eu_sales_description_get` | `GET /eu_sales_descriptions/{key}` | read | — | json_pointer |
| `sales_transactions` | `eu_sales_description_list` | `GET /eu_sales_descriptions` | read | page_number | json_pointer |
| `sales_transactions` | `sales_credit_note_create` | `POST /sales_credit_notes` | write | — | json_pointer |
| `sales_transactions` | `sales_credit_note_delete` | `DELETE /sales_credit_notes/{key}` | write | — | json_pointer |
| `sales_transactions` | `sales_credit_note_get` | `GET /sales_credit_notes/{key}` | read | — | json_pointer |
| `sales_transactions` | `sales_credit_note_list` | `GET /sales_credit_notes` | read | page_number | json_pointer |
| `sales_transactions` | `sales_credit_note_release` | `POST /sales_credit_notes/{key}/release` | write | — | json_pointer |
| `sales_transactions` | `sales_credit_note_update` | `PUT /sales_credit_notes/{key}` | write | — | json_pointer |
| `sales_transactions` | `sales_estimate_create` | `POST /sales_estimates` | write | — | json_pointer |
| `sales_transactions` | `sales_estimate_delete` | `DELETE /sales_estimates/{key}` | write | — | json_pointer |
| `sales_transactions` | `sales_estimate_get` | `GET /sales_estimates/{key}` | read | — | json_pointer |
| `sales_transactions` | `sales_estimate_list` | `GET /sales_estimates` | read | page_number | json_pointer |
| `sales_transactions` | `sales_estimate_update` | `PUT /sales_estimates/{key}` | write | — | json_pointer |
| `sales_transactions` | `sales_invoice_create` | `POST /sales_invoices` | write | — | json_pointer |
| `sales_transactions` | `sales_invoice_delete` | `DELETE /sales_invoices/{key}` | write | — | json_pointer |
| `sales_transactions` | `sales_invoice_get` | `GET /sales_invoices/{key}` | read | — | json_pointer |
| `sales_transactions` | `sales_invoice_list` | `GET /sales_invoices` | read | page_number | json_pointer |
| `sales_transactions` | `sales_invoice_release` | `POST /sales_invoices/{key}/release` | write | — | json_pointer |
| `sales_transactions` | `sales_invoice_update` | `PUT /sales_invoices/{key}` | write | — | json_pointer |
| `sales_transactions` | `sales_quick_entry_create` | `POST /sales_quick_entries` | write | — | json_pointer |
| `sales_transactions` | `sales_quick_entry_delete` | `DELETE /sales_quick_entries/{key}` | write | — | json_pointer |
| `sales_transactions` | `sales_quick_entry_get` | `GET /sales_quick_entries/{key}` | read | — | json_pointer |
| `sales_transactions` | `sales_quick_entry_list` | `GET /sales_quick_entries` | read | page_number | json_pointer |
| `sales_transactions` | `sales_quick_entry_update` | `PUT /sales_quick_entries/{key}` | write | — | json_pointer |
| `sales_transactions` | `sales_quote_create` | `POST /sales_quotes` | write | — | json_pointer |
| `sales_transactions` | `sales_quote_delete` | `DELETE /sales_quotes/{key}` | write | — | json_pointer |
| `sales_transactions` | `sales_quote_get` | `GET /sales_quotes/{key}` | read | — | json_pointer |
| `sales_transactions` | `sales_quote_list` | `GET /sales_quotes` | read | page_number | json_pointer |
| `sales_transactions` | `sales_quote_update` | `PUT /sales_quotes/{key}` | write | — | json_pointer |
| `settings` | `analysis_type_category_create` | `POST /analysis_type_categories` | write | — | json_pointer |
| `settings` | `analysis_type_category_delete` | `DELETE /analysis_type_categories/{key}` | write | — | json_pointer |
| `settings` | `analysis_type_category_get` | `GET /analysis_type_categories/{key}` | read | — | json_pointer |
| `settings` | `analysis_type_category_list` | `GET /analysis_type_categories` | read | page_number | json_pointer |
| `settings` | `analysis_type_category_update` | `PUT /analysis_type_categories/{key}` | write | — | json_pointer |
| `settings` | `analysis_type_get` | `GET /analysis_types/{key}` | read | — | json_pointer |
| `settings` | `analysis_type_list` | `GET /analysis_types` | read | page_number | json_pointer |
| `settings` | `analysis_type_update` | `PUT /analysis_types/{key}` | write | — | json_pointer |
| `settings` | `business_activity_type_get` | `GET /business_activity_types/{key}` | read | — | json_pointer |
| `settings` | `business_activity_type_list` | `GET /business_activity_types` | read | page_number | json_pointer |
| `settings` | `business_get` | `GET /businesses/{key}` | read | — | json_pointer |
| `settings` | `business_list` | `GET /businesses` | read | page_number | json_pointer |
| `settings` | `business_setting_list` | `GET /business_settings` | read | — | json_pointer |
| `settings` | `business_setting_update` | `PUT /business_settings` | write | — | json_pointer |
| `settings` | `business_type_get` | `GET /business_types/{key}` | read | — | json_pointer |
| `settings` | `business_type_list` | `GET /business_types` | read | page_number | json_pointer |
| `settings` | `business_update` | `PUT /businesses/{key}` | write | — | json_pointer |
| `settings` | `cis_setting_list` | `GET /cis_settings` | read | — | json_pointer |
| `settings` | `cis_setting_update` | `PUT /cis_settings` | write | — | json_pointer |
| `settings` | `country_of_registration_get` | `GET /countries_of_registration/{key}` | read | — | json_pointer |
| `settings` | `country_of_registration_list` | `GET /countries_of_registration` | read | page_number | json_pointer |
| `settings` | `email_setting_list` | `GET /email_settings` | read | — | json_pointer |
| `settings` | `email_setting_update` | `PUT /email_settings` | write | — | json_pointer |
| `settings` | `financial_setting_list` | `GET /financial_settings` | read | — | json_pointer |
| `settings` | `financial_setting_update` | `PUT /financial_settings` | write | — | json_pointer |
| `settings` | `hosted_artefact_payment_setting_create` | `POST /hosted_artefact_payment_settings` | write | — | json_pointer |
| `settings` | `hosted_artefact_payment_setting_delete` | `DELETE /hosted_artefact_payment_settings/{key}` | write | — | json_pointer |
| `settings` | `hosted_artefact_payment_setting_get` | `GET /hosted_artefact_payment_settings/{key}` | read | — | json_pointer |
| `settings` | `hosted_artefact_payment_setting_list` | `GET /hosted_artefact_payment_settings` | read | page_number | json_pointer |
| `settings` | `income_tax_setting_list` | `GET /income_tax_settings` | read | — | json_pointer |
| `settings` | `invoice_setting_list` | `GET /invoice_settings` | read | — | json_pointer |
| `settings` | `invoice_setting_update` | `PUT /invoice_settings` | write | — | json_pointer |
| `settings` | `legal_form_type_get` | `GET /legal_form_types/{key}` | read | — | json_pointer |
| `settings` | `legal_form_type_list` | `GET /legal_form_types` | read | page_number | json_pointer |
| `settings` | `user_get` | `GET /user` | read | — | json_pointer |
| `settings` | `user_update` | `PUT /user` | write | — | json_pointer |
| `statuses` | `artefact_status_get` | `GET /artefact_statuses/{key}` | read | — | json_pointer |
| `statuses` | `artefact_status_list` | `GET /artefact_statuses` | read | page_number | json_pointer |
| `statuses` | `eu_goods_services_type_get` | `GET /eu_goods_services_types/{key}` | read | — | json_pointer |
| `statuses` | `eu_goods_services_type_list` | `GET /eu_goods_services_types` | read | page_number | json_pointer |
| `statuses` | `quick_entry_type_get` | `GET /quick_entry_types/{key}` | read | — | json_pointer |
| `statuses` | `quick_entry_type_list` | `GET /quick_entry_types` | read | page_number | json_pointer |
| `taxes` | `draft_tax_return_create` | `POST /draft_tax_returns` | write | — | json_pointer |
| `taxes` | `draft_tax_return_delete` | `DELETE /draft_tax_returns/{key}` | write | — | json_pointer |
| `taxes` | `draft_tax_return_get` | `GET /draft_tax_returns/{key}` | read | — | json_pointer |
| `taxes` | `draft_tax_return_list` | `GET /draft_tax_returns` | read | page_number | json_pointer |
| `taxes` | `tax_determination_list` | `GET /tax_determinations` | read | page_number | json_pointer |
| `taxes` | `tax_office_get` | `GET /tax_offices/{key}` | read | — | json_pointer |
| `taxes` | `tax_office_list` | `GET /tax_offices` | read | page_number | json_pointer |
| `taxes` | `tax_profile_get` | `GET /tax_profiles/{key}` | read | — | json_pointer |
| `taxes` | `tax_profile_list` | `GET /tax_profiles` | read | page_number | json_pointer |
| `taxes` | `tax_profile_update` | `PUT /tax_profiles/{key}` | write | — | json_pointer |
| `taxes` | `tax_rate_create` | `POST /tax_rates` | write | — | json_pointer |
| `taxes` | `tax_rate_delete` | `DELETE /tax_rates/{key}` | write | — | json_pointer |
| `taxes` | `tax_rate_get` | `GET /tax_rates/{key}` | read | — | json_pointer |
| `taxes` | `tax_rate_list` | `GET /tax_rates` | read | page_number | json_pointer |
| `taxes` | `tax_rate_update` | `PUT /tax_rates/{key}` | write | — | json_pointer |
| `taxes` | `tax_return_frequency_get` | `GET /tax_return_frequencies/{key}` | read | — | json_pointer |
| `taxes` | `tax_return_frequency_list` | `GET /tax_return_frequencies` | read | page_number | json_pointer |
| `taxes` | `tax_return_get` | `GET /tax_returns/{key}` | read | — | json_pointer |
| `taxes` | `tax_return_list` | `GET /tax_returns` | read | page_number | json_pointer |
| `taxes` | `tax_return_obligation_period_create` | `POST /tax_returns/obligation_periods` | write | — | json_pointer |
| `taxes` | `tax_scheme_get` | `GET /tax_schemes/{key}` | read | — | json_pointer |
| `taxes` | `tax_scheme_list` | `GET /tax_schemes` | read | page_number | json_pointer |
| `taxes` | `tax_type_get` | `GET /tax_types/{key}` | read | — | json_pointer |
| `taxes` | `tax_type_list` | `GET /tax_types` | read | page_number | json_pointer |
| `transactions` | `journal_code_create` | `POST /journal_codes` | write | — | json_pointer |
| `transactions` | `journal_code_delete` | `DELETE /journal_codes/{key}` | write | — | json_pointer |
| `transactions` | `journal_code_get` | `GET /journal_codes/{key}` | read | — | json_pointer |
| `transactions` | `journal_code_list` | `GET /journal_codes` | read | page_number | json_pointer |
| `transactions` | `journal_code_type_get` | `GET /journal_code_types/{key}` | read | — | json_pointer |
| `transactions` | `journal_code_type_list` | `GET /journal_code_types` | read | page_number | json_pointer |
| `transactions` | `journal_code_update` | `PUT /journal_codes/{key}` | write | — | json_pointer |
| `transactions` | `journal_create` | `POST /journals` | write | — | json_pointer |
| `transactions` | `journal_delete` | `DELETE /journals/{key}` | write | — | json_pointer |
| `transactions` | `journal_get` | `GET /journals/{key}` | read | — | json_pointer |
| `transactions` | `journal_list` | `GET /journals` | read | page_number | json_pointer |
| `transactions` | `journal_reissue` | `POST /journals/{key}/reissue` | write | — | json_pointer |
| `transactions` | `ledger_entry_get` | `GET /ledger_entries/{key}` | read | — | json_pointer |
| `transactions` | `ledger_entry_list` | `GET /ledger_entries` | read | page_number | json_pointer |
| `transactions` | `transaction_get` | `GET /transactions/{key}` | read | — | json_pointer |
| `transactions` | `transaction_list` | `GET /transactions` | read | page_number | json_pointer |
| `transactions` | `transaction_type_get` | `GET /transaction_types/{key}` | read | — | json_pointer |
| `transactions` | `transaction_type_list` | `GET /transaction_types` | read | page_number | json_pointer |

Écrites à la main et gardées : `attachment_file_get`, `document_changes`, `user_whoami`.

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `GET /attachments/{key}/file` | déclarée à la main (en-tête Accept: application/octet-stream) : attachment_file_get | réglages |

## Écarts depuis la génération précédente

Version `0.1.1` (spécification `3.1`) : ajouts ou modifications compatibles.
* Ajoutées : `address_create`, `address_delete`, `address_get`, `address_list`, `address_region_get`, `address_region_list`, `address_type_get`, `address_type_list`, `address_update`, `bank_deposit_create`, `bank_deposit_delete`, `bank_deposit_get`, `bank_deposit_list`, `contact_create`, `contact_delete`, `contact_get`, `contact_list`, `contact_person_create`, `contact_person_delete`, `contact_person_get`, `contact_person_list`, `contact_person_type_get`, `contact_person_type_list`, `contact_person_update`, `contact_type_get`, `contact_type_list`, `contact_update`, `country_get`, `country_group_get`, `country_group_list`, `country_list`
* Modifiées : `analysis_type_category_list`, `analysis_type_list`, `artefact_status_list`, `attachment_context_type_list`, `attachment_list`, `bank_account_list`, `bank_account_type_list`, `bank_opening_balance_list`, `bank_reconciliation_list`, `bank_transfer_list`, `business_activity_type_list`, `business_exchange_rate_list`, `business_list`, `business_type_list`, `catalog_item_type_list`, `coa_account_list`, `coa_template_list`, `contact_allocation_list`, `contact_opening_balance_list`, `contact_opening_balance_type_list`, `contact_payment_list`, `country_of_registration_list`, `currency_list`, `draft_tax_return_list`, `eu_goods_services_type_list`, `eu_sales_description_list`, `exchange_rate_list`, `hosted_artefact_payment_setting_list`, `journal_code_list`, `journal_code_type_list`, `journal_list`, `ledger_account_classification_list`, `ledger_account_list`, `ledger_account_opening_balance_list`, `ledger_account_type_list`, `ledger_entry_list`, `legal_form_type_list`, `live_exchange_rate_list`, `opening_balance_journal_list`, `other_payment_list`, `payment_method_list`, `product_list`, `product_sales_price_type_list`, `purchase_credit_note_list`, `purchase_invoice_list`, `purchase_quick_entry_list`, `quick_entry_type_list`, `sales_credit_note_list`, `sales_estimate_list`, `sales_invoice_list`, `sales_quick_entry_list`, `sales_quote_list`, `service_list`, `service_rate_type_list`, `stock_item_list`, `stock_movement_list`, `stock_movement_type_list`, `tax_determination_list`, `tax_office_list`, `tax_profile_list`, `tax_rate_list`, `tax_return_frequency_list`, `tax_return_list`, `tax_scheme_list`, `tax_type_list`, `transaction_list`, `transaction_type_list`, `unallocated_artefact_list`

## Points à relire

- [x] `auth` : moyens oauth2_code : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai user_whoami ; « qui suis-je » user_whoami
- [x] `cases` : business_list : entrées du cas fixées par les réglages (items_per_page) ; tax_determination_list : exemple du paramètre usage contraire à son schéma, écarté
- [x] `i18n` : clés lyxal_i18n connect.sage_accounting.name, connect.sage_accounting.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : address_list.items_per_page : valeur par défaut 100 (réglages [inputs.defaults]) ; address_region_list.items_per_page : valeur par défaut 100 (réglages [inputs.defaults]) ; address_type_list.items_per_page : valeur par défaut 100 (réglages [inputs.defaults]) ; analysis_type_category_list.items_per_page : valeur par défaut 100 (réglages [inputs.defaults]) ; analysis_type_list.items_per_page : valeur par défaut 100 (réglages [inputs.defaults]) ; artefact_status_list.items_per_page : valeur par défaut 100 (réglages [inputs.defaults]) ; attachment_context_type_list.items_per_page : valeur par défaut 100 (réglages [inputs.defaults]) ; attachment_create.attachment.file : contenu de fichier en Base64, 4000000 caractères au plus (réglages [inputs] base64_content) ; attachment_list.items_per_page : valeur par défaut 100 (réglages [inputs.defaults]) ; attachment_update.attachment.file : contenu de fichier en Base64, 4000000 caractères au plus (réglages [inputs] base64_content) ; bank_account_create.bank_account.bank_account_details.bic : règle bic déduite du nom ; bank_account_create.bank_account.bank_account_details.iban : règle iban déduite du nom ; bank_account_list.items_per_page : valeur par défaut 100 (réglages [inputs.defaults]) ; bank_account_type_list.items_per_page : valeur par défaut 100 (réglages [inputs.defaults]) ; bank_account_update.bank_account.bank_account_details.bic : règle bic déduite du nom ; bank_account_update.bank_account.bank_account_details.iban : règle iban déduite du nom ; bank_deposit_list.items_per_page : valeur par défaut 100 (réglages [inputs.defaults]) ; bank_opening_balance_list.items_per_page : valeur par défaut 100 (réglages [inputs.defaults]) ; bank_reconciliation_list.items_per_page : valeur par défaut 100 (réglages [inputs.defaults]) ; bank_transfer_list.items_per_page : valeur par défaut 100 (réglages [inputs.defaults]) ; business_activity_type_list.items_per_page : valeur par défaut 100 (réglages [inputs.defaults]) ; business_exchange_rate_list.items_per_page : valeur par défaut 100 (réglages [inputs.defaults]) ; business_list.items_per_page : valeur par défaut 100 (réglages [inputs.defaults]) ; business_setting_update.business_settings.siret : règle luhn déduite du nom ; business_type_list.items_per_page : valeur par défaut 100 (réglages [inputs.defaults]) ; catalog_item_type_list.items_per_page : valeur par défaut 100 (réglages [inputs.defaults]) ; coa_account_list.items_per_page : valeur par défaut 100 (réglages [inputs.defaults]) ; coa_template_list.items_per_page : valeur par défaut 100 (réglages [inputs.defaults]) ; contact_allocation_list.items_per_page : valeur par défaut 100 (réglages [inputs.defaults]) ; contact_create.contact.bank_account_details.bic : règle bic déduite du nom ; contact_create.contact.bank_account_details.iban : règle iban déduite du nom ; contact_list.items_per_page : valeur par défaut 100 (réglages [inputs.defaults]) ; contact_opening_balance_list.items_per_page : valeur par défaut 100 (réglages [inputs.defaults]) ; contact_opening_balance_type_list.items_per_page : valeur par défaut 100 (réglages [inputs.defaults]) ; contact_payment_list.items_per_page : valeur par défaut 100 (réglages [inputs.defaults]) ; contact_person_list.items_per_page : valeur par défaut 100 (réglages [inputs.defaults]) ; contact_person_type_list.items_per_page : valeur par défaut 100 (réglages [inputs.defaults]) ; contact_type_list.items_per_page : valeur par défaut 100 (réglages [inputs.defaults]) ; contact_update.contact.bank_account_details.bic : règle bic déduite du nom ; contact_update.contact.bank_account_details.iban : règle iban déduite du nom ; country_group_list.items_per_page : valeur par défaut 100 (réglages [inputs.defaults]) ; country_list.items_per_page : valeur par défaut 100 (réglages [inputs.defaults]) ; country_of_registration_list.items_per_page : valeur par défaut 100 (réglages [inputs.defaults]) ; currency_list.items_per_page : valeur par défaut 100 (réglages [inputs.defaults]) ; draft_tax_return_list.items_per_page : valeur par défaut 100 (réglages [inputs.defaults]) ; eu_goods_services_type_list.items_per_page : valeur par défaut 100 (réglages [inputs.defaults]) ; eu_sales_description_list.items_per_page : valeur par défaut 100 (réglages [inputs.defaults]) ; exchange_rate_list.items_per_page : valeur par défaut 100 (réglages [inputs.defaults]) ; hosted_artefact_payment_setting_list.items_per_page : valeur par défaut 100 (réglages [inputs.defaults]) ; journal_code_list.items_per_page : valeur par défaut 100 (réglages [inputs.defaults]) ; journal_code_type_list.items_per_page : valeur par défaut 100 (réglages [inputs.defaults]) ; journal_list.items_per_page : valeur par défaut 100 (réglages [inputs.defaults]) ; ledger_account_classification_list.items_per_page : valeur par défaut 100 (réglages [inputs.defaults]) ; ledger_account_list.items_per_page : valeur par défaut 100 (réglages [inputs.defaults]) ; ledger_account_opening_balance_list.items_per_page : valeur par défaut 100 (réglages [inputs.defaults]) ; ledger_account_type_list.items_per_page : valeur par défaut 100 (réglages [inputs.defaults]) ; ledger_entry_list.items_per_page : valeur par défaut 100 (réglages [inputs.defaults]) ; legal_form_type_list.items_per_page : valeur par défaut 100 (réglages [inputs.defaults]) ; live_exchange_rate_list.items_per_page : valeur par défaut 100 (réglages [inputs.defaults]) ; opening_balance_journal_list.items_per_page : valeur par défaut 100 (réglages [inputs.defaults]) ; other_payment_list.items_per_page : valeur par défaut 100 (réglages [inputs.defaults]) ; payment_method_list.items_per_page : valeur par défaut 100 (réglages [inputs.defaults]) ; product_list.items_per_page : valeur par défaut 100 (réglages [inputs.defaults]) ; product_sales_price_type_list.items_per_page : valeur par défaut 100 (réglages [inputs.defaults]) ; purchase_credit_note_list.items_per_page : valeur par défaut 100 (réglages [inputs.defaults]) ; purchase_invoice_list.items_per_page : valeur par défaut 100 (réglages [inputs.defaults]) ; purchase_quick_entry_list.items_per_page : valeur par défaut 100 (réglages [inputs.defaults]) ; quick_entry_type_list.items_per_page : valeur par défaut 100 (réglages [inputs.defaults]) ; sales_credit_note_list.items_per_page : valeur par défaut 100 (réglages [inputs.defaults]) ; sales_estimate_list.items_per_page : valeur par défaut 100 (réglages [inputs.defaults]) ; sales_invoice_list.items_per_page : valeur par défaut 100 (réglages [inputs.defaults]) ; sales_quick_entry_list.items_per_page : valeur par défaut 100 (réglages [inputs.defaults]) ; sales_quote_list.items_per_page : valeur par défaut 100 (réglages [inputs.defaults]) ; service_list.items_per_page : valeur par défaut 100 (réglages [inputs.defaults]) ; service_rate_type_list.items_per_page : valeur par défaut 100 (réglages [inputs.defaults]) ; stock_item_list.items_per_page : valeur par défaut 100 (réglages [inputs.defaults]) ; stock_movement_list.items_per_page : valeur par défaut 100 (réglages [inputs.defaults]) ; stock_movement_type_list.items_per_page : valeur par défaut 100 (réglages [inputs.defaults]) ; tax_determination_list.items_per_page : valeur par défaut 100 (réglages [inputs.defaults]) ; tax_office_list.items_per_page : valeur par défaut 100 (réglages [inputs.defaults]) ; tax_profile_list.items_per_page : valeur par défaut 100 (réglages [inputs.defaults]) ; tax_rate_list.items_per_page : valeur par défaut 100 (réglages [inputs.defaults]) ; tax_return_frequency_list.items_per_page : valeur par défaut 100 (réglages [inputs.defaults]) ; tax_return_list.items_per_page : valeur par défaut 100 (réglages [inputs.defaults]) ; tax_scheme_list.items_per_page : valeur par défaut 100 (réglages [inputs.defaults]) ; tax_type_list.items_per_page : valeur par défaut 100 (réglages [inputs.defaults]) ; transaction_list.items_per_page : valeur par défaut 100 (réglages [inputs.defaults]) ; transaction_type_list.items_per_page : valeur par défaut 100 (réglages [inputs.defaults]) ; unallocated_artefact_list.items_per_page : valeur par défaut 100 (réglages [inputs.defaults])
- [x] `license` : licence de la spécification : aucune licence déclarée : description non recopiée, empreinte et adresse notées
- [x] `output` : email_setting_list : réponse entière (pdf_attached, send_bcc, updated_at à côté de default_messages)
- [x] `polling` : déclencheurs polling proposés (opération de liste à réponse propre { items, cursor }, CONNECTORS.md §15) : address_list (updated_or_created_since); analysis_type_category_list (updated_or_created_since); analysis_type_list (updated_or_created_since); attachment_list (updated_or_created_since); bank_account_list (updated_or_created_since); bank_deposit_list (updated_or_created_since); bank_opening_balance_list (updated_or_created_since); bank_reconciliation_list (updated_or_created_since); bank_transfer_list (updated_or_created_since); coa_account_list (updated_or_created_since); contact_allocation_list (updated_or_created_since); contact_opening_balance_list (updated_or_created_since); contact_payment_list (updated_or_created_since); contact_person_list (updated_or_created_since); contact_list (updated_or_created_since); journal_code_list (updated_or_created_since); journal_list (updated_or_created_since); ledger_account_opening_balance_list (updated_or_created_since); ledger_account_list (updated_or_created_since); ledger_entry_list (updated_or_created_since); other_payment_list (updated_or_created_since); product_list (updated_or_created_since); purchase_credit_note_list (updated_or_created_since); purchase_invoice_list (updated_or_created_since); purchase_quick_entry_list (updated_or_created_since); sales_credit_note_list (updated_or_created_since); sales_estimate_list (updated_or_created_since); sales_invoice_list (updated_or_created_since); sales_quick_entry_list (updated_or_created_since); sales_quote_list (updated_or_created_since); service_rate_type_list (updated_or_created_since); service_list (updated_or_created_since); stock_item_list (updated_or_created_since); stock_movement_list (updated_or_created_since); tax_profile_list (updated_or_created_since); tax_rate_list (updated_or_created_since); tax_return_list (updated_or_created_since); transaction_list (updated_or_created_since, updated_from_date)
- [x] `rate_limit` : débit déclaré : {"level": "connection", "per_second": 5} (documentation du service) et limites des réponses (4 Mio)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : address_delete, analysis_type_category_delete, attachment_delete, bank_account_delete, bank_deposit_create, bank_deposit_delete, bank_opening_balance_create, bank_opening_balance_delete, bank_opening_balance_update, bank_transfer_create, bank_transfer_delete, bank_transfer_update, business_exchange_rate_delete, contact_allocation_create, contact_allocation_delete, contact_allocation_update, contact_delete, contact_opening_balance_create, contact_opening_balance_delete, contact_opening_balance_update, contact_payment_create, contact_payment_delete, contact_payment_update, contact_person_delete, draft_tax_return_create, draft_tax_return_delete, hosted_artefact_payment_setting_create, hosted_artefact_payment_setting_delete, journal_code_delete, journal_create, journal_delete, journal_reissue, ledger_account_opening_balance_create, ledger_account_opening_balance_delete, ledger_account_opening_balance_update, opening_balance_journal_create, opening_balance_journal_delete, other_payment_create, other_payment_delete, other_payment_update, product_delete, product_sales_price_type_delete, purchase_credit_note_create, purchase_credit_note_delete, purchase_credit_note_release, purchase_credit_note_update, purchase_invoice_create, purchase_invoice_delete, purchase_invoice_release, purchase_invoice_update, purchase_quick_entry_create, purchase_quick_entry_delete, purchase_quick_entry_update, sales_credit_note_create, sales_credit_note_delete, sales_credit_note_release, sales_credit_note_update, sales_estimate_delete, sales_invoice_create, sales_invoice_delete, sales_invoice_release, sales_invoice_update, sales_quick_entry_create, sales_quick_entry_delete, sales_quick_entry_update, sales_quote_delete, service_delete, service_rate_type_delete, stock_item_delete, stock_movement_delete, tax_rate_delete, tax_return_obligation_period_create
