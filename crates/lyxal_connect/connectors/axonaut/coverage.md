# Couverture du connecteur `axonaut`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : Axonaut, version `2.0.0` (OpenAPI 3.0.0)
* Empreinte de la spécification : `sha256:aef405648661dacb68fa2f938f2829b6877b3efdf59eaea7cb0e9266d30641f1`
* Source : https://axonaut.com/api/v2/doc.json (version 2.0.0, téléchargée le 2026-12-22, non recopiée)
* Licence de la spécification : aucune licence déclarée par la description : non recopiée dans le dépôt, lue pour les noms, chemins et schémas
* Version du connecteur : `0.1.0`
* Opérations : 136 générées, 0 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `account` | `credits_history_get` | `GET /api/v2/credits-history` | read | — | http_status |
| `account` | `customfield_list` | `GET /api/v2/customfields` | read | — | http_status |
| `account` | `me_get` | `GET /api/v2/me` | read | — | http_status |
| `account` | `user_list` | `GET /api/v2/users` | read | — | http_status |
| `accounting_codes` | `accounting_code_create` | `POST /api/v2/accounting-codes` | write | — | http_status |
| `accounting_codes` | `accounting_code_list` | `GET /api/v2/accounting-codes` | read | — | http_status |
| `address` | `address_create` | `POST /api/v2/addresses` | write | — | http_status |
| `address` | `address_delete` | `DELETE /api/v2/addresses/{addressId}` | write | — | http_status |
| `address` | `address_update` | `PATCH /api/v2/addresses/{addressId}` | write | — | http_status |
| `address` | `company_address_list` | `GET /api/v2/companies/{companyId}/addresses` | read | — | http_status |
| `bank` | `bank_account_list` | `GET /api/v2/bank-accounts` | read | — | http_status |
| `bank` | `bank_transaction_list` | `GET /api/v2/bank-transactions` | read | — | http_status |
| `companies` | `company_create` | `POST /api/v2/companies` | write | — | http_status |
| `companies` | `company_delete` | `DELETE /api/v2/companies/{companyId}` | write | — | http_status |
| `companies` | `company_get` | `GET /api/v2/companies/{companyId}` | read | — | http_status |
| `companies` | `company_list` | `GET /api/v2/companies` | read | — | http_status |
| `companies` | `company_mandate_list` | `GET /api/v2/companies/{companyId}/mandates` | read | — | http_status |
| `companies` | `company_mandate_signature_url_get` | `GET /api/v2/companies/{companyId}/mandate-signature-url` | read | — | http_status |
| `companies` | `company_update` | `PATCH /api/v2/companies/{companyId}` | write | — | http_status |
| `company_category` | `company_category_create` | `POST /api/v2/company-categories` | write | — | http_status |
| `company_category` | `company_category_list` | `GET /api/v2/company-categories` | read | — | http_status |
| `company_document` | `company_document_list` | `GET /api/v2/companies/{companyId}/documents` | read | — | http_status |
| `company_document` | `document_create` | `POST /api/v2/documents` | write | — | http_status |
| `company_document` | `document_download_get` | `GET /api/v2/documents/{documentId}/download` | read | — | http_status |
| `company_document` | `document_get` | `GET /api/v2/documents/{documentId}` | read | — | http_status |
| `company_document` | `document_update` | `PATCH /api/v2/documents/{documentId}` | write | — | http_status |
| `contract` | `company_contract_list` | `GET /api/v2/companies/{companyId}/contracts` | read | — | http_status |
| `contract` | `contract_create` | `POST /api/v2/contracts` | write | — | http_status |
| `contract` | `contract_delete` | `DELETE /api/v2/contracts/{contractId}` | write | — | http_status |
| `contract` | `contract_forecast_create` | `POST /api/v2/contracts/{contractId}/forecasts` | write | — | http_status |
| `contract` | `contract_forecast_delete` | `DELETE /api/v2/contracts/{contractId}/forecasts/{forecastId}` | write | — | http_status |
| `contract` | `contract_forecast_get` | `GET /api/v2/contracts/{contractId}/forecasts/{forecastId}` | read | — | http_status |
| `contract` | `contract_forecast_list` | `GET /api/v2/contracts/{contractId}/forecasts` | read | — | http_status |
| `contract` | `contract_forecast_update` | `PATCH /api/v2/contracts/{contractId}/forecasts/{forecastId}` | write | — | http_status |
| `contract` | `contract_get` | `GET /api/v2/contracts/{contractId}` | read | — | http_status |
| `contract` | `contract_list` | `GET /api/v2/contracts` | read | — | http_status |
| `contract` | `contract_update` | `PATCH /api/v2/contracts/{contractId}` | write | — | http_status |
| `customer_support_tickets` | `ticket_comment_create` | `POST /api/v2/tickets/{ticketId}/comments` | write | — | http_status |
| `customer_support_tickets` | `ticket_create` | `POST /api/v2/tickets` | write | — | http_status |
| `customer_support_tickets` | `ticket_get` | `GET /api/v2/tickets/{ticketId}` | read | — | http_status |
| `customer_support_tickets` | `ticket_list` | `GET /api/v2/tickets` | read | — | http_status |
| `customer_support_tickets` | `ticket_update` | `PATCH /api/v2/tickets/{ticketId}` | write | — | http_status |
| `delivery_notes` | `delivery_form_create` | `POST /api/v2/delivery-forms` | write | — | http_status |
| `delivery_notes` | `delivery_form_download_get` | `GET /api/v2/delivery-forms/{deliveryFormId}/download` | read | — | http_status |
| `delivery_notes` | `delivery_form_get` | `GET /api/v2/delivery-forms/{deliveryFormId}` | read | — | http_status |
| `delivery_notes` | `delivery_form_list` | `GET /api/v2/delivery-forms` | read | — | http_status |
| `diverse_operations` | `diverse_operation_get` | `GET /api/v2/diverse-operations/{diverseOperationId}` | read | — | http_status |
| `diverse_operations` | `diverse_operation_list` | `GET /api/v2/diverse-operations` | read | — | http_status |
| `employees` | `company_employee_list` | `GET /api/v2/companies/{companyId}/employees` | read | — | http_status |
| `employees` | `employee_create` | `POST /api/v2/employees` | write | — | http_status |
| `employees` | `employee_delete` | `DELETE /api/v2/employees/{employeeId}` | write | — | http_status |
| `employees` | `employee_get` | `GET /api/v2/employees/{employeeId}` | read | — | http_status |
| `employees` | `employee_list` | `GET /api/v2/employees` | read | — | http_status |
| `employees` | `employee_update` | `PATCH /api/v2/employees/{employeeId}` | write | — | http_status |
| `events` | `company_event_list` | `GET /api/v2/companies/{companyId}/events` | read | — | http_status |
| `events` | `event_create` | `POST /api/v2/events` | write | — | http_status |
| `events` | `event_list` | `GET /api/v2/events` | read | — | http_status |
| `events` | `event_send` | `POST /api/v2/events/{eventId}/send` | write | — | http_status |
| `expense_payments` | `expense_payment_create` | `POST /api/v2/expenses/payments` | write | — | http_status |
| `expense_payments` | `expense_payment_list` | `GET /api/v2/expense-payments` | read | — | http_status |
| `expenses` | `expense_create` | `POST /api/v2/expenses` | write | — | http_status |
| `expenses` | `expense_get` | `GET /api/v2/expenses/{expenseId}` | read | — | http_status |
| `expenses` | `expense_list` | `GET /api/v2/expenses` | read | — | http_status |
| `expenses` | `expense_update` | `PATCH /api/v2/expenses/{expenseId}` | write | — | http_status |
| `invoice_payments` | `payment_create` | `POST /api/v2/payments` | write | — | http_status |
| `invoice_payments` | `payment_list` | `GET /api/v2/payments` | read | — | http_status |
| `invoices_theme` | `theme_list` | `GET /api/v2/themes` | read | — | http_status |
| `languages` | `language_list` | `GET /api/v2/languages` | read | — | http_status |
| `opportunities` | `company_opportunity_list` | `GET /api/v2/companies/{companyId}/opportunities` | read | — | http_status |
| `opportunities` | `opportunity_create` | `POST /api/v2/opportunities` | write | — | http_status |
| `opportunities` | `opportunity_delete` | `DELETE /api/v2/opportunities/{opportunityId}` | write | — | http_status |
| `opportunities` | `opportunity_get` | `GET /api/v2/opportunities/{opportunityId}` | read | — | http_status |
| `opportunities` | `opportunity_list` | `GET /api/v2/opportunities` | read | — | http_status |
| `opportunities` | `opportunity_lost_update` | `PATCH /api/v2/opportunities/{opportunityId}/lost` | write | — | http_status |
| `opportunities` | `opportunity_update` | `PATCH /api/v2/opportunities/{opportunityId}` | write | — | http_status |
| `opportunities` | `opportunity_won_update` | `PATCH /api/v2/opportunities/{opportunityId}/won` | write | — | http_status |
| `order_forms` | `order_form_create` | `POST /api/v2/order-forms` | write | — | http_status |
| `order_forms` | `order_form_download_get` | `GET /api/v2/order-forms/{orderFormId}/download` | read | — | http_status |
| `order_forms` | `order_form_get` | `GET /api/v2/order-forms/{orderFormId}` | read | — | http_status |
| `order_forms` | `order_form_list` | `GET /api/v2/order-forms` | read | — | http_status |
| `order_forms` | `order_form_sent_update` | `PATCH /api/v2/order-forms/{orderFormId}/sent` | write | — | http_status |
| `payslips` | `payslip_list` | `GET /api/v2/payslips` | read | — | http_status |
| `pipes` | `pipe_create` | `POST /api/v2/pipes` | write | — | http_status |
| `pipes` | `pipe_list` | `GET /api/v2/pipes` | read | — | http_status |
| `products_services` | `product_create` | `POST /api/v2/products` | write | — | http_status |
| `products_services` | `product_get` | `GET /api/v2/products/{productId}` | read | — | http_status |
| `products_services` | `product_list` | `GET /api/v2/products` | read | — | http_status |
| `products_services` | `product_stock_get` | `GET /api/v2/products/{productId}/stock` | read | — | http_status |
| `products_services` | `product_stock_update` | `PATCH /api/v2/products/{productId}/stock` | write | — | http_status |
| `products_services` | `product_update` | `PATCH /api/v2/products/{productId}` | write | — | http_status |
| `projects` | `project_create` | `POST /api/v2/projects` | write | — | http_status |
| `projects` | `project_delete` | `DELETE /api/v2/projects/{projectId}` | write | — | http_status |
| `projects` | `project_get` | `GET /api/v2/projects/{projectId}` | read | — | http_status |
| `projects` | `project_list` | `GET /api/v2/projects` | read | — | http_status |
| `projects` | `project_update` | `PATCH /api/v2/projects/{projectId}` | write | — | http_status |
| `projects_nature` | `project_nature_list` | `GET /api/v2/projectNatures` | read | — | http_status |
| `quotations` | `company_quotation_list` | `GET /api/v2/companies/{companyId}/quotations` | read | — | http_status |
| `quotations` | `quotation_accepted_update` | `PATCH /api/v2/quotations/{quotationId}/accepted` | write | — | http_status |
| `quotations` | `quotation_create` | `POST /api/v2/quotations` | write | — | http_status |
| `quotations` | `quotation_get` | `GET /api/v2/quotations/{quotationId}` | read | — | http_status |
| `quotations` | `quotation_list` | `GET /api/v2/quotations` | read | — | http_status |
| `quotations` | `quotation_refused_update` | `PATCH /api/v2/quotations/{quotationId}/refused` | write | — | http_status |
| `quotations` | `quotation_update` | `PATCH /api/v2/quotations/{quotationId}` | write | — | http_status |
| `sales_invoices` | `company_invoice_list` | `GET /api/v2/companies/{companyId}/invoices` | read | — | http_status |
| `sales_invoices` | `invoice_create` | `POST /api/v2/invoices` | write | — | http_status |
| `sales_invoices` | `invoice_download_get` | `GET /api/v2/invoices/{invoiceId}/download` | read | — | http_status |
| `sales_invoices` | `invoice_get` | `GET /api/v2/invoices/{invoiceId}` | read | — | http_status |
| `sales_invoices` | `invoice_list` | `GET /api/v2/invoices` | read | — | http_status |
| `supplier_contract` | `supplier_contract_create` | `POST /api/v2/supplier-contracts` | write | — | http_status |
| `supplier_contract` | `supplier_contract_get` | `GET /api/v2/supplier-contracts/{supplierContractId}` | read | — | http_status |
| `supplier_contract` | `supplier_contract_list` | `GET /api/v2/supplier-contracts` | read | — | http_status |
| `supplier_delivery` | `supplier_delivery_get` | `GET /api/v2/supplier-deliveries/{supplierDeliveryId}` | read | — | http_status |
| `supplier_delivery` | `supplier_delivery_list` | `GET /api/v2/supplier-deliveries` | read | — | http_status |
| `supplier_delivery` | `supplier_delivery_receipt_create` | `POST /api/v2/supplier-deliveries/{supplierDeliveryId}/receipt` | write | — | http_status |
| `supplier_delivery` | `supplier_delivery_receipt_delete` | `DELETE /api/v2/supplier-deliveries/{supplierDeliveryId}/receipt/{supplierDeliveryReceiptId}` | write | — | http_status |
| `suppliers` | `supplier_create` | `POST /api/v2/suppliers` | write | — | http_status |
| `suppliers` | `supplier_get` | `GET /api/v2/suppliers/{supplierId}` | read | — | http_status |
| `suppliers` | `supplier_list` | `GET /api/v2/suppliers` | read | — | http_status |
| `tasks` | `task_create` | `POST /api/v2/tasks` | write | — | http_status |
| `tasks` | `task_delete` | `DELETE /api/v2/tasks/{taskId}` | write | — | http_status |
| `tasks` | `task_get` | `GET /api/v2/tasks/{taskId}` | read | — | http_status |
| `tasks` | `task_list` | `GET /api/v2/tasks` | read | — | http_status |
| `tasks` | `task_update` | `PATCH /api/v2/tasks/{taskId}` | write | — | http_status |
| `tasks_nature` | `task_nature_list` | `GET /api/v2/taskNatures` | read | — | http_status |
| `tasks_status` | `task_status_list` | `GET /api/v2/taskStatus` | read | — | http_status |
| `tax_rates` | `tax_rate_list` | `GET /api/v2/tax-rates` | read | — | http_status |
| `timetrackings` | `task_timetracking_list` | `GET /api/v2/tasks/{taskId}/timetrackings` | read | — | http_status |
| `timetrackings` | `ticket_timetracking_list` | `GET /api/v2/tickets/{ticketId}/timetrackings` | read | — | http_status |
| `timetrackings` | `timetracking_create` | `POST /api/v2/timetrackings` | write | — | http_status |
| `timetrackings` | `timetracking_delete` | `DELETE /api/v2/timetrackings/{timetrackingId}` | write | — | http_status |
| `timetrackings` | `timetracking_list` | `GET /api/v2/timetrackings` | read | — | http_status |
| `timetrackings` | `timetracking_update` | `PATCH /api/v2/timetrackings/{timetrackingId}` | write | — | http_status |
| `workforces` | `absence_list` | `GET /api/v2/absences` | read | — | http_status |
| `workforces` | `workforce_get` | `GET /api/v2/workforces/{workforceId}` | read | — | http_status |
| `workforces` | `workforce_list` | `GET /api/v2/workforces` | read | — | http_status |
| `workforces` | `workforce_update` | `PATCH /api/v2/workforces/{workforceId}` | write | — | http_status |

## Opérations exclues

Aucune.

## Écarts depuis la génération précédente

Version `0.1.1` (spécification `2.0.0`) : ajouts ou modifications compatibles.
* Modifiées : `address_delete`, `company_delete`, `delivery_form_download_get`, `document_download_get`, `employee_delete`, `event_send`, `invoice_download_get`, `opportunity_delete`, `order_form_download_get`, `project_delete`, `supplier_delivery_receipt_delete`, `task_delete`

## Points à relire

- [x] `auth` : moyens api_key_header : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai me_get ; « qui suis-je » absent
- [x] `cases` : accounting_code_create : entrées du cas fixées par les réglages (code) ; address_create : entrées du cas fixées par les réglages (address_zip_code) ; address_update : entrées du cas fixées par les réglages (address_zip_code) ; company_create : entrées du cas fixées par les réglages (address_zip_code, siret, thirdparty_code) ; company_update : entrées du cas fixées par les réglages (address_zip_code, siret, thirdparty_code) ; supplier_create : entrées du cas fixées par les réglages (address_zip_code, siret) ; task_create : entrées du cas fixées par les réglages (priority) ; textes d'exemple remplacés par des textes fictifs ([cases.replace]) : 5
- [x] `errors` : absence_list : aucune forme d'erreur reconnue (http_status) ; accounting_code_create : aucune forme d'erreur reconnue (http_status) ; accounting_code_list : aucune forme d'erreur reconnue (http_status) ; address_create : aucune forme d'erreur reconnue (http_status) ; address_delete : aucune forme d'erreur reconnue (http_status) ; address_update : aucune forme d'erreur reconnue (http_status) ; bank_account_list : aucune forme d'erreur reconnue (http_status) ; bank_transaction_list : aucune forme d'erreur reconnue (http_status) ; company_address_list : aucune forme d'erreur reconnue (http_status) ; company_category_create : aucune forme d'erreur reconnue (http_status) ; company_category_list : aucune forme d'erreur reconnue (http_status) ; company_contract_list : aucune forme d'erreur reconnue (http_status) ; company_create : aucune forme d'erreur reconnue (http_status) ; company_delete : aucune forme d'erreur reconnue (http_status) ; company_document_list : aucune forme d'erreur reconnue (http_status) ; company_employee_list : aucune forme d'erreur reconnue (http_status) ; company_event_list : aucune forme d'erreur reconnue (http_status) ; company_get : aucune forme d'erreur reconnue (http_status) ; company_invoice_list : aucune forme d'erreur reconnue (http_status) ; company_list : aucune forme d'erreur reconnue (http_status) ; company_mandate_list : aucune forme d'erreur reconnue (http_status) ; company_mandate_signature_url_get : aucune forme d'erreur reconnue (http_status) ; company_opportunity_list : aucune forme d'erreur reconnue (http_status) ; company_quotation_list : aucune forme d'erreur reconnue (http_status) ; company_update : aucune forme d'erreur reconnue (http_status) ; contract_create : aucune forme d'erreur reconnue (http_status) ; contract_delete : aucune forme d'erreur reconnue (http_status) ; contract_forecast_create : aucune forme d'erreur reconnue (http_status) ; contract_forecast_delete : aucune forme d'erreur reconnue (http_status) ; contract_forecast_get : aucune forme d'erreur reconnue (http_status) ; contract_forecast_list : aucune forme d'erreur reconnue (http_status) ; contract_forecast_update : aucune forme d'erreur reconnue (http_status) ; contract_get : aucune forme d'erreur reconnue (http_status) ; contract_list : aucune forme d'erreur reconnue (http_status) ; contract_update : aucune forme d'erreur reconnue (http_status) ; credits_history_get : aucune forme d'erreur reconnue (http_status) ; customfield_list : aucune forme d'erreur reconnue (http_status) ; delivery_form_create : aucune forme d'erreur reconnue (http_status) ; delivery_form_download_get : aucune forme d'erreur reconnue (http_status) ; delivery_form_get : aucune forme d'erreur reconnue (http_status) ; delivery_form_list : aucune forme d'erreur reconnue (http_status) ; diverse_operation_get : aucune forme d'erreur reconnue (http_status) ; diverse_operation_list : aucune forme d'erreur reconnue (http_status) ; document_create : aucune forme d'erreur reconnue (http_status) ; document_download_get : aucune forme d'erreur reconnue (http_status) ; document_get : aucune forme d'erreur reconnue (http_status) ; document_update : aucune forme d'erreur reconnue (http_status) ; employee_create : aucune forme d'erreur reconnue (http_status) ; employee_delete : aucune forme d'erreur reconnue (http_status) ; employee_get : aucune forme d'erreur reconnue (http_status) ; employee_list : aucune forme d'erreur reconnue (http_status) ; employee_update : aucune forme d'erreur reconnue (http_status) ; event_create : aucune forme d'erreur reconnue (http_status) ; event_list : aucune forme d'erreur reconnue (http_status) ; event_send : aucune forme d'erreur reconnue (http_status) ; expense_create : aucune forme d'erreur reconnue (http_status) ; expense_get : aucune forme d'erreur reconnue (http_status) ; expense_list : aucune forme d'erreur reconnue (http_status) ; expense_payment_create : aucune forme d'erreur reconnue (http_status) ; expense_payment_list : aucune forme d'erreur reconnue (http_status) ; expense_update : aucune forme d'erreur reconnue (http_status) ; invoice_create : aucune forme d'erreur reconnue (http_status) ; invoice_download_get : aucune forme d'erreur reconnue (http_status) ; invoice_get : aucune forme d'erreur reconnue (http_status) ; invoice_list : aucune forme d'erreur reconnue (http_status) ; language_list : aucune forme d'erreur reconnue (http_status) ; me_get : aucune forme d'erreur reconnue (http_status) ; opportunity_create : aucune forme d'erreur reconnue (http_status) ; opportunity_delete : aucune forme d'erreur reconnue (http_status) ; opportunity_get : aucune forme d'erreur reconnue (http_status) ; opportunity_list : aucune forme d'erreur reconnue (http_status) ; opportunity_lost_update : aucune forme d'erreur reconnue (http_status) ; opportunity_update : aucune forme d'erreur reconnue (http_status) ; opportunity_won_update : aucune forme d'erreur reconnue (http_status) ; order_form_create : aucune forme d'erreur reconnue (http_status) ; order_form_download_get : aucune forme d'erreur reconnue (http_status) ; order_form_get : aucune forme d'erreur reconnue (http_status) ; order_form_list : aucune forme d'erreur reconnue (http_status) ; order_form_sent_update : aucune forme d'erreur reconnue (http_status) ; payment_create : aucune forme d'erreur reconnue (http_status) ; payment_list : aucune forme d'erreur reconnue (http_status) ; payslip_list : aucune forme d'erreur reconnue (http_status) ; pipe_create : aucune forme d'erreur reconnue (http_status) ; pipe_list : aucune forme d'erreur reconnue (http_status) ; product_create : aucune forme d'erreur reconnue (http_status) ; product_get : aucune forme d'erreur reconnue (http_status) ; product_list : aucune forme d'erreur reconnue (http_status) ; product_stock_get : aucune forme d'erreur reconnue (http_status) ; product_stock_update : aucune forme d'erreur reconnue (http_status) ; product_update : aucune forme d'erreur reconnue (http_status) ; project_create : aucune forme d'erreur reconnue (http_status) ; project_delete : aucune forme d'erreur reconnue (http_status) ; project_get : aucune forme d'erreur reconnue (http_status) ; project_list : aucune forme d'erreur reconnue (http_status) ; project_nature_list : aucune forme d'erreur reconnue (http_status) ; project_update : aucune forme d'erreur reconnue (http_status) ; quotation_accepted_update : aucune forme d'erreur reconnue (http_status) ; quotation_create : aucune forme d'erreur reconnue (http_status) ; quotation_get : aucune forme d'erreur reconnue (http_status) ; quotation_list : aucune forme d'erreur reconnue (http_status) ; quotation_refused_update : aucune forme d'erreur reconnue (http_status) ; quotation_update : aucune forme d'erreur reconnue (http_status) ; supplier_contract_create : aucune forme d'erreur reconnue (http_status) ; supplier_contract_get : aucune forme d'erreur reconnue (http_status) ; supplier_contract_list : aucune forme d'erreur reconnue (http_status) ; supplier_create : aucune forme d'erreur reconnue (http_status) ; supplier_delivery_get : aucune forme d'erreur reconnue (http_status) ; supplier_delivery_list : aucune forme d'erreur reconnue (http_status) ; supplier_delivery_receipt_create : aucune forme d'erreur reconnue (http_status) ; supplier_delivery_receipt_delete : aucune forme d'erreur reconnue (http_status) ; supplier_get : aucune forme d'erreur reconnue (http_status) ; supplier_list : aucune forme d'erreur reconnue (http_status) ; task_create : aucune forme d'erreur reconnue (http_status) ; task_delete : aucune forme d'erreur reconnue (http_status) ; task_get : aucune forme d'erreur reconnue (http_status) ; task_list : aucune forme d'erreur reconnue (http_status) ; task_nature_list : aucune forme d'erreur reconnue (http_status) ; task_status_list : aucune forme d'erreur reconnue (http_status) ; task_timetracking_list : aucune forme d'erreur reconnue (http_status) ; task_update : aucune forme d'erreur reconnue (http_status) ; tax_rate_list : aucune forme d'erreur reconnue (http_status) ; theme_list : aucune forme d'erreur reconnue (http_status) ; ticket_comment_create : aucune forme d'erreur reconnue (http_status) ; ticket_create : aucune forme d'erreur reconnue (http_status) ; ticket_get : aucune forme d'erreur reconnue (http_status) ; ticket_list : aucune forme d'erreur reconnue (http_status) ; ticket_timetracking_list : aucune forme d'erreur reconnue (http_status) ; ticket_update : aucune forme d'erreur reconnue (http_status) ; timetracking_create : aucune forme d'erreur reconnue (http_status) ; timetracking_delete : aucune forme d'erreur reconnue (http_status) ; timetracking_list : aucune forme d'erreur reconnue (http_status) ; timetracking_update : aucune forme d'erreur reconnue (http_status) ; user_list : aucune forme d'erreur reconnue (http_status) ; workforce_get : aucune forme d'erreur reconnue (http_status) ; workforce_list : aucune forme d'erreur reconnue (http_status) ; workforce_update : aucune forme d'erreur reconnue (http_status)
- [x] `i18n` : clés lyxal_i18n connect.axonaut.name, connect.axonaut.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : address_create.company_id : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; company_create.bic : règle bic déduite du nom ; company_create.currency : règle currency_code déduite du nom ; company_create.custom_fields : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; company_create.employees[].custom_fields : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; company_create.iban : règle iban déduite du nom ; company_create.siret : règle luhn déduite du nom ; company_list : paramètre objet custom_fields (deepObject) non repris ; company_list.siret : règle luhn déduite du nom ; company_update.bic : règle bic déduite du nom ; company_update.currency : règle currency_code déduite du nom ; company_update.custom_fields : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; company_update.iban : règle iban déduite du nom ; company_update.siret : règle luhn déduite du nom ; contract_create.custom_fields : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; contract_update.custom_fields : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; employee_create.custom_fields : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; employee_list : paramètre objet custom_fields (deepObject) non repris ; employee_update.custom_fields : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; expense_payment_create.nature : liste de libellés déclarée pour un entier, non reprise (type seul contrôlé) ; opportunity_create.custom_fields : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; opportunity_update.custom_fields : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; paramètre alt non repris (réglages [inputs] query_omitted) ; payment_create.nature : liste de libellés déclarée pour un entier, non reprise (type seul contrôlé) ; product_create.custom_fields : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; product_update.custom_fields : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; project_create.custom_fields : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; project_update.custom_fields : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; supplier_create.custom_fields : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; supplier_create.siret : règle luhn déduite du nom ; ticket_create.custom_fields : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects)
- [x] `license` : licence de la spécification : aucune licence déclarée par la description : non recopiée dans le dépôt, lue pour les noms, chemins et schémas
- [x] `output` : 10 succès dont la description ne dit pas le contenu, rendus tels quels sauf une page HTML (output.format any) : address_delete, company_delete, delivery_form_download_get, document_download_get, employee_delete, event_send, opportunity_delete, project_delete, supplier_delivery_receipt_delete, task_delete ; credits_history_get : réponse entière (current_credits, total_credits_added, total_credits_consumed, total_euros à côté de mouvements) ; invoice_download_get : réponse binaire, rendue { size, content_type, content_base64 } ; order_form_download_get : réponse binaire, rendue { size, content_type, content_base64 }
- [x] `pagination` : me_get : liste sans pagination reconnue (none)
- [x] `rate_limit` : débit non déclaré (documentation du service) et limites des réponses (4 Mio)
- [x] `secrets` : champs au nom secret acceptés avec leur raison ([secrets.exceptions]) : mandate_signature_url ; champs secrets retirés des réponses (output.redact) : user_api_key (1)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : address_delete, company_delete, contract_delete, contract_forecast_create, contract_forecast_delete, employee_delete, event_send, expense_payment_create, invoice_create, opportunity_delete, payment_create, project_delete, supplier_delivery_receipt_delete, task_delete, timetracking_delete
