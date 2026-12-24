# Couverture du connecteur `evoliz`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : Api Evoliz , version `1.63` (OpenAPI 3.0.0)
* Empreinte de la spécification : `sha256:e4b2fba4b9ed197954ddb87d3d1902a50a04bbc76dfff63b8649bad8158be06f`
* Source : https://www.evoliz.io/api-docs/api-docs.yaml (version 1.63, téléchargée le 2026-12-22, non recopiée)
* Licence de la spécification : aucune licence déclarée par la description : non recopiée dans le dépôt, lue pour les noms, chemins et schémas
* Version du connecteur : `0.1.0`
* Opérations : 226 générées, 10 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `accounts` | `account_create` | `POST /api/v1/companies/{companyid}/accounts` | write | — | json_pointer |
| `accounts` | `account_delete` | `DELETE /api/v1/companies/{companyid}/accounts/{accountid}` | write | — | json_pointer |
| `accounts` | `account_get` | `GET /api/v1/companies/{companyid}/accounts/{accountid}` | read | — | json_pointer |
| `accounts` | `account_list` | `GET /api/v1/companies/{companyid}/accounts` | read | next_url | json_pointer |
| `accounts` | `account_update` | `PATCH /api/v1/companies/{companyid}/accounts/{accountid}` | write | — | json_pointer |
| `advances` | `advance_credit` | `POST /api/v1/companies/{companyid}/advances/{advanceid}/credit` | write | — | json_pointer |
| `advances` | `advance_electronic_address_list` | `GET /api/v1/companies/{companyid}/advances/{advanceid}/electronic-addresses` | read | — | json_pointer |
| `advances` | `advance_get` | `GET /api/v1/companies/{companyid}/advances/{advanceid}` | read | — | json_pointer |
| `advances` | `advance_list` | `GET /api/v1/companies/{companyid}/advances` | read | next_url | json_pointer |
| `advances` | `advance_payment_create` | `POST /api/v1/companies/{companyid}/advances/{advanceid}/payments` | write | — | json_pointer |
| `advances` | `advance_payment_list` | `GET /api/v1/companies/{companyid}/advances/{advanceid}/payments` | read | next_url | json_pointer |
| `advances` | `advance_routing_address_update` | `PATCH /api/v1/companies/{companyid}/advances/{advanceid}/routing-address` | write | — | json_pointer |
| `advances` | `advance_transmit` | `POST /api/v1/companies/{companyid}/advances/{advanceid}/transmit` | write | — | json_pointer |
| `apps` | `inqom_connect` | `POST /api/v1/companies/{companyid}/inqom/connect` | write | — | json_pointer |
| `apps` | `inqom_connect_get` | `GET /api/v1/companies/{companyid}/inqom/connect` | read | — | json_pointer |
| `articles` | `article_batch_create` | `POST /api/v1/companies/{companyid}/articles/batch` | write | — | json_pointer |
| `articles` | `article_create` | `POST /api/v1/companies/{companyid}/articles` | write | — | json_pointer |
| `articles` | `article_get` | `GET /api/v1/companies/{companyid}/articles/{articleid}` | read | — | json_pointer |
| `articles` | `article_list` | `GET /api/v1/companies/{companyid}/articles` | read | next_url | json_pointer |
| `articles` | `article_update` | `PATCH /api/v1/companies/{companyid}/articles/{articleid}` | write | — | json_pointer |
| `banks` | `bank_create` | `POST /api/v1/companies/{companyid}/banks` | write | — | json_pointer |
| `banks` | `bank_get` | `GET /api/v1/companies/{companyid}/banks/{bankid}` | read | — | json_pointer |
| `banks` | `bank_item_get` | `GET /api/v1/companies/{companyid}/bank-items/{bank_itemid}` | read | — | json_pointer |
| `banks` | `bank_item_list` | `GET /api/v1/companies/{companyid}/bank-items` | read | next_url | json_pointer |
| `banks` | `bank_item_locked_update` | `PUT /api/v1/companies/{companyid}/bank-items/{bank_itemid}/locked` | write | — | json_pointer |
| `banks` | `bank_list` | `GET /api/v1/companies/{companyid}/banks` | read | next_url | json_pointer |
| `banks` | `bank_update` | `PATCH /api/v1/companies/{companyid}/banks/{bankid}` | write | — | json_pointer |
| `buys` | `buy_create` | `POST /api/v1/companies/{companyid}/buys` | write | — | json_pointer |
| `buys` | `buy_get` | `GET /api/v1/companies/{companyid}/buys/{buyid}` | read | — | json_pointer |
| `buys` | `buy_list` | `GET /api/v1/companies/{companyid}/buys` | read | next_url | json_pointer |
| `buys` | `buy_locked_update` | `PUT /api/v1/companies/{companyid}/buys/{buyid}/locked` | write | — | json_pointer |
| `buys` | `buy_refuse` | `POST /api/v1/companies/{companyid}/buys/{buyid}/refuse` | write | — | json_pointer |
| `cashes` | `cash_entry_create` | `POST /api/v1/companies/{companyid}/cashes/{cashid}/entries` | write | — | json_pointer |
| `cashes` | `cash_entry_get` | `GET /api/v1/companies/{companyid}/cashes/{cashid}/entries/{entryid}` | read | — | json_pointer |
| `cashes` | `cash_entry_list` | `GET /api/v1/companies/{companyid}/cashes/{cashid}/entries` | read | next_url | json_pointer |
| `cashes` | `cash_get` | `GET /api/v1/companies/{companyid}/cashes/{cashid}` | read | — | json_pointer |
| `cashes` | `cash_list` | `GET /api/v1/companies/{companyid}/cashes` | read | next_url | json_pointer |
| `classifications` | `analytic_get` | `GET /api/v1/companies/{companyid}/analytics/{analyticid}` | read | — | json_pointer |
| `classifications` | `analytic_list` | `GET /api/v1/companies/{companyid}/analytics` | read | next_url | json_pointer |
| `classifications` | `purchase_affectation_create` | `POST /api/v1/companies/{companyid}/purchase-affectations` | write | — | json_pointer |
| `classifications` | `purchase_affectation_delete` | `DELETE /api/v1/companies/{companyid}/purchase-affectations/{affectationid}` | write | — | json_pointer |
| `classifications` | `purchase_affectation_get` | `GET /api/v1/companies/{companyid}/purchase-affectations/{affectationid}` | read | — | json_pointer |
| `classifications` | `purchase_affectation_list` | `GET /api/v1/companies/{companyid}/purchase-affectations` | read | next_url | json_pointer |
| `classifications` | `purchase_affectation_update` | `PATCH /api/v1/companies/{companyid}/purchase-affectations/{affectationid}` | write | — | json_pointer |
| `classifications` | `purchase_classification_create` | `POST /api/v1/companies/{companyid}/purchase-classifications` | write | — | json_pointer |
| `classifications` | `purchase_classification_delete` | `DELETE /api/v1/companies/{companyid}/purchase-classifications/{classificationid}` | write | — | json_pointer |
| `classifications` | `purchase_classification_get` | `GET /api/v1/companies/{companyid}/purchase-classifications/{classificationid}` | read | — | json_pointer |
| `classifications` | `purchase_classification_list` | `GET /api/v1/companies/{companyid}/purchase-classifications` | read | next_url | json_pointer |
| `classifications` | `purchase_classification_update` | `PATCH /api/v1/companies/{companyid}/purchase-classifications/{classificationid}` | write | — | json_pointer |
| `classifications` | `sale_affectation_create` | `POST /api/v1/companies/{companyid}/sale-affectations` | write | — | json_pointer |
| `classifications` | `sale_affectation_delete` | `DELETE /api/v1/companies/{companyid}/sale-affectations/{affectationid}` | write | — | json_pointer |
| `classifications` | `sale_affectation_get` | `GET /api/v1/companies/{companyid}/sale-affectations/{affectationid}` | read | — | json_pointer |
| `classifications` | `sale_affectation_list` | `GET /api/v1/companies/{companyid}/sale-affectations` | read | next_url | json_pointer |
| `classifications` | `sale_affectation_update` | `PATCH /api/v1/companies/{companyid}/sale-affectations/{affectationid}` | write | — | json_pointer |
| `classifications` | `sale_classification_create` | `POST /api/v1/companies/{companyid}/sale-classifications` | write | — | json_pointer |
| `classifications` | `sale_classification_delete` | `DELETE /api/v1/companies/{companyid}/sale-classifications/{classificationid}` | write | — | json_pointer |
| `classifications` | `sale_classification_get` | `GET /api/v1/companies/{companyid}/sale-classifications/{classificationid}` | read | — | json_pointer |
| `classifications` | `sale_classification_list` | `GET /api/v1/companies/{companyid}/sale-classifications` | read | next_url | json_pointer |
| `classifications` | `sale_classification_update` | `PATCH /api/v1/companies/{companyid}/sale-classifications/{classificationid}` | write | — | json_pointer |
| `clients` | `client_address_create` | `POST /api/v1/companies/{companyid}/client-addresses` | write | — | json_pointer |
| `clients` | `client_address_get` | `GET /api/v1/companies/{companyid}/client-addresses/{addressid}` | read | — | json_pointer |
| `clients` | `client_address_list` | `GET /api/v1/companies/{companyid}/client-addresses` | read | next_url | json_pointer |
| `clients` | `client_address_update` | `PATCH /api/v1/companies/{companyid}/client-addresses/{addressid}` | write | — | json_pointer |
| `clients` | `client_batch_create` | `POST /api/v1/companies/{companyid}/clients/batch` | write | — | json_pointer |
| `clients` | `client_contact_create` | `POST /api/v1/companies/{companyid}/contacts-clients` | write | — | json_pointer |
| `clients` | `client_contact_get` | `GET /api/v1/companies/{companyid}/contacts-clients/{contactid}` | read | — | json_pointer |
| `clients` | `client_contact_list` | `GET /api/v1/companies/{companyid}/contacts-clients` | read | next_url | json_pointer |
| `clients` | `client_contact_update` | `PATCH /api/v1/companies/{companyid}/contacts-clients/{contactid}` | write | — | json_pointer |
| `clients` | `client_create` | `POST /api/v1/companies/{companyid}/clients` | write | — | json_pointer |
| `clients` | `client_get` | `GET /api/v1/companies/{companyid}/clients/{clientid}` | read | — | json_pointer |
| `clients` | `client_list` | `GET /api/v1/companies/{companyid}/clients` | read | next_url | json_pointer |
| `clients` | `client_update` | `PATCH /api/v1/companies/{companyid}/clients/{clientid}` | write | — | json_pointer |
| `companies` | `access_path_get` | `GET /api/v1/access-path` | read | — | json_pointer |
| `companies` | `company_create` | `POST /api/v1/companies` | write | — | json_pointer |
| `companies` | `company_get` | `GET /api/v1/companies/{companyid}` | read | — | json_pointer |
| `companies` | `company_go_live` | `PUT /api/v1/companies/{companyid}/live` | write | — | json_pointer |
| `companies` | `company_list` | `GET /api/v1/companies` | read | next_url | json_pointer |
| `companies` | `company_template_menu_update` | `PUT /api/v1/companies/{companyid}/template-menu` | write | — | json_pointer |
| `companies` | `company_unlink` | `PUT /api/v1/companies/{companyid}/unlink` | write | — | json_pointer |
| `companies` | `company_update` | `PATCH /api/v1/companies/{companyid}` | write | — | json_pointer |
| `companies` | `company_user_unlink` | `PUT /api/v1/companies/{companyid}/users/unlink` | write | — | json_pointer |
| `companies` | `feature_settings_get` | `GET /api/v1/companies/{companyid}/settings/features` | read | — | json_pointer |
| `companies` | `feature_settings_update` | `PATCH /api/v1/companies/{companyid}/settings/features` | write | — | json_pointer |
| `companies` | `pdf_settings_get` | `GET /api/v1/companies/{companyid}/settings/pdf` | read | — | json_pointer |
| `companies` | `sale_general_condition_delete` | `DELETE /api/v1/companies/{companyid}/settings/sale-general-conditions/{cgvid}` | write | — | json_pointer |
| `companies` | `sale_general_condition_list` | `GET /api/v1/companies/{companyid}/settings/sale-general-conditions` | read | — | json_pointer |
| `companies` | `sale_general_condition_update` | `PATCH /api/v1/companies/{companyid}/settings/sale-general-conditions/{cgvid}` | write | — | json_pointer |
| `companies` | `subscription_list` | `GET /api/v1/companies/{companyid}/subscriptions` | read | next_url | json_pointer |
| `companies` | `subscription_update` | `PATCH /api/v1/companies/{companyid}/subscriptions` | write | — | json_pointer |
| `companies` | `template_export_get` | `GET /api/v1/template-exports/{template_exportid}` | read | — | json_pointer |
| `companies` | `template_export_list` | `GET /api/v1/template-exports` | read | next_url | json_pointer |
| `companies` | `template_menu_get` | `GET /api/v1/template-menus/{template_menuid}` | read | — | json_pointer |
| `companies` | `template_menu_list` | `GET /api/v1/template-menus` | read | next_url | json_pointer |
| `credits` | `credit_create` | `POST /api/v1/companies/{companyid}/credits` | write | — | json_pointer |
| `credits` | `credit_delete` | `DELETE /api/v1/companies/{companyid}/credits/{creditid}` | write | — | json_pointer |
| `credits` | `credit_electronic_address_list` | `GET /api/v1/companies/{companyid}/credits/{creditid}/electronic-addresses` | read | — | json_pointer |
| `credits` | `credit_get` | `GET /api/v1/companies/{companyid}/credits/{creditid}` | read | — | json_pointer |
| `credits` | `credit_list` | `GET /api/v1/companies/{companyid}/credits` | read | next_url | json_pointer |
| `credits` | `credit_partial_update` | `PATCH /api/v1/companies/{companyid}/credits/{creditid}` | write | — | json_pointer |
| `credits` | `credit_routing_address_update` | `PATCH /api/v1/companies/{companyid}/credits/{creditid}/routing-address` | write | — | json_pointer |
| `credits` | `credit_save` | `POST /api/v1/companies/{companyid}/credits/{creditid}/create` | write | — | json_pointer |
| `credits` | `credit_send` | `POST /api/v1/companies/{companyid}/credits/{creditid}/send` | write | — | json_pointer |
| `credits` | `credit_transmit` | `POST /api/v1/companies/{companyid}/credits/{creditid}/transmit` | write | — | json_pointer |
| `credits` | `credit_update` | `PUT /api/v1/companies/{companyid}/credits/{creditid}` | write | — | json_pointer |
| `deliveries` | `delivery_create` | `POST /api/v1/companies/{companyid}/deliveries` | write | — | json_pointer |
| `deliveries` | `delivery_delete` | `DELETE /api/v1/companies/{companyid}/deliveries/{deliveryid}` | write | — | json_pointer |
| `deliveries` | `delivery_get` | `GET /api/v1/companies/{companyid}/deliveries/{deliveryid}` | read | — | json_pointer |
| `deliveries` | `delivery_invoice` | `POST /api/v1/companies/{companyid}/deliveries/{deliveryid}/invoice` | write | — | json_pointer |
| `deliveries` | `delivery_list` | `GET /api/v1/companies/{companyid}/deliveries` | read | next_url | json_pointer |
| `deliveries` | `delivery_partial_update` | `PATCH /api/v1/companies/{companyid}/deliveries/{deliveryid}/send` | write | — | json_pointer |
| `deliveries` | `delivery_send` | `POST /api/v1/companies/{companyid}/deliveries/{deliveryid}/send` | write | — | json_pointer |
| `deliveries` | `delivery_update` | `PUT /api/v1/companies/{companyid}/deliveries/{deliveryid}` | write | — | json_pointer |
| `files` | `accounting_file_get` | `GET /api/v1/companies/{companyid}/files/{doc_type}/{docid}` | read | — | json_pointer |
| `files` | `attachment_get` | `GET /api/v1/companies/{companyid}/{doc_type}/{docid}/attachments/{fileid}` | read | — | json_pointer |
| `files` | `attachment_list` | `GET /api/v1/companies/{companyid}/{doc_type}/{docid}/attachments` | read | next_url | json_pointer |
| `files` | `document_link_list` | `GET /api/v1/companies/{companyid}/links/{doc_type}/{docid}` | read | — | json_pointer |
| `files` | `logo_file_get` | `GET /api/v1/companies/{companyid}/files/logo/{usage}/{filename}` | read | — | json_pointer |
| `invoices` | `invoice_bonus_payment_create` | `POST /api/v1/companies/{companyid}/invoices/{invoiceid}/bonus-payments` | write | — | json_pointer |
| `invoices` | `invoice_bonus_payment_list` | `GET /api/v1/companies/{companyid}/invoices/{invoiceid}/bonus-payments` | read | next_url | json_pointer |
| `invoices` | `invoice_create` | `POST /api/v1/companies/{companyid}/invoices` | write | — | json_pointer |
| `invoices` | `invoice_credit` | `POST /api/v1/companies/{companyid}/invoices/{invoiceid}/credit` | write | — | json_pointer |
| `invoices` | `invoice_delete` | `DELETE /api/v1/companies/{companyid}/invoices/{invoiceid}` | write | — | json_pointer |
| `invoices` | `invoice_electronic_address_list` | `GET /api/v1/companies/{companyid}/invoices/{invoiceid}/electronic-addresses` | read | — | json_pointer |
| `invoices` | `invoice_get` | `GET /api/v1/companies/{companyid}/invoices/{invoiceid}` | read | — | json_pointer |
| `invoices` | `invoice_item_create` | `POST /api/v1/companies/{companyid}/invoices/{invoiceid}/items` | write | — | json_pointer |
| `invoices` | `invoice_item_delete` | `DELETE /api/v1/companies/{companyid}/invoices/{invoiceid}/item/{itemid}` | write | — | json_pointer |
| `invoices` | `invoice_list` | `GET /api/v1/companies/{companyid}/invoices` | read | next_url | json_pointer |
| `invoices` | `invoice_partial_credit` | `POST /api/v1/companies/{companyid}/invoices/{invoiceid}/partial-credit` | write | — | json_pointer |
| `invoices` | `invoice_partial_update` | `PATCH /api/v1/companies/{companyid}/invoices/{invoiceid}` | write | — | json_pointer |
| `invoices` | `invoice_payment_create` | `POST /api/v1/companies/{companyid}/invoices/{invoiceid}/payments` | write | — | json_pointer |
| `invoices` | `invoice_payment_list` | `GET /api/v1/companies/{companyid}/invoices/{invoiceid}/payments` | read | next_url | json_pointer |
| `invoices` | `invoice_progress_update` | `PATCH /api/v1/companies/{companyid}/invoices/{invoiceid}/progress` | write | — | json_pointer |
| `invoices` | `invoice_routing_address_update` | `PATCH /api/v1/companies/{companyid}/invoices/{invoiceid}/routing-address` | write | — | json_pointer |
| `invoices` | `invoice_save` | `POST /api/v1/companies/{companyid}/invoices/{invoiceid}/create` | write | — | json_pointer |
| `invoices` | `invoice_send` | `POST /api/v1/companies/{companyid}/invoices/{invoiceid}/send` | write | — | json_pointer |
| `invoices` | `invoice_transmit` | `POST /api/v1/companies/{companyid}/invoices/{invoiceid}/transmit` | write | — | json_pointer |
| `invoices` | `invoice_update` | `PUT /api/v1/companies/{companyid}/invoices/{invoiceid}` | write | — | json_pointer |
| `journals` | `journal_bank_list` | `GET /api/v1/companies/{companyid}/journals/banks` | read | next_url | json_pointer |
| `journals` | `journal_cash_list` | `GET /api/v1/companies/{companyid}/journals/cashes` | read | next_url | json_pointer |
| `journals` | `journal_fec_get` | `GET /api/v1/companies/{companyid}/journals/fec` | read | next_url | json_pointer |
| `journals` | `journal_general_ledger_get` | `GET /api/v1/companies/{companyid}/journals/general-ledger` | read | — | json_pointer |
| `journals` | `journal_miscellaneous_operation_list` | `GET /api/v1/companies/{companyid}/journals/miscellaneous-operations` | read | next_url | json_pointer |
| `journals` | `journal_opening_balance_get` | `GET /api/v1/companies/{companyid}/journals/opening-balance` | read | next_url | json_pointer |
| `journals` | `journal_purchase_list` | `GET /api/v1/companies/{companyid}/journals/purchases` | read | next_url | json_pointer |
| `journals` | `journal_sale_list` | `GET /api/v1/companies/{companyid}/journals/sales` | read | next_url | json_pointer |
| `journals` | `journal_trial_balance_get` | `GET /api/v1/companies/{companyid}/journals/trial-balance` | read | — | json_pointer |
| `payments` | `payment_delete` | `DELETE /api/v1/companies/{companyid}/payments/{paymentid}` | write | — | json_pointer |
| `payments` | `payment_get` | `GET /api/v1/companies/{companyid}/payments/{paymentid}` | read | — | json_pointer |
| `payments` | `payment_list` | `GET /api/v1/companies/{companyid}/payments` | read | next_url | json_pointer |
| `payments` | `payment_notify` | `POST /api/v1/companies/{companyid}/payments/{paymentid}/notify-payment` | write | — | json_pointer |
| `prospects` | `prospect_contact_create` | `POST /api/v1/companies/{companyid}/contacts-prospects` | write | — | json_pointer |
| `prospects` | `prospect_contact_get` | `GET /api/v1/companies/{companyid}/contacts-prospects/{contactid}` | read | — | json_pointer |
| `prospects` | `prospect_contact_list` | `GET /api/v1/companies/{companyid}/contacts-prospects` | read | next_url | json_pointer |
| `prospects` | `prospect_create` | `POST /api/v1/companies/{companyid}/prospects` | write | — | json_pointer |
| `prospects` | `prospect_get` | `GET /api/v1/companies/{companyid}/prospects/{prospectid}` | read | — | json_pointer |
| `prospects` | `prospect_list` | `GET /api/v1/companies/{companyid}/prospects` | read | next_url | json_pointer |
| `prospects` | `prospect_transform` | `POST /api/v1/companies/{companyid}/prospects/{prospectid}/transform` | write | — | json_pointer |
| `quotes` | `quote_advance_create` | `POST /api/v1/companies/{companyid}/quotes/{quoteid}/advances` | write | — | json_pointer |
| `quotes` | `quote_create` | `POST /api/v1/companies/{companyid}/quotes` | write | — | json_pointer |
| `quotes` | `quote_delete` | `DELETE /api/v1/companies/{companyid}/quotes/{quoteid}` | write | — | json_pointer |
| `quotes` | `quote_get` | `GET /api/v1/companies/{companyid}/quotes/{quoteid}` | read | — | json_pointer |
| `quotes` | `quote_invoice` | `POST /api/v1/companies/{companyid}/quotes/{quoteid}/invoice` | write | — | json_pointer |
| `quotes` | `quote_list` | `GET /api/v1/companies/{companyid}/quotes` | read | next_url | json_pointer |
| `quotes` | `quote_partial_update` | `PATCH /api/v1/companies/{companyid}/quotes/{quoteid}` | write | — | json_pointer |
| `quotes` | `quote_progress_invoice` | `POST /api/v1/companies/{companyid}/quotes/{quoteid}/progress-invoice` | write | — | json_pointer |
| `quotes` | `quote_send` | `POST /api/v1/companies/{companyid}/quotes/{quoteid}/send` | write | — | json_pointer |
| `quotes` | `quote_update` | `PUT /api/v1/companies/{companyid}/quotes/{quoteid}` | write | — | json_pointer |
| `receipts` | `receipt_create` | `POST /api/v1/companies/{companyid}/receipts` | write | — | json_pointer |
| `receipts` | `receipt_get` | `GET /api/v1/companies/{companyid}/receipts/{receiptid}` | read | — | json_pointer |
| `receipts` | `receipt_list` | `GET /api/v1/companies/{companyid}/receipts` | read | next_url | json_pointer |
| `receipts` | `receipt_partial_update` | `PATCH /api/v1/companies/{companyid}/receipts/{receiptid}` | write | — | json_pointer |
| `receipts` | `receipt_update` | `PUT /api/v1/companies/{companyid}/receipts/{receiptid}` | write | — | json_pointer |
| `reception_box` | `reception_box_document_refuse` | `POST /api/v1/companies/{companyid}/bintray/{documentid}/refuse` | write | — | json_pointer |
| `reception_box` | `reception_box_list` | `GET /api/v1/companies/{companyid}/bintray` | read | — | json_pointer |
| `reception_box` | `reception_box_personal_list` | `GET /api/v1/companies/{companyid}/bintray/me` | read | — | json_pointer |
| `recoveries` | `recovery_create` | `POST /api/v1/companies/{companyid}/recoveries` | write | — | json_pointer |
| `recoveries` | `recovery_send` | `POST /api/v1/companies/{companyid}/recoveries/{recoveryid}/send` | write | — | json_pointer |
| `reports` | `overdue_payment_report_get` | `GET /api/v1/companies/{companyid}/reports/overdue-payment` | read | — | json_pointer |
| `reports` | `overdue_settlement_report_get` | `GET /api/v1/companies/{companyid}/reports/overdue-settlement` | read | — | json_pointer |
| `reports` | `turnover_report_get` | `GET /api/v1/companies/{companyid}/reports/turnover` | read | — | json_pointer |
| `sale_orders` | `sale_order_advance_create` | `POST /api/v1/companies/{companyid}/sale-orders/{orderid}/advances` | write | — | json_pointer |
| `sale_orders` | `sale_order_create` | `POST /api/v1/companies/{companyid}/sale-orders` | write | — | json_pointer |
| `sale_orders` | `sale_order_get` | `GET /api/v1/companies/{companyid}/sale-orders/{orderid}` | read | — | json_pointer |
| `sale_orders` | `sale_order_invoice` | `POST /api/v1/companies/{companyid}/sale-orders/{orderid}/invoice` | write | — | json_pointer |
| `sale_orders` | `sale_order_list` | `GET /api/v1/companies/{companyid}/sale-orders` | read | next_url | json_pointer |
| `sale_orders` | `sale_order_partial_update` | `PATCH /api/v1/companies/{companyid}/sale-orders/{orderid}` | write | — | json_pointer |
| `sale_orders` | `sale_order_progress_invoice` | `POST /api/v1/companies/{companyid}/sale-orders/{orderid}/progress-invoice` | write | — | json_pointer |
| `sale_orders` | `sale_order_update` | `PUT /api/v1/companies/{companyid}/sale-orders/{orderid}` | write | — | json_pointer |
| `settings` | `document_number_get` | `GET /api/v1/companies/{companyid}/document-numbers/{documentType}` | read | — | json_pointer |
| `settings` | `document_number_update` | `PATCH /api/v1/companies/{companyid}/document-numbers/{documentType}` | write | — | json_pointer |
| `settings` | `document_template_get` | `GET /api/v1/companies/{companyid}/document-templates/{templateid}` | read | — | json_pointer |
| `settings` | `document_template_list` | `GET /api/v1/companies/{companyid}/document-templates` | read | next_url | json_pointer |
| `settings` | `document_template_update` | `POST /api/v1/companies/{companyid}/document-templates/{templateid}` | write | — | json_pointer |
| `settings` | `event_get` | `GET /api/v1/companies/{companyid}/events/{eventid}` | read | — | json_pointer |
| `settings` | `event_list` | `GET /api/v1/companies/{companyid}/events` | read | next_url | json_pointer |
| `settings` | `payterm_get` | `GET /api/v1/companies/{companyid}/payterms/{paytermid}` | read | — | json_pointer |
| `settings` | `payterm_list` | `GET /api/v1/companies/{companyid}/payterms` | read | next_url | json_pointer |
| `settings` | `paytype_get` | `GET /api/v1/companies/{companyid}/paytypes/{paytypeid}` | read | — | json_pointer |
| `settings` | `paytype_list` | `GET /api/v1/companies/{companyid}/paytypes` | read | next_url | json_pointer |
| `settings` | `unit_code_get` | `GET /api/v1/companies/{companyid}/unit-codes/{unitcodeid}` | read | — | json_pointer |
| `settings` | `unit_code_list` | `GET /api/v1/companies/{companyid}/unit-codes` | read | next_url | json_pointer |
| `settings` | `vat_rate_activate` | `POST /api/v1/companies/{companyid}/vat-rates` | write | — | json_pointer |
| `settings` | `vat_rate_available_list` | `GET /api/v1/companies/{companyid}/vat-rates/available` | read | next_url | json_pointer |
| `settings` | `vat_rate_disable` | `DELETE /api/v1/companies/{companyid}/vat-rates/{vatid}` | write | — | json_pointer |
| `settings` | `vat_rate_get` | `GET /api/v1/companies/{companyid}/vat-rates/{vatid}` | read | — | json_pointer |
| `settings` | `vat_rate_list` | `GET /api/v1/companies/{companyid}/vat-rates` | read | next_url | json_pointer |
| `supplier_credits` | `supplier_credit_get` | `GET /api/v1/companies/{companyid}/supplier-credits/{supplier_creditid}` | read | — | json_pointer |
| `supplier_credits` | `supplier_credit_list` | `GET /api/v1/companies/{companyid}/supplier-credits` | read | next_url | json_pointer |
| `supplier_credits` | `supplier_credit_locked_update` | `PUT /api/v1/companies/{companyid}/supplier-credits/{supplier_creditid}/locked` | write | — | json_pointer |
| `supplier_credits` | `supplier_credit_refuse` | `POST /api/v1/companies/{companyid}/supplier-credits/{supplier_creditid}/refuse` | write | — | json_pointer |
| `supplier_orders` | `supplier_order_create` | `POST /api/v1/companies/{companyid}/supplier-orders` | write | — | json_pointer |
| `supplier_orders` | `supplier_order_get` | `GET /api/v1/companies/{companyid}/supplier-orders/{orderid}` | read | — | json_pointer |
| `supplier_orders` | `supplier_order_list` | `GET /api/v1/companies/{companyid}/supplier-orders` | read | next_url | json_pointer |
| `supplier_orders` | `supplier_order_partial_update` | `PATCH /api/v1/companies/{companyid}/supplier-orders/{orderid}` | write | — | json_pointer |
| `supplier_orders` | `supplier_order_update` | `PUT /api/v1/companies/{companyid}/supplier-orders/{orderid}` | write | — | json_pointer |
| `suppliers` | `supplier_contact_create` | `POST /api/v1/companies/{companyid}/contacts-suppliers` | write | — | json_pointer |
| `suppliers` | `supplier_contact_get` | `GET /api/v1/companies/{companyid}/contacts-suppliers/{contactid}` | read | — | json_pointer |
| `suppliers` | `supplier_contact_list` | `GET /api/v1/companies/{companyid}/contacts-suppliers` | read | next_url | json_pointer |
| `suppliers` | `supplier_contact_update` | `PATCH /api/v1/companies/{companyid}/contacts-suppliers/{contactid}` | write | — | json_pointer |
| `suppliers` | `supplier_create` | `POST /api/v1/companies/{companyid}/suppliers` | write | — | json_pointer |
| `suppliers` | `supplier_get` | `GET /api/v1/companies/{companyid}/suppliers/{supplierid}` | read | — | json_pointer |
| `suppliers` | `supplier_list` | `GET /api/v1/companies/{companyid}/suppliers` | read | next_url | json_pointer |
| `users` | `user_create` | `POST /api/v1/companies/{companyid}/users` | write | — | json_pointer |
| `users` | `user_get` | `GET /api/v1/companies/{companyid}/users/{userid}` | read | — | json_pointer |
| `users` | `user_list` | `GET /api/v1/companies/{companyid}/users` | read | next_url | json_pointer |
| `users` | `user_update` | `PATCH /api/v1/companies/{companyid}/users/{userid}` | write | — | json_pointer |

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `DELETE /api/v1/token` | révocation du jeton de session, tenue par lyxal_connect à la révocation ou la suppression de la connexion (logout), jamais une opération | réglages |
| `POST /api/login` | appel de connexion du moyen « session », tenu par lyxal_connect (jeton gardé en mémoire par nœud), jamais une opération | réglages |
| `POST /api/v1/companies/{companyid}/bintray` | corps multipart/form-data : fonction propre ou encodeur à écrire à la main | automatique |
| `POST /api/v1/companies/{companyid}/document-templates` | corps multipart/form-data : fonction propre ou encodeur à écrire à la main | automatique |
| `POST /api/v1/companies/{companyid}/myunisoft/connect` | l'entrée porte la clé d'API d'un service tiers (MyUnisoft) : une entrée d'opération ne porte jamais de secret ; liaison faite dans l'application Evoliz | réglages |
| `POST /api/v1/companies/{companyid}/pdf/logo` | dépréciée par la spécification | automatique |
| `POST /api/v1/companies/{companyid}/settings/pdf` | corps multipart/form-data : fonction propre ou encodeur à écrire à la main | automatique |
| `POST /api/v1/companies/{companyid}/settings/sale-general-conditions` | corps multipart/form-data : fonction propre ou encodeur à écrire à la main | automatique |
| `POST /api/v1/companies/{companyid}/users/{userid}/api-keys` | la réponse porte une clé secrète d'API, rendue une seule fois : clés créées dans l'application Evoliz (une opération ne rend jamais de secret) | réglages |
| `POST /api/v1/companies/{companyid}/{doc_type}/{docid}/attachments` | corps multipart/form-data : fonction propre ou encodeur à écrire à la main | automatique |

## Écarts depuis la génération précédente

Première génération (version `0.1.0`, spécification `1.63`).

## Points à relire

- [x] `auth` : moyens session : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai company_list ; « qui suis-je » absent
- [x] `cases` : textes d'exemple remplacés par des textes fictifs ([cases.replace]) : 12
- [x] `excluded` : exclusions automatiques à confirmer (ou opérations à écrire à la main) : POST /api/v1/companies/{companyid}/bintray, POST /api/v1/companies/{companyid}/document-templates, POST /api/v1/companies/{companyid}/pdf/logo, POST /api/v1/companies/{companyid}/settings/pdf, POST /api/v1/companies/{companyid}/settings/sale-general-conditions, POST /api/v1/companies/{companyid}/{doc_type}/{docid}/attachments
- [x] `i18n` : clés lyxal_i18n connect.evoliz.name, connect.evoliz.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : access_path_get.path : motif remplacé par les réglages ([inputs.patterns]) ; advance_list.currency : règle currency_code déduite du nom ; bank_create.bic : règle bic déduite du nom ; bank_create.iban : règle iban déduite du nom ; bank_update.bic : règle bic déduite du nom ; bank_update.iban : règle iban déduite du nom ; cash_entry_create.sales.turnover.payments.advances[] : objet de plus de 4 niveaux, taille sérialisée bornée ; cash_entry_create.sales.turnover.payments.invoices[] : objet de plus de 4 niveaux, taille sérialisée bornée ; client_batch_create.items[].bank_information.iban : règle iban déduite du nom ; client_batch_create.items[].term.vat_exoneration : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; client_create.bank_information.iban : règle iban déduite du nom ; client_create.term.vat_exoneration : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; client_update.bank_information.iban : règle iban déduite du nom ; client_update.term.vat_exoneration.value : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; company_create.access_path : motif remplacé par les réglages ([inputs.body_patterns]) ; company_create.accounting.accounts_client : motif remplacé par les réglages ([inputs.body_patterns]) ; company_create.accounting.vat_exoneration.reason : anyOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; company_update.access_path : motif remplacé par les réglages ([inputs.body_patterns]) ; company_update.accounting.accounts_client : motif remplacé par les réglages ([inputs.body_patterns]) ; company_update.accounting.vat_exoneration.reason : anyOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; credit_create.global_rebate : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; credit_create.vat_exoneration : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; credit_list.currency : règle currency_code déduite du nom ; credit_send.body : longueur admise 1000000 (réglages [inputs.text_lengths]) ; credit_update.global_rebate : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; credit_update.vat_exoneration : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; delivery_create.vat_exoneration : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; delivery_list.currency : règle currency_code déduite du nom ; delivery_send.body : longueur admise 1000000 (réglages [inputs.text_lengths]) ; invoice_create.global_rebate : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; invoice_create.vat_exoneration : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; invoice_list.currency : règle currency_code déduite du nom ; invoice_partial_credit.global_rebate : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; invoice_partial_credit.vat_exoneration : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; invoice_progress_update.global_rebate : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; invoice_send.body : longueur admise 1000000 (réglages [inputs.text_lengths]) ; invoice_update.global_rebate : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; invoice_update.vat_exoneration : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; quote_create.global_rebate : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; quote_create.vat_exoneration : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; quote_list.currency : règle currency_code déduite du nom ; quote_send.body : longueur admise 1000000 (réglages [inputs.text_lengths]) ; quote_update.global_rebate : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; receipt_create.global_rebate : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; receipt_list.currency : règle currency_code déduite du nom ; receipt_update.global_rebate : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; recovery_create.body : longueur admise 1000000 (réglages [inputs.text_lengths]) ; sale_order_create.global_rebate : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; sale_order_create.vat_exoneration : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; sale_order_list.currency : règle currency_code déduite du nom ; sale_order_update.global_rebate : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; supplier_create.bank_information.iban : règle iban déduite du nom ; supplier_order_create.global_rebate : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; supplier_order_list.currency : règle currency_code déduite du nom ; supplier_order_update.global_rebate : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée)
- [x] `license` : licence de la spécification : aucune licence déclarée par la description : non recopiée dans le dépôt, lue pour les noms, chemins et schémas
- [x] `output` : overdue_payment_report_get : réponse entière (infos, total à côté de data) ; overdue_settlement_report_get : réponse entière (infos, total à côté de data) ; turnover_report_get : réponse entière (infos, total à côté de data)
- [x] `pagination` : journal_general_ledger_get : liste sans pagination reconnue (none) ; journal_trial_balance_get : liste sans pagination reconnue (none) ; sale_general_condition_list : liste sans pagination reconnue (none)
- [x] `rate_limit` : débit déclaré : {"burst": 20, "per_second": 1} (documentation du service) et limites des réponses (4 Mio)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : account_delete, advance_credit, advance_payment_create, advance_transmit, buy_refuse, company_create, company_go_live, company_unlink, company_user_unlink, credit_delete, credit_save, credit_send, credit_transmit, delivery_delete, delivery_send, document_number_update, inqom_connect, invoice_bonus_payment_create, invoice_credit, invoice_delete, invoice_item_delete, invoice_partial_credit, invoice_payment_create, invoice_save, invoice_send, invoice_transmit, payment_delete, payment_notify, prospect_transform, purchase_affectation_delete, purchase_classification_delete, quote_delete, quote_send, reception_box_document_refuse, recovery_send, sale_affectation_delete, sale_classification_delete, sale_general_condition_delete, subscription_update, supplier_credit_refuse, user_create, user_update, vat_rate_disable
