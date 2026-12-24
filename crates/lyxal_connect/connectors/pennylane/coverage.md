# Couverture du connecteur `pennylane`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : Company V2, version `2.0` (OpenAPI 3.0.1)
* Empreinte de la spécification : `sha256:48e6709e7cb3863b34680e0f54e893a907bed2e0b3f5e39522258b12d5d20d14`
* Source : https://pennylane.readme.io/openapi/accounting.json (téléchargée le 2026-12-06, non recopiée)
* Licence de la spécification : aucune licence déclarée par la description (conditions d'utilisation de Pennylane seulement) : non recopiée dans le dépôt, lue pour les noms, chemins et schémas
* Version du connecteur : `0.1.0`
* Opérations : 173 générées, 14 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `bank_accounts` | `bank_account_create` | `POST /api/external/v2/bank_accounts` | write | — | json_pointer |
| `bank_accounts` | `bank_account_get` | `GET /api/external/v2/bank_accounts/{id}` | read | — | json_pointer |
| `bank_accounts` | `bank_account_list` | `GET /api/external/v2/bank_accounts` | read | cursor_param | json_pointer |
| `bank_establishments` | `bank_establishment_list` | `GET /api/external/v2/bank_establishments` | read | cursor_param | json_pointer |
| `billing_email_templates` | `billing_email_template_list` | `GET /api/external/v2/billing_email_templates` | read | cursor_param | json_pointer |
| `billing_subscriptions` | `billing_subscription_create` | `POST /api/external/v2/billing_subscriptions` | write | — | json_pointer |
| `billing_subscriptions` | `billing_subscription_get` | `GET /api/external/v2/billing_subscriptions/{id}` | read | — | json_pointer |
| `billing_subscriptions` | `billing_subscription_invoice_line_list` | `GET /api/external/v2/billing_subscriptions/{billing_subscription_id}/invoice_lines` | read | cursor_param | json_pointer |
| `billing_subscriptions` | `billing_subscription_invoice_line_section_list` | `GET /api/external/v2/billing_subscriptions/{billing_subscription_id}/invoice_line_sections` | read | cursor_param | json_pointer |
| `billing_subscriptions` | `billing_subscription_list` | `GET /api/external/v2/billing_subscriptions` | read | cursor_param | json_pointer |
| `billing_subscriptions` | `billing_subscription_update` | `PUT /api/external/v2/billing_subscriptions/{id}` | write | — | json_pointer |
| `categories` | `category_create` | `POST /api/external/v2/categories` | write | — | json_pointer |
| `categories` | `category_get` | `GET /api/external/v2/categories/{id}` | read | — | json_pointer |
| `categories` | `category_group_list` | `GET /api/external/v2/category_groups` | read | cursor_param | json_pointer |
| `categories` | `category_list` | `GET /api/external/v2/categories` | read | cursor_param | json_pointer |
| `categories` | `category_update` | `PUT /api/external/v2/categories/{id}` | write | — | json_pointer |
| `category_groups` | `category_group_category_list` | `GET /api/external/v2/category_groups/{category_group_id}/categories` | read | cursor_param | json_pointer |
| `category_groups` | `category_group_create` | `POST /api/external/v2/category_groups` | write | — | json_pointer |
| `category_groups` | `category_group_get` | `GET /api/external/v2/category_groups/{id}` | read | — | json_pointer |
| `category_groups` | `category_group_update` | `PUT /api/external/v2/category_groups/{id}` | write | — | json_pointer |
| `changelogs` | `changelog_customer_invoice_list` | `GET /api/external/v2/changelogs/customer_invoices` | read | cursor_param | json_pointer |
| `changelogs` | `changelog_customer_list` | `GET /api/external/v2/changelogs/customers` | read | cursor_param | json_pointer |
| `changelogs` | `changelog_ledger_entry_category_list` | `GET /api/external/v2/changelogs/ledger_entries_categories` | read | cursor_param | json_pointer |
| `changelogs` | `changelog_ledger_entry_line_category_list` | `GET /api/external/v2/changelogs/ledger_entry_lines_categories` | read | cursor_param | json_pointer |
| `changelogs` | `changelog_ledger_entry_line_list` | `GET /api/external/v2/changelogs/ledger_entry_lines` | read | cursor_param | json_pointer |
| `changelogs` | `changelog_ledger_entry_list` | `GET /api/external/v2/changelogs/ledger_entries` | read | cursor_param | json_pointer |
| `changelogs` | `changelog_product_list` | `GET /api/external/v2/changelogs/products` | read | cursor_param | json_pointer |
| `changelogs` | `changelog_supplier_invoice_list` | `GET /api/external/v2/changelogs/supplier_invoices` | read | cursor_param | json_pointer |
| `changelogs` | `changelog_supplier_list` | `GET /api/external/v2/changelogs/suppliers` | read | cursor_param | json_pointer |
| `changelogs` | `changelog_transaction_list` | `GET /api/external/v2/changelogs/transactions` | read | cursor_param | json_pointer |
| `commercial_documents` | `commercial_document_appendix_list` | `GET /api/external/v2/commercial_documents/{commercial_document_id}/appendices` | read | cursor_param | json_pointer |
| `commercial_documents` | `commercial_document_create` | `POST /api/external/v2/commercial_documents` | write | — | json_pointer |
| `commercial_documents` | `commercial_document_get` | `GET /api/external/v2/commercial_documents/{id}` | read | — | json_pointer |
| `commercial_documents` | `commercial_document_invoice_line_list` | `GET /api/external/v2/commercial_documents/{commercial_document_id}/invoice_lines` | read | cursor_param | json_pointer |
| `commercial_documents` | `commercial_document_invoice_line_section_list` | `GET /api/external/v2/commercial_documents/{commercial_document_id}/invoice_line_sections` | read | cursor_param | json_pointer |
| `commercial_documents` | `commercial_document_list` | `GET /api/external/v2/commercial_documents` | read | cursor_param | json_pointer |
| `commercial_documents` | `commercial_document_send_by_email` | `POST /api/external/v2/commercial_documents/{id}/send_by_email` | write | — | json_pointer |
| `commercial_documents` | `commercial_document_update` | `PUT /api/external/v2/commercial_documents/{id}` | write | — | json_pointer |
| `company` | `company_feature_list` | `GET /api/external/v2/company/features` | read | — | json_pointer |
| `customer_invoice_templates` | `customer_invoice_template_list` | `GET /api/external/v2/customer_invoice_templates` | read | cursor_param | json_pointer |
| `customer_invoices` | `customer_invoice_appendix_list` | `GET /api/external/v2/customer_invoices/{customer_invoice_id}/appendices` | read | cursor_param | json_pointer |
| `customer_invoices` | `customer_invoice_category_list` | `GET /api/external/v2/customer_invoices/{customer_invoice_id}/categories` | read | cursor_param | json_pointer |
| `customer_invoices` | `customer_invoice_category_update` | `PUT /api/external/v2/customer_invoices/{customer_invoice_id}/categories` | write | — | json_pointer |
| `customer_invoices` | `customer_invoice_comment_create` | `POST /api/external/v2/customer_invoices/{customer_invoice_id}/comments` | write | — | json_pointer |
| `customer_invoices` | `customer_invoice_comment_list` | `GET /api/external/v2/customer_invoices/{customer_invoice_id}/comments` | read | cursor_param | json_pointer |
| `customer_invoices` | `customer_invoice_create` | `POST /api/external/v2/customer_invoices` | write | — | json_pointer |
| `customer_invoices` | `customer_invoice_create_from_quote` | `POST /api/external/v2/customer_invoices/create_from_quote` | write | — | json_pointer |
| `customer_invoices` | `customer_invoice_custom_header_field_list` | `GET /api/external/v2/customer_invoices/{customer_invoice_id}/custom_header_fields` | read | cursor_param | json_pointer |
| `customer_invoices` | `customer_invoice_delete` | `DELETE /api/external/v2/customer_invoices/{id}` | write | — | json_pointer |
| `customer_invoices` | `customer_invoice_finalize` | `PUT /api/external/v2/customer_invoices/{id}/finalize` | write | — | json_pointer |
| `customer_invoices` | `customer_invoice_get` | `GET /api/external/v2/customer_invoices/{id}` | read | — | json_pointer |
| `customer_invoices` | `customer_invoice_import` | `POST /api/external/v2/customer_invoices/import` | write | — | json_pointer |
| `customer_invoices` | `customer_invoice_imported_update` | `PUT /api/external/v2/customer_invoices/{id}/update_imported` | write | — | json_pointer |
| `customer_invoices` | `customer_invoice_installment_list` | `GET /api/external/v2/customer_invoices/{customer_invoice_id}/installments` | read | cursor_param | json_pointer |
| `customer_invoices` | `customer_invoice_installment_mark_as_paid` | `PUT /api/external/v2/customer_invoices/{customer_invoice_id}/installments/{id}/mark_as_paid` | write | — | json_pointer |
| `customer_invoices` | `customer_invoice_invoice_line_list` | `GET /api/external/v2/customer_invoices/{customer_invoice_id}/invoice_lines` | read | cursor_param | json_pointer |
| `customer_invoices` | `customer_invoice_invoice_line_section_list` | `GET /api/external/v2/customer_invoices/{customer_invoice_id}/invoice_line_sections` | read | cursor_param | json_pointer |
| `customer_invoices` | `customer_invoice_link_credit_note` | `POST /api/external/v2/customer_invoices/{id}/link_credit_note` | write | — | json_pointer |
| `customer_invoices` | `customer_invoice_list` | `GET /api/external/v2/customer_invoices` | read | cursor_param | json_pointer |
| `customer_invoices` | `customer_invoice_mark_as_paid` | `PUT /api/external/v2/customer_invoices/{id}/mark_as_paid` | write | — | json_pointer |
| `customer_invoices` | `customer_invoice_matched_transaction_list` | `GET /api/external/v2/customer_invoices/{customer_invoice_id}/matched_transactions` | read | cursor_param | json_pointer |
| `customer_invoices` | `customer_invoice_payment_list` | `GET /api/external/v2/customer_invoices/{customer_invoice_id}/payments` | read | cursor_param | json_pointer |
| `customer_invoices` | `customer_invoice_send_by_email` | `POST /api/external/v2/customer_invoices/{id}/send_by_email` | write | — | json_pointer |
| `customer_invoices` | `customer_invoice_send_to_pa` | `POST /api/external/v2/customer_invoices/{id}/send_to_pa` | write | — | json_pointer |
| `customer_invoices` | `customer_invoice_update` | `PUT /api/external/v2/customer_invoices/{id}` | write | — | json_pointer |
| `customers` | `company_customer_create` | `POST /api/external/v2/company_customers` | write | — | json_pointer |
| `customers` | `company_customer_get` | `GET /api/external/v2/company_customers/{id}` | read | — | json_pointer |
| `customers` | `company_customer_update` | `PUT /api/external/v2/company_customers/{id}` | write | — | json_pointer |
| `customers` | `customer_category_list` | `GET /api/external/v2/customers/{customer_id}/categories` | read | cursor_param | json_pointer |
| `customers` | `customer_category_update` | `PUT /api/external/v2/customers/{customer_id}/categories` | write | — | json_pointer |
| `customers` | `customer_contact_create` | `POST /api/external/v2/customers/{customer_id}/contacts` | write | — | json_pointer |
| `customers` | `customer_contact_delete` | `DELETE /api/external/v2/customers/{customer_id}/contacts/{id}` | write | — | json_pointer |
| `customers` | `customer_contact_get` | `GET /api/external/v2/customers/{customer_id}/contacts/{id}` | read | — | json_pointer |
| `customers` | `customer_contact_list` | `GET /api/external/v2/customers/{customer_id}/contacts` | read | cursor_param | json_pointer |
| `customers` | `customer_contact_update` | `PUT /api/external/v2/customers/{customer_id}/contacts/{id}` | write | — | json_pointer |
| `customers` | `customer_create` | `POST /api/external/v2/customers` | write | — | json_pointer |
| `customers` | `customer_electronic_billing_address_list` | `GET /api/external/v2/customers/{customer_id}/electronic_billing_addresses` | read | — | json_pointer |
| `customers` | `customer_get` | `GET /api/external/v2/customers/{id}` | read | — | json_pointer |
| `customers` | `customer_list` | `GET /api/external/v2/customers` | read | cursor_param | json_pointer |
| `customers` | `customer_update` | `PUT /api/external/v2/customers/{id}` | write | — | json_pointer |
| `customers` | `individual_customer_create` | `POST /api/external/v2/individual_customers` | write | — | json_pointer |
| `customers` | `individual_customer_get` | `GET /api/external/v2/individual_customers/{id}` | read | — | json_pointer |
| `customers` | `individual_customer_update` | `PUT /api/external/v2/individual_customers/{id}` | write | — | json_pointer |
| `fiscal_years` | `fiscal_year_list` | `GET /api/external/v2/fiscal_years` | read | cursor_param | json_pointer |
| `journals` | `journal_create` | `POST /api/external/v2/journals` | write | — | json_pointer |
| `journals` | `journal_get` | `GET /api/external/v2/journals/{id}` | read | — | json_pointer |
| `journals` | `journal_list` | `GET /api/external/v2/journals` | read | cursor_param | json_pointer |
| `ledger_accounts` | `ledger_account_create` | `POST /api/external/v2/ledger_accounts` | write | — | json_pointer |
| `ledger_accounts` | `ledger_account_get` | `GET /api/external/v2/ledger_accounts/{id}` | read | — | json_pointer |
| `ledger_accounts` | `ledger_account_list` | `GET /api/external/v2/ledger_accounts` | read | cursor_param | json_pointer |
| `ledger_accounts` | `ledger_account_update` | `PUT /api/external/v2/ledger_accounts/{id}` | write | — | json_pointer |
| `ledger_entries` | `ledger_entry_create` | `POST /api/external/v2/ledger_entries` | write | — | json_pointer |
| `ledger_entries` | `ledger_entry_dms_file_list` | `GET /api/external/v2/ledger_entries/{ledger_entry_id}/dms_files` | read | cursor_param | json_pointer |
| `ledger_entries` | `ledger_entry_get` | `GET /api/external/v2/ledger_entries/{id}` | read | — | json_pointer |
| `ledger_entries` | `ledger_entry_ledger_entry_line_list` | `GET /api/external/v2/ledger_entries/{ledger_entry_id}/ledger_entry_lines` | read | cursor_param | json_pointer |
| `ledger_entries` | `ledger_entry_list` | `GET /api/external/v2/ledger_entries` | read | cursor_param | json_pointer |
| `ledger_entries` | `ledger_entry_update` | `PUT /api/external/v2/ledger_entries/{id}` | write | — | json_pointer |
| `ledger_entry_lines` | `ledger_entry_line_category_list` | `GET /api/external/v2/ledger_entry_lines/{ledger_entry_line_id}/categories` | read | cursor_param | json_pointer |
| `ledger_entry_lines` | `ledger_entry_line_category_update` | `PUT /api/external/v2/ledger_entry_lines/{ledger_entry_line_id}/categories` | write | — | json_pointer |
| `ledger_entry_lines` | `ledger_entry_line_get` | `GET /api/external/v2/ledger_entry_lines/{id}` | read | — | json_pointer |
| `ledger_entry_lines` | `ledger_entry_line_lettered_ledger_entry_line_list` | `GET /api/external/v2/ledger_entry_lines/{ledger_entry_line_id}/lettered_ledger_entry_lines` | read | cursor_param | json_pointer |
| `ledger_entry_lines` | `ledger_entry_line_lettering_create` | `POST /api/external/v2/ledger_entry_lines/lettering` | write | — | json_pointer |
| `ledger_entry_lines` | `ledger_entry_line_lettering_delete` | `DELETE /api/external/v2/ledger_entry_lines/lettering` | write | — | json_pointer |
| `ledger_entry_lines` | `ledger_entry_line_list` | `GET /api/external/v2/ledger_entry_lines` | read | cursor_param | json_pointer |
| `mandates` | `gocardless_mandate_associate` | `POST /api/external/v2/gocardless_mandates/{gocardless_mandate_id}/associations` | write | — | json_pointer |
| `mandates` | `gocardless_mandate_cancel` | `POST /api/external/v2/gocardless_mandates/{gocardless_mandate_id}/cancellations` | write | — | json_pointer |
| `mandates` | `gocardless_mandate_get` | `GET /api/external/v2/gocardless_mandates/{id}` | read | — | json_pointer |
| `mandates` | `gocardless_mandate_list` | `GET /api/external/v2/gocardless_mandates` | read | cursor_param | json_pointer |
| `mandates` | `gocardless_mandate_mail_request_create` | `POST /api/external/v2/gocardless_mandates/mail_requests` | write | — | json_pointer |
| `mandates` | `pro_account_mandate_list` | `GET /api/external/v2/pro_account/mandates` | read | cursor_param | json_pointer |
| `mandates` | `pro_account_mandate_migration_create` | `POST /api/external/v2/pro_account/mandate_migrations` | write | — | json_pointer |
| `mandates` | `pro_account_mandate_migration_list` | `GET /api/external/v2/pro_account/mandate_migrations` | read | cursor_param | json_pointer |
| `mandates` | `pro_account_mandate_request_create` | `POST /api/external/v2/pro_account/mandate_requests` | write | — | json_pointer |
| `mandates` | `sepa_mandate_create` | `POST /api/external/v2/sepa_mandates` | write | — | json_pointer |
| `mandates` | `sepa_mandate_delete` | `DELETE /api/external/v2/sepa_mandates/{id}` | write | — | json_pointer |
| `mandates` | `sepa_mandate_get` | `GET /api/external/v2/sepa_mandates/{id}` | read | — | json_pointer |
| `mandates` | `sepa_mandate_list` | `GET /api/external/v2/sepa_mandates` | read | cursor_param | json_pointer |
| `mandates` | `sepa_mandate_update` | `PUT /api/external/v2/sepa_mandates/{id}` | write | — | json_pointer |
| `numberings` | `numbering_list` | `GET /api/external/v2/numberings` | read | cursor_param | json_pointer |
| `pa_registrations` | `pa_registration_list` | `GET /api/external/v2/pa_registrations` | read | — | json_pointer |
| `products` | `product_create` | `POST /api/external/v2/products` | write | — | json_pointer |
| `products` | `product_get` | `GET /api/external/v2/products/{id}` | read | — | json_pointer |
| `products` | `product_list` | `GET /api/external/v2/products` | read | cursor_param | json_pointer |
| `products` | `product_update` | `PUT /api/external/v2/products/{id}` | write | — | json_pointer |
| `purchase_requests` | `purchase_request_get` | `GET /api/external/v2/purchase_requests/{id}` | read | — | json_pointer |
| `purchase_requests` | `purchase_request_import` | `POST /api/external/v2/purchase_requests/imports` | write | — | json_pointer |
| `purchase_requests` | `purchase_request_list` | `GET /api/external/v2/purchase_requests` | read | cursor_param | json_pointer |
| `quotes` | `changelog_quote_list` | `GET /api/external/v2/changelogs/quotes` | read | cursor_param | json_pointer |
| `quotes` | `quote_appendix_list` | `GET /api/external/v2/quotes/{quote_id}/appendices` | read | cursor_param | json_pointer |
| `quotes` | `quote_create` | `POST /api/external/v2/quotes` | write | — | json_pointer |
| `quotes` | `quote_get` | `GET /api/external/v2/quotes/{id}` | read | — | json_pointer |
| `quotes` | `quote_invoice_line_list` | `GET /api/external/v2/quotes/{quote_id}/invoice_lines` | read | cursor_param | json_pointer |
| `quotes` | `quote_invoice_line_section_list` | `GET /api/external/v2/quotes/{quote_id}/invoice_line_sections` | read | cursor_param | json_pointer |
| `quotes` | `quote_list` | `GET /api/external/v2/quotes` | read | cursor_param | json_pointer |
| `quotes` | `quote_send_by_email` | `POST /api/external/v2/quotes/{id}/send_by_email` | write | — | json_pointer |
| `quotes` | `quote_status_update` | `PUT /api/external/v2/quotes/{id}/update_status` | write | — | json_pointer |
| `quotes` | `quote_update` | `PUT /api/external/v2/quotes/{id}` | write | — | json_pointer |
| `supplier_invoices` | `supplier_invoice_accounting_validate` | `PUT /api/external/v2/supplier_invoices/{id}/validate_accounting` | write | — | json_pointer |
| `supplier_invoices` | `supplier_invoice_category_list` | `GET /api/external/v2/supplier_invoices/{supplier_invoice_id}/categories` | read | cursor_param | json_pointer |
| `supplier_invoices` | `supplier_invoice_category_update` | `PUT /api/external/v2/supplier_invoices/{supplier_invoice_id}/categories` | write | — | json_pointer |
| `supplier_invoices` | `supplier_invoice_e_invoice_status_update` | `PUT /api/external/v2/supplier_invoices/{supplier_invoice_id}/e_invoice_status` | write | — | json_pointer |
| `supplier_invoices` | `supplier_invoice_get` | `GET /api/external/v2/supplier_invoices/{id}` | read | — | json_pointer |
| `supplier_invoices` | `supplier_invoice_import` | `POST /api/external/v2/supplier_invoices/import` | write | — | json_pointer |
| `supplier_invoices` | `supplier_invoice_invoice_line_list` | `GET /api/external/v2/supplier_invoices/{supplier_invoice_id}/invoice_lines` | read | cursor_param | json_pointer |
| `supplier_invoices` | `supplier_invoice_list` | `GET /api/external/v2/supplier_invoices` | read | cursor_param | json_pointer |
| `supplier_invoices` | `supplier_invoice_matched_transaction_list` | `GET /api/external/v2/supplier_invoices/{supplier_invoice_id}/matched_transactions` | read | cursor_param | json_pointer |
| `supplier_invoices` | `supplier_invoice_payment_list` | `GET /api/external/v2/supplier_invoices/{supplier_invoice_id}/payments` | read | cursor_param | json_pointer |
| `supplier_invoices` | `supplier_invoice_payment_status_update` | `PUT /api/external/v2/supplier_invoices/{supplier_invoice_id}/payment_status` | write | — | json_pointer |
| `supplier_invoices` | `supplier_invoice_purchase_request_link` | `POST /api/external/v2/supplier_invoices/{supplier_invoice_id}/linked_purchase_requests` | write | — | json_pointer |
| `supplier_invoices` | `supplier_invoice_update` | `PUT /api/external/v2/supplier_invoices/{id}` | write | — | json_pointer |
| `suppliers` | `supplier_category_list` | `GET /api/external/v2/suppliers/{supplier_id}/categories` | read | cursor_param | json_pointer |
| `suppliers` | `supplier_category_update` | `PUT /api/external/v2/suppliers/{supplier_id}/categories` | write | — | json_pointer |
| `suppliers` | `supplier_create` | `POST /api/external/v2/suppliers` | write | — | json_pointer |
| `suppliers` | `supplier_get` | `GET /api/external/v2/suppliers/{id}` | read | — | json_pointer |
| `suppliers` | `supplier_list` | `GET /api/external/v2/suppliers` | read | cursor_param | json_pointer |
| `suppliers` | `supplier_update` | `PUT /api/external/v2/suppliers/{id}` | write | — | json_pointer |
| `transactions` | `customer_invoice_matched_transaction_create` | `POST /api/external/v2/customer_invoices/{customer_invoice_id}/matched_transactions` | write | — | json_pointer |
| `transactions` | `customer_invoice_matched_transaction_delete` | `DELETE /api/external/v2/customer_invoices/{customer_invoice_id}/matched_transactions/{id}` | write | — | json_pointer |
| `transactions` | `supplier_invoice_matched_transaction_create` | `POST /api/external/v2/supplier_invoices/{supplier_invoice_id}/matched_transactions` | write | — | json_pointer |
| `transactions` | `supplier_invoice_matched_transaction_delete` | `DELETE /api/external/v2/supplier_invoices/{supplier_invoice_id}/matched_transactions/{id}` | write | — | json_pointer |
| `transactions` | `transaction_category_list` | `GET /api/external/v2/transactions/{transaction_id}/categories` | read | cursor_param | json_pointer |
| `transactions` | `transaction_category_update` | `PUT /api/external/v2/transactions/{transaction_id}/categories` | write | — | json_pointer |
| `transactions` | `transaction_create` | `POST /api/external/v2/transactions` | write | — | json_pointer |
| `transactions` | `transaction_get` | `GET /api/external/v2/transactions/{id}` | read | — | json_pointer |
| `transactions` | `transaction_list` | `GET /api/external/v2/transactions` | read | cursor_param | json_pointer |
| `transactions` | `transaction_matched_invoice_list` | `GET /api/external/v2/transactions/{transaction_id}/matched_invoices` | read | cursor_param | json_pointer |
| `transactions` | `transaction_update` | `PUT /api/external/v2/transactions/{id}` | write | — | json_pointer |
| `trial_balance` | `trial_balance_get` | `GET /api/external/v2/trial_balance` | read | cursor_param | json_pointer |
| `users` | `me_get` | `GET /api/external/v2/me` | read | — | json_pointer |
| `webhooks` | `webhook_subscription_delete` | `DELETE /api/external/v2/webhook_subscriptions/{id}` | write | — | json_pointer |
| `webhooks` | `webhook_subscription_get` | `GET /api/external/v2/webhook_subscriptions/{id}` | read | — | json_pointer |
| `webhooks` | `webhook_subscription_list` | `GET /api/external/v2/webhook_subscriptions` | read | cursor_param | json_pointer |
| `webhooks` | `webhook_subscription_update` | `PUT /api/external/v2/webhook_subscriptions/{id}` | write | — | json_pointer |

Écrites à la main et gardées : `changelog_changes`, `me_whoami`.

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `GET /api/external/v2/exports/analytical_general_ledgers/{id}` | export dont l'adresse signée à durée courte (file_url) est le seul résultat : un secret ne passe jamais par une opération déclarée | réglages |
| `GET /api/external/v2/exports/fecs/{id}` | export dont l'adresse signée à durée courte (file_url) est le seul résultat : un secret ne passe jamais par une opération déclarée | réglages |
| `GET /api/external/v2/exports/general_ledgers/{id}` | export dont l'adresse signée à durée courte (file_url) est le seul résultat : un secret ne passe jamais par une opération déclarée | réglages |
| `POST /api/external/v2/commercial_documents/{commercial_document_id}/appendices` | corps multipart/form-data : fonction propre ou encodeur à écrire à la main | automatique |
| `POST /api/external/v2/customer_invoices/e_invoices/imports` | corps multipart/form-data : fonction propre ou encodeur à écrire à la main | automatique |
| `POST /api/external/v2/customer_invoices/{customer_invoice_id}/appendices` | corps multipart/form-data : fonction propre ou encodeur à écrire à la main | automatique |
| `POST /api/external/v2/exports/analytical_general_ledgers` | export dont l'adresse signée à durée courte (file_url) est le seul résultat : un secret ne passe jamais par une opération déclarée | réglages |
| `POST /api/external/v2/exports/fecs` | export dont l'adresse signée à durée courte (file_url) est le seul résultat : un secret ne passe jamais par une opération déclarée | réglages |
| `POST /api/external/v2/exports/general_ledgers` | export dont l'adresse signée à durée courte (file_url) est le seul résultat : un secret ne passe jamais par une opération déclarée | réglages |
| `POST /api/external/v2/file_attachments` | corps multipart/form-data : fonction propre ou encodeur à écrire à la main | automatique |
| `POST /api/external/v2/ledger_attachments` | dépréciée par la spécification | automatique |
| `POST /api/external/v2/quotes/{quote_id}/appendices` | corps multipart/form-data : fonction propre ou encodeur à écrire à la main | automatique |
| `POST /api/external/v2/supplier_invoices/e_invoices/imports` | corps multipart/form-data : fonction propre ou encodeur à écrire à la main | automatique |
| `POST /api/external/v2/webhook_subscriptions` | rend le secret de signature de l'abonnement : l'abonnement est créé par Rust (pennylane_webhook_subscription) | réglages |

## Écarts depuis la génération précédente

Première génération (version `0.1.0`, spécification `2.0`).

## Points à relire

- [x] `auth` : moyens oauth2_code, bearer : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai me_whoami ; « qui suis-je » me_whoami
- [x] `excluded` : exclusions automatiques à confirmer (ou opérations à écrire à la main) : POST /api/external/v2/commercial_documents/{commercial_document_id}/appendices, POST /api/external/v2/customer_invoices/e_invoices/imports, POST /api/external/v2/customer_invoices/{customer_invoice_id}/appendices, POST /api/external/v2/file_attachments, POST /api/external/v2/ledger_attachments, POST /api/external/v2/quotes/{quote_id}/appendices, POST /api/external/v2/supplier_invoices/e_invoices/imports
- [x] `i18n` : clés lyxal_i18n connect.pennylane.name, connect.pennylane.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : bank_account_create.bic : règle bic déduite du nom ; bank_account_create.iban : règle iban déduite du nom ; billing_subscription_create.mode : anyOf : forme la plus large (taille sérialisée bornée) ; billing_subscription_create.recurring_rule : anyOf : forme la plus large (taille sérialisée bornée) ; billing_subscription_update.customer_invoice_data.invoice_lines.create[].discount : objet de plus de 4 niveaux, taille sérialisée bornée ; billing_subscription_update.customer_invoice_data.invoice_lines.update[].discount : objet de plus de 4 niveaux, taille sérialisée bornée ; billing_subscription_update.mode : anyOf : forme la plus large (taille sérialisée bornée) ; billing_subscription_update.recurring_rule : anyOf : forme la plus large (taille sérialisée bornée) ; category_create.direction : anyOf : première forme retenue ; commercial_document_update.invoice_lines.update[].custom_fields[] : objet de plus de 4 niveaux, taille sérialisée bornée ; company_customer_create.billing_iban : règle iban déduite du nom ; company_customer_create.phone : règle phone déduite du nom ; company_customer_update.billing_iban : règle iban déduite du nom ; company_customer_update.phone : règle phone déduite du nom ; customer_contact_create.mobile_number : règle phone déduite du nom ; customer_contact_create.telephone_number : règle phone déduite du nom ; customer_contact_update.mobile_number : règle phone déduite du nom ; customer_contact_update.telephone_number : règle phone déduite du nom ; customer_invoice_import.invoice_lines[].performance_period : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; customer_invoice_import.sale_type : oneOf : première forme retenue ; customer_invoice_imported_update.invoice_lines.create[].performance_period : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; customer_invoice_imported_update.invoice_lines.update[].performance_period : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; customer_update.billing_iban : règle iban déduite du nom ; customer_update.phone : règle phone déduite du nom ; individual_customer_create.billing_iban : règle iban déduite du nom ; individual_customer_create.phone : règle phone déduite du nom ; individual_customer_update.billing_iban : règle iban déduite du nom ; individual_customer_update.phone : règle phone déduite du nom ; product_create.custom_fields[].value : anyOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; product_update.custom_fields[].value : anyOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; quote_update.currency : règle currency_code déduite du nom ; quote_update.invoice_lines.update[].custom_fields[] : objet de plus de 4 niveaux, taille sérialisée bornée ; sepa_mandate_create.bic : règle bic déduite du nom ; sepa_mandate_create.iban : règle iban déduite du nom ; sepa_mandate_update.bic : règle bic déduite du nom ; sepa_mandate_update.iban : règle iban déduite du nom ; supplier_create.iban : règle iban déduite du nom ; supplier_invoice_update.invoice_lines.update[].ledger_entry_line.label : anyOf : première forme retenue ; supplier_update.iban : règle iban déduite du nom ; corrigé à la main au lot C9 a (paquet non régénérable à l'identique) : longueurs admises des textes longs 200000 (réglages [inputs.text_lengths])
- [x] `license` : licence de la spécification : aucune licence déclarée par la description (conditions d'utilisation de Pennylane seulement) : non recopiée dans le dépôt, lue pour les noms, chemins et schémas
- [x] `pagination` : customer_electronic_billing_address_list : liste sans pagination reconnue (none)
- [x] `polling` : déclencheurs polling proposés (opération de liste à réponse propre { items, cursor }, CONNECTORS.md §15) : customer_invoice_list (include_invoices_created_from_ledger_entries)
- [x] `rate_limit` : débit déclaré : {"burst": 25, "per_second": 5} (documentation du service) et limites des réponses (4 Mio)
- [x] `scopes` : GET /api/external/v2/bank_accounts : 2 exigences alternatives, portées communes seules exigées ; GET /api/external/v2/bank_accounts/{id} : 2 exigences alternatives, portées communes seules exigées ; GET /api/external/v2/billing_email_templates : 6 exigences alternatives, portées communes seules exigées ; GET /api/external/v2/billing_subscriptions : 2 exigences alternatives, portées communes seules exigées ; GET /api/external/v2/billing_subscriptions/{billing_subscription_id}/invoice_line_sections : 2 exigences alternatives, portées communes seules exigées ; GET /api/external/v2/billing_subscriptions/{billing_subscription_id}/invoice_lines : 2 exigences alternatives, portées communes seules exigées ; GET /api/external/v2/billing_subscriptions/{id} : 2 exigences alternatives, portées communes seules exigées ; GET /api/external/v2/categories : 2 exigences alternatives, portées communes seules exigées ; GET /api/external/v2/categories/{id} : 2 exigences alternatives, portées communes seules exigées ; GET /api/external/v2/category_groups : 2 exigences alternatives, portées communes seules exigées ; GET /api/external/v2/category_groups/{category_group_id}/categories : 2 exigences alternatives, portées communes seules exigées ; GET /api/external/v2/category_groups/{id} : 2 exigences alternatives, portées communes seules exigées ; GET /api/external/v2/changelogs/customer_invoices : 2 exigences alternatives, portées communes seules exigées ; GET /api/external/v2/changelogs/customers : 2 exigences alternatives, portées communes seules exigées ; GET /api/external/v2/changelogs/ledger_entries : 2 exigences alternatives, portées communes seules exigées ; GET /api/external/v2/changelogs/ledger_entries_categories : 2 exigences alternatives, portées communes seules exigées ; GET /api/external/v2/changelogs/ledger_entry_lines : 2 exigences alternatives, portées communes seules exigées ; GET /api/external/v2/changelogs/ledger_entry_lines_categories : 2 exigences alternatives, portées communes seules exigées ; GET /api/external/v2/changelogs/products : 2 exigences alternatives, portées communes seules exigées ; GET /api/external/v2/changelogs/quotes : 2 exigences alternatives, portées communes seules exigées ; GET /api/external/v2/changelogs/supplier_invoices : 2 exigences alternatives, portées communes seules exigées ; GET /api/external/v2/changelogs/suppliers : 2 exigences alternatives, portées communes seules exigées ; GET /api/external/v2/changelogs/transactions : 2 exigences alternatives, portées communes seules exigées ; GET /api/external/v2/commercial_documents : 2 exigences alternatives, portées communes seules exigées ; GET /api/external/v2/commercial_documents/{commercial_document_id}/appendices : 2 exigences alternatives, portées communes seules exigées ; GET /api/external/v2/commercial_documents/{commercial_document_id}/invoice_line_sections : 2 exigences alternatives, portées communes seules exigées ; GET /api/external/v2/commercial_documents/{commercial_document_id}/invoice_lines : 2 exigences alternatives, portées communes seules exigées ; GET /api/external/v2/commercial_documents/{id} : 2 exigences alternatives, portées communes seules exigées ; GET /api/external/v2/company_customers/{id} : 2 exigences alternatives, portées communes seules exigées ; GET /api/external/v2/customer_invoices : 2 exigences alternatives, portées communes seules exigées ; GET /api/external/v2/customer_invoices/{customer_invoice_id}/appendices : 2 exigences alternatives, portées communes seules exigées ; GET /api/external/v2/customer_invoices/{customer_invoice_id}/categories : 2 exigences alternatives, portées communes seules exigées ; GET /api/external/v2/customer_invoices/{customer_invoice_id}/comments : 2 exigences alternatives, portées communes seules exigées ; GET /api/external/v2/customer_invoices/{customer_invoice_id}/custom_header_fields : 2 exigences alternatives, portées communes seules exigées ; GET /api/external/v2/customer_invoices/{customer_invoice_id}/installments : 2 exigences alternatives, portées communes seules exigées ; GET /api/external/v2/customer_invoices/{customer_invoice_id}/invoice_line_sections : 2 exigences alternatives, portées communes seules exigées ; GET /api/external/v2/customer_invoices/{customer_invoice_id}/invoice_lines : 2 exigences alternatives, portées communes seules exigées ; GET /api/external/v2/customer_invoices/{customer_invoice_id}/matched_transactions : 2 exigences alternatives, portées communes seules exigées ; GET /api/external/v2/customer_invoices/{customer_invoice_id}/payments : 2 exigences alternatives, portées communes seules exigées ; GET /api/external/v2/customer_invoices/{id} : 2 exigences alternatives, portées communes seules exigées ; GET /api/external/v2/customers : 2 exigences alternatives, portées communes seules exigées ; GET /api/external/v2/customers/{customer_id}/categories : 2 exigences alternatives, portées communes seules exigées ; GET /api/external/v2/customers/{customer_id}/contacts : 2 exigences alternatives, portées communes seules exigées ; GET /api/external/v2/customers/{customer_id}/contacts/{id} : 2 exigences alternatives, portées communes seules exigées ; GET /api/external/v2/customers/{customer_id}/electronic_billing_addresses : 2 exigences alternatives, portées communes seules exigées ; GET /api/external/v2/customers/{id} : 2 exigences alternatives, portées communes seules exigées ; GET /api/external/v2/gocardless_mandates : 2 exigences alternatives, portées communes seules exigées ; GET /api/external/v2/gocardless_mandates/{id} : 2 exigences alternatives, portées communes seules exigées ; GET /api/external/v2/individual_customers/{id} : 2 exigences alternatives, portées communes seules exigées ; GET /api/external/v2/journals : 2 exigences alternatives, portées communes seules exigées ; GET /api/external/v2/journals/{id} : 2 exigences alternatives, portées communes seules exigées ; GET /api/external/v2/ledger_accounts : 2 exigences alternatives, portées communes seules exigées ; GET /api/external/v2/ledger_accounts/{id} : 2 exigences alternatives, portées communes seules exigées ; GET /api/external/v2/ledger_entries : 2 exigences alternatives, portées communes seules exigées ; GET /api/external/v2/ledger_entries/{id} : 2 exigences alternatives, portées communes seules exigées ; GET /api/external/v2/ledger_entries/{ledger_entry_id}/dms_files : 2 exigences alternatives, portées communes seules exigées ; GET /api/external/v2/ledger_entries/{ledger_entry_id}/ledger_entry_lines : 2 exigences alternatives, portées communes seules exigées ; GET /api/external/v2/ledger_entry_lines : 2 exigences alternatives, portées communes seules exigées ; GET /api/external/v2/ledger_entry_lines/{id} : 2 exigences alternatives, portées communes seules exigées ; GET /api/external/v2/ledger_entry_lines/{ledger_entry_line_id}/categories : 2 exigences alternatives, portées communes seules exigées ; GET /api/external/v2/ledger_entry_lines/{ledger_entry_line_id}/lettered_ledger_entry_lines : 2 exigences alternatives, portées communes seules exigées ; GET /api/external/v2/numberings : 6 exigences alternatives, portées communes seules exigées ; GET /api/external/v2/pro_account/mandate_migrations : 2 exigences alternatives, portées communes seules exigées ; GET /api/external/v2/pro_account/mandates : 2 exigences alternatives, portées communes seules exigées ; GET /api/external/v2/products : 2 exigences alternatives, portées communes seules exigées ; GET /api/external/v2/products/{id} : 2 exigences alternatives, portées communes seules exigées ; GET /api/external/v2/purchase_requests : 2 exigences alternatives, portées communes seules exigées ; GET /api/external/v2/purchase_requests/{id} : 2 exigences alternatives, portées communes seules exigées ; GET /api/external/v2/quotes : 2 exigences alternatives, portées communes seules exigées ; GET /api/external/v2/quotes/{id} : 2 exigences alternatives, portées communes seules exigées ; GET /api/external/v2/quotes/{quote_id}/appendices : 2 exigences alternatives, portées communes seules exigées ; GET /api/external/v2/quotes/{quote_id}/invoice_line_sections : 2 exigences alternatives, portées communes seules exigées ; GET /api/external/v2/quotes/{quote_id}/invoice_lines : 2 exigences alternatives, portées communes seules exigées ; GET /api/external/v2/sepa_mandates : 2 exigences alternatives, portées communes seules exigées ; GET /api/external/v2/sepa_mandates/{id} : 2 exigences alternatives, portées communes seules exigées ; GET /api/external/v2/supplier_invoices : 2 exigences alternatives, portées communes seules exigées ; GET /api/external/v2/supplier_invoices/{id} : 2 exigences alternatives, portées communes seules exigées ; GET /api/external/v2/supplier_invoices/{supplier_invoice_id}/categories : 2 exigences alternatives, portées communes seules exigées ; GET /api/external/v2/supplier_invoices/{supplier_invoice_id}/invoice_lines : 2 exigences alternatives, portées communes seules exigées ; GET /api/external/v2/supplier_invoices/{supplier_invoice_id}/matched_transactions : 2 exigences alternatives, portées communes seules exigées ; GET /api/external/v2/supplier_invoices/{supplier_invoice_id}/payments : 2 exigences alternatives, portées communes seules exigées ; GET /api/external/v2/suppliers : 2 exigences alternatives, portées communes seules exigées ; GET /api/external/v2/suppliers/{id} : 2 exigences alternatives, portées communes seules exigées ; GET /api/external/v2/suppliers/{supplier_id}/categories : 2 exigences alternatives, portées communes seules exigées ; GET /api/external/v2/transactions : 2 exigences alternatives, portées communes seules exigées ; GET /api/external/v2/transactions/{id} : 2 exigences alternatives, portées communes seules exigées ; GET /api/external/v2/transactions/{transaction_id}/categories : 2 exigences alternatives, portées communes seules exigées ; GET /api/external/v2/transactions/{transaction_id}/matched_invoices : 2 exigences alternatives, portées communes seules exigées ; moyen oauth2_code : 16 portées offertes à l'autorisation (offered_scopes), exigées par aucune opération
- [x] `secrets` : champs secrets retirés des réponses (output.redact) : /items/*/url (1), public_file_url (24), source_file_url (6)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : customer_contact_delete, customer_invoice_delete, customer_invoice_matched_transaction_delete, ledger_entry_line_lettering_delete, sepa_mandate_delete, supplier_invoice_matched_transaction_delete, supplier_invoice_payment_status_update, webhook_subscription_delete
