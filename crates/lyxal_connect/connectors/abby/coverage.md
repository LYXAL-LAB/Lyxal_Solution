# Couverture du connecteur `abby`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : Abby Public API, version `1.130.0+1d3f52f5f677` (OpenAPI 3.0.0)
* Empreinte de la spécification : `sha256:9501ae4ac10da21ae3de0c6d8c9b9f2620aec0426ec71c8bc7ac5c6ce99de111`
* Source : https://api.abby.fr/api-docs/public.json (version 1.130.0, téléchargée le 2026-12-22, non recopiée)
* Licence de la spécification : aucune licence déclarée par la description : non recopiée dans le dépôt, lue pour les noms, chemins et schémas
* Version du connecteur : `0.1.0`
* Opérations : 147 générées, 19 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `accounting` | `accounting_account_list` | `GET /v2/accounting-accounts` | read | — | json_pointer |
| `accounting` | `advance_mark_as_paid` | `POST /v2/accounting-billing/advance/{advanceId}/reconciliate` | write | — | json_pointer |
| `accounting` | `invoice_mark_as_paid` | `POST /v2/accounting-billing/invoice/{invoiceId}/reconciliate` | write | — | json_pointer |
| `accounting` | `invoice_mark_as_unpaid` | `POST /v2/accounting-billing/invoice/{invoiceId}/mark-as-unpaid` | write | — | json_pointer |
| `accounting` | `invoice_payment_list` | `GET /v2/accounting-billing/{invoiceId}/payments` | read | — | json_pointer |
| `advances` | `advance_amount_update` | `PATCH /v2/billing/advance/{advanceId}/amount` | write | — | json_pointer |
| `advances` | `advance_asset_create` | `POST /v2/billing/advance/{advanceId}/asset` | write | — | json_pointer |
| `advances` | `advance_cancel` | `POST /v2/billing/advance/{advanceId}/cancel` | write | — | json_pointer |
| `advances` | `advance_general_information_update` | `PATCH /v2/billing/advance/{advanceId}/general-informations` | write | — | json_pointer |
| `advances` | `advance_get` | `GET /v2/billing/advance/{advanceId}` | read | — | json_pointer |
| `advances` | `advance_online_payment_activate` | `PATCH /v2/billing/advance/{advanceId}/activate-online-payment` | write | — | json_pointer |
| `advances` | `advance_timeline_update` | `PATCH /v2/billing/advance/{advanceId}/timeline` | write | — | json_pointer |
| `assets` | `asset_create` | `POST /v2/billing/asset/{customerId}` | write | — | json_pointer |
| `assets` | `asset_currency_update` | `PUT /v2/billing/asset/{assetId}/currency` | write | — | json_pointer |
| `assets` | `asset_general_information_update` | `PATCH /v2/billing/asset/{assetId}/general-informations` | write | — | json_pointer |
| `assets` | `asset_get` | `GET /v2/billing/asset/{assetId}` | read | — | json_pointer |
| `assets` | `asset_locale_update` | `PUT /v2/billing/asset/{assetId}/locale` | write | — | json_pointer |
| `assets` | `asset_timeline_update` | `PATCH /v2/billing/asset/{assetId}/timeline` | write | — | json_pointer |
| `billing` | `billing_archive` | `PATCH /v2/billing/{documentId}/archive` | write | — | json_pointer |
| `billing` | `billing_attachment_add` | `POST /v2/billing/{billingId}/attachment` | write | — | json_pointer |
| `billing` | `billing_bank_information_update` | `PATCH /v2/billing/{billingId}/bank-information` | write | — | json_pointer |
| `billing` | `billing_delete` | `DELETE /v2/billing/{documentId}` | write | — | json_pointer |
| `billing` | `billing_delivery_address_update` | `PATCH /v2/billing/{billingId}/delivery-address` | write | — | json_pointer |
| `billing` | `billing_discount_disbursement_update` | `PATCH /v2/billing/{billingId}/include-discount-disbursement` | write | — | json_pointer |
| `billing` | `billing_display_setting_update` | `PATCH /v2/billing/{billingId}/display-settings` | write | — | json_pointer |
| `billing` | `billing_document_theme_update` | `PATCH /v2/billing/{billingId}/theme` | write | — | json_pointer |
| `billing` | `billing_download` | `GET /v2/billing/{billingId}/download` | read | — | json_pointer |
| `billing` | `billing_email_render` | `GET /v2/billing/{billingId}/email/{emailType}/render` | read | — | json_pointer |
| `billing` | `billing_email_test` | `POST /v2/billing/{billingId}/email/{emailType}/test` | write | — | json_pointer |
| `billing` | `billing_finalize` | `PATCH /v2/billing/{billingId}/finalize` | write | — | json_pointer |
| `billing` | `billing_get` | `GET /v2/billing/{documentId}` | read | — | json_pointer |
| `billing` | `billing_line_update` | `PATCH /v2/billing/{billingId}/lines` | write | — | json_pointer |
| `billing` | `billing_list` | `GET /v2/billings` | read | cursor_param | json_pointer |
| `billing` | `billing_sap_product_migrate` | `PATCH /v2/billing/{billingId}/sap-products` | write | — | json_pointer |
| `billing` | `billing_send_by_email` | `POST /v2/billing/{billingId}/send-by-email` | write | — | json_pointer |
| `billing` | `billing_statistic_get` | `GET /v2/billings/statistics` | read | — | json_pointer |
| `billing` | `billing_title_update` | `PATCH /v2/billing/{documentId}/title` | write | — | json_pointer |
| `billing` | `billing_unarchive` | `PATCH /v2/billing/{documentId}/unarchive` | write | — | json_pointer |
| `billing` | `payment_account_get` | `GET /v2/billing/payment-account` | read | — | json_pointer |
| `billing_themes` | `billing_theme_article_image_size_update` | `PUT /v2/billing/theme/{themeId}/article-image-size` | write | — | json_pointer |
| `billing_themes` | `billing_theme_assignment_list` | `GET /v2/billing/theme/assignments` | read | — | json_pointer |
| `billing_themes` | `billing_theme_assignment_update` | `PUT /v2/billing/theme/assignments` | write | — | json_pointer |
| `billing_themes` | `billing_theme_color_update` | `PUT /v2/billing/theme/{themeId}/colors` | write | — | json_pointer |
| `billing_themes` | `billing_theme_create` | `POST /v2/billing/theme` | write | — | json_pointer |
| `billing_themes` | `billing_theme_decoration_update` | `PUT /v2/billing/theme/{themeId}/decoration` | write | — | json_pointer |
| `billing_themes` | `billing_theme_delete` | `DELETE /v2/billing/theme/{themeId}` | write | — | json_pointer |
| `billing_themes` | `billing_theme_document_type_update` | `PUT /v2/billing/theme/{themeId}/document-types` | write | — | json_pointer |
| `billing_themes` | `billing_theme_duplicate` | `POST /v2/billing/theme/{themeId}/duplicate` | write | — | json_pointer |
| `billing_themes` | `billing_theme_file_delete` | `DELETE /v2/billing/theme/assets/{assetId}` | write | — | json_pointer |
| `billing_themes` | `billing_theme_file_list` | `GET /v2/billing/theme/assets/{category}` | read | — | json_pointer |
| `billing_themes` | `billing_theme_file_suggested_color_get` | `GET /v2/billing/theme/assets/suggested-colors/{assetId}` | read | — | json_pointer |
| `billing_themes` | `billing_theme_footer_update` | `PUT /v2/billing/theme/{themeId}/footer` | write | — | json_pointer |
| `billing_themes` | `billing_theme_get` | `GET /v2/billing/theme/{themeId}` | read | — | json_pointer |
| `billing_themes` | `billing_theme_link_update` | `PUT /v2/billing/theme/{themeId}/links` | write | — | json_pointer |
| `billing_themes` | `billing_theme_list` | `GET /v2/billing/theme` | read | — | json_pointer |
| `billing_themes` | `billing_theme_logo_update` | `PUT /v2/billing/theme/{themeId}/logo` | write | — | json_pointer |
| `billing_themes` | `billing_theme_margin_update` | `PUT /v2/billing/theme/{themeId}/margins` | write | — | json_pointer |
| `billing_themes` | `billing_theme_name_update` | `PUT /v2/billing/theme/{themeId}/name` | write | — | json_pointer |
| `billing_themes` | `billing_theme_structure_update` | `PUT /v2/billing/theme/{themeId}/structure` | write | — | json_pointer |
| `billing_themes` | `billing_theme_table_update` | `PUT /v2/billing/theme/{themeId}/table` | write | — | json_pointer |
| `billing_themes` | `billing_theme_typography_update` | `PUT /v2/billing/theme/{themeId}/typography` | write | — | json_pointer |
| `billing_themes` | `billing_theme_update` | `PATCH /v2/billing/theme/{themeId}` | write | — | json_pointer |
| `catalog` | `catalog_product_create` | `POST /v2/catalog/product` | write | — | json_pointer |
| `catalog` | `catalog_product_delete` | `DELETE /v2/catalog/product/{productId}` | write | — | json_pointer |
| `catalog` | `catalog_product_get` | `GET /v2/catalog/product/{productId}` | read | — | json_pointer |
| `catalog` | `catalog_product_list` | `GET /v2/catalog` | read | cursor_param | json_pointer |
| `catalog` | `catalog_product_update` | `PUT /v2/catalog/product/{productId}` | write | — | json_pointer |
| `company` | `company_me_get` | `GET /v2/company/me` | read | — | json_pointer |
| `contacts` | `contact_by_legacy_get` | `GET /contact/by-legacy/{legacyId}` | read | — | json_pointer |
| `contacts` | `contact_create` | `POST /contact` | write | — | json_pointer |
| `contacts` | `contact_delete` | `DELETE /contact/{id}` | write | — | json_pointer |
| `contacts` | `contact_get` | `GET /contact/{id}` | read | — | json_pointer |
| `contacts` | `contact_list` | `GET /contacts` | read | cursor_param | json_pointer |
| `contacts` | `contact_update` | `PUT /contact/{id}` | write | — | json_pointer |
| `customers` | `customer_contact_get` | `GET /v2/customer/contact/{id}` | read | — | json_pointer |
| `customers` | `customer_list` | `GET /v2/billing/customers` | read | cursor_param | json_pointer |
| `customers` | `customer_organization_get` | `GET /v2/customer/organization/{id}` | read | — | json_pointer |
| `e_invoicing` | `received_invoice_list` | `GET /v2/e-invoicing/income-flow` | read | cursor_param | json_pointer |
| `e_invoicing` | `received_invoice_pdf_download` | `GET /v2/e-invoicing/income-flow/{id}/pdf` | read | — | json_pointer |
| `e_invoicing` | `received_invoice_xml_download` | `GET /v2/e-invoicing/income-flow/{id}/xml` | read | — | json_pointer |
| `estimates` | `estimate_advance_create` | `POST /v2/billing/estimate/{id}/advance` | write | — | json_pointer |
| `estimates` | `estimate_advance_line_update` | `PATCH /v2/billing/estimate/{estimateId}/advance-lines` | write | — | json_pointer |
| `estimates` | `estimate_create` | `POST /v2/billing/estimate/{customerId}` | write | — | json_pointer |
| `estimates` | `estimate_currency_update` | `PUT /v2/billing/estimate/{estimateId}/currency` | write | — | json_pointer |
| `estimates` | `estimate_final_invoice_create` | `POST /v2/billing/estimate/{id}/final-invoice` | write | — | json_pointer |
| `estimates` | `estimate_general_information_update` | `PATCH /v2/billing/estimate/{estimateId}/general-informations` | write | — | json_pointer |
| `estimates` | `estimate_get` | `GET /v2/billing/estimate/{id}` | read | — | json_pointer |
| `estimates` | `estimate_locale_update` | `PUT /v2/billing/estimate/{estimateId}/locale` | write | — | json_pointer |
| `estimates` | `estimate_refuse` | `PATCH /v2/billing/estimate/{estimateId}/refuse` | write | — | json_pointer |
| `estimates` | `estimate_revert_to_draft` | `PATCH /v2/billing/estimate/{estimateId}/revert-to-draft` | write | — | json_pointer |
| `estimates` | `estimate_sign` | `PATCH /v2/billing/estimate/{estimateId}/sign` | write | — | json_pointer |
| `estimates` | `estimate_timeline_update` | `PATCH /v2/billing/estimate/{estimateId}/timeline` | write | — | json_pointer |
| `estimates` | `estimate_unrefuse` | `PATCH /v2/billing/estimate/{estimateId}/unrefuse` | write | — | json_pointer |
| `estimates` | `estimate_unsign` | `PATCH /v2/billing/estimate/{estimateId}/unsign` | write | — | json_pointer |
| `income_book` | `income_book_item_create` | `POST /incomeBook` | write | — | json_pointer |
| `income_book` | `income_book_item_delete` | `DELETE /incomeBook/{id}` | write | — | json_pointer |
| `income_book` | `income_book_item_get` | `GET /v2/income-book/{id}` | read | — | json_pointer |
| `income_book` | `income_book_item_list` | `GET /incomeBook/items` | read | cursor_param | json_pointer |
| `income_book` | `income_book_statistic_get` | `GET /v2/income-book/statistics` | read | — | json_pointer |
| `invoices` | `invoice_asset_create` | `POST /v2/billing/invoice/{invoiceId}/asset` | write | — | json_pointer |
| `invoices` | `invoice_cancel` | `POST /v2/billing/invoice/{invoiceId}/cancel` | write | — | json_pointer |
| `invoices` | `invoice_create` | `POST /v2/billing/invoice/{customerId}` | write | — | json_pointer |
| `invoices` | `invoice_currency_update` | `PUT /v2/billing/invoice/{invoiceId}/currency` | write | — | json_pointer |
| `invoices` | `invoice_frequency_create` | `POST /v2/billing/invoice/{invoiceId}/frequency` | write | — | json_pointer |
| `invoices` | `invoice_frequency_delete` | `DELETE /v2/billing/invoice/{invoiceId}/frequency` | write | — | json_pointer |
| `invoices` | `invoice_frequency_update` | `PUT /v2/billing/invoice/{invoiceId}/frequency` | write | — | json_pointer |
| `invoices` | `invoice_general_information_update` | `PATCH /v2/billing/invoice/{invoiceId}/general-informations` | write | — | json_pointer |
| `invoices` | `invoice_get` | `GET /v2/billing/invoice/{invoiceId}` | read | — | json_pointer |
| `invoices` | `invoice_locale_update` | `PUT /v2/billing/invoice/{invoiceId}/locale` | write | — | json_pointer |
| `invoices` | `invoice_online_payment_activate` | `PATCH /v2/billing/invoice/{invoiceId}/activate-online-payment` | write | — | json_pointer |
| `invoices` | `invoice_payment_request_update` | `PATCH /v2/billing/invoice/{invoiceId}/payment-request` | write | — | json_pointer |
| `invoices` | `invoice_timeline_update` | `PATCH /v2/billing/invoice/{invoiceId}/timeline` | write | — | json_pointer |
| `opportunities` | `opportunity_all_list` | `GET /v2/opportunities/all` | read | — | json_pointer |
| `opportunities` | `opportunity_category_list` | `GET /v2/opportunity/categories` | read | — | json_pointer |
| `opportunities` | `opportunity_create` | `POST /v2/opportunity` | write | — | json_pointer |
| `opportunities` | `opportunity_delete` | `DELETE /v2/opportunity/{id}` | write | — | json_pointer |
| `opportunities` | `opportunity_get` | `GET /v2/opportunity/{id}` | read | — | json_pointer |
| `opportunities` | `opportunity_list` | `GET /v2/opportunities` | read | cursor_param | json_pointer |
| `opportunities` | `opportunity_update` | `PUT /v2/opportunity/{id}` | write | — | json_pointer |
| `organizations` | `organization_contact_create` | `POST /organization/{id}/contact` | write | — | json_pointer |
| `organizations` | `organization_contact_list` | `GET /organization/{id}/contacts` | read | — | json_pointer |
| `organizations` | `organization_contact_update` | `PUT /organization/contact/{id}` | write | — | json_pointer |
| `organizations` | `organization_create` | `POST /organization` | write | — | json_pointer |
| `organizations` | `organization_default_contact_update` | `PATCH /organization/{organizationId}/default-contact` | write | — | json_pointer |
| `organizations` | `organization_delete` | `DELETE /organization/{organizationId}` | write | — | json_pointer |
| `organizations` | `organization_get` | `GET /organization/{id}` | read | — | json_pointer |
| `organizations` | `organization_list` | `GET /organizations` | read | cursor_param | json_pointer |
| `organizations` | `organization_update` | `PUT /organization/{id}` | write | — | json_pointer |
| `providers` | `provider_batch_create` | `POST /providers` | write | — | json_pointer |
| `providers` | `provider_create` | `POST /provider` | write | — | json_pointer |
| `providers` | `provider_delete` | `DELETE /provider/{id}` | write | — | json_pointer |
| `providers` | `provider_list` | `GET /providers` | read | page_number | json_pointer |
| `providers` | `provider_update` | `PATCH /provider/{id}` | write | — | json_pointer |
| `purchase_register` | `purchase_register_item_create` | `POST /v3/purchaseRegister` | write | — | json_pointer |
| `purchase_register` | `purchase_register_item_delete` | `DELETE /v3/purchaseRegister/{id}` | write | — | json_pointer |
| `purchase_register` | `purchase_register_item_get` | `GET /v3/purchaseRegister/{id}` | read | — | json_pointer |
| `purchase_register` | `purchase_register_item_list` | `GET /v3/purchaseRegister/list` | read | cursor_param | json_pointer |
| `purchase_register` | `purchase_register_item_update` | `PUT /v3/purchaseRegister/{id}` | write | — | json_pointer |
| `tasks` | `task_create` | `POST /task` | write | — | json_pointer |
| `tasks` | `task_delete` | `DELETE /task/{id}` | write | — | json_pointer |
| `tasks` | `task_list` | `GET /tasks` | read | — | json_pointer |
| `tasks` | `task_update` | `PATCH /task/{id}` | write | — | json_pointer |
| `transactions` | `transaction_get` | `GET /v2/transactions/{id}` | read | — | json_pointer |
| `webhooks` | `webhook_delete` | `DELETE /v2/webhooks/{id}` | write | — | json_pointer |
| `webhooks` | `webhook_list` | `GET /v2/webhooks` | read | — | json_pointer |
| `webhooks` | `webhook_test` | `POST /v2/webhooks/{id}/test` | write | — | json_pointer |
| `webhooks` | `webhook_update` | `PATCH /v2/webhooks/{id}` | write | — | json_pointer |

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `DELETE /opportunity/{id}` | dépréciée par la spécification | automatique |
| `DELETE /purchaseRegister/{id}` | doublée par DELETE /v3/purchaseRegister/{id} (documentation d'Abby, « Endpoints dépréciés ») | réglages |
| `DELETE /v2/purchaseRegister/{id}` | doublée par DELETE /v3/purchaseRegister/{id} (documentation d'Abby, « Endpoints dépréciés ») | réglages |
| `DELETE /webhook/{id}` | ancienne route de webhook sans description ni documentation (la référence ne documente que les webhooks signés de /v2/webhooks) | réglages |
| `GET /opportunity/categories` | dépréciée par la spécification | automatique |
| `GET /opportunity/{id}` | dépréciée par la spécification | automatique |
| `PATCH /v2/billing/invoice/{invoiceId}/bank-information` | dépréciée par la spécification | automatique |
| `PATCH /v2/billing/invoice/{invoiceId}/delivery-address` | dépréciée par la spécification | automatique |
| `PATCH /v2/billing/invoice/{invoiceId}/display-settings` | dépréciée par la spécification | automatique |
| `PATCH /v2/billing/invoice/{invoiceId}/finalize` | dépréciée par la spécification | automatique |
| `PATCH /v2/billing/invoice/{invoiceId}/lines` | dépréciée par la spécification | automatique |
| `POST /opportunity` | dépréciée par la spécification | automatique |
| `POST /v2/billing/article-images/upload-url` | rend une adresse signée de téléversement hors des hôtes déclarés : le fichier ne peut pas y être envoyé par le connecteur | réglages |
| `POST /v2/billing/article-images/{fileId}/confirm` | suite du téléversement d'une image d'article par adresse signée, exclu | réglages |
| `POST /v2/billing/theme/assets/upload` | rend une adresse signée de téléversement hors des hôtes déclarés : le fichier ne peut pas y être envoyé par le connecteur | réglages |
| `POST /v2/purchaseRegister` | doublée par POST /v3/purchaseRegister (documentation d'Abby, « Endpoints dépréciés ») | réglages |
| `POST /v2/webhooks` | la réponse porte le secret de signature du webhook, rendu une seule fois : webhook créé dans l'application Abby (une opération ne rend jamais de secret) | réglages |
| `POST /webhook` | ancienne route de webhook sans description ni documentation (la référence ne documente que les webhooks signés de /v2/webhooks) | réglages |
| `PUT /opportunity/{id}` | dépréciée par la spécification | automatique |

## Écarts depuis la génération précédente

Première génération (version `0.1.0`, spécification `1.130.0+1d3f52f5f677`).

## Points à relire

- [x] `auth` : moyens bearer : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai company_me_get ; « qui suis-je » absent
- [x] `cases` : billing_bank_information_update : entrées du cas fixées par les réglages (bank_information) ; contact_list : entrées du cas fixées par les réglages (limit, page) ; organization_create : entrées du cas fixées par les réglages (siret) ; textes d'exemple remplacés par des textes fictifs ([cases.replace]) : 3
- [x] `core` : règle manquante du Core (signalée au CTO, non ajoutée) : uuid en texte (la règle uuid du Core n'accepte qu'un UUID natif) : remplacé par regex
- [x] `excluded` : exclusions automatiques à confirmer (ou opérations à écrire à la main) : DELETE /opportunity/{id}, GET /opportunity/categories, GET /opportunity/{id}, PATCH /v2/billing/invoice/{invoiceId}/bank-information, PATCH /v2/billing/invoice/{invoiceId}/delivery-address, PATCH /v2/billing/invoice/{invoiceId}/display-settings, PATCH /v2/billing/invoice/{invoiceId}/finalize, PATCH /v2/billing/invoice/{invoiceId}/lines, POST /opportunity, PUT /opportunity/{id}
- [x] `i18n` : clés lyxal_i18n connect.abby.name, connect.abby.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : billing_bank_information_update.bank_information.bic : règle bic déduite du nom ; billing_bank_information_update.bank_information.iban : règle iban déduite du nom ; contact_create.bank_informations.bic : règle bic déduite du nom ; contact_create.bank_informations.iban : règle iban déduite du nom ; contact_create.phone : règle phone déduite du nom ; contact_list.limit : valeur par défaut 50 (réglages [inputs.defaults]) ; contact_list.page : valeur par défaut 1 (réglages [inputs.defaults]) ; contact_update.bank_informations.bic : règle bic déduite du nom ; contact_update.bank_informations.iban : règle iban déduite du nom ; contact_update.phone : règle phone déduite du nom ; invoice_frequency_update : paramètre de chemin frequencyId absent du chemin, non repris ; organization_contact_create.phone : règle phone déduite du nom ; organization_contact_update.phone : règle phone déduite du nom ; organization_create.bank_informations.bic : règle bic déduite du nom ; organization_create.bank_informations.iban : règle iban déduite du nom ; organization_create.siret : règle luhn déduite du nom ; organization_update.bank_informations.bic : règle bic déduite du nom ; organization_update.bank_informations.iban : règle iban déduite du nom ; organization_update.siret : règle luhn déduite du nom ; provider_batch_create.body[].contacts[].phone : règle phone déduite du nom ; provider_batch_create.body[].country : règle country_code_iso2 déduite du nom ; provider_batch_create.body[].phone : règle phone déduite du nom ; provider_batch_create.body[].siren : règle siren déduite du nom ; provider_batch_create.body[].siret : règle luhn déduite du nom ; provider_create.contacts[].phone : règle phone déduite du nom ; provider_create.country : règle country_code_iso2 déduite du nom ; provider_create.phone : règle phone déduite du nom ; provider_create.siren : règle siren déduite du nom ; provider_create.siret : règle luhn déduite du nom ; provider_update.contacts[].phone : règle phone déduite du nom ; provider_update.country : règle country_code_iso2 déduite du nom ; provider_update.phone : règle phone déduite du nom ; provider_update.siren : règle siren déduite du nom ; provider_update.siret : règle luhn déduite du nom
- [x] `license` : licence de la spécification : aucune licence déclarée par la description : non recopiée dans le dépôt, lue pour les noms, chemins et schémas
- [x] `output` : GET /v2/billing/{billingId}/download : réponse binaire, rendue { size, content_type, content_base64 } ; GET /v2/e-invoicing/income-flow/{id}/pdf : réponse binaire, rendue { size, content_type, content_base64 }
- [x] `pagination` : billing_theme_assignment_list : liste sans pagination reconnue (none)
- [x] `rate_limit` : débit non déclaré (documentation du service) et limites des réponses (4 Mio)
- [x] `secrets` : champs secrets retirés des réponses (output.redact) : firebaseToken (5), magicLink (53), thumbnailUrl (4), token (62)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : advance_cancel, advance_mark_as_paid, advance_online_payment_activate, billing_delete, billing_finalize, billing_send_by_email, billing_theme_delete, billing_theme_file_delete, catalog_product_delete, contact_delete, estimate_advance_create, estimate_final_invoice_create, estimate_refuse, estimate_sign, income_book_item_delete, invoice_cancel, invoice_frequency_create, invoice_frequency_delete, invoice_mark_as_paid, invoice_mark_as_unpaid, invoice_online_payment_activate, invoice_payment_request_update, opportunity_delete, organization_delete, provider_delete, purchase_register_item_delete, task_delete, webhook_delete
