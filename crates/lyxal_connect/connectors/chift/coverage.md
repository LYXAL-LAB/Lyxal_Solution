# Couverture du connecteur `chift`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : Chift API, version `1.0.0` (OpenAPI 3.1.0)
* Empreinte de la spécification : `sha256:a7b4bc206ecf96a2e367ae4cf2132696a7f040afca9e27ab1b980bd4d3751568`
* Source : non notée
* Licence de la spécification : aucune licence déclarée par la description : non recopiée dans le dépôt (sha256 a7b4bc206ecf96a2e367ae4cf2132696a7f040afca9e27ab1b980bd4d3751568, relevée en décembre 2026), lue pour les noms, chemins et schémas
* Version du connecteur : `0.1.0`
* Opérations : 237 générées, 11 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `accounting` | `accounting_account_create` | `POST /consumers/{consumer_id}/accounting/accounts` | write | — | json_pointer |
| `accounting` | `accounting_analytic_account_create` | `POST /consumers/{consumer_id}/accounting/analytic-accounts` | write | — | json_pointer |
| `accounting` | `accounting_analytic_account_get` | `GET /consumers/{consumer_id}/accounting/analytic-accounts/{analytic_account_id}` | read | — | json_pointer |
| `accounting` | `accounting_analytic_account_list` | `GET /consumers/{consumer_id}/accounting/analytic-accounts` | read | page_number | json_pointer |
| `accounting` | `accounting_analytic_account_multi_analytic_plan_create` | `POST /consumers/{consumer_id}/accounting/analytic-accounts/multi-analytic-plans/{analytic_plan}` | write | — | json_pointer |
| `accounting` | `accounting_analytic_account_multi_analytic_plan_get` | `GET /consumers/{consumer_id}/accounting/analytic-accounts/{analytic_account_id}/multi-analytic-plans/{analytic_plan}` | read | — | json_pointer |
| `accounting` | `accounting_analytic_account_multi_analytic_plan_list` | `GET /consumers/{consumer_id}/accounting/analytic-accounts/multi-analytic-plans` | read | page_number | json_pointer |
| `accounting` | `accounting_analytic_account_multi_analytic_plan_update` | `PATCH /consumers/{consumer_id}/accounting/analytic-accounts/{analytic_account_id}/multi-analytic-plans/{analytic_plan}` | write | — | json_pointer |
| `accounting` | `accounting_analytic_account_update` | `PATCH /consumers/{consumer_id}/accounting/analytic-accounts/{analytic_account_id}` | write | — | json_pointer |
| `accounting` | `accounting_analytic_plan_list` | `GET /consumers/{consumer_id}/accounting/analytic-plans` | read | page_number | json_pointer |
| `accounting` | `accounting_attachment_list` | `GET /consumers/{consumer_id}/accounting/attachments` | read | page_number | json_pointer |
| `accounting` | `accounting_bank_account_create` | `POST /consumers/{consumer_id}/accounting/bank-accounts` | write | — | json_pointer |
| `accounting` | `accounting_bank_account_list` | `GET /consumers/{consumer_id}/accounting/bank-accounts` | read | page_number | json_pointer |
| `accounting` | `accounting_bank_transaction_create` | `POST /consumers/{consumer_id}/accounting/bank-transactions` | write | — | json_pointer |
| `accounting` | `accounting_bookyear_list` | `GET /consumers/{consumer_id}/accounting/bookyears` | read | page_number | json_pointer |
| `accounting` | `accounting_chart_of_account_balance_list` | `POST /consumers/{consumer_id}/accounting/chart-of-accounts/balance` | read | page_number | json_pointer |
| `accounting` | `accounting_chart_of_account_list` | `GET /consumers/{consumer_id}/accounting/chart-of-accounts` | read | page_number | json_pointer |
| `accounting` | `accounting_client_create` | `POST /consumers/{consumer_id}/accounting/clients` | write | — | json_pointer |
| `accounting` | `accounting_client_get` | `GET /consumers/{consumer_id}/accounting/clients/{client_id}` | read | — | json_pointer |
| `accounting` | `accounting_client_list` | `GET /consumers/{consumer_id}/accounting/clients` | read | page_number | json_pointer |
| `accounting` | `accounting_client_update` | `PATCH /consumers/{consumer_id}/accounting/clients/{client_id}` | write | — | json_pointer |
| `accounting` | `accounting_contact_list` | `GET /consumers/{consumer_id}/accounting/contacts` | read | page_number | json_pointer |
| `accounting` | `accounting_employee_list` | `GET /consumers/{consumer_id}/accounting/employees` | read | page_number | json_pointer |
| `accounting` | `accounting_expense_create` | `POST /consumers/{consumer_id}/accounting/expenses` | write | — | json_pointer |
| `accounting` | `accounting_export_fec_get` | `GET /consumers/{consumer_id}/accounting/export-fec` | read | — | json_pointer |
| `accounting` | `accounting_financial_entry_create` | `POST /consumers/{consumer_id}/accounting/financial-entries` | write | — | json_pointer |
| `accounting` | `accounting_folder_get` | `GET /consumers/{consumer_id}/accounting/folders/{folder_id}` | read | — | json_pointer |
| `accounting` | `accounting_folder_list` | `GET /consumers/{consumer_id}/accounting/folders` | read | — | json_pointer |
| `accounting` | `accounting_invoice_create` | `POST /consumers/{consumer_id}/accounting/invoices` | write | — | json_pointer |
| `accounting` | `accounting_invoice_get` | `GET /consumers/{consumer_id}/accounting/invoices/{invoice_id}` | read | — | json_pointer |
| `accounting` | `accounting_invoice_list` | `GET /consumers/{consumer_id}/accounting/invoices/type/{invoice_type}` | read | page_number | json_pointer |
| `accounting` | `accounting_invoice_multi_analytic_plan_create` | `POST /consumers/{consumer_id}/accounting/invoices/multi-analytic-plans` | write | — | json_pointer |
| `accounting` | `accounting_invoice_multi_analytic_plan_get` | `GET /consumers/{consumer_id}/accounting/invoices/multi-analytic-plans/{invoice_id}` | read | — | json_pointer |
| `accounting` | `accounting_invoice_multi_analytic_plan_list` | `GET /consumers/{consumer_id}/accounting/invoices/multi-analytic-plans/type/{invoice_type}` | read | page_number | json_pointer |
| `accounting` | `accounting_invoice_payment_create` | `POST /consumers/{consumer_id}/accounting/invoices/payments` | write | — | json_pointer |
| `accounting` | `accounting_invoice_pdf_attach` | `POST /consumers/{consumer_id}/accounting/invoices/pdf/{invoice_id}` | write | — | json_pointer |
| `accounting` | `accounting_journal_create` | `POST /consumers/{consumer_id}/accounting/journal` | write | — | json_pointer |
| `accounting` | `accounting_journal_entry_create` | `POST /consumers/{consumer_id}/accounting/journal-entries` | write | — | json_pointer |
| `accounting` | `accounting_journal_entry_get` | `GET /consumers/{consumer_id}/accounting/journal/entries/{journal_entry_id}` | read | — | json_pointer |
| `accounting` | `accounting_journal_entry_list` | `GET /consumers/{consumer_id}/accounting/journal/entries` | read | page_number | json_pointer |
| `accounting` | `accounting_journal_entry_multi_analytic_plan_list` | `GET /consumers/{consumer_id}/accounting/journal/entries/multi-analytic-plans` | read | page_number | json_pointer |
| `accounting` | `accounting_journal_list` | `GET /consumers/{consumer_id}/accounting/journals` | read | page_number | json_pointer |
| `accounting` | `accounting_matching_create` | `POST /consumers/{consumer_id}/accounting/matching` | write | — | json_pointer |
| `accounting` | `accounting_outstanding_list` | `GET /consumers/{consumer_id}/accounting/outstandings` | read | page_number | json_pointer |
| `accounting` | `accounting_payment_method_list` | `GET /consumers/{consumer_id}/accounting/payment-methods` | read | page_number | json_pointer |
| `accounting` | `accounting_payment_term_list` | `GET /consumers/{consumer_id}/accounting/payment-terms` | read | page_number | json_pointer |
| `accounting` | `accounting_supplier_create` | `POST /consumers/{consumer_id}/accounting/suppliers` | write | — | json_pointer |
| `accounting` | `accounting_supplier_get` | `GET /consumers/{consumer_id}/accounting/suppliers/{supplier_id}` | read | — | json_pointer |
| `accounting` | `accounting_supplier_list` | `GET /consumers/{consumer_id}/accounting/suppliers` | read | page_number | json_pointer |
| `accounting` | `accounting_supplier_update` | `PATCH /consumers/{consumer_id}/accounting/suppliers/{supplier_id}` | write | — | json_pointer |
| `accounting` | `accounting_vat_code_list` | `GET /consumers/{consumer_id}/accounting/vat-codes` | read | page_number | json_pointer |
| `banking` | `banking_account_list` | `GET /consumers/{consumer_id}/banking/accounts` | read | page_number | json_pointer |
| `banking` | `banking_attachment_list` | `GET /consumers/{consumer_id}/banking/attachments` | read | page_number | json_pointer |
| `banking` | `banking_counterpart_list` | `GET /consumers/{consumer_id}/banking/counterparts` | read | page_number | json_pointer |
| `banking` | `banking_financial_institution_list` | `GET /consumers/{consumer_id}/banking/financial-institutions` | read | page_number | json_pointer |
| `banking` | `banking_opening_balance_get` | `GET /consumers/{consumer_id}/banking/opening-balance` | read | — | json_pointer |
| `banking` | `banking_transaction_list` | `GET /consumers/{consumer_id}/banking/transactions` | read | page_number | json_pointer |
| `connections` | `connection_create` | `POST /consumers/{consumer_id}/connections` | write | — | json_pointer |
| `connections` | `connection_delete` | `DELETE /consumers/{consumer_id}/connections/{connectionid}` | write | — | json_pointer |
| `connections` | `connection_get` | `GET /consumers/{consumer_id}/connections/{connectionid}` | read | — | json_pointer |
| `connections` | `connection_list` | `GET /consumers/{consumer_id}/connections` | read | — | json_pointer |
| `connections` | `connection_transaction_get` | `GET /consumers/{consumer_id}/connections/{connection_id}/transactions` | read | — | json_pointer |
| `connections` | `connection_update` | `PATCH /consumers/{consumer_id}/connections/{connectionid}` | write | — | json_pointer |
| `consumers` | `access_link_create` | `POST /consumers/{consumer_id}/access-links` | write | — | json_pointer |
| `consumers` | `access_link_delete` | `DELETE /consumers/{consumer_id}/access-links/{access_id}` | write | — | json_pointer |
| `consumers` | `consumer_create` | `POST /consumers` | write | — | json_pointer |
| `consumers` | `consumer_delete` | `DELETE /consumers/{consumer_id}` | write | — | json_pointer |
| `consumers` | `consumer_get` | `GET /consumers/{consumer_id}` | read | — | json_pointer |
| `consumers` | `consumer_list` | `GET /consumers` | read | — | json_pointer |
| `consumers` | `consumer_reminder_send` | `POST /consumers/{consumer_id}/reminders` | write | — | json_pointer |
| `consumers` | `consumer_update` | `PATCH /consumers/{consumer_id}` | write | — | json_pointer |
| `consumers` | `datastore_data_create` | `POST /consumers/{consumer_id}/datastore/{datastoreid}/data` | write | — | json_pointer |
| `consumers` | `datastore_data_delete` | `DELETE /consumers/{consumer_id}/datastore/{datastoreid}/data/{datastoredataid}` | write | — | json_pointer |
| `consumers` | `datastore_data_get` | `GET /consumers/{consumer_id}/datastore/{datastoreid}/data` | read | — | json_pointer |
| `consumers` | `datastore_data_update` | `PATCH /consumers/{consumer_id}/datastore/{datastoreid}/data/{datastoredataid}` | write | — | json_pointer |
| `consumers` | `sync_create` | `POST /consumers/{consumer_id}/syncs` | write | — | json_pointer |
| `consumers` | `sync_flow_execution_list` | `GET /consumers/{consumer_id}/syncs/{syncid}/flows/{flowid}/executions` | read | — | json_pointer |
| `consumers` | `sync_get` | `GET /consumers/{consumer_id}/syncs/{syncid}` | read | — | json_pointer |
| `datalayer` | `connection_disable_datalayer` | `POST /consumers/{consumer_id}/connections/{connection_id}/disable_datalayer` | write | — | json_pointer |
| `datalayer` | `connection_enable_datalayer` | `POST /consumers/{consumer_id}/connections/{connection_id}/enable_datalayer` | write | — | json_pointer |
| `datalayer` | `connection_refresh_datalayer` | `POST /consumers/{consumer_id}/connections/{connection_id}/refresh_datalayer` | write | — | json_pointer |
| `datastores` | `datastore_list` | `GET /datastores` | read | — | json_pointer |
| `e_commerce` | `commerce_country_list` | `GET /consumers/{consumer_id}/commerce/countries` | read | page_number | json_pointer |
| `e_commerce` | `commerce_customer_get` | `GET /consumers/{consumer_id}/commerce/customers/{customer_id}` | read | — | json_pointer |
| `e_commerce` | `commerce_customer_list` | `GET /consumers/{consumer_id}/commerce/customers` | read | page_number | json_pointer |
| `e_commerce` | `commerce_location_list` | `GET /consumers/{consumer_id}/commerce/locations` | read | page_number | json_pointer |
| `e_commerce` | `commerce_order_create` | `POST /consumers/{consumer_id}/commerce/orders` | write | — | json_pointer |
| `e_commerce` | `commerce_order_get` | `GET /consumers/{consumer_id}/commerce/orders/{order_id}` | read | — | json_pointer |
| `e_commerce` | `commerce_order_list` | `GET /consumers/{consumer_id}/commerce/orders` | read | page_number | json_pointer |
| `e_commerce` | `commerce_payment_method_list` | `GET /consumers/{consumer_id}/commerce/payment-methods` | read | page_number | json_pointer |
| `e_commerce` | `commerce_product_category_list` | `GET /consumers/{consumer_id}/commerce/product-categories` | read | page_number | json_pointer |
| `e_commerce` | `commerce_product_get` | `GET /consumers/{consumer_id}/commerce/products/{product_id}` | read | — | json_pointer |
| `e_commerce` | `commerce_product_list` | `GET /consumers/{consumer_id}/commerce/products` | read | page_number | json_pointer |
| `e_commerce` | `commerce_tax_list` | `GET /consumers/{consumer_id}/commerce/taxes` | read | page_number | json_pointer |
| `e_commerce` | `commerce_variant_get` | `GET /consumers/{consumer_id}/commerce/variants/{variant_id}` | read | — | json_pointer |
| `e_commerce` | `commerce_variant_quantity_set` | `POST /consumers/{consumer_id}/commerce/variants/set_quantity/{variant_id}` | write | — | json_pointer |
| `insights` | `insight_catalog_get` | `GET /insights/catalog` | read | — | json_pointer |
| `insights` | `insight_query` | `POST /insights/query-groups-join` | read | — | json_pointer |
| `integrations` | `integration_get` | `GET /integrations/{integrationid}` | read | — | json_pointer |
| `integrations` | `integration_image_get` | `GET /integrations/{integrationid}/{image_type}.json` | read | — | json_pointer |
| `integrations` | `integration_list` | `GET /integrations` | read | — | json_pointer |
| `invoicing` | `invoicing_bank_account_list` | `GET /consumers/{consumer_id}/invoicing/bank-accounts` | read | page_number | json_pointer |
| `invoicing` | `invoicing_bank_transaction_list` | `GET /consumers/{consumer_id}/invoicing/bank-transactions` | read | page_number | json_pointer |
| `invoicing` | `invoicing_contact_create` | `POST /consumers/{consumer_id}/invoicing/contacts` | write | — | json_pointer |
| `invoicing` | `invoicing_contact_get` | `GET /consumers/{consumer_id}/invoicing/contacts/{contact_id}` | read | — | json_pointer |
| `invoicing` | `invoicing_contact_list` | `GET /consumers/{consumer_id}/invoicing/contacts` | read | page_number | json_pointer |
| `invoicing` | `invoicing_document_upload` | `POST /consumers/{consumer_id}/invoicing/upload-document` | write | — | json_pointer |
| `invoicing` | `invoicing_invoice_create` | `POST /consumers/{consumer_id}/invoicing/invoices` | write | — | json_pointer |
| `invoicing` | `invoicing_invoice_get` | `GET /consumers/{consumer_id}/invoicing/invoices/{invoice_id}` | read | — | json_pointer |
| `invoicing` | `invoicing_invoice_list` | `GET /consumers/{consumer_id}/invoicing/invoices` | read | page_number | json_pointer |
| `invoicing` | `invoicing_opportunity_get` | `GET /consumers/{consumer_id}/invoicing/opportunities/{opportunity_id}` | read | — | json_pointer |
| `invoicing` | `invoicing_opportunity_list` | `GET /consumers/{consumer_id}/invoicing/opportunities` | read | page_number | json_pointer |
| `invoicing` | `invoicing_payment_create` | `POST /consumers/{consumer_id}/invoicing/payments` | write | — | json_pointer |
| `invoicing` | `invoicing_payment_list` | `GET /consumers/{consumer_id}/invoicing/payments` | read | page_number | json_pointer |
| `invoicing` | `invoicing_payment_method_list` | `GET /consumers/{consumer_id}/invoicing/payment-methods` | read | page_number | json_pointer |
| `invoicing` | `invoicing_payment_update` | `PATCH /consumers/{consumer_id}/invoicing/payments/{payment_id}` | write | — | json_pointer |
| `invoicing` | `invoicing_product_create` | `POST /consumers/{consumer_id}/invoicing/products` | write | — | json_pointer |
| `invoicing` | `invoicing_product_get` | `GET /consumers/{consumer_id}/invoicing/products/{product_id}` | read | — | json_pointer |
| `invoicing` | `invoicing_product_list` | `GET /consumers/{consumer_id}/invoicing/products` | read | page_number | json_pointer |
| `invoicing` | `invoicing_tax_get` | `GET /consumers/{consumer_id}/invoicing/taxes/{tax_id}` | read | — | json_pointer |
| `invoicing` | `invoicing_tax_list` | `GET /consumers/{consumer_id}/invoicing/taxes` | read | page_number | json_pointer |
| `issues` | `consumer_issue_list` | `GET /consumers/{consumer_id}/issues` | read | — | json_pointer |
| `issues` | `issue_get` | `GET /issues/{issue_id}` | read | — | json_pointer |
| `issues` | `issue_list` | `GET /issues` | read | — | json_pointer |
| `payment` | `payment_balance_list` | `GET /consumers/{consumer_id}/payment/balances` | read | page_number | json_pointer |
| `payment` | `payment_location_list` | `GET /consumers/{consumer_id}/payment/locations` | read | page_number | json_pointer |
| `payment` | `payment_payment_get` | `GET /consumers/{consumer_id}/payment/payments/{payment_id}` | read | — | json_pointer |
| `payment` | `payment_payment_list` | `GET /consumers/{consumer_id}/payment/payments` | read | page_number | json_pointer |
| `payment` | `payment_payout_list` | `GET /consumers/{consumer_id}/payment/payouts` | read | page_number | json_pointer |
| `payment` | `payment_refund_list` | `GET /consumers/{consumer_id}/payment/refunds` | read | page_number | json_pointer |
| `payment` | `payment_transaction_list` | `GET /consumers/{consumer_id}/payment/transactions` | read | page_number | json_pointer |
| `point_of_sale` | `pos_accounting_category_list` | `GET /consumers/{consumer_id}/pos/accounting-categories` | read | page_number | json_pointer |
| `point_of_sale` | `pos_closure_get` | `GET /consumers/{consumer_id}/pos/closures/{date}` | read | — | json_pointer |
| `point_of_sale` | `pos_customer_create` | `POST /consumers/{consumer_id}/pos/customers` | write | — | json_pointer |
| `point_of_sale` | `pos_customer_get` | `GET /consumers/{consumer_id}/pos/customers/{customer_id}` | read | — | json_pointer |
| `point_of_sale` | `pos_customer_list` | `GET /consumers/{consumer_id}/pos/customers` | read | page_number | json_pointer |
| `point_of_sale` | `pos_location_list` | `GET /consumers/{consumer_id}/pos/locations` | read | page_number | json_pointer |
| `point_of_sale` | `pos_modifier_list` | `GET /consumers/{consumer_id}/pos/modifiers` | read | page_number | json_pointer |
| `point_of_sale` | `pos_objective_list` | `GET /consumers/{consumer_id}/pos/objectives` | read | page_number | json_pointer |
| `point_of_sale` | `pos_order_get` | `GET /consumers/{consumer_id}/pos/orders/{order_id}` | read | — | json_pointer |
| `point_of_sale` | `pos_order_list` | `GET /consumers/{consumer_id}/pos/orders` | read | page_number | json_pointer |
| `point_of_sale` | `pos_order_update` | `PATCH /consumers/{consumer_id}/pos/orders/{order_id}` | write | — | json_pointer |
| `point_of_sale` | `pos_payment_list` | `GET /consumers/{consumer_id}/pos/payments` | read | page_number | json_pointer |
| `point_of_sale` | `pos_payment_method_list` | `GET /consumers/{consumer_id}/pos/payment-methods` | read | page_number | json_pointer |
| `point_of_sale` | `pos_product_category_list` | `GET /consumers/{consumer_id}/pos/product-categories` | read | page_number | json_pointer |
| `point_of_sale` | `pos_product_list` | `GET /consumers/{consumer_id}/pos/products` | read | page_number | json_pointer |
| `point_of_sale` | `pos_report_get` | `GET /consumers/{consumer_id}/pos/report` | read | — | json_pointer |
| `point_of_sale` | `pos_sale_list` | `GET /consumers/{consumer_id}/pos/sales` | read | — | json_pointer |
| `point_of_sale` | `pos_tax_rate_list` | `GET /consumers/{consumer_id}/pos/tax-rates` | read | page_number | json_pointer |
| `property_management_system` | `pms_accounting_category_list` | `GET /consumers/{consumer_id}/pms/accounting-categories` | read | page_number | json_pointer |
| `property_management_system` | `pms_accounting_transaction_list` | `GET /consumers/{consumer_id}/pms/accounting-transactions` | read | page_number | json_pointer |
| `property_management_system` | `pms_closure_get` | `GET /consumers/{consumer_id}/pms/closures/{date}` | read | — | json_pointer |
| `property_management_system` | `pms_customer_get` | `GET /consumers/{consumer_id}/pms/customers/{customer_id}` | read | — | json_pointer |
| `property_management_system` | `pms_customer_list` | `GET /consumers/{consumer_id}/pms/customers` | read | page_number | json_pointer |
| `property_management_system` | `pms_invoice_list` | `GET /consumers/{consumer_id}/pms/invoices` | read | page_number | json_pointer |
| `property_management_system` | `pms_location_list` | `GET /consumers/{consumer_id}/pms/locations` | read | page_number | json_pointer |
| `property_management_system` | `pms_order_list` | `GET /consumers/{consumer_id}/pms/orders` | read | page_number | json_pointer |
| `property_management_system` | `pms_payment_list` | `GET /consumers/{consumer_id}/pms/payments` | read | page_number | json_pointer |
| `property_management_system` | `pms_payment_method_list` | `GET /consumers/{consumer_id}/pms/payment-methods` | read | page_number | json_pointer |
| `property_management_system` | `pms_tax_list` | `GET /consumers/{consumer_id}/pms/taxes` | read | page_number | json_pointer |
| `spend_management` | `spend_analytic_account_create` | `POST /consumers/{consumer_id}/spend_management/analytic-accounts/analytic-plans/{analytic_plan}` | write | — | json_pointer |
| `spend_management` | `spend_analytic_account_get` | `GET /consumers/{consumer_id}/spend_management/analytic-accounts/{analytic_account_id}/analytic-plans/{analytic_plan}` | read | — | json_pointer |
| `spend_management` | `spend_analytic_account_list` | `GET /consumers/{consumer_id}/spend_management/analytic-accounts` | read | page_number | json_pointer |
| `spend_management` | `spend_analytic_account_update` | `PATCH /consumers/{consumer_id}/spend_management/analytic-accounts/{analytic_account_id}/analytic-plans/{analytic_plan}` | write | — | json_pointer |
| `spend_management` | `spend_analytic_plan_create` | `POST /consumers/{consumer_id}/spend_management/analytical-plans` | write | — | json_pointer |
| `spend_management` | `spend_analytic_plan_list` | `GET /consumers/{consumer_id}/spend_management/analytical-plans` | read | page_number | json_pointer |
| `spend_management` | `spend_analytic_plan_update` | `PATCH /consumers/{consumer_id}/spend_management/analytical-plans/{analytical_plan_id}` | write | — | json_pointer |
| `spend_management` | `spend_employee_list` | `GET /consumers/{consumer_id}/spend_management/employees` | read | page_number | json_pointer |
| `spend_management` | `spend_expense_category_create` | `POST /consumers/{consumer_id}/spend_management/expense-categories` | write | — | json_pointer |
| `spend_management` | `spend_expense_category_list` | `GET /consumers/{consumer_id}/spend_management/expense-categories` | read | page_number | json_pointer |
| `spend_management` | `spend_expense_category_update` | `PATCH /consumers/{consumer_id}/spend_management/expense-categories/{expense_category_id}` | write | — | json_pointer |
| `spend_management` | `spend_financial_movement_list` | `GET /consumers/{consumer_id}/spend_management/financial-movements` | read | page_number | json_pointer |
| `spend_management` | `spend_financial_movement_mark_exported` | `PATCH /consumers/{consumer_id}/spend_management/financial-movements/{financial_movement_id}/mark-as-exported` | write | — | json_pointer |
| `spend_management` | `spend_ledger_account_create` | `POST /consumers/{consumer_id}/spend_management/ledger-accounts` | write | — | json_pointer |
| `spend_management` | `spend_ledger_account_list` | `GET /consumers/{consumer_id}/spend_management/ledger-accounts` | read | page_number | json_pointer |
| `spend_management` | `spend_ledger_account_update` | `PATCH /consumers/{consumer_id}/spend_management/ledger-accounts/{ledger_account_id}` | write | — | json_pointer |
| `spend_management` | `spend_legal_entity_list` | `GET /consumers/{consumer_id}/spend_management/legal-entities` | read | — | json_pointer |
| `spend_management` | `spend_payable_get` | `GET /consumers/{consumer_id}/spend_management/payables/{payable_id}` | read | — | json_pointer |
| `spend_management` | `spend_payable_list` | `GET /consumers/{consumer_id}/spend_management/payables` | read | page_number | json_pointer |
| `spend_management` | `spend_payable_mark_exported` | `PATCH /consumers/{consumer_id}/spend_management/payables/{payable_id}/mark-as-exported` | write | — | json_pointer |
| `spend_management` | `spend_supplier_create` | `POST /consumers/{consumer_id}/spend_management/suppliers` | write | — | json_pointer |
| `spend_management` | `spend_supplier_get` | `GET /consumers/{consumer_id}/spend_management/suppliers/{supplier_id}` | read | — | json_pointer |
| `spend_management` | `spend_supplier_list` | `GET /consumers/{consumer_id}/spend_management/suppliers` | read | page_number | json_pointer |
| `spend_management` | `spend_supplier_update` | `PATCH /consumers/{consumer_id}/spend_management/suppliers/{supplier_id}` | write | — | json_pointer |
| `spend_management` | `spend_tax_code_create` | `POST /consumers/{consumer_id}/spend_management/tax-codes` | write | — | json_pointer |
| `spend_management` | `spend_tax_code_list` | `GET /consumers/{consumer_id}/spend_management/tax-codes` | read | page_number | json_pointer |
| `spend_management` | `spend_tax_code_update` | `PATCH /consumers/{consumer_id}/spend_management/tax-codes/{tax_code_id}` | write | — | json_pointer |
| `syncs` | `sync_capability_list` | `GET /consumers/{consumer_id}/syncs/{syncid}/capabilities` | read | — | json_pointer |
| `syncs` | `sync_capability_update` | `PUT /consumers/{consumer_id}/syncs/{syncid}/capabilities` | write | — | json_pointer |
| `syncs` | `sync_definition_capability_list` | `GET /syncs/{syncid}/capabilities` | read | — | json_pointer |
| `syncs` | `sync_definition_capability_update` | `PUT /syncs/{syncid}/capabilities` | write | — | json_pointer |
| `syncs` | `sync_definition_get` | `GET /syncs/{syncid}` | read | — | json_pointer |
| `syncs` | `sync_definition_trigger_list` | `GET /syncs/{syncid}/triggers` | read | — | json_pointer |
| `syncs` | `sync_definition_trigger_update` | `PUT /syncs/{syncid}/triggers` | write | — | json_pointer |
| `syncs` | `sync_disable` | `POST /consumers/{consumer_id}/syncs/{syncid}/disable` | write | — | json_pointer |
| `syncs` | `sync_enable` | `POST /consumers/{consumer_id}/syncs/{syncid}/enable` | write | — | json_pointer |
| `syncs` | `sync_execution_list` | `GET /syncs/{syncid}/executions` | read | page_number | json_pointer |
| `syncs` | `sync_flow_disable` | `POST /consumers/{consumer_id}/syncs/{syncid}/flows/{flowid}/disable` | write | — | json_pointer |
| `syncs` | `sync_flow_enable` | `POST /consumers/{consumer_id}/syncs/{syncid}/flows/{flowid}/enable` | write | — | json_pointer |
| `syncs` | `sync_flow_execute` | `POST /syncs/{syncid}/flows/{flowid}/execute` | write | — | json_pointer |
| `syncs` | `sync_flow_execution_get` | `GET /syncs/{syncid}/flows/{flowid}/executions/{executionid}` | read | — | json_pointer |
| `syncs` | `sync_flow_execution_log_list` | `GET /syncs/{syncid}/flows/{flowid}/executions/{executionid}/logs` | read | page_number | json_pointer |
| `syncs` | `sync_flow_execution_transaction_list` | `GET /syncs/{syncid}/flows/{flowid}/executions/{executionid}/transactions` | read | page_number | json_pointer |
| `syncs` | `sync_flow_mapping_update` | `PATCH /consumers/{consumer_id}/syncs/{syncid}` | write | — | json_pointer |
| `syncs` | `sync_flow_setting_list` | `GET /syncs/{syncid}/flows/{flowid}/settings` | read | — | json_pointer |
| `syncs` | `sync_flow_update` | `PATCH /consumers/{consumer_id}/syncs/{syncid}/flows/{flowid}` | write | — | json_pointer |
| `syncs` | `sync_integration_list` | `GET /syncs/{syncid}/integrations` | read | — | json_pointer |
| `syncs` | `sync_issue_action_execute` | `POST /consumers/{consumer_id}/syncs/{syncid}/issues/{issue_id}/actions/execute` | write | — | json_pointer |
| `syncs` | `sync_issue_get` | `GET /consumers/{consumer_id}/syncs/{syncid}/issues/{issue_id}` | read | — | json_pointer |
| `syncs` | `sync_issue_list` | `GET /consumers/{consumer_id}/syncs/{syncid}/issues` | read | page_number | json_pointer |
| `syncs` | `sync_issue_object_list` | `GET /consumers/{consumer_id}/syncs/{syncid}/issues/{issue_id}/objects` | read | page_number | json_pointer |
| `syncs` | `sync_journey_get` | `GET /consumers/{consumer_id}/syncs/{syncid}/journey` | read | — | json_pointer |
| `syncs` | `sync_list` | `GET /syncs` | read | — | json_pointer |
| `syncs` | `sync_mapping_get` | `GET /consumers/{consumer_id}/syncs/{syncid}/mappings/{mapping_key}` | read | — | json_pointer |
| `syncs` | `sync_mapping_link_get` | `GET /consumers/{consumer_id}/syncs/{syncid}/mappings/{mapping_key}/link` | read | — | json_pointer |
| `syncs` | `sync_mapping_list` | `GET /consumers/{consumer_id}/syncs/{syncid}/mappings` | read | — | json_pointer |
| `syncs` | `sync_mapping_update` | `PATCH /consumers/{consumer_id}/syncs/{syncid}/mappings` | write | — | json_pointer |
| `syncs` | `sync_object_action_execute` | `POST /consumers/{consumer_id}/syncs/{syncid}/objects/{kind}/{object_id}/actions/execute` | write | — | json_pointer |
| `syncs` | `sync_object_count_list` | `GET /consumers/{consumer_id}/syncs/{syncid}/objects/{kind}/counts` | read | — | json_pointer |
| `syncs` | `sync_object_get` | `GET /consumers/{consumer_id}/syncs/{syncid}/objects/{kind}/{object_id}` | read | — | json_pointer |
| `syncs` | `sync_object_kind_action_execute` | `POST /consumers/{consumer_id}/syncs/{syncid}/objects/{kind}/actions/execute` | write | — | json_pointer |
| `syncs` | `sync_object_kind_list` | `GET /consumers/{consumer_id}/syncs/{syncid}/objects/{kind}` | read | page_number | json_pointer |
| `syncs` | `sync_object_list` | `GET /consumers/{consumer_id}/syncs/{syncid}/objects` | read | — | json_pointer |
| `syncs` | `sync_object_period_list` | `GET /consumers/{consumer_id}/syncs/{syncid}/objects/{kind}/periods` | read | — | json_pointer |
| `syncs` | `sync_preview_create` | `POST /consumers/{consumer_id}/syncs/{syncid}/previews` | write | — | json_pointer |
| `syncs` | `sync_preview_get` | `GET /consumers/{consumer_id}/syncs/{syncid}/previews/{preview_id}` | read | — | json_pointer |
| `syncs` | `sync_preview_list` | `GET /consumers/{consumer_id}/syncs/{syncid}/previews` | read | page_number | json_pointer |
| `syncs` | `sync_preview_object_list` | `GET /consumers/{consumer_id}/syncs/{syncid}/previews/{preview_id}/objects` | read | page_number | json_pointer |
| `syncs` | `sync_question_list` | `GET /consumers/{consumer_id}/syncs/{syncid}/questions` | read | — | json_pointer |
| `syncs` | `sync_question_update` | `PATCH /consumers/{consumer_id}/syncs/{syncid}/questions` | write | — | json_pointer |
| `syncs` | `sync_trigger_list` | `GET /consumers/{consumer_id}/syncs/{syncid}/triggers` | read | — | json_pointer |
| `syncs` | `sync_trigger_update` | `PUT /consumers/{consumer_id}/syncs/{syncid}/triggers` | write | — | json_pointer |
| `webhooks` | `webhook_delete` | `DELETE /webhooks/{webhookid}` | write | — | json_pointer |
| `webhooks` | `webhook_get` | `GET /webhooks/{webhookid}` | read | — | json_pointer |
| `webhooks` | `webhook_list` | `GET /webhooks` | read | — | json_pointer |
| `webhooks` | `webhook_log_list` | `GET /webhooks/{webhookid}/logs` | read | — | json_pointer |
| `webhooks` | `webhook_type_list` | `GET /webhooks/list` | read | — | json_pointer |

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `GET /consumers/{consumer_id}/accounting/invoices/id/{invoice_id}/payments` | dépréciée par la spécification | automatique |
| `GET /consumers/{consumer_id}/accounting/miscellaneous-operation` | dépréciée par la spécification | automatique |
| `GET /consumers/{consumer_id}/accounting/miscellaneous-operation/{operation_id}` | dépréciée par la spécification | automatique |
| `GET /consumers/{consumer_id}/accounting/schemes` | dépréciée par la spécification | automatique |
| `GET /local-agents/releases` | rend l'adresse de téléchargement signée d'un programme à installer : se télécharge dans l'espace Chift | réglages |
| `PATCH /webhooks/{webhookid}` | reçoit le secret de signature de l'alerte : à modifier dans l'espace Chift | réglages |
| `POST /consumers/{consumer_id}/accounting/matching-multiple` | dépréciée par la spécification | automatique |
| `POST /consumers/{consumer_id}/accounting/miscellaneous-operation` | dépréciée par la spécification | automatique |
| `POST /syncs/{syncid}/flows/{flowid}/event` | dépréciée par la spécification | automatique |
| `POST /token` | demande de jeton : tenue par le moyen « session » | réglages |
| `POST /webhooks` | reçoit le secret de signature de l'alerte : à créer dans l'espace Chift | réglages |

## Écarts depuis la génération précédente

Version `0.1.2` (spécification `1.0.0`) : ajouts ou modifications compatibles.
* Modifiées : `accounting_analytic_account_list`, `accounting_analytic_account_multi_analytic_plan_list`, `accounting_analytic_plan_list`, `accounting_attachment_list`, `accounting_bank_account_list`, `accounting_bookyear_list`, `accounting_chart_of_account_balance_list`, `accounting_chart_of_account_list`, `accounting_client_list`, `accounting_contact_list`, `accounting_employee_list`, `accounting_invoice_list`, `accounting_invoice_multi_analytic_plan_list`, `accounting_journal_entry_list`, `accounting_journal_entry_multi_analytic_plan_list`, `accounting_journal_list`, `accounting_outstanding_list`, `accounting_payment_method_list`, `accounting_payment_term_list`, `accounting_supplier_list`, `accounting_vat_code_list`, `banking_account_list`, `banking_attachment_list`, `banking_counterpart_list`, `banking_financial_institution_list`, `banking_transaction_list`, `commerce_country_list`, `commerce_customer_list`, `commerce_location_list`, `commerce_order_list`, `commerce_payment_method_list`, `commerce_product_category_list`, `commerce_product_list`, `commerce_tax_list`, `invoicing_bank_account_list`, `invoicing_bank_transaction_list`, `invoicing_contact_list`, `invoicing_invoice_list`, `invoicing_opportunity_list`, `invoicing_payment_list`, `invoicing_payment_method_list`, `invoicing_product_list`, `invoicing_tax_list`, `payment_balance_list`, `payment_location_list`, `payment_payment_list`, `payment_payout_list`, `payment_refund_list`, `payment_transaction_list`, `pms_accounting_category_list`, `pms_accounting_transaction_list`, `pms_customer_list`, `pms_invoice_list`, `pms_location_list`, `pms_order_list`, `pms_payment_list`, `pms_payment_method_list`, `pms_tax_list`, `pos_accounting_category_list`, `pos_customer_list`, `pos_location_list`, `pos_modifier_list`, `pos_objective_list`, `pos_order_list`, `pos_payment_list`, `pos_payment_method_list`, `pos_product_category_list`, `pos_product_list`, `pos_tax_rate_list`, `spend_analytic_account_list`, `spend_analytic_plan_list`, `spend_employee_list`, `spend_expense_category_list`, `spend_financial_movement_list`, `spend_ledger_account_list`, `spend_payable_list`, `spend_supplier_list`, `spend_tax_code_list`, `sync_execution_list`, `sync_flow_execution_log_list`, `sync_flow_execution_transaction_list`, `sync_issue_list`, `sync_issue_object_list`, `sync_object_kind_list`, `sync_preview_list`, `sync_preview_object_list`

## Points à relire

- [x] `auth` : moyens session : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai webhook_type_list ; « qui suis-je » absent
- [x] `cases` : textes d'exemple remplacés par des textes fictifs ([cases.replace]) : 3
- [x] `core` : règle manquante du Core (signalée au CTO, non ajoutée) : uuid en texte (la règle uuid du Core n'accepte qu'un UUID natif) : remplacé par regex
- [x] `effects` : POST /consumers/{consumer_id}/accounting/chart-of-accounts/balance : effet read imposé par les réglages ; POST /insights/query-groups-join : effet read imposé par les réglages
- [x] `excluded` : exclusions automatiques à confirmer (ou opérations à écrire à la main) : GET /consumers/{consumer_id}/accounting/invoices/id/{invoice_id}/payments, GET /consumers/{consumer_id}/accounting/miscellaneous-operation, GET /consumers/{consumer_id}/accounting/miscellaneous-operation/{operation_id}, GET /consumers/{consumer_id}/accounting/schemes, POST /consumers/{consumer_id}/accounting/matching-multiple, POST /consumers/{consumer_id}/accounting/miscellaneous-operation, POST /syncs/{syncid}/flows/{flowid}/event
- [x] `i18n` : clés lyxal_i18n connect.chift.name, connect.chift.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : PATCH /consumers/{consumer_id}/connections/{connectionid} : propriétés du corps non reprises (réglages [inputs.body_omitted]) : credentials ; POST /consumers/{consumer_id}/connections : propriétés du corps non reprises (réglages [inputs.body_omitted]) : credentials ; accounting_analytic_account_create.currency : règle currency_code déduite du nom ; accounting_analytic_account_list.size : valeur par défaut 50 (réglages [inputs.defaults]) ; accounting_analytic_account_multi_analytic_plan_create.currency : règle currency_code déduite du nom ; accounting_analytic_account_multi_analytic_plan_list.size : valeur par défaut 50 (réglages [inputs.defaults]) ; accounting_analytic_account_multi_analytic_plan_update.currency : règle currency_code déduite du nom ; accounting_analytic_account_update.currency : règle currency_code déduite du nom ; accounting_analytic_plan_list.size : valeur par défaut 50 (réglages [inputs.defaults]) ; accounting_attachment_list.size : valeur par défaut 50 (réglages [inputs.defaults]) ; accounting_bank_account_create.currency : règle currency_code déduite du nom ; accounting_bank_account_create.iban : règle iban déduite du nom ; accounting_bank_account_list.size : valeur par défaut 50 (réglages [inputs.defaults]) ; accounting_bank_transaction_create.currency : règle currency_code déduite du nom ; accounting_bank_transaction_create.items[].counterpart.iban : règle iban déduite du nom ; accounting_bookyear_list.size : valeur par défaut 50 (réglages [inputs.defaults]) ; accounting_chart_of_account_balance_list.size : valeur par défaut 50 (réglages [inputs.defaults]) ; accounting_chart_of_account_list.size : valeur par défaut 50 (réglages [inputs.defaults]) ; accounting_client_create.addresses[].country : règle country_code_iso2 déduite du nom ; accounting_client_create.currency : règle currency_code déduite du nom ; accounting_client_create.iban : règle iban déduite du nom ; accounting_client_list.size : valeur par défaut 50 (réglages [inputs.defaults]) ; accounting_client_update.addresses[].country : règle country_code_iso2 déduite du nom ; accounting_client_update.currency : règle currency_code déduite du nom ; accounting_client_update.iban : règle iban déduite du nom ; accounting_contact_list.size : valeur par défaut 50 (réglages [inputs.defaults]) ; accounting_employee_list.size : valeur par défaut 50 (réglages [inputs.defaults]) ; accounting_expense_create.currency : règle currency_code déduite du nom ; accounting_expense_create.lines[].analytic_distribution[].analytic_accounts[] : objet de plus de 4 niveaux, taille sérialisée bornée ; accounting_financial_entry_create.currency : règle currency_code déduite du nom ; accounting_financial_entry_create.items[].analytic_distribution[].analytic_accounts[] : objet de plus de 4 niveaux, taille sérialisée bornée ; accounting_invoice_create.currency : règle currency_code déduite du nom ; accounting_invoice_create.nl_payment_terms_split.g_account.iban : règle iban déduite du nom ; accounting_invoice_create.nl_payment_terms_split.n_account.iban : règle iban déduite du nom ; accounting_invoice_create.shipping_country : règle country_code_iso2 déduite du nom ; accounting_invoice_list.size : valeur par défaut 50 (réglages [inputs.defaults]) ; accounting_invoice_multi_analytic_plan_create.currency : règle currency_code déduite du nom ; accounting_invoice_multi_analytic_plan_create.lines[].analytic_distribution[].analytic_accounts[] : objet de plus de 4 niveaux, taille sérialisée bornée ; accounting_invoice_multi_analytic_plan_create.nl_payment_terms_split.g_account.iban : règle iban déduite du nom ; accounting_invoice_multi_analytic_plan_create.nl_payment_terms_split.n_account.iban : règle iban déduite du nom ; accounting_invoice_multi_analytic_plan_create.shipping_country : règle country_code_iso2 déduite du nom ; accounting_invoice_multi_analytic_plan_list.size : valeur par défaut 50 (réglages [inputs.defaults]) ; accounting_invoice_payment_create.currency : règle currency_code déduite du nom ; accounting_journal_entry_create.currency : règle currency_code déduite du nom ; accounting_journal_entry_create.items[].analytic_distribution[].analytic_accounts[] : objet de plus de 4 niveaux, taille sérialisée bornée ; accounting_journal_entry_list.size : valeur par défaut 50 (réglages [inputs.defaults]) ; accounting_journal_entry_multi_analytic_plan_list.size : valeur par défaut 50 (réglages [inputs.defaults]) ; accounting_journal_list.size : valeur par défaut 50 (réglages [inputs.defaults]) ; accounting_outstanding_list.size : valeur par défaut 50 (réglages [inputs.defaults]) ; accounting_payment_method_list.size : valeur par défaut 50 (réglages [inputs.defaults]) ; accounting_payment_term_list.size : valeur par défaut 50 (réglages [inputs.defaults]) ; accounting_supplier_create.addresses[].country : règle country_code_iso2 déduite du nom ; accounting_supplier_create.currency : règle currency_code déduite du nom ; accounting_supplier_create.iban : règle iban déduite du nom ; accounting_supplier_list.size : valeur par défaut 50 (réglages [inputs.defaults]) ; accounting_supplier_update.addresses[].country : règle country_code_iso2 déduite du nom ; accounting_supplier_update.currency : règle currency_code déduite du nom ; accounting_supplier_update.iban : règle iban déduite du nom ; accounting_vat_code_list.size : valeur par défaut 50 (réglages [inputs.defaults]) ; banking_account_list.size : valeur par défaut 50 (réglages [inputs.defaults]) ; banking_attachment_list.size : valeur par défaut 50 (réglages [inputs.defaults]) ; banking_counterpart_list.size : valeur par défaut 50 (réglages [inputs.defaults]) ; banking_financial_institution_list.size : valeur par défaut 50 (réglages [inputs.defaults]) ; banking_transaction_list.size : valeur par défaut 50 (réglages [inputs.defaults]) ; commerce_country_list.size : valeur par défaut 50 (réglages [inputs.defaults]) ; commerce_customer_list.size : valeur par défaut 50 (réglages [inputs.defaults]) ; commerce_location_list.size : valeur par défaut 50 (réglages [inputs.defaults]) ; commerce_order_create.billing_address.country : règle country_code_iso2 déduite du nom ; commerce_order_create.currency : règle currency_code déduite du nom ; commerce_order_create.shipping_address.country : règle country_code_iso2 déduite du nom ; commerce_order_list.size : valeur par défaut 50 (réglages [inputs.defaults]) ; commerce_payment_method_list.size : valeur par défaut 50 (réglages [inputs.defaults]) ; commerce_product_category_list.size : valeur par défaut 50 (réglages [inputs.defaults]) ; commerce_product_list.size : valeur par défaut 50 (réglages [inputs.defaults]) ; commerce_tax_list.size : valeur par défaut 50 (réglages [inputs.defaults]) ; connection_create.country : règle country_code_iso2 déduite du nom ; insight_query.queries[].order : anyOf : forme la plus large (taille sérialisée bornée) ; insight_query.queries[].timeDimensions[].dateRange : anyOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; invoicing_bank_account_list.size : valeur par défaut 50 (réglages [inputs.defaults]) ; invoicing_bank_transaction_list.size : valeur par défaut 50 (réglages [inputs.defaults]) ; invoicing_contact_create.addresses[].country : règle country_code_iso2 déduite du nom ; invoicing_contact_create.currency : règle currency_code déduite du nom ; invoicing_contact_list.size : valeur par défaut 50 (réglages [inputs.defaults]) ; invoicing_invoice_create.currency : règle currency_code déduite du nom ; invoicing_invoice_list.size : valeur par défaut 50 (réglages [inputs.defaults]) ; invoicing_opportunity_list.size : valeur par défaut 50 (réglages [inputs.defaults]) ; invoicing_payment_create.currency : règle currency_code déduite du nom ; invoicing_payment_list.size : valeur par défaut 50 (réglages [inputs.defaults]) ; invoicing_payment_method_list.size : valeur par défaut 50 (réglages [inputs.defaults]) ; invoicing_product_create.currency : règle currency_code déduite du nom ; invoicing_product_list.size : valeur par défaut 50 (réglages [inputs.defaults]) ; invoicing_tax_list.size : valeur par défaut 50 (réglages [inputs.defaults]) ; payment_balance_list.size : valeur par défaut 50 (réglages [inputs.defaults]) ; payment_location_list.size : valeur par défaut 50 (réglages [inputs.defaults]) ; payment_payment_list.size : valeur par défaut 50 (réglages [inputs.defaults]) ; payment_payout_list.size : valeur par défaut 50 (réglages [inputs.defaults]) ; payment_refund_list.size : valeur par défaut 50 (réglages [inputs.defaults]) ; payment_transaction_list.size : valeur par défaut 50 (réglages [inputs.defaults]) ; pms_accounting_category_list.size : valeur par défaut 50 (réglages [inputs.defaults]) ; pms_accounting_transaction_list.size : valeur par défaut 50 (réglages [inputs.defaults]) ; pms_customer_list.size : valeur par défaut 50 (réglages [inputs.defaults]) ; pms_invoice_list.size : valeur par défaut 50 (réglages [inputs.defaults]) ; pms_location_list.size : valeur par défaut 50 (réglages [inputs.defaults]) ; pms_order_list.size : valeur par défaut 50 (réglages [inputs.defaults]) ; pms_payment_list.size : valeur par défaut 50 (réglages [inputs.defaults]) ; pms_payment_method_list.size : valeur par défaut 50 (réglages [inputs.defaults]) ; pms_tax_list.size : valeur par défaut 50 (réglages [inputs.defaults]) ; pos_accounting_category_list.size : valeur par défaut 50 (réglages [inputs.defaults]) ; pos_customer_create.address.country : règle country_code_iso2 déduite du nom ; pos_customer_list.size : valeur par défaut 50 (réglages [inputs.defaults]) ; pos_location_list.size : valeur par défaut 50 (réglages [inputs.defaults]) ; pos_modifier_list.size : valeur par défaut 50 (réglages [inputs.defaults]) ; pos_objective_list.size : valeur par défaut 50 (réglages [inputs.defaults]) ; pos_order_list.size : valeur par défaut 50 (réglages [inputs.defaults]) ; pos_payment_list.size : valeur par défaut 50 (réglages [inputs.defaults]) ; pos_payment_method_list.size : valeur par défaut 50 (réglages [inputs.defaults]) ; pos_product_category_list.size : valeur par défaut 50 (réglages [inputs.defaults]) ; pos_product_list.size : valeur par défaut 50 (réglages [inputs.defaults]) ; pos_tax_rate_list.size : valeur par défaut 50 (réglages [inputs.defaults]) ; spend_analytic_account_create.currency : règle currency_code déduite du nom ; spend_analytic_account_list.size : valeur par défaut 50 (réglages [inputs.defaults]) ; spend_analytic_account_update.currency : règle currency_code déduite du nom ; spend_analytic_plan_list.size : valeur par défaut 50 (réglages [inputs.defaults]) ; spend_employee_list.size : valeur par défaut 50 (réglages [inputs.defaults]) ; spend_expense_category_list.size : valeur par défaut 50 (réglages [inputs.defaults]) ; spend_financial_movement_list.cursor : non repris, contraire au curseur de la pagination ; spend_financial_movement_list.size : valeur par défaut 50 (réglages [inputs.defaults]) ; spend_ledger_account_list.size : valeur par défaut 50 (réglages [inputs.defaults]) ; spend_payable_list.cursor : non repris, contraire au curseur de la pagination ; spend_payable_list.size : valeur par défaut 50 (réglages [inputs.defaults]) ; spend_supplier_create.addresses[].country : règle country_code_iso2 déduite du nom ; spend_supplier_create.currency : règle currency_code déduite du nom ; spend_supplier_create.iban : règle iban déduite du nom ; spend_supplier_list.size : valeur par défaut 50 (réglages [inputs.defaults]) ; spend_supplier_update.addresses[].country : règle country_code_iso2 déduite du nom ; spend_supplier_update.currency : règle currency_code déduite du nom ; spend_supplier_update.iban : règle iban déduite du nom ; spend_tax_code_list.size : valeur par défaut 50 (réglages [inputs.defaults]) ; sync_create.country : règle country_code_iso2 déduite du nom ; sync_execution_list.size : valeur par défaut 50 (réglages [inputs.defaults]) ; sync_flow_execution_log_list.size : valeur par défaut 50 (réglages [inputs.defaults]) ; sync_flow_execution_transaction_list.size : valeur par défaut 50 (réglages [inputs.defaults]) ; sync_issue_list.size : valeur par défaut 50 (réglages [inputs.defaults]) ; sync_issue_object_list.size : valeur par défaut 50 (réglages [inputs.defaults]) ; sync_object_kind_list.size : valeur par défaut 50 (réglages [inputs.defaults]) ; sync_preview_list.size : valeur par défaut 50 (réglages [inputs.defaults]) ; sync_preview_object_list.size : valeur par défaut 50 (réglages [inputs.defaults])
- [x] `license` : licence de la spécification : aucune licence déclarée par la description : non recopiée dans le dépôt (sha256 a7b4bc206ecf96a2e367ae4cf2132696a7f040afca9e27ab1b980bd4d3751568, relevée en décembre 2026), lue pour les noms, chemins et schémas
- [x] `output` : pos_sale_list : réponse entière (tax_amount à côté de taxes) ; sync_question_list : réponse entière (answers à côté de fields) ; sync_trigger_list : réponse entière (cron à côté de crons)
- [x] `pagination` : insight_query : liste sans pagination reconnue (none) ; sync_definition_capability_list : liste sans pagination reconnue (none) ; sync_definition_trigger_list : liste sans pagination reconnue (none) ; sync_integration_list : liste sans pagination reconnue (none) ; sync_mapping_list : liste sans pagination reconnue (none)
- [x] `polling` : déclencheurs polling proposés (opération de liste à réponse propre { items, cursor }, CONNECTORS.md §15) : accounting_client_list (updated_after); accounting_invoice_multi_analytic_plan_list (updated_after); accounting_invoice_list (updated_after); accounting_journal_entry_list (updated_after); accounting_journal_entry_multi_analytic_plan_list (updated_after); accounting_supplier_list (updated_after); banking_transaction_list (updated_after); commerce_order_list (updated_after); commerce_product_list (updated_after); invoicing_invoice_list (updated_after); spend_payable_list (updated_after)
- [x] `rate_limit` : débit déclaré : {"level": "connection", "per_second": 5} (documentation du service) et limites des réponses (4 Mio)
- [x] `secrets` : champs au nom secret acceptés avec leur raison ([secrets.exceptions]) : access_link_create:url ; champs secrets retirés des réponses (output.redact) : /*/data (1), /data (1)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : access_link_create, access_link_delete, accounting_invoice_payment_create, accounting_matching_create, connection_delete, consumer_delete, consumer_reminder_send, datastore_data_delete, invoicing_payment_create, invoicing_payment_update, spend_payable_mark_exported, sync_flow_execute, sync_issue_action_execute, sync_object_action_execute, sync_object_kind_action_execute, webhook_delete
