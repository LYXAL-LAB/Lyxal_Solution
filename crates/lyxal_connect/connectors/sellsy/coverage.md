# Couverture du connecteur `sellsy`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : Sellsy API, version `2.342.0` (OpenAPI 3.0.2)
* Empreinte de la spécification : `sha256:1e1746ef3ea551037ef46a6e395452fbf1cb343d638afc64c8777bb04139dca7`
* Source : https://docs.sellsy.com/api/v2/dist/sellsy.v2.latest.yaml (version 2.342.0, téléchargée le 2026-12-22, non recopiée)
* Licence de la spécification : aucune licence déclarée par la description : non recopiée dans le dépôt, lue pour les noms, chemins et schémas
* Version du connecteur : `0.1.0`
* Opérations : 428 générées, 21 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `account` | `account_document_list` | `GET /accounts/documents` | read | cursor_param | json_pointer |
| `account` | `account_plugin_get` | `GET /account/plugins/{name}` | read | — | json_pointer |
| `account` | `setting_subscription_get` | `GET /settings/subscription` | read | — | json_pointer |
| `accounting` | `accounting_code_create` | `POST /accounting-codes` | write | — | json_pointer |
| `accounting` | `accounting_code_delete` | `DELETE /accounting-codes/{id}` | write | — | json_pointer |
| `accounting` | `accounting_code_list` | `GET /accounting-codes` | read | cursor_param | json_pointer |
| `accounting` | `accounting_code_search` | `POST /accounting-codes/search` | read | cursor_param | json_pointer |
| `accounting` | `accounting_journal_export` | `POST /accounting-journal/{type}/export` | write | — | json_pointer |
| `accounting` | `accounting_journal_get` | `GET /accounting-journal/{type}` | read | cursor_param | json_pointer |
| `accounting` | `accounting_journal_meta_list` | `GET /accounting-journal/{type}/metas` | read | — | json_pointer |
| `accounting` | `accounting_journal_search` | `POST /accounting-journal/{type}/search` | read | cursor_param | json_pointer |
| `accounting` | `setting_accounting_chart_list` | `GET /settings/accounting-charts` | read | — | json_pointer |
| `accounting` | `setting_accounting_chart_update` | `PUT /settings/accounting-charts` | write | — | json_pointer |
| `activities` | `activity_search` | `POST /activities/search` | read | cursor_param | json_pointer |
| `activities` | `timeline_search` | `POST /timeline/{type}/{id}/search` | read | cursor_param | json_pointer |
| `addresses` | `address_list` | `GET /addresses` | read | — | json_pointer |
| `ai_features` | `ai_extract` | `POST /ai/extraction` | write | — | json_pointer |
| `api_management` | `client_delete` | `DELETE /clients/{id}` | write | — | json_pointer |
| `api_management` | `client_get` | `GET /clients/{id}` | read | — | json_pointer |
| `api_management` | `client_list` | `GET /clients` | read | cursor_param | json_pointer |
| `api_management` | `scope_list` | `GET /scopes` | read | — | json_pointer |
| `api_management` | `scope_tree_get` | `GET /scopes/tree` | read | — | json_pointer |
| `assigned_staff_labels` | `assigned_staff_label_list` | `GET /assigned-staff-labels` | read | cursor_param | json_pointer |
| `bank_accounts` | `bank_account_list` | `GET /bank-accounts` | read | cursor_param | json_pointer |
| `calendar` | `calendar_event_create` | `POST /calendar-events` | write | — | json_pointer |
| `calendar` | `calendar_event_delete` | `DELETE /calendar-events/{id}` | write | — | json_pointer |
| `calendar` | `calendar_event_get` | `GET /calendar-events/{id}` | read | — | json_pointer |
| `calendar` | `calendar_event_label_list` | `GET /calendar-events/labels` | read | cursor_param | json_pointer |
| `calendar` | `calendar_event_list` | `GET /calendar-events` | read | cursor_param | json_pointer |
| `calendar` | `calendar_event_search` | `POST /calendar-events/search` | read | cursor_param | json_pointer |
| `calendar` | `calendar_event_update` | `PUT /calendar-events/{id}` | write | — | json_pointer |
| `calendar` | `calendar_list` | `GET /calendars` | read | — | json_pointer |
| `check_labels` | `check_label_list` | `GET /check-labels` | read | cursor_param | json_pointer |
| `comments` | `comment_create` | `POST /comments` | write | — | json_pointer |
| `comments` | `comment_delete` | `DELETE /comments/{id}` | write | — | json_pointer |
| `comments` | `comment_get` | `GET /comments/{id}` | read | — | json_pointer |
| `comments` | `comment_list` | `GET /comments` | read | cursor_param | json_pointer |
| `comments` | `comment_search` | `POST /comments/search` | read | cursor_param | json_pointer |
| `comments` | `comment_update` | `PUT /comments/{id}` | write | — | json_pointer |
| `companies` | `company_address_create` | `POST /companies/{companyId}/addresses` | write | — | json_pointer |
| `companies` | `company_address_delete` | `DELETE /companies/{companyId}/addresses/{id}` | write | — | json_pointer |
| `companies` | `company_address_get` | `GET /companies/{companyId}/addresses/{id}` | read | — | json_pointer |
| `companies` | `company_address_list` | `GET /companies/{companyId}/addresses` | read | — | json_pointer |
| `companies` | `company_address_update` | `PUT /companies/{companyId}/addresses/{id}` | write | — | json_pointer |
| `companies` | `company_contact_delete` | `DELETE /companies/{companyId}/contacts/{contactId}` | write | — | json_pointer |
| `companies` | `company_contact_link` | `POST /companies/{companyId}/contacts/{contactId}` | write | — | json_pointer |
| `companies` | `company_contact_list` | `GET /companies/{id}/contacts` | read | cursor_param | json_pointer |
| `companies` | `company_contact_update` | `PUT /companies/{companyId}/contacts/{contactId}` | write | — | json_pointer |
| `companies` | `company_convert` | `POST /companies/{id}/convert` | write | — | json_pointer |
| `companies` | `company_create` | `POST /companies` | write | — | json_pointer |
| `companies` | `company_custom_field_list` | `GET /companies/{id}/custom-fields` | read | cursor_param | json_pointer |
| `companies` | `company_custom_field_update` | `PUT /companies/{id}/custom-fields` | write | — | json_pointer |
| `companies` | `company_delete` | `DELETE /companies/{id}` | write | — | json_pointer |
| `companies` | `company_export` | `POST /companies/export` | write | — | json_pointer |
| `companies` | `company_favourite_filter_list` | `GET /companies/favourite-filters` | read | cursor_param | json_pointer |
| `companies` | `company_file_list` | `GET /companies/{companyId}/files` | read | — | json_pointer |
| `companies` | `company_get` | `GET /companies/{id}` | read | — | json_pointer |
| `companies` | `company_list` | `GET /companies` | read | cursor_param | json_pointer |
| `companies` | `company_payment_create` | `POST /companies/{id}/payments` | write | — | json_pointer |
| `companies` | `company_search` | `POST /companies/search` | read | cursor_param | json_pointer |
| `companies` | `company_share_update` | `PUT /companies/{id}/share` | write | — | json_pointer |
| `companies` | `company_smart_tag_link` | `POST /companies/{companyId}/smart-tags` | write | — | json_pointer |
| `companies` | `company_smart_tag_list` | `GET /companies/{companyId}/smart-tags` | read | — | json_pointer |
| `companies` | `company_update` | `PUT /companies/{id}` | write | — | json_pointer |
| `conformities` | `account_conformity_create` | `POST /accounts/conformities` | write | — | json_pointer |
| `conformities` | `account_conformity_list` | `GET /accounts/conformities` | read | — | json_pointer |
| `contacts` | `contact_address_create` | `POST /contacts/{contactId}/addresses` | write | — | json_pointer |
| `contacts` | `contact_address_delete` | `DELETE /contacts/{contactId}/addresses/{id}` | write | — | json_pointer |
| `contacts` | `contact_address_get` | `GET /contacts/{contactId}/addresses/{id}` | read | — | json_pointer |
| `contacts` | `contact_address_list` | `GET /contacts/{contactId}/addresses` | read | — | json_pointer |
| `contacts` | `contact_address_update` | `PUT /contacts/{contactId}/addresses/{id}` | write | — | json_pointer |
| `contacts` | `contact_company_list` | `GET /contacts/{id}/companies` | read | — | json_pointer |
| `contacts` | `contact_create` | `POST /contacts` | write | — | json_pointer |
| `contacts` | `contact_custom_field_list` | `GET /contacts/{contactId}/custom-fields` | read | cursor_param | json_pointer |
| `contacts` | `contact_custom_field_update` | `PUT /contacts/{contactId}/custom-fields` | write | — | json_pointer |
| `contacts` | `contact_delete` | `DELETE /contacts/{id}` | write | — | json_pointer |
| `contacts` | `contact_export` | `POST /contacts/export` | write | — | json_pointer |
| `contacts` | `contact_favourite_filter_list` | `GET /contacts/favourite-filters` | read | cursor_param | json_pointer |
| `contacts` | `contact_file_list` | `GET /contacts/{contactId}/files` | read | — | json_pointer |
| `contacts` | `contact_get` | `GET /contacts/{id}` | read | — | json_pointer |
| `contacts` | `contact_list` | `GET /contacts` | read | cursor_param | json_pointer |
| `contacts` | `contact_search` | `POST /contacts/search` | read | cursor_param | json_pointer |
| `contacts` | `contact_share_update` | `PUT /contacts/{id}/share` | write | — | json_pointer |
| `contacts` | `contact_smart_tag_link` | `POST /contacts/{contactId}/smart-tags` | write | — | json_pointer |
| `contacts` | `contact_smart_tag_list` | `GET /contacts/{contactId}/smart-tags` | read | — | json_pointer |
| `contacts` | `contact_update` | `PUT /contacts/{id}` | write | — | json_pointer |
| `countries` | `country_list` | `GET /countries` | read | — | json_pointer |
| `credit_notes` | `credit_note_compute` | `POST /credit-notes/compute` | read | — | json_pointer |
| `credit_notes` | `credit_note_create` | `POST /credit-notes` | write | — | json_pointer |
| `credit_notes` | `credit_note_custom_field_list` | `GET /credit-notes/{id}/custom-fields` | read | cursor_param | json_pointer |
| `credit_notes` | `credit_note_custom_field_update` | `PUT /credit-notes/{id}/custom-fields` | write | — | json_pointer |
| `credit_notes` | `credit_note_discount_incl_tax_delete` | `DELETE /credit-notes/{creditNoteId}/discount-incl-taxes/{discountId}` | write | — | json_pointer |
| `credit_notes` | `credit_note_discount_incl_tax_link` | `POST /credit-notes/{creditNoteId}/discount-incl-taxes/{discountId}` | write | — | json_pointer |
| `credit_notes` | `credit_note_favourite_filter_list` | `GET /credit-notes/favourite-filters` | read | cursor_param | json_pointer |
| `credit_notes` | `credit_note_file_list` | `GET /credit-notes/{documentId}/files` | read | — | json_pointer |
| `credit_notes` | `credit_note_get` | `GET /credit-notes/{id}` | read | — | json_pointer |
| `credit_notes` | `credit_note_invoice_delete` | `DELETE /credit-notes/{creditNoteId}/invoices/{invoiceId}` | write | — | json_pointer |
| `credit_notes` | `credit_note_invoice_link` | `POST /credit-notes/{creditNoteId}/invoices/{invoiceId}` | write | — | json_pointer |
| `credit_notes` | `credit_note_invoice_list` | `GET /credit-notes/{id}/invoices` | read | cursor_param | json_pointer |
| `credit_notes` | `credit_note_list` | `GET /credit-notes` | read | cursor_param | json_pointer |
| `credit_notes` | `credit_note_payment_delete` | `DELETE /credit-notes/{documentId}/payments/{paymentId}` | write | — | json_pointer |
| `credit_notes` | `credit_note_payment_link` | `POST /credit-notes/{documentId}/payments/{paymentId}` | write | — | json_pointer |
| `credit_notes` | `credit_note_payment_list` | `GET /credit-notes/{id}/payments` | read | — | json_pointer |
| `credit_notes` | `credit_note_search` | `POST /credit-notes/search` | read | cursor_param | json_pointer |
| `credit_notes` | `credit_note_share_update` | `PUT /credit-notes/{id}/share` | write | — | json_pointer |
| `credit_notes` | `credit_note_smart_tag_link` | `POST /credit-notes/{id}/smart-tags` | write | — | json_pointer |
| `credit_notes` | `credit_note_smart_tag_list` | `GET /credit-notes/{id}/smart-tags` | read | — | json_pointer |
| `credit_notes` | `credit_note_update` | `PUT /credit-notes/{id}` | write | — | json_pointer |
| `credit_notes` | `credit_note_validate` | `POST /credit-notes/{id}/validate` | write | — | json_pointer |
| `crm_activities` | `crm_activity_export` | `POST /activities/crm/export` | write | — | json_pointer |
| `crm_activities` | `crm_activity_list` | `GET /activities/crm` | read | cursor_param | json_pointer |
| `crm_activities` | `crm_activity_meta_list` | `GET /activities/crm/metas` | read | — | json_pointer |
| `crm_activities` | `crm_activity_search` | `POST /activities/crm/search` | read | cursor_param | json_pointer |
| `currencies` | `currency_list` | `GET /currencies` | read | cursor_param | json_pointer |
| `custom_activities` | `custom_activity_create` | `POST /custom-activities` | write | — | json_pointer |
| `custom_activities` | `custom_activity_delete` | `DELETE /custom-activities/{id}` | write | — | json_pointer |
| `custom_activities` | `custom_activity_get` | `GET /custom-activities/{id}` | read | — | json_pointer |
| `custom_activities` | `custom_activity_list` | `GET /custom-activities` | read | cursor_param | json_pointer |
| `custom_activities` | `custom_activity_search` | `POST /custom-activities/search` | read | cursor_param | json_pointer |
| `custom_activities` | `custom_activity_type_create` | `POST /custom-activity-types` | write | — | json_pointer |
| `custom_activities` | `custom_activity_type_get` | `GET /custom-activity-types/{id}` | read | — | json_pointer |
| `custom_activities` | `custom_activity_type_list` | `GET /custom-activity-types` | read | cursor_param | json_pointer |
| `custom_activities` | `custom_activity_type_update` | `PUT /custom-activity-types/{id}` | write | — | json_pointer |
| `custom_activities` | `custom_activity_update` | `PUT /custom-activities/{id}` | write | — | json_pointer |
| `custom_fields` | `custom_field_get` | `GET /custom-fields/{id}` | read | — | json_pointer |
| `custom_fields` | `custom_field_list` | `GET /custom-fields` | read | cursor_param | json_pointer |
| `custom_fields` | `custom_field_search` | `POST /custom-fields/search` | read | cursor_param | json_pointer |
| `deliveries` | `delivery_get` | `GET /deliveries/{id}` | read | — | json_pointer |
| `deliveries` | `delivery_list` | `GET /deliveries` | read | cursor_param | json_pointer |
| `deliveries` | `delivery_search` | `POST /deliveries/search` | read | cursor_param | json_pointer |
| `deliveries` | `delivery_share_update` | `PUT /deliveries/{id}/share` | write | — | json_pointer |
| `deposit_invoices` | `deposit_invoice_compute` | `POST /deposit-invoices/compute` | read | — | json_pointer |
| `deposit_invoices` | `deposit_invoice_create` | `POST /deposit-invoices` | write | — | json_pointer |
| `deposit_invoices` | `deposit_invoice_credit_note_list` | `GET /deposit-invoices/{id}/credit-notes` | read | — | json_pointer |
| `deposit_invoices` | `deposit_invoice_custom_field_list` | `GET /deposit-invoices/{id}/custom-fields` | read | cursor_param | json_pointer |
| `deposit_invoices` | `deposit_invoice_custom_field_update` | `PUT /deposit-invoices/{id}/custom-fields` | write | — | json_pointer |
| `deposit_invoices` | `deposit_invoice_file_list` | `GET /deposit-invoices/{documentId}/files` | read | — | json_pointer |
| `deposit_invoices` | `deposit_invoice_get` | `GET /deposit-invoices/{id}` | read | — | json_pointer |
| `deposit_invoices` | `deposit_invoice_list` | `GET /deposit-invoices` | read | cursor_param | json_pointer |
| `deposit_invoices` | `deposit_invoice_payment_delete` | `DELETE /deposit-invoices/{documentId}/payments/{paymentId}` | write | — | json_pointer |
| `deposit_invoices` | `deposit_invoice_payment_link` | `POST /deposit-invoices/{documentId}/payments/{paymentId}` | write | — | json_pointer |
| `deposit_invoices` | `deposit_invoice_payment_list` | `GET /deposit-invoices/{id}/payments` | read | — | json_pointer |
| `deposit_invoices` | `deposit_invoice_prepare` | `POST /deposit-invoices/prepare` | write | — | json_pointer |
| `deposit_invoices` | `deposit_invoice_quick_create` | `POST /deposit-invoices/quick-create` | write | — | json_pointer |
| `deposit_invoices` | `deposit_invoice_search` | `POST /deposit-invoices/search` | read | cursor_param | json_pointer |
| `deposit_invoices` | `deposit_invoice_share_update` | `PUT /deposit-invoices/{id}/share` | write | — | json_pointer |
| `deposit_invoices` | `deposit_invoice_smart_tag_link` | `POST /deposit-invoices/{id}/smart-tags` | write | — | json_pointer |
| `deposit_invoices` | `deposit_invoice_smart_tag_list` | `GET /deposit-invoices/{id}/smart-tags` | read | — | json_pointer |
| `deposit_invoices` | `deposit_invoice_update` | `PUT /deposit-invoices/{id}` | write | — | json_pointer |
| `deposit_invoices` | `deposit_invoice_validate` | `POST /deposit-invoices/{id}/validate` | write | — | json_pointer |
| `discount_including_taxes` | `discount_incl_tax_create` | `POST /discount-incl-taxes` | write | — | json_pointer |
| `discount_including_taxes` | `discount_incl_tax_delete` | `DELETE /discount-incl-taxes/{id}` | write | — | json_pointer |
| `discount_including_taxes` | `discount_incl_tax_get` | `GET /discount-incl-taxes/{id}` | read | — | json_pointer |
| `discount_including_taxes` | `discount_incl_tax_list` | `GET /discount-incl-taxes` | read | — | json_pointer |
| `discount_including_taxes` | `discount_incl_tax_update` | `PUT /discount-incl-taxes/{id}` | write | — | json_pointer |
| `document_layouts` | `document_layout_list` | `GET /document-layouts` | read | cursor_param | json_pointer |
| `document_models` | `document_model_convert` | `POST /documents/models/{id}/convert` | write | — | json_pointer |
| `document_models` | `document_model_create` | `POST /documents/models` | write | — | json_pointer |
| `document_models` | `document_model_delete` | `DELETE /documents/models/{id}` | write | — | json_pointer |
| `document_models` | `document_model_get` | `GET /documents/models/{id}` | read | — | json_pointer |
| `document_models` | `document_model_list` | `GET /documents/models` | read | — | json_pointer |
| `document_models` | `document_model_search` | `POST /documents/models/search` | read | cursor_param | json_pointer |
| `document_models` | `document_model_share_update` | `PUT /documents/models/{id}/share` | write | — | json_pointer |
| `document_models` | `document_model_tag_list` | `GET /documents/models/tags` | read | — | json_pointer |
| `document_models` | `document_model_update` | `PUT /documents/models/{id}` | write | — | json_pointer |
| `emails` | `email_authenticate_get` | `GET /email/authenticate` | read | — | json_pointer |
| `emails` | `email_domain_validate` | `POST /email/domain/validate` | write | — | json_pointer |
| `emails` | `email_get` | `GET /emails/{id}` | read | — | json_pointer |
| `emails` | `email_send` | `POST /email/send` | write | — | json_pointer |
| `emails` | `email_system_template_render` | `POST /email/system-templates/{context}` | read | — | json_pointer |
| `emails` | `email_template_get` | `GET /email/templates/{id}` | read | — | json_pointer |
| `emails` | `email_template_list` | `GET /email/templates` | read | — | json_pointer |
| `emails` | `email_template_render` | `POST /email/templates/{id}` | read | — | json_pointer |
| `emails` | `email_template_tag_list` | `GET /email/templates/tags` | read | — | json_pointer |
| `emails` | `email_thread_get` | `GET /emails/threads/{id}` | read | — | json_pointer |
| `emails` | `setting_email_get` | `GET /settings/email` | read | — | json_pointer |
| `emails` | `setting_email_tag_list` | `GET /settings/email/tags` | read | — | json_pointer |
| `emails` | `setting_email_update` | `PUT /settings/email` | write | — | json_pointer |
| `estimates` | `estimate_compute` | `POST /estimates/compute` | read | — | json_pointer |
| `estimates` | `estimate_create` | `POST /estimates` | write | — | json_pointer |
| `estimates` | `estimate_custom_field_list` | `GET /estimates/{id}/custom-fields` | read | cursor_param | json_pointer |
| `estimates` | `estimate_custom_field_update` | `PUT /estimates/{id}/custom-fields` | write | — | json_pointer |
| `estimates` | `estimate_discount_incl_tax_delete` | `DELETE /estimates/{estimateId}/discount-incl-taxes/{discountId}` | write | — | json_pointer |
| `estimates` | `estimate_discount_incl_tax_link` | `POST /estimates/{estimateId}/discount-incl-taxes/{discountId}` | write | — | json_pointer |
| `estimates` | `estimate_esign_create` | `POST /estimates/{id}/esign` | write | — | json_pointer |
| `estimates` | `estimate_esign_delete` | `DELETE /estimates/{id}/esign` | write | — | json_pointer |
| `estimates` | `estimate_esign_get` | `GET /estimates/{id}/esign` | read | — | json_pointer |
| `estimates` | `estimate_export` | `POST /estimates/export` | write | — | json_pointer |
| `estimates` | `estimate_favourite_filter_list` | `GET /estimates/favourite-filters` | read | cursor_param | json_pointer |
| `estimates` | `estimate_file_list` | `GET /estimates/{documentId}/files` | read | — | json_pointer |
| `estimates` | `estimate_get` | `GET /estimates/{id}` | read | — | json_pointer |
| `estimates` | `estimate_list` | `GET /estimates` | read | cursor_param | json_pointer |
| `estimates` | `estimate_payment_delete` | `DELETE /estimates/{documentId}/payments/{paymentId}` | write | — | json_pointer |
| `estimates` | `estimate_payment_link` | `POST /estimates/{documentId}/payments/{paymentId}` | write | — | json_pointer |
| `estimates` | `estimate_payment_list` | `GET /estimates/{id}/payments` | read | — | json_pointer |
| `estimates` | `estimate_search` | `POST /estimates/search` | read | cursor_param | json_pointer |
| `estimates` | `estimate_share_update` | `PUT /estimates/{id}/share` | write | — | json_pointer |
| `estimates` | `estimate_smart_tag_link` | `POST /estimates/{id}/smart-tags` | write | — | json_pointer |
| `estimates` | `estimate_smart_tag_list` | `GET /estimates/{id}/smart-tags` | read | — | json_pointer |
| `estimates` | `estimate_status_update` | `PUT /estimates/{id}/status` | write | — | json_pointer |
| `estimates` | `estimate_update` | `PUT /estimates/{id}` | write | — | json_pointer |
| `files` | `directory_create` | `POST /directories` | write | — | json_pointer |
| `files` | `directory_delete` | `DELETE /directories/{id}` | write | — | json_pointer |
| `files` | `directory_file_list` | `GET /directories/{id}/files` | read | cursor_param | json_pointer |
| `files` | `directory_get` | `GET /directories/{id}` | read | — | json_pointer |
| `files` | `directory_update` | `PUT /directories/{id}` | write | — | json_pointer |
| `files` | `file_delete` | `DELETE /files/{id}` | write | — | json_pointer |
| `files` | `file_get` | `GET /files/{id}` | read | — | json_pointer |
| `files` | `file_update` | `PATCH /files/{id}` | write | — | json_pointer |
| `fiscal_year` | `fiscal_year_list` | `GET /fiscal-years` | read | cursor_param | json_pointer |
| `individuals` | `individual_address_create` | `POST /individuals/{individualId}/addresses` | write | — | json_pointer |
| `individuals` | `individual_address_delete` | `DELETE /individuals/{individualId}/addresses/{id}` | write | — | json_pointer |
| `individuals` | `individual_address_get` | `GET /individuals/{individualId}/addresses/{id}` | read | — | json_pointer |
| `individuals` | `individual_address_list` | `GET /individuals/{individualId}/addresses` | read | — | json_pointer |
| `individuals` | `individual_address_update` | `PUT /individuals/{individualId}/addresses/{id}` | write | — | json_pointer |
| `individuals` | `individual_contact_list` | `GET /individuals/{id}/contacts` | read | cursor_param | json_pointer |
| `individuals` | `individual_convert` | `POST /individuals/{id}/convert` | write | — | json_pointer |
| `individuals` | `individual_create` | `POST /individuals` | write | — | json_pointer |
| `individuals` | `individual_custom_field_list` | `GET /individuals/{id}/custom-fields` | read | cursor_param | json_pointer |
| `individuals` | `individual_custom_field_update` | `PUT /individuals/{id}/custom-fields` | write | — | json_pointer |
| `individuals` | `individual_delete` | `DELETE /individuals/{id}` | write | — | json_pointer |
| `individuals` | `individual_favourite_filter_list` | `GET /individuals/favourite-filters` | read | cursor_param | json_pointer |
| `individuals` | `individual_file_list` | `GET /individuals/{individualId}/files` | read | — | json_pointer |
| `individuals` | `individual_get` | `GET /individuals/{id}` | read | — | json_pointer |
| `individuals` | `individual_list` | `GET /individuals` | read | cursor_param | json_pointer |
| `individuals` | `individual_payment_create` | `POST /individuals/{id}/payments` | write | — | json_pointer |
| `individuals` | `individual_search` | `POST /individuals/search` | read | cursor_param | json_pointer |
| `individuals` | `individual_share_update` | `PUT /individuals/{id}/share` | write | — | json_pointer |
| `individuals` | `individual_smart_tag_link` | `POST /individuals/{id}/smart-tags` | write | — | json_pointer |
| `individuals` | `individual_smart_tag_list` | `GET /individuals/{id}/smart-tags` | read | — | json_pointer |
| `individuals` | `individual_update` | `PUT /individuals/{id}` | write | — | json_pointer |
| `invoices` | `invoice_compute` | `POST /invoices/compute` | read | — | json_pointer |
| `invoices` | `invoice_create` | `POST /invoices` | write | — | json_pointer |
| `invoices` | `invoice_credit_note_delete` | `DELETE /invoices/{invoiceId}/credit-notes/{creditNoteId}` | write | — | json_pointer |
| `invoices` | `invoice_credit_note_link` | `POST /invoices/{invoiceId}/credit-notes/{creditNoteId}` | write | — | json_pointer |
| `invoices` | `invoice_credit_note_list` | `GET /invoices/{id}/credit-notes` | read | cursor_param | json_pointer |
| `invoices` | `invoice_custom_field_list` | `GET /invoices/{id}/custom-fields` | read | cursor_param | json_pointer |
| `invoices` | `invoice_custom_field_update` | `PUT /invoices/{id}/custom-fields` | write | — | json_pointer |
| `invoices` | `invoice_discount_incl_tax_delete` | `DELETE /invoices/{invoiceId}/discount-incl-taxes/{discountId}` | write | — | json_pointer |
| `invoices` | `invoice_discount_incl_tax_link` | `POST /invoices/{invoiceId}/discount-incl-taxes/{discountId}` | write | — | json_pointer |
| `invoices` | `invoice_export` | `POST /invoices/export` | write | — | json_pointer |
| `invoices` | `invoice_favourite_filter_list` | `GET /invoices/favourite-filters` | read | cursor_param | json_pointer |
| `invoices` | `invoice_file_list` | `GET /invoices/{documentId}/files` | read | — | json_pointer |
| `invoices` | `invoice_get` | `GET /invoices/{id}` | read | — | json_pointer |
| `invoices` | `invoice_list` | `GET /invoices` | read | cursor_param | json_pointer |
| `invoices` | `invoice_payment_delete` | `DELETE /invoices/{documentId}/payments/{paymentId}` | write | — | json_pointer |
| `invoices` | `invoice_payment_link` | `POST /invoices/{documentId}/payments/{paymentId}` | write | — | json_pointer |
| `invoices` | `invoice_payment_list` | `GET /invoices/{id}/payments` | read | — | json_pointer |
| `invoices` | `invoice_search` | `POST /invoices/search` | read | cursor_param | json_pointer |
| `invoices` | `invoice_share_update` | `PUT /invoices/{id}/share` | write | — | json_pointer |
| `invoices` | `invoice_smart_tag_link` | `POST /invoices/{id}/smart-tags` | write | — | json_pointer |
| `invoices` | `invoice_smart_tag_list` | `GET /invoices/{id}/smart-tags` | read | — | json_pointer |
| `invoices` | `invoice_update` | `PUT /invoices/{id}` | write | — | json_pointer |
| `invoices` | `invoice_validate` | `POST /invoices/{id}/validate` | write | — | json_pointer |
| `items` | `item_barcode_search` | `POST /items/barcodes/search` | read | cursor_param | json_pointer |
| `items` | `item_create` | `POST /items` | write | — | json_pointer |
| `items` | `item_custom_field_list` | `GET /items/{id}/custom-fields` | read | cursor_param | json_pointer |
| `items` | `item_custom_field_update` | `PUT /items/{id}/custom-fields` | write | — | json_pointer |
| `items` | `item_declination_list` | `GET /items/{id}/declinations` | read | — | json_pointer |
| `items` | `item_declination_price_exception_create` | `POST /items/{id}/declinations/{declinationId}/price-exceptions` | write | — | json_pointer |
| `items` | `item_declination_price_exception_delete` | `DELETE /items/{id}/declinations/{declinationId}/price-exceptions/{exceptionId}` | write | — | json_pointer |
| `items` | `item_declination_price_exception_list` | `GET /items/{id}/declinations/{declinationId}/price-exceptions` | read | cursor_param | json_pointer |
| `items` | `item_declination_price_exception_search` | `POST /items/{id}/declinations/{declinationId}/price-exceptions/search` | read | cursor_param | json_pointer |
| `items` | `item_declination_price_exception_update` | `PUT /items/{id}/declinations/{declinationId}/price-exceptions/{exceptionId}` | write | — | json_pointer |
| `items` | `item_declination_price_list` | `GET /items/{id}/declinations/{declinationId}/prices` | read | cursor_param | json_pointer |
| `items` | `item_declination_search` | `POST /items/{id}/declinations` | read | — | json_pointer |
| `items` | `item_delete` | `DELETE /items/{id}` | write | — | json_pointer |
| `items` | `item_favourite_filter_list` | `GET /items/favourite-filters` | read | cursor_param | json_pointer |
| `items` | `item_get` | `GET /items/{id}` | read | — | json_pointer |
| `items` | `item_list` | `GET /items` | read | cursor_param | json_pointer |
| `items` | `item_price_exception_create` | `POST /items/{id}/price-exceptions` | write | — | json_pointer |
| `items` | `item_price_exception_delete` | `DELETE /items/{id}/price-exceptions/{exceptionId}` | write | — | json_pointer |
| `items` | `item_price_exception_list` | `GET /items/{id}/price-exceptions` | read | cursor_param | json_pointer |
| `items` | `item_price_exception_search` | `POST /items/{id}/price-exceptions/search` | read | cursor_param | json_pointer |
| `items` | `item_price_exception_update` | `PUT /items/{id}/price-exceptions/{exceptionId}` | write | — | json_pointer |
| `items` | `item_price_list` | `GET /items/{id}/prices` | read | cursor_param | json_pointer |
| `items` | `item_price_update` | `PUT /items/{id}/prices` | write | — | json_pointer |
| `items` | `item_search` | `POST /items/search` | read | cursor_param | json_pointer |
| `items` | `item_update` | `PUT /items/{id}` | write | — | json_pointer |
| `language` | `language_list` | `GET /languages` | read | — | json_pointer |
| `listings` | `listing_export_export` | `POST /listings/exports/export` | write | — | json_pointer |
| `listings` | `listing_export_get` | `GET /listings/exports/{id}` | read | — | json_pointer |
| `listings` | `listing_export_list` | `GET /listings/exports` | read | cursor_param | json_pointer |
| `listings` | `listing_export_reschedule` | `POST /listings/exports/{id}/reschedule` | write | — | json_pointer |
| `listings` | `listing_export_search` | `POST /listings/exports/search` | read | cursor_param | json_pointer |
| `listings` | `listing_export_update` | `PUT /listings/exports/{id}` | write | — | json_pointer |
| `listings` | `search` | `GET /search` | read | — | json_pointer |
| `notifications` | `notification_delete` | `DELETE /notifications/{id}` | write | — | json_pointer |
| `notifications` | `notification_list` | `GET /notifications` | read | — | json_pointer |
| `notifications` | `notification_mark_all_as_read` | `PATCH /notifications/mark-all-as-read` | write | — | json_pointer |
| `notifications` | `notification_mark_as_read` | `PATCH /notifications/{id}/mark-as-read` | write | — | json_pointer |
| `notifications` | `notification_search` | `POST /notifications/search` | read | cursor_param | json_pointer |
| `notifications` | `notification_setting_list` | `GET /notifications/settings` | read | — | json_pointer |
| `notifications` | `notification_setting_update` | `PUT /notifications/settings` | write | — | json_pointer |
| `opportunities` | `opportunity_category_get` | `GET /opportunities/categories/{id}` | read | — | json_pointer |
| `opportunities` | `opportunity_category_list` | `GET /opportunities/categories` | read | — | json_pointer |
| `opportunities` | `opportunity_category_source_list` | `GET /opportunities/categories/{sourceCategoryId}/sources` | read | cursor_param | json_pointer |
| `opportunities` | `opportunity_create` | `POST /opportunities` | write | — | json_pointer |
| `opportunities` | `opportunity_custom_field_list` | `GET /opportunities/{id}/custom-fields` | read | cursor_param | json_pointer |
| `opportunities` | `opportunity_custom_field_update` | `PUT /opportunities/{id}/custom-fields` | write | — | json_pointer |
| `opportunities` | `opportunity_delete` | `DELETE /opportunities/{id}` | write | — | json_pointer |
| `opportunities` | `opportunity_export` | `POST /opportunities/export` | write | — | json_pointer |
| `opportunities` | `opportunity_favourite_filter_list` | `GET /opportunities/favourite-filters` | read | cursor_param | json_pointer |
| `opportunities` | `opportunity_file_list` | `GET /opportunities/{opportunityId}/files` | read | — | json_pointer |
| `opportunities` | `opportunity_get` | `GET /opportunities/{id}` | read | — | json_pointer |
| `opportunities` | `opportunity_list` | `GET /opportunities` | read | cursor_param | json_pointer |
| `opportunities` | `opportunity_patch` | `PATCH /opportunities/{id}` | write | — | json_pointer |
| `opportunities` | `opportunity_pipeline_list` | `GET /opportunities/pipelines` | read | cursor_param | json_pointer |
| `opportunities` | `opportunity_pipeline_search` | `POST /opportunities/pipelines/search` | read | cursor_param | json_pointer |
| `opportunities` | `opportunity_pipeline_step_list` | `GET /opportunities/pipelines/{pipelineId}/steps` | read | cursor_param | json_pointer |
| `opportunities` | `opportunity_pipeline_step_search` | `POST /opportunities/pipelines/{pipelineId}/steps/search` | read | cursor_param | json_pointer |
| `opportunities` | `opportunity_search` | `POST /opportunities/search` | read | cursor_param | json_pointer |
| `opportunities` | `opportunity_share_update` | `PUT /opportunities/{id}/share` | write | — | json_pointer |
| `opportunities` | `opportunity_smart_tag_link` | `POST /opportunities/{id}/smart-tags` | write | — | json_pointer |
| `opportunities` | `opportunity_smart_tag_list` | `GET /opportunities/{id}/smart-tags` | read | — | json_pointer |
| `opportunities` | `opportunity_source_list` | `GET /opportunities/sources` | read | cursor_param | json_pointer |
| `opportunities` | `opportunity_source_search` | `POST /opportunities/sources/search` | read | cursor_param | json_pointer |
| `opportunities` | `opportunity_step_rank_update` | `PATCH /opportunities/{id}/step-rank` | write | — | json_pointer |
| `opportunities` | `opportunity_step_search` | `POST /opportunities/steps/search` | read | cursor_param | json_pointer |
| `opportunities` | `opportunity_update` | `PUT /opportunities/{id}` | write | — | json_pointer |
| `orders` | `order_compute` | `POST /orders/compute` | read | — | json_pointer |
| `orders` | `order_create` | `POST /orders` | write | — | json_pointer |
| `orders` | `order_custom_field_list` | `GET /orders/{id}/custom-fields` | read | cursor_param | json_pointer |
| `orders` | `order_custom_field_update` | `PUT /orders/{id}/custom-fields` | write | — | json_pointer |
| `orders` | `order_discount_incl_tax_delete` | `DELETE /orders/{orderId}/discount-incl-taxes/{discountId}` | write | — | json_pointer |
| `orders` | `order_discount_incl_tax_link` | `POST /orders/{orderId}/discount-incl-taxes/{discountId}` | write | — | json_pointer |
| `orders` | `order_esign_create` | `POST /orders/{id}/esign` | write | — | json_pointer |
| `orders` | `order_esign_delete` | `DELETE /orders/{id}/esign` | write | — | json_pointer |
| `orders` | `order_esign_get` | `GET /orders/{id}/esign` | read | — | json_pointer |
| `orders` | `order_favourite_filter_list` | `GET /orders/favourite-filters` | read | cursor_param | json_pointer |
| `orders` | `order_file_list` | `GET /orders/{documentId}/files` | read | — | json_pointer |
| `orders` | `order_get` | `GET /orders/{id}` | read | — | json_pointer |
| `orders` | `order_list` | `GET /orders` | read | cursor_param | json_pointer |
| `orders` | `order_payment_delete` | `DELETE /orders/{documentId}/payments/{paymentId}` | write | — | json_pointer |
| `orders` | `order_payment_link` | `POST /orders/{documentId}/payments/{paymentId}` | write | — | json_pointer |
| `orders` | `order_payment_list` | `GET /orders/{id}/payments` | read | — | json_pointer |
| `orders` | `order_search` | `POST /orders/search` | read | cursor_param | json_pointer |
| `orders` | `order_share_update` | `PUT /orders/{id}/share` | write | — | json_pointer |
| `orders` | `order_smart_tag_link` | `POST /orders/{id}/smart-tags` | write | — | json_pointer |
| `orders` | `order_smart_tag_list` | `GET /orders/{id}/smart-tags` | read | — | json_pointer |
| `orders` | `order_update` | `PUT /orders/{id}` | write | — | json_pointer |
| `payment_terms` | `payment_term_list` | `GET /payment-terms` | read | cursor_param | json_pointer |
| `payments` | `gocardless_direct_debit_timeline_get` | `GET /gocardless/directdebit/{id}/timeline` | read | — | json_pointer |
| `payments` | `mandate_list` | `GET /mandates` | read | — | json_pointer |
| `payments` | `mandate_search` | `POST /mandates/search` | read | cursor_param | json_pointer |
| `payments` | `payment_delete` | `DELETE /payments/{id}` | write | — | json_pointer |
| `payments` | `payment_get` | `GET /payments/{id}` | read | — | json_pointer |
| `payments` | `payment_list` | `GET /payments` | read | cursor_param | json_pointer |
| `payments` | `payment_method_get` | `GET /payments/methods/{id}` | read | — | json_pointer |
| `payments` | `payment_method_list` | `GET /payments/methods` | read | cursor_param | json_pointer |
| `payments` | `payment_method_search` | `POST /payments/methods/search` | read | cursor_param | json_pointer |
| `payments` | `payment_search` | `POST /payments/search` | read | cursor_param | json_pointer |
| `phone_calls` | `phone_call_create` | `POST /phone-calls` | write | — | json_pointer |
| `phone_calls` | `phone_call_delete` | `DELETE /phone-calls/{id}` | write | — | json_pointer |
| `phone_calls` | `phone_call_get` | `GET /phone-calls/{id}` | read | — | json_pointer |
| `phone_calls` | `phone_call_list` | `GET /phone-calls` | read | cursor_param | json_pointer |
| `phone_calls` | `phone_call_search` | `POST /phone-calls/search` | read | cursor_param | json_pointer |
| `phone_calls` | `phone_call_update` | `PUT /phone-calls/{id}` | write | — | json_pointer |
| `proforma_invoices` | `proforma_invoice_custom_field_list` | `GET /proforma-invoices/{id}/custom-fields` | read | cursor_param | json_pointer |
| `proforma_invoices` | `proforma_invoice_share_update` | `PUT /proforma-invoices/{id}/share` | write | — | json_pointer |
| `progress_invoices` | `progress_invoice_compute` | `POST /progress-invoices/compute` | read | — | json_pointer |
| `progress_invoices` | `progress_invoice_create` | `POST /progress-invoices` | write | — | json_pointer |
| `progress_invoices` | `progress_invoice_share_update` | `PUT /progress-invoices/{id}/share` | write | — | json_pointer |
| `progress_invoices` | `progress_invoice_update` | `PUT /progress-invoices/{id}` | write | — | json_pointer |
| `proposals` | `proposal_document_esign_create` | `POST /proposals/documents/{id}/esign` | write | — | json_pointer |
| `proposals` | `proposal_document_esign_delete` | `DELETE /proposals/documents/{id}/esign` | write | — | json_pointer |
| `proposals` | `proposal_document_esign_get` | `GET /proposals/documents/{id}/esign` | read | — | json_pointer |
| `proposals` | `proposal_document_get` | `GET /proposals/documents/{id}` | read | — | json_pointer |
| `proposals` | `proposal_model_generate_document` | `POST /proposals/models/{id}/generate-document` | write | — | json_pointer |
| `proposals` | `proposal_model_get` | `GET /proposals/models/{id}` | read | — | json_pointer |
| `proposals` | `proposal_model_list` | `GET /proposals/models` | read | cursor_param | json_pointer |
| `proposals` | `proposal_model_search` | `POST /proposals/models/search` | read | cursor_param | json_pointer |
| `purchases_incoming_documents` | `ocr_purchase_invoice_list` | `GET /ocr/pur-invoice` | read | cursor_param | json_pointer |
| `purchases_incoming_documents` | `ocr_purchase_invoice_meta_list` | `GET /ocr/pur-invoice/metas` | read | — | json_pointer |
| `purchases_incoming_documents` | `ocr_purchase_invoice_search` | `POST /ocr/pur-invoice/search` | read | cursor_param | json_pointer |
| `quotas` | `quota_list` | `GET /quotas` | read | — | json_pointer |
| `rate_categories` | `rate_category_create` | `POST /rate-categories` | write | — | json_pointer |
| `rate_categories` | `rate_category_delete` | `DELETE /rate-categories/{id}` | write | — | json_pointer |
| `rate_categories` | `rate_category_get` | `GET /rate-categories/{id}` | read | — | json_pointer |
| `rate_categories` | `rate_category_list` | `GET /rate-categories` | read | cursor_param | json_pointer |
| `rate_categories` | `rate_category_update` | `PUT /rate-categories/{id}` | write | — | json_pointer |
| `smart_tags` | `smart_tag_autocomplete` | `GET /smart-tags/{linkedtype}/autocomplete` | read | — | json_pointer |
| `smart_tags` | `smart_tag_delete` | `DELETE /smart-tags/{id}` | write | — | json_pointer |
| `staffs` | `group_list` | `GET /groups` | read | cursor_param | json_pointer |
| `staffs` | `profile_list` | `GET /profiles` | read | cursor_param | json_pointer |
| `staffs` | `staff_create` | `POST /staffs` | write | — | json_pointer |
| `staffs` | `staff_get` | `GET /staffs/{id}` | read | — | json_pointer |
| `staffs` | `staff_license_delete` | `DELETE /staffs/{id}/licenses` | write | — | json_pointer |
| `staffs` | `staff_license_update` | `PUT /staffs/{id}/licenses` | write | — | json_pointer |
| `staffs` | `staff_list` | `GET /staffs` | read | cursor_param | json_pointer |
| `staffs` | `staff_search` | `POST /staffs/search` | read | cursor_param | json_pointer |
| `staffs` | `staff_update` | `PUT /staffs/{id}` | write | — | json_pointer |
| `staffs` | `team_list` | `GET /teams` | read | cursor_param | json_pointer |
| `subscriptions` | `subscription_create` | `POST /subscriptions` | write | — | json_pointer |
| `subscriptions` | `subscription_delete` | `DELETE /subscriptions/{id}` | write | — | json_pointer |
| `subscriptions` | `subscription_get` | `GET /subscriptions/{id}` | read | — | json_pointer |
| `subscriptions` | `subscription_list` | `GET /subscriptions` | read | — | json_pointer |
| `subscriptions` | `subscription_payment_installment_add` | `PATCH /subscriptions/{id}/payment-installments` | write | — | json_pointer |
| `subscriptions` | `subscription_payment_installment_delete` | `DELETE /subscriptions/payment-installments/{paymentInstallmentId}` | write | — | json_pointer |
| `subscriptions` | `subscription_payment_installment_list` | `GET /subscriptions/payment-installments` | read | cursor_param | json_pointer |
| `subscriptions` | `subscription_payment_installment_search` | `POST /subscriptions/payment-installments/search` | read | cursor_param | json_pointer |
| `subscriptions` | `subscription_payment_installment_update` | `PUT /subscriptions/payment-installments/{paymentInstallmentId}` | write | — | json_pointer |
| `subscriptions` | `subscription_search` | `POST /subscriptions/search` | read | cursor_param | json_pointer |
| `subscriptions` | `subscription_update` | `PUT /subscriptions/{id}` | write | — | json_pointer |
| `tasks` | `task_create` | `POST /tasks` | write | — | json_pointer |
| `tasks` | `task_delete` | `DELETE /tasks/{id}` | write | — | json_pointer |
| `tasks` | `task_get` | `GET /tasks/{id}` | read | — | json_pointer |
| `tasks` | `task_label_list` | `GET /tasks/labels` | read | cursor_param | json_pointer |
| `tasks` | `task_list` | `GET /tasks` | read | cursor_param | json_pointer |
| `tasks` | `task_search` | `POST /tasks/search` | read | cursor_param | json_pointer |
| `tasks` | `task_update` | `PUT /tasks/{id}` | write | — | json_pointer |
| `taxes` | `tax_accounting_code_get` | `GET /taxes/{id}/accounting-codes` | read | — | json_pointer |
| `taxes` | `tax_accounting_code_list` | `GET /taxes/accounting-codes` | read | cursor_param | json_pointer |
| `taxes` | `tax_accounting_code_update` | `PUT /taxes/{id}/accounting-codes` | write | — | json_pointer |
| `taxes` | `tax_create` | `POST /taxes` | write | — | json_pointer |
| `taxes` | `tax_delete` | `DELETE /taxes/{id}` | write | — | json_pointer |
| `taxes` | `tax_get` | `GET /taxes/{id}` | read | — | json_pointer |
| `taxes` | `tax_list` | `GET /taxes` | read | cursor_param | json_pointer |
| `taxes` | `tax_search` | `POST /taxes/search` | read | cursor_param | json_pointer |
| `taxes` | `tax_update` | `PUT /taxes/{id}` | write | — | json_pointer |
| `units` | `unit_list` | `GET /units` | read | cursor_param | json_pointer |
| `webhooks` | `webhook_create` | `POST /webhooks` | write | — | json_pointer |
| `webhooks` | `webhook_delete` | `DELETE /webhooks/{id}` | write | — | json_pointer |
| `webhooks` | `webhook_event_list` | `GET /webhooks/events` | read | — | json_pointer |
| `webhooks` | `webhook_get` | `GET /webhooks/{id}` | read | — | json_pointer |
| `webhooks` | `webhook_list` | `GET /webhooks` | read | cursor_param | json_pointer |
| `webhooks` | `webhook_search` | `POST /webhooks/search` | read | cursor_param | json_pointer |
| `webhooks` | `webhook_update` | `PUT /webhooks/{id}` | write | — | json_pointer |

Écrites à la main et gardées : `staff_whoami`.

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `DELETE /credit-notes/{creditNoteId}/primes/{primeId}` | dépréciée par la spécification | automatique |
| `DELETE /estimates/{estimateId}/primes/{primeId}` | dépréciée par la spécification | automatique |
| `DELETE /invoices/{invoiceId}/primes/{primeId}` | dépréciée par la spécification | automatique |
| `DELETE /orders/{orderId}/primes/{primeId}` | dépréciée par la spécification | automatique |
| `GET /primes` | dépréciée par la spécification | automatique |
| `POST /batch` | corps text/plain : fonction propre ou encodeur à écrire à la main | automatique |
| `POST /companies/{companyId}/files` | corps multipart/form-data : fonction propre ou encodeur à écrire à la main | automatique |
| `POST /contacts/{contactId}/files` | corps multipart/form-data : fonction propre ou encodeur à écrire à la main | automatique |
| `POST /credit-notes/{creditNoteId}/primes/{primeId}` | dépréciée par la spécification | automatique |
| `POST /credit-notes/{documentId}/files` | corps multipart/form-data : fonction propre ou encodeur à écrire à la main | automatique |
| `POST /deposit-invoices/{documentId}/files` | corps multipart/form-data : fonction propre ou encodeur à écrire à la main | automatique |
| `POST /directories/{id}/files` | corps multipart/form-data : fonction propre ou encodeur à écrire à la main | automatique |
| `POST /email/attachment` | corps multipart/form-data : fonction propre ou encodeur à écrire à la main | automatique |
| `POST /estimates/{documentId}/files` | corps multipart/form-data : fonction propre ou encodeur à écrire à la main | automatique |
| `POST /estimates/{estimateId}/primes/{primeId}` | dépréciée par la spécification | automatique |
| `POST /individuals/{individualId}/files` | corps multipart/form-data : fonction propre ou encodeur à écrire à la main | automatique |
| `POST /invoices/{documentId}/files` | corps multipart/form-data : fonction propre ou encodeur à écrire à la main | automatique |
| `POST /invoices/{invoiceId}/primes/{primeId}` | dépréciée par la spécification | automatique |
| `POST /opportunities/{opportunityId}/files` | corps multipart/form-data : fonction propre ou encodeur à écrire à la main | automatique |
| `POST /orders/{documentId}/files` | corps multipart/form-data : fonction propre ou encodeur à écrire à la main | automatique |
| `POST /orders/{orderId}/primes/{primeId}` | dépréciée par la spécification | automatique |

## Écarts depuis la génération précédente

Version `0.1.0` (spécification `2.342.0`) : ajouts ou modifications compatibles.
* Modifiées : `comment_create`, `company_convert`, `company_smart_tag_link`, `contact_create`, `contact_custom_field_update`, `contact_smart_tag_link`, `contact_update`, `credit_note_compute`, `credit_note_create`, `credit_note_custom_field_update`, `credit_note_get`, `credit_note_invoice_link`, `credit_note_list`, `credit_note_search`, `credit_note_smart_tag_link`, `credit_note_update`, `delivery_get`, `delivery_list`, `delivery_search`, `deposit_invoice_compute`, `deposit_invoice_create`, `deposit_invoice_custom_field_update`, `deposit_invoice_get`, `deposit_invoice_list`, `deposit_invoice_prepare`, `deposit_invoice_quick_create`, `deposit_invoice_search`, `deposit_invoice_smart_tag_link`, `deposit_invoice_update`, `document_model_create`, `document_model_update`, `email_send`, `estimate_compute`, `estimate_create`, `estimate_custom_field_update`, `estimate_export`, `estimate_get`, `estimate_list`, `estimate_search`, `estimate_smart_tag_link`, `estimate_status_update`, `estimate_update`, `individual_convert`, `individual_custom_field_update`, `individual_list`, `individual_smart_tag_link`, `invoice_compute`, `invoice_create`, `invoice_custom_field_update`, `invoice_export`, `invoice_get`, `invoice_list`, `invoice_search`, `invoice_smart_tag_link`, `invoice_update`, `item_custom_field_update`, `item_declination_price_exception_search`, `item_list`, `opportunity_create`, `opportunity_custom_field_update`, `opportunity_export`, `opportunity_get`, `opportunity_list`, `opportunity_patch`, `opportunity_search`, `opportunity_smart_tag_link`, `opportunity_update`, `order_compute`, `order_create`, `order_custom_field_update`, `order_esign_create`, `order_get`, `order_list`, `order_search`, `order_smart_tag_link`, `order_update`, `progress_invoice_compute`, `progress_invoice_create`, `progress_invoice_update`, `proposal_document_esign_create`, `rate_category_create`, `rate_category_update`, `setting_email_update`, `subscription_create`, `subscription_update`, `tax_create`, `tax_update`, `webhook_create`, `webhook_update`

## Points à relire

- [x] `auth` : moyens oauth2_code, oauth2_client_credentials : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai staff_whoami ; « qui suis-je » staff_whoami
- [x] `cases` : company_export : entrées du cas fixées par les réglages (filters) ; company_search : entrées du cas fixées par les réglages (filters) ; discount_incl_tax_create : entrées du cas fixées par les réglages (amount) ; discount_incl_tax_update : entrées du cas fixées par les réglages (amount) ; invoice_list : entrées du cas fixées par les réglages (embed) ; item_update : entrées du cas fixées par les réglages (standard_quantity) ; textes d'exemple remplacés par des textes fictifs ([cases.replace]) : 6
- [x] `core` : règle manquante du Core (signalée au CTO, non ajoutée) : uuid en texte (la règle uuid du Core n'accepte qu'un UUID natif) : remplacé par regex
- [x] `effects` : POST /accounting-codes/search : effet read imposé par les réglages ; POST /accounting-journal/{type}/search : effet read imposé par les réglages ; POST /activities/crm/search : effet read imposé par les réglages ; POST /activities/search : effet read imposé par les réglages ; POST /calendar-events/search : effet read imposé par les réglages ; POST /comments/search : effet read imposé par les réglages ; POST /companies/search : effet read imposé par les réglages ; POST /contacts/search : effet read imposé par les réglages ; POST /credit-notes/compute : effet read imposé par les réglages ; POST /credit-notes/search : effet read imposé par les réglages ; POST /custom-activities/search : effet read imposé par les réglages ; POST /custom-fields/search : effet read imposé par les réglages ; POST /deliveries/search : effet read imposé par les réglages ; POST /deposit-invoices/compute : effet read imposé par les réglages ; POST /deposit-invoices/search : effet read imposé par les réglages ; POST /documents/models/search : effet read imposé par les réglages ; POST /email/system-templates/{context} : effet read imposé par les réglages ; POST /email/templates/{id} : effet read imposé par les réglages ; POST /estimates/compute : effet read imposé par les réglages ; POST /estimates/search : effet read imposé par les réglages ; POST /individuals/search : effet read imposé par les réglages ; POST /invoices/compute : effet read imposé par les réglages ; POST /invoices/search : effet read imposé par les réglages ; POST /items/barcodes/search : effet read imposé par les réglages ; POST /items/search : effet read imposé par les réglages ; POST /items/{id}/declinations : effet read imposé par les réglages ; POST /items/{id}/declinations/{declinationId}/price-exceptions/search : effet read imposé par les réglages ; POST /items/{id}/price-exceptions/search : effet read imposé par les réglages ; POST /listings/exports/search : effet read imposé par les réglages ; POST /mandates/search : effet read imposé par les réglages ; POST /notifications/search : effet read imposé par les réglages ; POST /ocr/pur-invoice/search : effet read imposé par les réglages ; POST /opportunities/pipelines/search : effet read imposé par les réglages ; POST /opportunities/pipelines/{pipelineId}/steps/search : effet read imposé par les réglages ; POST /opportunities/search : effet read imposé par les réglages ; POST /opportunities/sources/search : effet read imposé par les réglages ; POST /opportunities/steps/search : effet read imposé par les réglages ; POST /orders/compute : effet read imposé par les réglages ; POST /orders/search : effet read imposé par les réglages ; POST /payments/methods/search : effet read imposé par les réglages ; POST /payments/search : effet read imposé par les réglages ; POST /phone-calls/search : effet read imposé par les réglages ; POST /progress-invoices/compute : effet read imposé par les réglages ; POST /proposals/models/search : effet read imposé par les réglages ; POST /staffs/search : effet read imposé par les réglages ; POST /subscriptions/payment-installments/search : effet read imposé par les réglages ; POST /subscriptions/search : effet read imposé par les réglages ; POST /tasks/search : effet read imposé par les réglages ; POST /taxes/search : effet read imposé par les réglages ; POST /timeline/{type}/{id}/search : effet read imposé par les réglages ; POST /webhooks/search : effet read imposé par les réglages
- [x] `excluded` : exclusions automatiques à confirmer (ou opérations à écrire à la main) : DELETE /credit-notes/{creditNoteId}/primes/{primeId}, DELETE /estimates/{estimateId}/primes/{primeId}, DELETE /invoices/{invoiceId}/primes/{primeId}, DELETE /orders/{orderId}/primes/{primeId}, GET /primes, POST /batch, POST /companies/{companyId}/files, POST /contacts/{contactId}/files, POST /credit-notes/{creditNoteId}/primes/{primeId}, POST /credit-notes/{documentId}/files, POST /deposit-invoices/{documentId}/files, POST /directories/{id}/files, POST /email/attachment, POST /estimates/{documentId}/files, POST /estimates/{estimateId}/primes/{primeId}, POST /individuals/{individualId}/files, POST /invoices/{documentId}/files, POST /invoices/{invoiceId}/primes/{primeId}, POST /opportunities/{opportunityId}/files, POST /orders/{documentId}/files, POST /orders/{orderId}/primes/{primeId}
- [x] `i18n` : clés lyxal_i18n connect.sellsy.name, connect.sellsy.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : accounting_journal_search.filters.currency : règle currency_code déduite du nom ; calendar_event_create.participants[].id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; calendar_event_search.filters.participants[].id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; calendar_event_update.participants[].id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; comment_create.timetracking : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; company_address_create.country_code : règle country_code_iso2 déduite du nom ; company_address_update.country_code : règle country_code_iso2 déduite du nom ; company_convert.also_enable_custom_fields_on_target : oneOf : forme la plus large (taille sérialisée bornée) ; company_convert.also_enable_custom_fields_on_target : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; company_create.legal_france.siren : règle siren déduite du nom ; company_create.legal_france.siret : règle luhn déduite du nom ; company_custom_field_update.body[].value : anyOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; company_export.filters.country_code : règle country_code_iso2 déduite du nom ; company_export.filters.siret : règle luhn déduite du nom ; company_export.filters.type : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; company_payment_create.amount.currency : règle currency_code déduite du nom ; company_search.filters.country_code : règle country_code_iso2 déduite du nom ; company_search.filters.siret : règle luhn déduite du nom ; company_search.filters.type : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; company_smart_tag_link.body[] : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; company_update.legal_france.siren : règle siren déduite du nom ; company_update.legal_france.siret : règle luhn déduite du nom ; contact_address_create.country_code : règle country_code_iso2 déduite du nom ; contact_address_update.country_code : règle country_code_iso2 déduite du nom ; contact_create.body_embed : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; contact_create.custom_fields[].value : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; contact_custom_field_update.body : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; contact_export.filters.country_code : règle country_code_iso2 déduite du nom ; contact_search.filters.country_code : règle country_code_iso2 déduite du nom ; contact_smart_tag_link.body : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; contact_update.custom_fields : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; credit_note_compute.currency : règle currency_code déduite du nom ; credit_note_compute.custom_fields : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; credit_note_compute.parent : oneOf : forme la plus large (taille sérialisée bornée) ; credit_note_compute.parent : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; credit_note_compute.rows[] : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; credit_note_compute.save_related_preferences : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; credit_note_create.currency : règle currency_code déduite du nom ; credit_note_create.custom_fields : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; credit_note_create.embed[] : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; credit_note_create.parent : oneOf : forme la plus large (taille sérialisée bornée) ; credit_note_create.parent : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; credit_note_create.rows[] : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; credit_note_create.save_related_preferences : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; credit_note_custom_field_update.body : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; credit_note_get.embed[] : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; credit_note_invoice_link.body : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; credit_note_list.embed[] : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; credit_note_search.embed[] : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; credit_note_smart_tag_link.body : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; credit_note_update.custom_fields : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; credit_note_update.embed[] : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; credit_note_update.rows[] : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; credit_note_update.save_related_preferences : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; delivery_get.embed[] : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; delivery_list.embed[] : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; delivery_search.embed[] : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; deposit_invoice_compute.parent : oneOf : forme la plus large (taille sérialisée bornée) ; deposit_invoice_compute.parent : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; deposit_invoice_compute.rows[] : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; deposit_invoice_create.currency : règle currency_code déduite du nom ; deposit_invoice_create.custom_fields : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; deposit_invoice_create.embed[] : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; deposit_invoice_create.parent : oneOf : forme la plus large (taille sérialisée bornée) ; deposit_invoice_create.parent : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; deposit_invoice_create.payment_terms : anyOf : forme la plus large (taille sérialisée bornée) ; deposit_invoice_create.payment_terms : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; deposit_invoice_create.rows[] : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; deposit_invoice_custom_field_update.body : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; deposit_invoice_get.embed[] : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; deposit_invoice_list.embed[] : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; deposit_invoice_prepare.parent : oneOf : forme la plus large (taille sérialisée bornée) ; deposit_invoice_prepare.parent : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; deposit_invoice_quick_create.parent : oneOf : forme la plus large (taille sérialisée bornée) ; deposit_invoice_quick_create.parent : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; deposit_invoice_search.embed[] : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; deposit_invoice_search.filters : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; deposit_invoice_smart_tag_link.body : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; deposit_invoice_update.currency : règle currency_code déduite du nom ; deposit_invoice_update.custom_fields : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; deposit_invoice_update.embed[] : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; deposit_invoice_update.payment_terms : anyOf : forme la plus large (taille sérialisée bornée) ; deposit_invoice_update.payment_terms : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; deposit_invoice_update.rows[] : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; document_model_create.currency : règle currency_code déduite du nom ; document_model_create.custom_fields : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; document_model_create.rows[] : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; document_model_search.filters.currency : règle currency_code déduite du nom ; document_model_update.currency : règle currency_code déduite du nom ; document_model_update.custom_fields : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; document_model_update.rows[] : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; email_send.attachments[] : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; email_send.content : longueur admise 1000000 (réglages [inputs.text_lengths]) ; estimate_compute.custom_fields : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; estimate_compute.payment_terms : anyOf : forme la plus large (taille sérialisée bornée) ; estimate_compute.payment_terms : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; estimate_compute.rows[] : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; estimate_create.custom_fields : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; estimate_create.embed[] : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; estimate_create.payment_terms : anyOf : forme la plus large (taille sérialisée bornée) ; estimate_create.payment_terms : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; estimate_create.rows[] : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; estimate_custom_field_update.body : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; estimate_export.embed[] : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; estimate_export.filters.currency : règle currency_code déduite du nom ; estimate_get.embed[] : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; estimate_list.embed[] : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; estimate_search.embed[] : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; estimate_search.filters.currency : règle currency_code déduite du nom ; estimate_smart_tag_link.body : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; estimate_status_update.embed[] : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; estimate_update.custom_fields : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; estimate_update.embed[] : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; estimate_update.payment_terms : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; estimate_update.rows[] : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; estimate_update.save_related_preferences : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; estimate_update.settings : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; individual_address_create.country_code : règle country_code_iso2 déduite du nom ; individual_address_update.country_code : règle country_code_iso2 déduite du nom ; individual_convert.also_enable_custom_fields_on_target : oneOf : forme la plus large (taille sérialisée bornée) ; individual_convert.also_enable_custom_fields_on_target : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; individual_custom_field_update.body : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; individual_list.embed[] : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; individual_payment_create.amount.currency : règle currency_code déduite du nom ; individual_search.filters.country_code : règle country_code_iso2 déduite du nom ; individual_search.filters.type : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; individual_smart_tag_link.body : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; invoice_compute.currency : règle currency_code déduite du nom ; invoice_compute.custom_fields : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; invoice_compute.parent : oneOf : forme la plus large (taille sérialisée bornée) ; invoice_compute.parent : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; invoice_compute.payment_terms : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; invoice_compute.rows[] : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; invoice_compute.save_related_preferences : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; invoice_compute.settings : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; invoice_create.currency : règle currency_code déduite du nom ; invoice_create.custom_fields : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; invoice_create.embed[] : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; invoice_create.parent : oneOf : forme la plus large (taille sérialisée bornée) ; invoice_create.parent : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; invoice_create.payment_terms : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; invoice_create.rows[] : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; invoice_create.save_related_preferences : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; invoice_create.settings : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; invoice_custom_field_update.body : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; invoice_export.embed[] : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; invoice_export.filters.currency : règle currency_code déduite du nom ; invoice_get.embed[] : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; invoice_list.embed[] : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; invoice_search.embed[] : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; invoice_search.filters.currency : règle currency_code déduite du nom ; invoice_smart_tag_link.body : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; invoice_update.custom_fields : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; invoice_update.embed[] : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; invoice_update.rows[] : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; invoice_update.save_related_preferences : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; invoice_update.settings : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; item_custom_field_update.body : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; item_declination_price_exception_search.body : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; item_list.embed[] : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; listes de requête écrites à crochets (réglages [inputs] bracket_lists) : embed[], field[], only[], type[] ; listing_export_export.columns : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; opportunity_create.custom_fields : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; opportunity_create.embed[] : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; opportunity_custom_field_update.body : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; opportunity_export.embed[] : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; opportunity_get.embed[] : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; opportunity_list.embed[] : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; opportunity_patch.embed[] : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; opportunity_search.embed[] : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; opportunity_smart_tag_link.body : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; opportunity_update.custom_fields : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; opportunity_update.embed[] : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; order_compute.currency : règle currency_code déduite du nom ; order_compute.custom_fields : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; order_compute.parent : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; order_compute.rows[] : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; order_compute.save_related_preferences : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; order_compute.settings : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; order_create.currency : règle currency_code déduite du nom ; order_create.custom_fields : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; order_create.embed[] : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; order_create.parent : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; order_create.rows[] : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; order_create.save_related_preferences : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; order_create.settings : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; order_custom_field_update.body : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; order_esign_create.body : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; order_get.embed[] : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; order_list.embed[] : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; order_search.embed[] : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; order_smart_tag_link.body : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; order_update.custom_fields : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; order_update.embed[] : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; order_update.rows[] : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; order_update.save_related_preferences : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; order_update.settings : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; paramètre offset non repris (réglages [inputs] query_omitted) ; progress_invoice_compute.parent : oneOf : forme la plus large (taille sérialisée bornée) ; progress_invoice_compute.parent : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; progress_invoice_compute.rows[] : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; progress_invoice_create.currency : règle currency_code déduite du nom ; progress_invoice_create.custom_fields : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; progress_invoice_create.embed[] : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; progress_invoice_create.parent : oneOf : forme la plus large (taille sérialisée bornée) ; progress_invoice_create.parent : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; progress_invoice_create.payment_terms : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; progress_invoice_create.rows[] : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; progress_invoice_update.currency : règle currency_code déduite du nom ; progress_invoice_update.custom_fields : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; progress_invoice_update.embed[] : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; progress_invoice_update.payment_terms : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; progress_invoice_update.rows[] : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; proposal_document_esign_create.body : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; rate_category_create.currency : règle currency_code déduite du nom ; rate_category_create.price : oneOf : forme la plus large (taille sérialisée bornée) ; rate_category_create.price : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; rate_category_update.currency : règle currency_code déduite du nom ; rate_category_update.price : oneOf : forme la plus large (taille sérialisée bornée) ; rate_category_update.price : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; setting_email_update.signature : oneOf : forme la plus large (taille sérialisée bornée) ; setting_email_update.signature : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; subscription_create.conditions.interval : oneOf : forme la plus large (taille sérialisée bornée) ; subscription_create.conditions.interval : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; subscription_create.sending.recipients[] : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; subscription_update.sending.recipients[] : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; tax_create.body : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; tax_update.body : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; webhook_create.body : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; webhook_update.body : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values)
- [x] `license` : licence de la spécification : aucune licence déclarée par la description : non recopiée dans le dépôt, lue pour les noms, chemins et schémas
- [x] `output` : 20 succès dont la description ne dit pas le contenu, rendus tels quels sauf une page HTML (output.format any) : accounting_journal_export, company_contact_link, company_contact_update, company_custom_field_update, contact_custom_field_update, credit_note_custom_field_update, credit_note_discount_incl_tax_link, crm_activity_export, deposit_invoice_custom_field_update, estimate_custom_field_update, estimate_discount_incl_tax_link, individual_custom_field_update, invoice_custom_field_update, invoice_discount_incl_tax_link, item_custom_field_update, opportunity_custom_field_update, order_custom_field_update, order_discount_incl_tax_link, smart_tag_delete, subscription_payment_installment_add ; document_model_list : réponse entière (amounts, assigned_staff_id, created, currency, decimal_number, discount… à côté de taxes) ; notification_setting_list : réponse entière (do_not_disturb à côté de subscriptions) ; search : réponse entière (aggregations à côté de data) ; setting_email_get : réponse entière (add_sender_to_email, automatically_attach_document, connection, private_mode, signature à côté de cc_emails) ; setting_subscription_get : réponse entière (billing_address, billing_contact, billing_settings, features, next_payment_date, plugins… à côté de licenses)
- [x] `pagination` : address_list : liste sans pagination reconnue (none) ; calendar_list : liste sans pagination reconnue (none) ; company_address_list : liste sans pagination reconnue (none) ; company_file_list : liste sans pagination reconnue (none) ; company_smart_tag_list : liste sans pagination reconnue (none) ; contact_address_list : liste sans pagination reconnue (none) ; contact_company_list : liste sans pagination reconnue (none) ; contact_file_list : liste sans pagination reconnue (none) ; country_list : liste sans pagination reconnue (none) ; credit_note_file_list : liste sans pagination reconnue (none) ; credit_note_payment_list : liste sans pagination reconnue (none) ; deposit_invoice_credit_note_list : liste sans pagination reconnue (none) ; deposit_invoice_file_list : liste sans pagination reconnue (none) ; deposit_invoice_payment_list : liste sans pagination reconnue (none) ; discount_incl_tax_list : liste sans pagination reconnue (none) ; estimate_file_list : liste sans pagination reconnue (none) ; estimate_payment_list : liste sans pagination reconnue (none) ; gocardless_direct_debit_timeline_get : liste sans pagination reconnue (none) ; individual_address_list : liste sans pagination reconnue (none) ; individual_file_list : liste sans pagination reconnue (none) ; invoice_file_list : liste sans pagination reconnue (none) ; invoice_payment_list : liste sans pagination reconnue (none) ; item_declination_list : liste sans pagination reconnue (none) ; item_declination_search : liste sans pagination reconnue (none) ; language_list : liste sans pagination reconnue (none) ; mandate_list : liste sans pagination reconnue (none) ; notification_list : liste sans pagination reconnue (none) ; opportunity_category_list : liste sans pagination reconnue (none) ; opportunity_file_list : liste sans pagination reconnue (none) ; order_file_list : liste sans pagination reconnue (none) ; order_payment_list : liste sans pagination reconnue (none) ; subscription_list : liste sans pagination reconnue (none)
- [x] `rate_limit` : débit non déclaré (documentation du service) et limites des réponses (4 Mio)
- [x] `secrets` : champs au nom secret acceptés avec leur raison ([secrets.exceptions]) : signature_url ; champs secrets retirés des réponses (output.redact) : intercom_hash (1), sign_key (5)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : account_conformity_create, accounting_code_delete, calendar_event_delete, client_delete, comment_delete, company_address_delete, company_contact_delete, company_delete, company_payment_create, contact_address_delete, contact_delete, credit_note_create, credit_note_discount_incl_tax_delete, credit_note_invoice_delete, credit_note_payment_delete, credit_note_payment_link, credit_note_validate, custom_activity_delete, deposit_invoice_create, deposit_invoice_payment_delete, deposit_invoice_payment_link, deposit_invoice_quick_create, deposit_invoice_validate, directory_delete, discount_incl_tax_delete, document_model_delete, email_send, estimate_discount_incl_tax_delete, estimate_esign_create, estimate_esign_delete, estimate_payment_delete, estimate_payment_link, file_delete, individual_address_delete, individual_delete, individual_payment_create, invoice_create, invoice_credit_note_delete, invoice_discount_incl_tax_delete, invoice_payment_delete, invoice_payment_link, invoice_validate, item_declination_price_exception_delete, item_delete, item_price_exception_delete, notification_delete, opportunity_delete, order_discount_incl_tax_delete, order_esign_create, order_esign_delete, order_payment_delete, order_payment_link, payment_delete, phone_call_delete, progress_invoice_create, proposal_document_esign_create, proposal_document_esign_delete, rate_category_delete, smart_tag_delete, staff_create, staff_license_delete, staff_license_update, subscription_create, subscription_delete, subscription_payment_installment_add, subscription_payment_installment_delete, subscription_payment_installment_update, task_delete, tax_delete, webhook_delete
