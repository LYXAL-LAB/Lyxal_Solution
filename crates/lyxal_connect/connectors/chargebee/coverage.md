# Couverture du connecteur `chargebee`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : Chargebee API, version `2026-12-15.eff7afbef329` (OpenAPI 3.1.0)
* Empreinte de la spécification : `sha256:52a6ea78d4fa73e99ee519f6baf6b1add6de78080be017ccf613f016fcf55dbb`
* Source : https://github.com/chargebee/openapi (spec/chargebee_api_v2_pc_v2_spec.json, version 2026-12-15.eff7afbef329, révision c839114bd09dcbe907c62e914059a2015442ad9b, lue le 2026-12-25)
* Licence de la spécification : MIT (Copyright (c) 2023 - Chargebee, Inc.), recopiée avec sa licence dans crates/lyxal_connect/specs/chargebee/LICENSE
* Version du connecteur : `0.1.0`
* Opérations : 377 générées, 143 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `business_rules` | `business_rule_activate` | `POST /business_rules/{business-rule-id}/activate` | write | — | json_pointer |
| `business_rules` | `business_rule_create` | `POST /business_rules` | write | — | json_pointer |
| `business_rules` | `business_rule_deactivate` | `POST /business_rules/{business-rule-id}/deactivate` | write | — | json_pointer |
| `business_rules` | `business_rule_delete` | `POST /business_rules/{business-rule-id}/delete` | write | — | json_pointer |
| `business_rules` | `business_rule_delete_draft` | `POST /business_rules/{business-rule-id}/delete_draft` | write | — | json_pointer |
| `business_rules` | `business_rule_draft_get` | `GET /business_rules/{business-rule-id}/draft` | read | — | json_pointer |
| `business_rules` | `business_rule_draft_update` | `POST /business_rules/{business-rule-id}/draft` | write | — | json_pointer |
| `business_rules` | `business_rule_get` | `GET /business_rules/{business-rule-id}` | read | — | json_pointer |
| `business_rules` | `business_rule_list` | `GET /business_rules` | read | cursor_param | json_pointer |
| `business_rules` | `business_rule_release` | `POST /business_rules/{business-rule-id}/release` | write | — | json_pointer |
| `business_rules` | `business_ruleset_activate` | `POST /business_rulesets/{business-ruleset-id}/activate` | write | — | json_pointer |
| `business_rules` | `business_ruleset_add_rules` | `POST /business_rulesets/{business-ruleset-id}/add_rules` | write | — | json_pointer |
| `business_rules` | `business_ruleset_create` | `POST /business_rulesets` | write | — | json_pointer |
| `business_rules` | `business_ruleset_deactivate` | `POST /business_rulesets/{business-ruleset-id}/deactivate` | write | — | json_pointer |
| `business_rules` | `business_ruleset_delete` | `POST /business_rulesets/{business-ruleset-id}/delete` | write | — | json_pointer |
| `business_rules` | `business_ruleset_get` | `GET /business_rulesets/{business-ruleset-id}` | read | — | json_pointer |
| `business_rules` | `business_ruleset_list` | `GET /business_rulesets` | read | cursor_param | json_pointer |
| `business_rules` | `business_ruleset_remove_rules` | `POST /business_rulesets/{business-ruleset-id}/remove_rules` | write | — | json_pointer |
| `business_rules` | `business_ruleset_rule_list` | `GET /business_rulesets/{business-ruleset-id}/rules` | read | — | json_pointer |
| `business_rules` | `business_ruleset_update` | `POST /business_rulesets/{business-ruleset-id}` | write | — | json_pointer |
| `catalog` | `attached_item_delete` | `POST /attached_items/{attached-item-id}/delete` | write | — | json_pointer |
| `catalog` | `attached_item_get` | `GET /attached_items/{attached-item-id}` | read | — | json_pointer |
| `catalog` | `attached_item_update` | `POST /attached_items/{attached-item-id}` | write | — | json_pointer |
| `catalog` | `differential_price_delete` | `POST /differential_prices/{differential-price-id}/delete` | write | — | json_pointer |
| `catalog` | `differential_price_get` | `GET /differential_prices/{differential-price-id}` | read | — | json_pointer |
| `catalog` | `differential_price_list` | `GET /differential_prices` | read | cursor_param | json_pointer |
| `catalog` | `differential_price_update` | `POST /differential_prices/{differential-price-id}` | write | — | json_pointer |
| `catalog` | `item_attached_item_create` | `POST /items/{item-id}/attached_items` | write | — | json_pointer |
| `catalog` | `item_attached_item_list` | `GET /items/{item-id}/attached_items` | read | cursor_param | json_pointer |
| `catalog` | `item_create` | `POST /items` | write | — | json_pointer |
| `catalog` | `item_delete` | `POST /items/{item-id}/delete` | write | — | json_pointer |
| `catalog` | `item_entitlement_list` | `GET /items/{item-id}/item_entitlements` | read | cursor_param | json_pointer |
| `catalog` | `item_entitlement_set` | `POST /items/{item-id}/item_entitlements` | write | — | json_pointer |
| `catalog` | `item_family_create` | `POST /item_families` | write | — | json_pointer |
| `catalog` | `item_family_delete` | `POST /item_families/{item-family-id}/delete` | write | — | json_pointer |
| `catalog` | `item_family_get` | `GET /item_families/{item-family-id}` | read | — | json_pointer |
| `catalog` | `item_family_list` | `GET /item_families` | read | cursor_param | json_pointer |
| `catalog` | `item_family_update` | `POST /item_families/{item-family-id}` | write | — | json_pointer |
| `catalog` | `item_get` | `GET /items/{item-id}` | read | — | json_pointer |
| `catalog` | `item_list` | `GET /items` | read | cursor_param | json_pointer |
| `catalog` | `item_price_applicable_item_list` | `GET /item_prices/{item-price-id}/applicable_items` | read | cursor_param | json_pointer |
| `catalog` | `item_price_applicable_item_price_list` | `GET /item_prices/{item-price-id}/applicable_item_prices` | read | cursor_param | json_pointer |
| `catalog` | `item_price_create` | `POST /item_prices` | write | — | json_pointer |
| `catalog` | `item_price_delete` | `POST /item_prices/{item-price-id}/delete` | write | — | json_pointer |
| `catalog` | `item_price_differential_price_create` | `POST /item_prices/{item-price-id}/differential_prices` | write | — | json_pointer |
| `catalog` | `item_price_get` | `GET /item_prices/{item-price-id}` | read | — | json_pointer |
| `catalog` | `item_price_list` | `GET /item_prices` | read | cursor_param | json_pointer |
| `catalog` | `item_price_update` | `POST /item_prices/{item-price-id}` | write | — | json_pointer |
| `catalog` | `item_update` | `POST /items/{item-id}` | write | — | json_pointer |
| `catalog` | `price_ramp_create` | `POST /price_ramps` | write | — | json_pointer |
| `catalog` | `price_ramp_delete` | `POST /price_ramps/{price-ramp-id}/delete` | write | — | json_pointer |
| `catalog` | `price_ramp_get` | `GET /price_ramps/{price-ramp-id}` | read | — | json_pointer |
| `catalog` | `price_ramp_list` | `GET /price_ramps` | read | cursor_param | json_pointer |
| `catalog` | `price_ramp_update` | `POST /price_ramps/{price-ramp-id}` | write | — | json_pointer |
| `catalog` | `price_variant_create` | `POST /price_variants` | write | — | json_pointer |
| `catalog` | `price_variant_delete` | `POST /price_variants/{price-variant-id}/delete` | write | — | json_pointer |
| `catalog` | `price_variant_get` | `GET /price_variants/{price-variant-id}` | read | — | json_pointer |
| `catalog` | `price_variant_list` | `GET /price_variants` | read | cursor_param | json_pointer |
| `catalog` | `price_variant_update` | `POST /price_variants/{price-variant-id}` | write | — | json_pointer |
| `catalog` | `product_create` | `POST /products` | write | — | json_pointer |
| `catalog` | `product_delete` | `POST /products/{product-id}/delete` | write | — | json_pointer |
| `catalog` | `product_get` | `GET /products/{product-id}` | read | — | json_pointer |
| `catalog` | `product_list` | `GET /products` | read | cursor_param | json_pointer |
| `catalog` | `product_update` | `POST /products/{product-id}` | write | — | json_pointer |
| `catalog` | `product_update_options` | `POST /products/{product-id}/update_options` | write | — | json_pointer |
| `catalog` | `product_variant_create` | `POST /products/{product-id}/variants` | write | — | json_pointer |
| `catalog` | `product_variant_delete` | `POST /variants/{product-variant-id}/delete` | write | — | json_pointer |
| `catalog` | `product_variant_get` | `GET /variants/{product-variant-id}` | read | — | json_pointer |
| `catalog` | `product_variant_list` | `GET /products/{product-id}/variants` | read | cursor_param | json_pointer |
| `catalog` | `product_variant_update` | `POST /variants/{product-variant-id}` | write | — | json_pointer |
| `coupons` | `coupon_code_archive` | `POST /coupon_codes/{coupon-code-code}/archive` | write | — | json_pointer |
| `coupons` | `coupon_code_get` | `GET /coupon_codes/{coupon-code-code}` | read | — | json_pointer |
| `coupons` | `coupon_code_list` | `GET /coupon_codes` | read | cursor_param | json_pointer |
| `coupons` | `coupon_copy` | `POST /coupons/copy` | write | — | json_pointer |
| `coupons` | `coupon_create` | `POST /coupons/create_for_items` | write | — | json_pointer |
| `coupons` | `coupon_delete` | `POST /coupons/{coupon-id}/delete` | write | — | json_pointer |
| `coupons` | `coupon_get` | `GET /coupons/{coupon-id}` | read | — | json_pointer |
| `coupons` | `coupon_list` | `GET /coupons` | read | cursor_param | json_pointer |
| `coupons` | `coupon_set_add_codes` | `POST /coupon_sets/{coupon-set-id}/add_coupon_codes` | write | — | json_pointer |
| `coupons` | `coupon_set_create` | `POST /coupon_sets` | write | — | json_pointer |
| `coupons` | `coupon_set_delete` | `POST /coupon_sets/{coupon-set-id}/delete` | write | — | json_pointer |
| `coupons` | `coupon_set_delete_unused_codes` | `POST /coupon_sets/{coupon-set-id}/delete_unused_coupon_codes` | write | — | json_pointer |
| `coupons` | `coupon_set_get` | `GET /coupon_sets/{coupon-set-id}` | read | — | json_pointer |
| `coupons` | `coupon_set_list` | `GET /coupon_sets` | read | cursor_param | json_pointer |
| `coupons` | `coupon_set_update` | `POST /coupon_sets/{coupon-set-id}/update` | write | — | json_pointer |
| `coupons` | `coupon_unarchive` | `POST /coupons/{coupon-id}/unarchive` | write | — | json_pointer |
| `coupons` | `coupon_update` | `POST /coupons/{coupon-id}/update_for_items` | write | — | json_pointer |
| `credit_notes` | `credit_note_create` | `POST /credit_notes` | write | — | json_pointer |
| `credit_notes` | `credit_note_delete` | `POST /credit_notes/{credit-note-id}/delete` | write | — | json_pointer |
| `credit_notes` | `credit_note_get` | `GET /credit_notes/{credit-note-id}` | read | — | json_pointer |
| `credit_notes` | `credit_note_import` | `POST /credit_notes/import_credit_note` | write | — | json_pointer |
| `credit_notes` | `credit_note_list` | `GET /credit_notes` | read | cursor_param | json_pointer |
| `credit_notes` | `credit_note_record_refund` | `POST /credit_notes/{credit-note-id}/record_refund` | write | — | json_pointer |
| `credit_notes` | `credit_note_refund` | `POST /credit_notes/{credit-note-id}/refund` | write | — | json_pointer |
| `credit_notes` | `credit_note_remove_tax_withheld_refund` | `POST /credit_notes/{credit-note-id}/remove_tax_withheld_refund` | write | — | json_pointer |
| `credit_notes` | `credit_note_resend_einvoice` | `POST /credit_notes/{credit-note-id}/resend_einvoice` | write | — | json_pointer |
| `credit_notes` | `credit_note_send_einvoice` | `POST /credit_notes/{credit-note-id}/send_einvoice` | write | — | json_pointer |
| `credit_notes` | `credit_note_update` | `POST /credit_notes/{credit-note-id}/update` | write | — | json_pointer |
| `credit_notes` | `credit_note_void` | `POST /credit_notes/{credit-note-id}/void` | write | — | json_pointer |
| `credits` | `credit_unit_archive` | `POST /credit_units/{credit-unit-id}/archive_command` | write | — | json_pointer |
| `credits` | `credit_unit_create` | `POST /credit_units` | write | — | json_pointer |
| `credits` | `credit_unit_list` | `GET /credit_units` | read | cursor_param | json_pointer |
| `credits` | `credit_unit_reactivate` | `POST /credit_units/{credit-unit-id}/reactivate_command` | write | — | json_pointer |
| `credits` | `credit_unit_update` | `POST /credit_units/{credit-unit-id}` | write | — | json_pointer |
| `credits` | `grant_block_list` | `GET /grant_blocks` | read | cursor_param | json_pointer |
| `credits` | `ledger_account_balance_list` | `GET /ledger_account_balances` | read | cursor_param | json_pointer |
| `credits` | `ledger_account_balance_update_overdraft_limit` | `POST /ledger_account_balances/update_overdraft_limit` | write | — | json_pointer |
| `credits` | `ledger_entry_list` | `GET /ledger_entries` | read | cursor_param | json_pointer |
| `credits` | `ledger_operation_allocate` | `POST /ledger_operations/allocate` | write | — | json_pointer |
| `credits` | `ledger_operation_authorize` | `POST /ledger_operations/authorize` | write | — | json_pointer |
| `credits` | `ledger_operation_capture` | `POST /ledger_operations/capture` | write | — | json_pointer |
| `credits` | `ledger_operation_capture_authorization` | `POST /ledger_operations/capture_authorization` | write | — | json_pointer |
| `credits` | `ledger_operation_get` | `GET /ledger_operations/{ledger-operation-id}` | read | — | json_pointer |
| `credits` | `ledger_operation_list` | `GET /ledger_operations` | read | cursor_param | json_pointer |
| `credits` | `ledger_operation_release_authorization` | `POST /ledger_operations/release_authorization` | write | — | json_pointer |
| `credits` | `promotional_credit_add` | `POST /promotional_credits/add` | write | — | json_pointer |
| `credits` | `promotional_credit_deduct` | `POST /promotional_credits/deduct` | write | — | json_pointer |
| `credits` | `promotional_credit_get` | `GET /promotional_credits/{account-credit-id}` | read | — | json_pointer |
| `credits` | `promotional_credit_list` | `GET /promotional_credits` | read | cursor_param | json_pointer |
| `credits` | `promotional_credit_set` | `POST /promotional_credits/set` | write | — | json_pointer |
| `credits` | `promotional_grant_create` | `POST /promotional_grants` | write | — | json_pointer |
| `customers` | `customer_add_contact` | `POST /customers/{customer-id}/add_contact` | write | — | json_pointer |
| `customers` | `customer_assign_payment_role` | `POST /customers/{customer-id}/assign_payment_role` | write | — | json_pointer |
| `customers` | `customer_change_billing_date` | `POST /customers/{customer-id}/change_billing_date` | write | — | json_pointer |
| `customers` | `customer_clear_personal_data` | `POST /customers/{customer-id}/clear_personal_data` | write | — | json_pointer |
| `customers` | `customer_collect_payment` | `POST /customers/{customer-id}/collect_payment` | write | — | json_pointer |
| `customers` | `customer_contact_list` | `GET /customers/{customer-id}/contacts` | read | cursor_param | json_pointer |
| `customers` | `customer_create` | `POST /customers` | write | — | json_pointer |
| `customers` | `customer_delete` | `POST /customers/{customer-id}/delete` | write | — | json_pointer |
| `customers` | `customer_delete_contact` | `POST /customers/{customer-id}/delete_contact` | write | — | json_pointer |
| `customers` | `customer_delete_relationship` | `POST /customers/{customer-id}/delete_relationship` | write | — | json_pointer |
| `customers` | `customer_email_log_list` | `GET /customers/{customer-id}/email_logs` | read | cursor_param | json_pointer |
| `customers` | `customer_entitlement_list` | `GET /customers/{customer-id}/customer_entitlements` | read | cursor_param | json_pointer |
| `customers` | `customer_get` | `GET /customers/{customer-id}` | read | — | json_pointer |
| `customers` | `customer_hierarchy_detail_list` | `GET /customers/{customer-id}/hierarchy_detail` | read | cursor_param | json_pointer |
| `customers` | `customer_hierarchy_get` | `GET /customers/{customer-id}/hierarchy` | read | — | json_pointer |
| `customers` | `customer_list` | `GET /customers` | read | cursor_param | json_pointer |
| `customers` | `customer_merge` | `POST /customers/merge` | write | — | json_pointer |
| `customers` | `customer_record_excess_payment` | `POST /customers/{customer-id}/record_excess_payment` | write | — | json_pointer |
| `customers` | `customer_relationship_set` | `POST /customers/{customer-id}/relationships` | write | — | json_pointer |
| `customers` | `customer_subscription_create` | `POST /customers/{customer-id}/subscription_for_items` | write | — | json_pointer |
| `customers` | `customer_subscription_create_estimate` | `POST /customers/{customer-id}/create_subscription_for_items_estimate` | read | — | json_pointer |
| `customers` | `customer_subscription_import` | `POST /customers/{customer-id}/import_for_items` | write | — | json_pointer |
| `customers` | `customer_subscription_quote_create` | `POST /customers/{customer-id}/create_subscription_quote_for_items` | write | — | json_pointer |
| `customers` | `customer_upcoming_invoices_estimate` | `GET /customers/{customer-id}/upcoming_invoices_estimate` | read | — | json_pointer |
| `customers` | `customer_update` | `POST /customers/{customer-id}` | write | — | json_pointer |
| `customers` | `customer_update_billing_info` | `POST /customers/{customer-id}/update_billing_info` | write | — | json_pointer |
| `customers` | `customer_update_contact` | `POST /customers/{customer-id}/update_contact` | write | — | json_pointer |
| `customers` | `customer_update_hierarchy_settings` | `POST /customers/{customer-id}/update_hierarchy_settings` | write | — | json_pointer |
| `entitlements` | `entitlement_create` | `POST /entitlements` | write | — | json_pointer |
| `entitlements` | `entitlement_list` | `GET /entitlements` | read | cursor_param | json_pointer |
| `entitlements` | `feature_activate` | `POST /features/{feature-id}/activate_command` | write | — | json_pointer |
| `entitlements` | `feature_archive` | `POST /features/{feature-id}/archive_command` | write | — | json_pointer |
| `entitlements` | `feature_create` | `POST /features` | write | — | json_pointer |
| `entitlements` | `feature_delete` | `POST /features/{feature-id}/delete` | write | — | json_pointer |
| `entitlements` | `feature_get` | `GET /features/{feature-id}` | read | — | json_pointer |
| `entitlements` | `feature_item_entitlement_list` | `GET /features/{feature-id}/item_entitlements` | read | cursor_param | json_pointer |
| `entitlements` | `feature_item_entitlement_set` | `POST /features/{feature-id}/item_entitlements` | write | — | json_pointer |
| `entitlements` | `feature_list` | `GET /features` | read | cursor_param | json_pointer |
| `entitlements` | `feature_reactivate` | `POST /features/{feature-id}/reactivate_command` | write | — | json_pointer |
| `entitlements` | `feature_update` | `POST /features/{feature-id}` | write | — | json_pointer |
| `entitlements` | `rule_get` | `GET /rules/{rule-id}` | read | — | json_pointer |
| `estimates` | `estimate_gift_create` | `POST /estimates/gift_subscription_for_items` | read | — | json_pointer |
| `estimates` | `estimate_invoice_create` | `POST /estimates/create_invoice_for_items` | read | — | json_pointer |
| `estimates` | `estimate_payment_schedules` | `POST /estimates/payment_schedules` | read | — | json_pointer |
| `estimates` | `estimate_subscription_create` | `POST /estimates/create_subscription_for_items` | read | — | json_pointer |
| `estimates` | `estimate_subscription_update` | `POST /estimates/update_subscription_for_items` | read | — | json_pointer |
| `invoices` | `collections_payment_promise_cancel` | `POST /collections_payment_promises/{collections-payment-promise-id}/cancel` | write | — | json_pointer |
| `invoices` | `collections_payment_promise_create` | `POST /collections_payment_promises` | write | — | json_pointer |
| `invoices` | `collections_payment_promise_get` | `GET /collections_payment_promises/{collections-payment-promise-id}` | read | — | json_pointer |
| `invoices` | `collections_payment_promise_list` | `GET /collections_payment_promises` | read | cursor_param | json_pointer |
| `invoices` | `collections_payment_promise_update` | `POST /collections_payment_promises/{collections-payment-promise-id}` | write | — | json_pointer |
| `invoices` | `einvoice_get` | `GET /einvoices/{einvoice-id}` | read | — | json_pointer |
| `invoices` | `einvoice_list` | `GET /einvoices` | read | cursor_param | json_pointer |
| `invoices` | `invoice_add_charge` | `POST /invoices/{invoice-id}/add_charge` | write | — | json_pointer |
| `invoices` | `invoice_add_charge_item` | `POST /invoices/{invoice-id}/add_charge_item` | write | — | json_pointer |
| `invoices` | `invoice_apply_credits` | `POST /invoices/{invoice-id}/apply_credits` | write | — | json_pointer |
| `invoices` | `invoice_apply_payment_schedule_scheme` | `POST /invoices/{invoice-id}/apply_payment_schedule_scheme` | write | — | json_pointer |
| `invoices` | `invoice_apply_payments` | `POST /invoices/{invoice-id}/apply_payments` | write | — | json_pointer |
| `invoices` | `invoice_close` | `POST /invoices/{invoice-id}/close` | write | — | json_pointer |
| `invoices` | `invoice_collect_payment` | `POST /invoices/{invoice-id}/collect_payment` | write | — | json_pointer |
| `invoices` | `invoice_create` | `POST /invoices/create_for_charge_items_and_charges` | write | — | json_pointer |
| `invoices` | `invoice_delete` | `POST /invoices/{invoice-id}/delete` | write | — | json_pointer |
| `invoices` | `invoice_delete_line_items` | `POST /invoices/{invoice-id}/delete_line_items` | write | — | json_pointer |
| `invoices` | `invoice_get` | `GET /invoices/{invoice-id}` | read | — | json_pointer |
| `invoices` | `invoice_import` | `POST /invoices/import_invoice` | write | — | json_pointer |
| `invoices` | `invoice_list` | `GET /invoices` | read | cursor_param | json_pointer |
| `invoices` | `invoice_pause_dunning` | `POST /invoices/{invoice-id}/pause_dunning` | write | — | json_pointer |
| `invoices` | `invoice_payment_list` | `GET /invoices/{invoice-id}/payments` | read | cursor_param | json_pointer |
| `invoices` | `invoice_payment_reference_number_list` | `GET /invoices/payment_reference_numbers` | read | cursor_param | json_pointer |
| `invoices` | `invoice_payment_schedule_list` | `GET /invoices/{invoice-id}/payment_schedules` | read | — | json_pointer |
| `invoices` | `invoice_record_payment` | `POST /invoices/{invoice-id}/record_payment` | write | — | json_pointer |
| `invoices` | `invoice_record_refund` | `POST /invoices/{invoice-id}/record_refund` | write | — | json_pointer |
| `invoices` | `invoice_record_tax_withheld` | `POST /invoices/{invoice-id}/record_tax_withheld` | write | — | json_pointer |
| `invoices` | `invoice_refund` | `POST /invoices/{invoice-id}/refund` | write | — | json_pointer |
| `invoices` | `invoice_remove_credit_note` | `POST /invoices/{invoice-id}/remove_credit_note` | write | — | json_pointer |
| `invoices` | `invoice_remove_payment` | `POST /invoices/{invoice-id}/remove_payment` | write | — | json_pointer |
| `invoices` | `invoice_remove_payment_schedule_scheme` | `POST /invoices/{invoice-id}/remove_payment_schedule_scheme` | write | — | json_pointer |
| `invoices` | `invoice_remove_tax_withheld` | `POST /invoices/{invoice-id}/remove_tax_withheld` | write | — | json_pointer |
| `invoices` | `invoice_resend_einvoice` | `POST /invoices/{invoice-id}/resend_einvoice` | write | — | json_pointer |
| `invoices` | `invoice_resume_dunning` | `POST /invoices/{invoice-id}/resume_dunning` | write | — | json_pointer |
| `invoices` | `invoice_retry_context_list` | `GET /invoice_retry_contexts` | read | cursor_param | json_pointer |
| `invoices` | `invoice_send_einvoice` | `POST /invoices/{invoice-id}/send_einvoice` | write | — | json_pointer |
| `invoices` | `invoice_stop_dunning` | `POST /invoices/{invoice-id}/stop_dunning` | write | — | json_pointer |
| `invoices` | `invoice_sync_usages` | `POST /invoices/{invoice-id}/sync_usages` | write | — | json_pointer |
| `invoices` | `invoice_update_details` | `POST /invoices/{invoice-id}/update_details` | write | — | json_pointer |
| `invoices` | `invoice_void` | `POST /invoices/{invoice-id}/void` | write | — | json_pointer |
| `invoices` | `invoice_void_before_capture` | `POST /invoices/{invoice-id}/void_before_capture` | write | — | json_pointer |
| `invoices` | `invoice_write_off` | `POST /invoices/{invoice-id}/write_off` | write | — | json_pointer |
| `invoices` | `payment_schedule_list` | `GET /payment_schedules` | read | cursor_param | json_pointer |
| `invoices` | `payment_schedule_scheme_create` | `POST /payment_schedule_schemes` | write | — | json_pointer |
| `invoices` | `payment_schedule_scheme_delete` | `POST /payment_schedule_schemes/{payment-schedule-scheme-id}/delete` | write | — | json_pointer |
| `invoices` | `payment_schedule_scheme_get` | `GET /payment_schedule_schemes/{payment-schedule-scheme-id}` | read | — | json_pointer |
| `invoices` | `payment_schedule_scheme_list` | `GET /payment_schedule_schemes` | read | cursor_param | json_pointer |
| `invoices` | `retry_segment_get` | `GET /retry_segments/{retry-segment-id}` | read | — | json_pointer |
| `invoices` | `retry_segment_list` | `GET /retry_segments` | read | cursor_param | json_pointer |
| `invoices` | `unbilled_charge_create` | `POST /unbilled_charges` | write | — | json_pointer |
| `invoices` | `unbilled_charge_delete` | `POST /unbilled_charges/{unbilled-charge-id}/delete` | write | — | json_pointer |
| `invoices` | `unbilled_charge_invoice` | `POST /unbilled_charges/invoice_unbilled_charges` | write | — | json_pointer |
| `invoices` | `unbilled_charge_invoice_estimate` | `POST /unbilled_charges/invoice_now_estimate` | read | — | json_pointer |
| `invoices` | `unbilled_charge_list` | `GET /unbilled_charges` | read | cursor_param | json_pointer |
| `omnichannel` | `omnichannel_one_time_order_get` | `GET /omnichannel_one_time_orders/{omnichannel-one-time-order-id}` | read | — | json_pointer |
| `omnichannel` | `omnichannel_one_time_order_list` | `GET /omnichannel_one_time_orders` | read | cursor_param | json_pointer |
| `omnichannel` | `omnichannel_subscription_get` | `GET /omnichannel_subscriptions/{omnichannel-subscription-id}` | read | — | json_pointer |
| `omnichannel` | `omnichannel_subscription_item_scheduled_change_list` | `GET /omnichannel_subscription_items/{omnichannel-subscription-item-id}/scheduled_changes` | read | cursor_param | json_pointer |
| `omnichannel` | `omnichannel_subscription_list` | `GET /omnichannel_subscriptions` | read | cursor_param | json_pointer |
| `omnichannel` | `omnichannel_subscription_move` | `POST /omnichannel_subscriptions/{omnichannel-subscription-id}/move` | write | — | json_pointer |
| `omnichannel` | `omnichannel_subscription_transaction_list` | `GET /omnichannel_subscriptions/{omnichannel-subscription-id}/omnichannel_transactions` | read | cursor_param | json_pointer |
| `orders` | `gift_cancel` | `POST /gifts/{gift-id}/cancel` | write | — | json_pointer |
| `orders` | `gift_claim` | `POST /gifts/{gift-id}/claim` | write | — | json_pointer |
| `orders` | `gift_create` | `POST /gifts/create_for_items` | write | — | json_pointer |
| `orders` | `gift_get` | `GET /gifts/{gift-id}` | read | — | json_pointer |
| `orders` | `gift_list` | `GET /gifts` | read | cursor_param | json_pointer |
| `orders` | `gift_update` | `POST /gifts/{gift-id}/update_gift` | write | — | json_pointer |
| `orders` | `order_assign_number` | `POST /orders/{order-id}/assign_order_number` | write | — | json_pointer |
| `orders` | `order_cancel` | `POST /orders/{order-id}/cancel` | write | — | json_pointer |
| `orders` | `order_create` | `POST /orders` | write | — | json_pointer |
| `orders` | `order_create_refundable_credit_note` | `POST /orders/{order-id}/create_refundable_credit_note` | write | — | json_pointer |
| `orders` | `order_delete` | `POST /orders/{order-id}/delete` | write | — | json_pointer |
| `orders` | `order_get` | `GET /orders/{order-id}` | read | — | json_pointer |
| `orders` | `order_import` | `POST /orders/import_order` | write | — | json_pointer |
| `orders` | `order_list` | `GET /orders` | read | cursor_param | json_pointer |
| `orders` | `order_reopen` | `POST /orders/{order-id}/reopen` | write | — | json_pointer |
| `orders` | `order_resend` | `POST /orders/{order-id}/resend` | write | — | json_pointer |
| `orders` | `order_update` | `POST /orders/{order-id}` | write | — | json_pointer |
| `orders` | `purchase_create` | `POST /purchases` | write | — | json_pointer |
| `orders` | `purchase_estimate` | `POST /purchases/estimate` | read | — | json_pointer |
| `quotes` | `quote_convert` | `POST /quotes/{quote-id}/convert` | write | — | json_pointer |
| `quotes` | `quote_create` | `POST /quotes/create_for_charge_items_and_charges` | write | — | json_pointer |
| `quotes` | `quote_delete` | `POST /quotes/{quote-id}/delete` | write | — | json_pointer |
| `quotes` | `quote_edit` | `POST /quotes/{quote-id}/edit_for_charge_items_and_charges` | write | — | json_pointer |
| `quotes` | `quote_entitlement_list` | `GET /quotes/{quote-id}/quote_entitlements` | read | cursor_param | json_pointer |
| `quotes` | `quote_extend_expiry_date` | `POST /quotes/{quote-id}/extend_expiry_date` | write | — | json_pointer |
| `quotes` | `quote_get` | `GET /quotes/{quote-id}` | read | — | json_pointer |
| `quotes` | `quote_line_group_list` | `GET /quotes/{quote-id}/quote_line_groups` | read | cursor_param | json_pointer |
| `quotes` | `quote_list` | `GET /quotes` | read | cursor_param | json_pointer |
| `quotes` | `quote_subscription_create_edit` | `POST /quotes/{quote-id}/edit_create_subscription_quote_for_items` | write | — | json_pointer |
| `quotes` | `quote_subscription_update_create` | `POST /quotes/update_subscription_quote_for_items` | write | — | json_pointer |
| `quotes` | `quote_subscription_update_edit` | `POST /quotes/{quote-id}/edit_update_subscription_quote_for_items` | write | — | json_pointer |
| `quotes` | `quote_update_status` | `POST /quotes/{quote-id}/update_status` | write | — | json_pointer |
| `site` | `address_create` | `POST /addresses` | write | — | json_pointer |
| `site` | `address_list` | `GET /addresses` | read | — | json_pointer |
| `site` | `business_entity_create` | `POST /business_entities` | write | — | json_pointer |
| `site` | `business_entity_get` | `GET /business_entities/{business-entity-id}` | read | — | json_pointer |
| `site` | `business_entity_list` | `GET /business_entities` | read | cursor_param | json_pointer |
| `site` | `business_entity_transfer` | `POST /business_entities/transfers` | write | — | json_pointer |
| `site` | `business_entity_transfer_list` | `GET /business_entities/transfers` | read | cursor_param | json_pointer |
| `site` | `business_entity_update` | `POST /business_entities/{business-entity-id}` | write | — | json_pointer |
| `site` | `comment_create` | `POST /comments` | write | — | json_pointer |
| `site` | `comment_delete` | `POST /comments/{comment-id}/delete` | write | — | json_pointer |
| `site` | `comment_get` | `GET /comments/{comment-id}` | read | — | json_pointer |
| `site` | `comment_list` | `GET /comments` | read | cursor_param | json_pointer |
| `site` | `configuration_list` | `GET /configurations` | read | — | json_pointer |
| `site` | `csv_tax_rule_create` | `POST /csv_tax_rules` | write | — | json_pointer |
| `site` | `currency_add_schedule` | `POST /currencies/{site-currency-id}/add_schedule` | write | — | json_pointer |
| `site` | `currency_create` | `POST /currencies` | write | — | json_pointer |
| `site` | `currency_get` | `GET /currencies/{site-currency-id}` | read | — | json_pointer |
| `site` | `currency_list` | `GET /currencies/list` | read | cursor_param | json_pointer |
| `site` | `currency_remove_schedule` | `POST /currencies/{site-currency-id}/remove_schedule` | write | — | json_pointer |
| `site` | `currency_update` | `POST /currencies/{site-currency-id}` | write | — | json_pointer |
| `site` | `custom_field_config_get` | `GET /custom_field_configs/retrieve` | read | — | json_pointer |
| `site` | `custom_field_config_list` | `GET /custom_field_configs` | read | cursor_param | json_pointer |
| `site` | `event_get` | `GET /events/{event-id}` | read | — | json_pointer |
| `site` | `event_list` | `GET /events` | read | cursor_param | json_pointer |
| `site` | `organization_detail_create` | `POST /organization_details` | write | — | json_pointer |
| `site` | `organization_detail_get` | `GET /organization_details/{organization-detail-id}` | read | — | json_pointer |
| `site` | `organization_detail_list` | `GET /organization_details` | read | cursor_param | json_pointer |
| `site` | `preference_definition_list` | `GET /preferences/definitions` | read | — | json_pointer |
| `site` | `preference_list` | `GET /preferences` | read | — | json_pointer |
| `site` | `preference_set` | `POST /preferences` | write | — | json_pointer |
| `subscriptions` | `ramp_delete` | `POST /ramps/{ramp-id}/delete` | write | — | json_pointer |
| `subscriptions` | `ramp_get` | `GET /ramps/{ramp-id}` | read | — | json_pointer |
| `subscriptions` | `ramp_list` | `GET /ramps` | read | cursor_param | json_pointer |
| `subscriptions` | `ramp_update` | `POST /ramps/{ramp-id}/update` | write | — | json_pointer |
| `subscriptions` | `subscription_add_charge_at_term_end` | `POST /subscriptions/{subscription-id}/add_charge_at_term_end` | write | — | json_pointer |
| `subscriptions` | `subscription_advance_invoice_estimate` | `POST /subscriptions/{subscription-id}/advance_invoice_estimate` | read | — | json_pointer |
| `subscriptions` | `subscription_advance_invoice_schedule_get` | `GET /subscriptions/{subscription-id}/retrieve_advance_invoice_schedule` | read | — | json_pointer |
| `subscriptions` | `subscription_alert_status_list` | `GET /subscriptions/{subscription-id}/alert_statuses` | read | cursor_param | json_pointer |
| `subscriptions` | `subscription_applicable_alert_list` | `GET /subscriptions/{subscription-id}/applicable_alerts` | read | cursor_param | json_pointer |
| `subscriptions` | `subscription_cancel` | `POST /subscriptions/{subscription-id}/cancel_for_items` | write | — | json_pointer |
| `subscriptions` | `subscription_cancel_estimate` | `POST /subscriptions/{subscription-id}/cancel_subscription_for_items_estimate` | read | — | json_pointer |
| `subscriptions` | `subscription_change_term_end` | `POST /subscriptions/{subscription-id}/change_term_end` | write | — | json_pointer |
| `subscriptions` | `subscription_change_term_end_estimate` | `POST /subscriptions/{subscription-id}/change_term_end_estimate` | read | — | json_pointer |
| `subscriptions` | `subscription_charge_future_renewals` | `POST /subscriptions/{subscription-id}/charge_future_renewals` | write | — | json_pointer |
| `subscriptions` | `subscription_contract_term_list` | `GET /subscriptions/{subscription-id}/contract_terms` | read | cursor_param | json_pointer |
| `subscriptions` | `subscription_credit_rate_list` | `GET /subscriptions/{subscription-id}/credit_rates` | read | cursor_param | json_pointer |
| `subscriptions` | `subscription_delete` | `POST /subscriptions/{subscription-id}/delete` | write | — | json_pointer |
| `subscriptions` | `subscription_discount_list` | `GET /subscriptions/{subscription-id}/discounts` | read | cursor_param | json_pointer |
| `subscriptions` | `subscription_edit_advance_invoice_schedule` | `POST /subscriptions/{subscription-id}/edit_advance_invoice_schedule` | write | — | json_pointer |
| `subscriptions` | `subscription_entitlement_list` | `GET /subscriptions/{subscription-id}/subscription_entitlements` | read | cursor_param | json_pointer |
| `subscriptions` | `subscription_entitlement_override_list` | `GET /subscriptions/{subscription-id}/entitlement_overrides` | read | cursor_param | json_pointer |
| `subscriptions` | `subscription_entitlement_override_set` | `POST /subscriptions/{subscription-id}/entitlement_overrides` | write | — | json_pointer |
| `subscriptions` | `subscription_entitlement_set_availability` | `POST /subscriptions/{subscription-id}/subscription_entitlements/set_availability` | write | — | json_pointer |
| `subscriptions` | `subscription_get` | `GET /subscriptions/{subscription-id}` | read | — | json_pointer |
| `subscriptions` | `subscription_import_contract_term` | `POST /subscriptions/{subscription-id}/import_contract_term` | write | — | json_pointer |
| `subscriptions` | `subscription_import_unbilled_charges` | `POST /subscriptions/{subscription-id}/import_unbilled_charges` | write | — | json_pointer |
| `subscriptions` | `subscription_list` | `GET /subscriptions` | read | cursor_param | json_pointer |
| `subscriptions` | `subscription_move` | `POST /subscriptions/{subscription-id}/move` | write | — | json_pointer |
| `subscriptions` | `subscription_override_billing_profile` | `POST /subscriptions/{subscription-id}/override_billing_profile` | write | — | json_pointer |
| `subscriptions` | `subscription_pause` | `POST /subscriptions/{subscription-id}/pause` | write | — | json_pointer |
| `subscriptions` | `subscription_pause_estimate` | `POST /subscriptions/{subscription-id}/pause_subscription_estimate` | read | — | json_pointer |
| `subscriptions` | `subscription_ramp_create` | `POST /subscriptions/{subscription-id}/create_ramp` | write | — | json_pointer |
| `subscriptions` | `subscription_reactivate` | `POST /subscriptions/{subscription-id}/reactivate` | write | — | json_pointer |
| `subscriptions` | `subscription_regenerate_invoice` | `POST /subscriptions/{subscription-id}/regenerate_invoice` | write | — | json_pointer |
| `subscriptions` | `subscription_regenerate_invoice_estimate` | `POST /subscriptions/{subscription-id}/regenerate_invoice_estimate` | read | — | json_pointer |
| `subscriptions` | `subscription_remove_advance_invoice_schedule` | `POST /subscriptions/{subscription-id}/remove_advance_invoice_schedule` | write | — | json_pointer |
| `subscriptions` | `subscription_remove_coupons` | `POST /subscriptions/{subscription-id}/remove_coupons` | write | — | json_pointer |
| `subscriptions` | `subscription_remove_scheduled_cancellation` | `POST /subscriptions/{subscription-id}/remove_scheduled_cancellation` | write | — | json_pointer |
| `subscriptions` | `subscription_remove_scheduled_changes` | `POST /subscriptions/{subscription-id}/remove_scheduled_changes` | write | — | json_pointer |
| `subscriptions` | `subscription_remove_scheduled_pause` | `POST /subscriptions/{subscription-id}/remove_scheduled_pause` | write | — | json_pointer |
| `subscriptions` | `subscription_remove_scheduled_resumption` | `POST /subscriptions/{subscription-id}/remove_scheduled_resumption` | write | — | json_pointer |
| `subscriptions` | `subscription_renewal_estimate` | `GET /subscriptions/{subscription-id}/renewal_estimate` | read | — | json_pointer |
| `subscriptions` | `subscription_resume` | `POST /subscriptions/{subscription-id}/resume` | write | — | json_pointer |
| `subscriptions` | `subscription_resume_estimate` | `POST /subscriptions/{subscription-id}/resume_subscription_estimate` | read | — | json_pointer |
| `subscriptions` | `subscription_scheduled_change_list` | `GET /subscriptions/{subscription-id}/scheduled_changes` | read | — | json_pointer |
| `subscriptions` | `subscription_update` | `POST /subscriptions/{subscription-id}/update_for_items` | write | — | json_pointer |
| `subscriptions` | `subscription_update_scheduled_changes` | `POST /subscriptions/{subscription-id}/update_scheduled_changes` | write | — | json_pointer |
| `subscriptions` | `subscription_usage_charge_list` | `GET /subscriptions/{subscription-id}/usage_charges` | read | cursor_param | json_pointer |
| `subscriptions` | `subscription_usage_create` | `POST /subscriptions/{subscription-id}/usages` | write | — | json_pointer |
| `subscriptions` | `subscription_usage_delete` | `POST /subscriptions/{subscription-id}/delete_usage` | write | — | json_pointer |
| `subscriptions` | `subscription_usage_list` | `GET /subscriptions/{subscription-id}/usages` | read | — | json_pointer |
| `subscriptions` | `subscription_usage_summary_get` | `GET /subscriptions/{subscription-id}/usage_summary` | read | cursor_param | json_pointer |
| `subscriptions` | `subscription_with_scheduled_changes_get` | `GET /subscriptions/{subscription-id}/retrieve_with_scheduled_changes` | read | — | json_pointer |
| `transactions` | `dispute_get` | `GET /disputes/{dispute-id}` | read | — | json_pointer |
| `transactions` | `dispute_list` | `GET /disputes` | read | cursor_param | json_pointer |
| `transactions` | `transaction_create_authorization` | `POST /transactions/create_authorization` | write | — | json_pointer |
| `transactions` | `transaction_delete_offline` | `POST /transactions/{transaction-id}/delete_offline_transaction` | write | — | json_pointer |
| `transactions` | `transaction_get` | `GET /transactions/{transaction-id}` | read | — | json_pointer |
| `transactions` | `transaction_list` | `GET /transactions` | read | cursor_param | json_pointer |
| `transactions` | `transaction_reconcile` | `POST /transactions/{transaction-id}/reconcile` | write | — | json_pointer |
| `transactions` | `transaction_record_refund` | `POST /transactions/{transaction-id}/record_refund` | write | — | json_pointer |
| `transactions` | `transaction_refund` | `POST /transactions/{transaction-id}/refund` | write | — | json_pointer |
| `transactions` | `transaction_void` | `POST /transactions/{transaction-id}/void` | write | — | json_pointer |
| `usages` | `alert_create` | `POST /alerts` | write | — | json_pointer |
| `usages` | `alert_delete` | `POST /alerts/{alert-id}/delete` | write | — | json_pointer |
| `usages` | `alert_get` | `GET /alerts/{alert-id}` | read | — | json_pointer |
| `usages` | `alert_list` | `GET /alerts` | read | cursor_param | json_pointer |
| `usages` | `alert_status_list` | `GET /alerts/{alert-id}/alert_statuses` | read | cursor_param | json_pointer |
| `usages` | `alert_update` | `POST /alerts/{alert-id}` | write | — | json_pointer |
| `usages` | `meter_list` | `GET /meters` | read | cursor_param | json_pointer |
| `usages` | `metered_feature_archive` | `POST /metered_features/{metered-feature-id}/archive_command` | write | — | json_pointer |
| `usages` | `metered_feature_cancel_scheduled_credit_rate_change` | `POST /metered_features/{metered-feature-id}/cancel_scheduled_credit_rate_change` | write | — | json_pointer |
| `usages` | `metered_feature_cancel_scheduled_credit_rate_override_change` | `POST /metered_features/{metered-feature-id}/cancel_scheduled_credit_rate_override_change` | write | — | json_pointer |
| `usages` | `metered_feature_create` | `POST /metered_features` | write | — | json_pointer |
| `usages` | `metered_feature_credit_rate_create` | `POST /metered_features/{metered-feature-id}/create_credit_rate` | write | — | json_pointer |
| `usages` | `metered_feature_credit_rate_get` | `GET /metered_features/{metered-feature-id}/credit_rate` | read | — | json_pointer |
| `usages` | `metered_feature_credit_rate_override_get` | `GET /metered_features/{metered-feature-id}/credit_rate_override` | read | — | json_pointer |
| `usages` | `metered_feature_credit_rate_update` | `POST /metered_features/{metered-feature-id}/update_credit_rate` | write | — | json_pointer |
| `usages` | `metered_feature_credit_rate_version_list` | `GET /metered_features/{metered-feature-id}/credit_rate_versions` | read | cursor_param | json_pointer |
| `usages` | `metered_feature_delete` | `POST /metered_features/{metered-feature-id}/delete` | write | — | json_pointer |
| `usages` | `metered_feature_meter_configuration_list` | `GET /metered_features/{metered-feature-id}/meter_configurations` | read | cursor_param | json_pointer |
| `usages` | `metered_feature_meter_configuration_remove` | `POST /metered_features/{metered-feature-id}/meter_configurations/remove` | write | — | json_pointer |
| `usages` | `metered_feature_meter_configuration_set` | `POST /metered_features/{metered-feature-id}/meter_configurations` | write | — | json_pointer |
| `usages` | `metered_feature_reactivate` | `POST /metered_features/{metered-feature-id}/reactivate_command` | write | — | json_pointer |
| `usages` | `metered_feature_remove_credit_rate_override` | `POST /metered_features/{metered-feature-id}/remove_credit_rate_override` | write | — | json_pointer |
| `usages` | `metered_feature_set_credit_rate_override` | `POST /metered_features/{metered-feature-id}/set_credit_rate_override` | write | — | json_pointer |
| `usages` | `usage_list` | `GET /usages` | read | cursor_param | json_pointer |

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `GET /cards/{customer-id}` | moyen de paiement : carte, compte bancaire ou jeton de passerelle | réglages |
| `GET /credit_notes/{credit-note-id}/download_einvoice` | fichier rendu par une adresse de téléchargement signée | réglages |
| `GET /customers/{customer-id}/payment_vouchers` | bon de paiement (Boleto, Oxxo) : page et code à payer | réglages |
| `GET /exports/{export-id}` | fichier rendu par une adresse de téléchargement signée | réglages |
| `GET /full_exports/status` | fichier rendu par une adresse de téléchargement signée | réglages |
| `GET /gateway_request_logs` | journal brut des échanges avec la passerelle de paiement | réglages |
| `GET /gateway_request_logs/{gateway-request-log-log-id}` | journal brut des échanges avec la passerelle de paiement | réglages |
| `GET /gateway_webhook_logs` | journal brut des échanges avec la passerelle de paiement | réglages |
| `GET /gateway_webhook_logs/{gateway-webhook-log-webhook-id}` | journal brut des échanges avec la passerelle de paiement | réglages |
| `GET /hosted_pages` | page hébergée de paiement ou d'offre : lien personnel | réglages |
| `GET /hosted_pages/{hosted-page-id}` | page hébergée de paiement ou d'offre : lien personnel | réglages |
| `GET /invoices/{invoice-id}/download_einvoice` | fichier rendu par une adresse de téléchargement signée | réglages |
| `GET /invoices/{invoice-id}/payment_vouchers` | bon de paiement (Boleto, Oxxo) : page et code à payer | réglages |
| `GET /offer_fulfillments/{offer-fulfillment-id}` | offres affichées dans une application (hôte propre, page hébergée et adresse de redirection) | réglages |
| `GET /payment_intents/{payment-intent-id}` | jeton ou intention de paiement : donnée de paiement | réglages |
| `GET /payment_sources` | moyen de paiement : carte, compte bancaire ou jeton de passerelle | réglages |
| `GET /payment_sources/{cust-payment-source-id}` | moyen de paiement : carte, compte bancaire ou jeton de passerelle | réglages |
| `GET /payment_sources/{cust-payment-source-id}/gateway_payment_method_tokens` | moyen de paiement : carte, compte bancaire ou jeton de passerelle | réglages |
| `GET /payment_vouchers/{payment-voucher-id}` | bon de paiement (Boleto, Oxxo) : page et code à payer | réglages |
| `GET /pc2_migration_item_families` | migration de catalogue ou de site : opération d'exploitation | réglages |
| `GET /pc2_migration_item_families/{pc2-migration-item-family-id}` | migration de catalogue ou de site : opération d'exploitation | réglages |
| `GET /pc2_migration_item_prices` | migration de catalogue ou de site : opération d'exploitation | réglages |
| `GET /pc2_migration_item_prices/{pc2-migration-item-price-id}` | migration de catalogue ou de site : opération d'exploitation | réglages |
| `GET /pc2_migration_items` | migration de catalogue ou de site : opération d'exploitation | réglages |
| `GET /pc2_migration_items/applicable_items` | migration de catalogue ou de site : opération d'exploitation | réglages |
| `GET /pc2_migration_items/{pc2-migration-item-id}` | migration de catalogue ou de site : opération d'exploitation | réglages |
| `GET /pc2_migrations/{pc2-migration-id}` | migration de catalogue ou de site : opération d'exploitation | réglages |
| `GET /portal_sessions/{portal-session-id}` | accès au portail d'un client : lien et jeton personnels | réglages |
| `GET /recorded_purchases/{recorded-purchase-id}` | reçu d'achat d'une boutique d'applications : justificatif secret | réglages |
| `GET /resource_migrations/retrieve_latest` | migration de catalogue ou de site : opération d'exploitation | réglages |
| `GET /site_migration_details` | migration de catalogue ou de site : opération d'exploitation | réglages |
| `GET /site_pc_meta_records` | migration de catalogue ou de site : opération d'exploitation | réglages |
| `GET /time_machines/{time-machine-name}` | horloge des sites d'essai | réglages |
| `GET /tokens/{cb-token-id}` | jeton ou intention de paiement : donnée de paiement | réglages |
| `GET /usage_files/{usage-file-id}/processing_status` | dépôt d'un fichier par une adresse signée | réglages |
| `GET /vaulted_payment_methods/{vaulted-payment-method-id}` | moyen de paiement : carte, compte bancaire ou jeton de passerelle | réglages |
| `GET /virtual_bank_accounts` | moyen de paiement : carte, compte bancaire ou jeton de passerelle | réglages |
| `GET /virtual_bank_accounts/{virtual-bank-account-id}` | moyen de paiement : carte, compte bancaire ou jeton de passerelle | réglages |
| `GET /webhook_endpoints` | webhooks : adresses de rappel et identifiants de l'authentification Basic | réglages |
| `GET /webhook_endpoints/{webhook-endpoint-id}` | webhooks : adresses de rappel et identifiants de l'authentification Basic | réglages |
| `POST /batch/usage_events` | envoi groupé, à résultat par élément | réglages |
| `POST /business_rules/apply_rules` | évalue plusieurs règles : une erreur par règle dans une réponse 200 | réglages |
| `POST /credit_notes/{credit-note-id}/pdf` | fichier rendu par une adresse de téléchargement signée | réglages |
| `POST /credit_notes/{credit-note-id}/send_email` | réponse remise à une adresse de rappel (appel asynchrone seulement) | réglages |
| `POST /customers/move` | copie d'un client entre deux sites, avec ses moyens de paiement | réglages |
| `POST /customers/{customer-id}/copy_card` | moyen de paiement : carte, compte bancaire ou jeton de passerelle | réglages |
| `POST /customers/{customer-id}/credit_card` | moyen de paiement : carte, compte bancaire ou jeton de passerelle | réglages |
| `POST /customers/{customer-id}/delete_card` | moyen de paiement : carte, compte bancaire ou jeton de passerelle | réglages |
| `POST /customers/{customer-id}/send_payment_request` | réponse remise à une adresse de rappel (appel asynchrone seulement) | réglages |
| `POST /customers/{customer-id}/switch_gateway` | moyen de paiement : carte, compte bancaire ou jeton de passerelle | réglages |
| `POST /customers/{customer-id}/update_payment_method` | moyen de paiement : carte, compte bancaire ou jeton de passerelle | réglages |
| `POST /exports/attached_items` | fichier rendu par une adresse de téléchargement signée | réglages |
| `POST /exports/coupons` | fichier rendu par une adresse de téléchargement signée | réglages |
| `POST /exports/credit_notes` | fichier rendu par une adresse de téléchargement signée | réglages |
| `POST /exports/customers` | fichier rendu par une adresse de téléchargement signée | réglages |
| `POST /exports/deferred_revenue` | fichier rendu par une adresse de téléchargement signée | réglages |
| `POST /exports/differential_prices` | fichier rendu par une adresse de téléchargement signée | réglages |
| `POST /exports/entitlements` | fichier rendu par une adresse de téléchargement signée | réglages |
| `POST /exports/features` | fichier rendu par une adresse de téléchargement signée | réglages |
| `POST /exports/invoices` | fichier rendu par une adresse de téléchargement signée | réglages |
| `POST /exports/item_families` | fichier rendu par une adresse de téléchargement signée | réglages |
| `POST /exports/item_prices` | fichier rendu par une adresse de téléchargement signée | réglages |
| `POST /exports/items` | fichier rendu par une adresse de téléchargement signée | réglages |
| `POST /exports/orders` | fichier rendu par une adresse de téléchargement signée | réglages |
| `POST /exports/price_variants` | fichier rendu par une adresse de téléchargement signée | réglages |
| `POST /exports/ramps` | fichier rendu par une adresse de téléchargement signée | réglages |
| `POST /exports/revenue_recognition` | fichier rendu par une adresse de téléchargement signée | réglages |
| `POST /exports/subscriptions` | fichier rendu par une adresse de téléchargement signée | réglages |
| `POST /exports/transactions` | fichier rendu par une adresse de téléchargement signée | réglages |
| `POST /hosted_pages/accept_quote` | page hébergée de paiement ou d'offre : lien personnel | réglages |
| `POST /hosted_pages/checkout_existing_for_items` | page hébergée de paiement ou d'offre : lien personnel | réglages |
| `POST /hosted_pages/checkout_gift_for_items` | page hébergée de paiement ou d'offre : lien personnel | réglages |
| `POST /hosted_pages/checkout_new_for_items` | page hébergée de paiement ou d'offre : lien personnel | réglages |
| `POST /hosted_pages/checkout_one_time_for_items` | page hébergée de paiement ou d'offre : lien personnel | réglages |
| `POST /hosted_pages/claim_gift` | page hébergée de paiement ou d'offre : lien personnel | réglages |
| `POST /hosted_pages/collect_now` | page hébergée de paiement ou d'offre : lien personnel | réglages |
| `POST /hosted_pages/events` | page hébergée de paiement ou d'offre : lien personnel | réglages |
| `POST /hosted_pages/extend_subscription` | page hébergée de paiement ou d'offre : lien personnel | réglages |
| `POST /hosted_pages/manage_payment_sources` | page hébergée de paiement ou d'offre : lien personnel | réglages |
| `POST /hosted_pages/pre_cancel` | page hébergée de paiement ou d'offre : lien personnel | réglages |
| `POST /hosted_pages/retrieve_agreement_pdf` | page hébergée de paiement ou d'offre : lien personnel | réglages |
| `POST /hosted_pages/view_voucher` | page hébergée de paiement ou d'offre : lien personnel | réglages |
| `POST /hosted_pages/{hosted-page-id}/acknowledge` | page hébergée de paiement ou d'offre : lien personnel | réglages |
| `POST /in_app_subscriptions/{in-app-subscription-app-id}/import_receipt` | reçu d'achat d'une boutique d'applications : justificatif secret | réglages |
| `POST /in_app_subscriptions/{in-app-subscription-app-id}/import_subscription` | reçu d'achat d'une boutique d'applications : justificatif secret | réglages |
| `POST /in_app_subscriptions/{in-app-subscription-app-id}/process_purchase_command` | reçu d'achat d'une boutique d'applications : justificatif secret | réglages |
| `POST /in_app_subscriptions/{in-app-subscription-app-id}/retrieve` | reçu d'achat d'une boutique d'applications : justificatif secret | réglages |
| `POST /invoices/{invoice-id}/pdf` | fichier rendu par une adresse de téléchargement signée | réglages |
| `POST /invoices/{invoice-id}/send_email` | réponse remise à une adresse de rappel (appel asynchrone seulement) | réglages |
| `POST /non_subscriptions/{non-subscription-app-id}/one_time_purchase` | reçu d'achat d'une boutique d'applications : justificatif secret | réglages |
| `POST /offer_events` | offres affichées dans une application (hôte propre, page hébergée et adresse de redirection) | réglages |
| `POST /offer_fulfillments` | offres affichées dans une application (hôte propre, page hébergée et adresse de redirection) | réglages |
| `POST /offer_fulfillments/{offer-fulfillment-id}` | offres affichées dans une application (hôte propre, page hébergée et adresse de redirection) | réglages |
| `POST /payment_intents` | jeton ou intention de paiement : donnée de paiement | réglages |
| `POST /payment_intents/{payment-intent-id}` | jeton ou intention de paiement : donnée de paiement | réglages |
| `POST /payment_sources/create_bank_account` | moyen de paiement : carte, compte bancaire ou jeton de passerelle | réglages |
| `POST /payment_sources/create_card` | moyen de paiement : carte, compte bancaire ou jeton de passerelle | réglages |
| `POST /payment_sources/create_using_payment_intent` | moyen de paiement : carte, compte bancaire ou jeton de passerelle | réglages |
| `POST /payment_sources/create_using_permanent_token` | moyen de paiement : carte, compte bancaire ou jeton de passerelle | réglages |
| `POST /payment_sources/create_using_temp_token` | moyen de paiement : carte, compte bancaire ou jeton de passerelle | réglages |
| `POST /payment_sources/create_using_token` | moyen de paiement : carte, compte bancaire ou jeton de passerelle | réglages |
| `POST /payment_sources/create_voucher_payment_source` | moyen de paiement : carte, compte bancaire ou jeton de passerelle | réglages |
| `POST /payment_sources/{cust-payment-source-id}/delete` | moyen de paiement : carte, compte bancaire ou jeton de passerelle | réglages |
| `POST /payment_sources/{cust-payment-source-id}/delete_local` | moyen de paiement : carte, compte bancaire ou jeton de passerelle | réglages |
| `POST /payment_sources/{cust-payment-source-id}/export_payment_source` | moyen de paiement : carte, compte bancaire ou jeton de passerelle | réglages |
| `POST /payment_sources/{cust-payment-source-id}/switch_gateway_account` | moyen de paiement : carte, compte bancaire ou jeton de passerelle | réglages |
| `POST /payment_sources/{cust-payment-source-id}/update_bank_account` | moyen de paiement : carte, compte bancaire ou jeton de passerelle | réglages |
| `POST /payment_sources/{cust-payment-source-id}/update_card` | moyen de paiement : carte, compte bancaire ou jeton de passerelle | réglages |
| `POST /payment_sources/{cust-payment-source-id}/verify_bank_account` | moyen de paiement : carte, compte bancaire ou jeton de passerelle | réglages |
| `POST /payment_vouchers` | bon de paiement (Boleto, Oxxo) : page et code à payer | réglages |
| `POST /pc2_migration_item_families` | migration de catalogue ou de site : opération d'exploitation | réglages |
| `POST /pc2_migration_item_families/{pc2-migration-item-family-id}` | migration de catalogue ou de site : opération d'exploitation | réglages |
| `POST /pc2_migration_item_families/{pc2-migration-item-family-id}/delete` | migration de catalogue ou de site : opération d'exploitation | réglages |
| `POST /pc2_migration_item_prices/{pc2-migration-item-price-id}` | migration de catalogue ou de site : opération d'exploitation | réglages |
| `POST /pc2_migration_item_prices/{pc2-migration-item-price-id}/delete` | migration de catalogue ou de site : opération d'exploitation | réglages |
| `POST /pc2_migration_items` | migration de catalogue ou de site : opération d'exploitation | réglages |
| `POST /pc2_migration_items/{pc2-migration-item-id}` | migration de catalogue ou de site : opération d'exploitation | réglages |
| `POST /pc2_migration_items/{pc2-migration-item-id}/delete` | migration de catalogue ou de site : opération d'exploitation | réglages |
| `POST /pc2_migrations` | migration de catalogue ou de site : opération d'exploitation | réglages |
| `POST /pc2_migrations/{pc2-migration-id}/contact_support` | migration de catalogue ou de site : opération d'exploitation | réglages |
| `POST /pc2_migrations/{pc2-migration-id}/initiate` | migration de catalogue ou de site : opération d'exploitation | réglages |
| `POST /personalized_offers` | offres affichées dans une application (hôte propre, page hébergée et adresse de redirection) | réglages |
| `POST /portal_sessions` | accès au portail d'un client : lien et jeton personnels | réglages |
| `POST /portal_sessions/{portal-session-id}/activate` | accès au portail d'un client : lien et jeton personnels | réglages |
| `POST /portal_sessions/{portal-session-id}/logout` | accès au portail d'un client : lien et jeton personnels | réglages |
| `POST /pricing_page_sessions/create_for_existing_subscription` | page hébergée de paiement ou d'offre : lien personnel | réglages |
| `POST /pricing_page_sessions/create_for_new_subscription` | page hébergée de paiement ou d'offre : lien personnel | réglages |
| `POST /quotes/{quote-id}/pdf` | fichier rendu par une adresse de téléchargement signée | réglages |
| `POST /recorded_purchases` | reçu d'achat d'une boutique d'applications : justificatif secret | réglages |
| `POST /time_machines/{time-machine-name}/start_afresh` | horloge des sites d'essai | réglages |
| `POST /time_machines/{time-machine-name}/travel_forward` | horloge des sites d'essai | réglages |
| `POST /tokens/create_for_card` | jeton ou intention de paiement : donnée de paiement | réglages |
| `POST /tokens/create_using_temp_token` | jeton ou intention de paiement : donnée de paiement | réglages |
| `POST /usage_events` | hôte propre au service de mesure ({site}.ingest.chargebee.com), que l'adresse du connecteur ne porte pas ; relevés d'usage par subscription_usage_create | réglages |
| `POST /usage_files/upload_url` | dépôt d'un fichier par une adresse signée | réglages |
| `POST /usages/pdf` | fichier rendu par une adresse de téléchargement signée | réglages |
| `POST /virtual_bank_accounts` | moyen de paiement : carte, compte bancaire ou jeton de passerelle | réglages |
| `POST /virtual_bank_accounts/create_using_permanent_token` | moyen de paiement : carte, compte bancaire ou jeton de passerelle | réglages |
| `POST /virtual_bank_accounts/{virtual-bank-account-id}/delete` | moyen de paiement : carte, compte bancaire ou jeton de passerelle | réglages |
| `POST /virtual_bank_accounts/{virtual-bank-account-id}/delete_local` | moyen de paiement : carte, compte bancaire ou jeton de passerelle | réglages |
| `POST /webhook_endpoints` | webhooks : adresses de rappel et identifiants de l'authentification Basic | réglages |
| `POST /webhook_endpoints/{webhook-endpoint-id}` | webhooks : adresses de rappel et identifiants de l'authentification Basic | réglages |
| `POST /webhook_endpoints/{webhook-endpoint-id}/delete` | webhooks : adresses de rappel et identifiants de l'authentification Basic | réglages |

## Écarts depuis la génération précédente

Première génération (version `0.1.0`, spécification `2026-12-15.eff7afbef329`).

## Points à relire

- [x] `auth` : moyens basic : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai configuration_list ; « qui suis-je » absent
- [x] `cases` : customer_subscription_create : entrées du cas fixées par les réglages (customer_id, meta_data, subscription_items)
- [x] `effects` : POST /customers/{customer-id}/create_subscription_for_items_estimate : effet read imposé par les réglages ; POST /estimates/create_invoice_for_items : effet read imposé par les réglages ; POST /estimates/create_subscription_for_items : effet read imposé par les réglages ; POST /estimates/gift_subscription_for_items : effet read imposé par les réglages ; POST /estimates/payment_schedules : effet read imposé par les réglages ; POST /estimates/update_subscription_for_items : effet read imposé par les réglages ; POST /purchases/estimate : effet read imposé par les réglages ; POST /subscriptions/{subscription-id}/advance_invoice_estimate : effet read imposé par les réglages ; POST /subscriptions/{subscription-id}/cancel_subscription_for_items_estimate : effet read imposé par les réglages ; POST /subscriptions/{subscription-id}/change_term_end_estimate : effet read imposé par les réglages ; POST /subscriptions/{subscription-id}/pause_subscription_estimate : effet read imposé par les réglages ; POST /subscriptions/{subscription-id}/regenerate_invoice_estimate : effet read imposé par les réglages ; POST /subscriptions/{subscription-id}/resume_subscription_estimate : effet read imposé par les réglages ; POST /unbilled_charges/invoice_now_estimate : effet read imposé par les réglages
- [x] `i18n` : clés lyxal_i18n connect.chargebee.name, connect.chargebee.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : POST /business_rules : actions_on_success donné en un seul texte (réglages [inputs] form_texts) ; POST /business_rules : structured_expression donné en un seul texte (réglages [inputs] form_texts) ; POST /business_rules : tags donné en un seul texte (réglages [inputs] form_texts) ; POST /business_rules/{business-rule-id}/draft : actions_on_success donné en un seul texte (réglages [inputs] form_texts) ; POST /business_rules/{business-rule-id}/draft : structured_expression donné en un seul texte (réglages [inputs] form_texts) ; POST /business_rules/{business-rule-id}/draft : tags donné en un seul texte (réglages [inputs] form_texts) ; POST /business_rulesets : rules donné en un seul texte (réglages [inputs] form_texts) ; POST /business_rulesets/{business-ruleset-id} : rules donné en un seul texte (réglages [inputs] form_texts) ; POST /business_rulesets/{business-ruleset-id}/add_rules : rules donné en un seul texte (réglages [inputs] form_texts) ; POST /business_rulesets/{business-ruleset-id}/remove_rules : rules donné en un seul texte (réglages [inputs] form_texts) ; POST /coupon_sets : meta_data donné en un seul texte (réglages [inputs] form_texts) ; POST /coupon_sets/{coupon-set-id}/update : meta_data donné en un seul texte (réglages [inputs] form_texts) ; POST /coupons/create_for_items : item_constraint_criteria.currencies donné en texte JSON (réglages [inputs] form_texts) ; POST /coupons/create_for_items : item_constraint_criteria.item_family_ids donné en texte JSON (réglages [inputs] form_texts) ; POST /coupons/create_for_items : item_constraint_criteria.item_price_periods donné en texte JSON (réglages [inputs] form_texts) ; POST /coupons/create_for_items : item_constraints.item_price_ids donné en texte JSON (réglages [inputs] form_texts) ; POST /coupons/create_for_items : meta_data donné en un seul texte (réglages [inputs] form_texts) ; POST /coupons/{coupon-id}/update_for_items : item_constraint_criteria.currencies donné en texte JSON (réglages [inputs] form_texts) ; POST /coupons/{coupon-id}/update_for_items : item_constraint_criteria.item_family_ids donné en texte JSON (réglages [inputs] form_texts) ; POST /coupons/{coupon-id}/update_for_items : item_constraint_criteria.item_price_periods donné en texte JSON (réglages [inputs] form_texts) ; POST /coupons/{coupon-id}/update_for_items : item_constraints.item_price_ids donné en texte JSON (réglages [inputs] form_texts) ; POST /coupons/{coupon-id}/update_for_items : meta_data donné en un seul texte (réglages [inputs] form_texts) ; POST /customers : exemption_details donné en un seul texte (réglages [inputs] form_texts) ; POST /customers : meta_data donné en un seul texte (réglages [inputs] form_texts) ; POST /customers : propriétés du corps non reprises (réglages [inputs.body_omitted]) : bank_account, card, payment_intent, payment_method, token_id ; POST /customers/{customer-id} : exemption_details donné en un seul texte (réglages [inputs] form_texts) ; POST /customers/{customer-id} : meta_data donné en un seul texte (réglages [inputs] form_texts) ; POST /customers/{customer-id}/collect_payment : propriétés du corps non reprises (réglages [inputs.body_omitted]) : card, payment_intent, payment_method, token_id ; POST /customers/{customer-id}/import_for_items : meta_data donné en un seul texte (réglages [inputs] form_texts) ; POST /customers/{customer-id}/subscription_for_items : meta_data donné en un seul texte (réglages [inputs] form_texts) ; POST /customers/{customer-id}/subscription_for_items : propriétés du corps non reprises (réglages [inputs.body_omitted]) : payment_intent ; POST /differential_prices/{differential-price-id} : parent_periods.period donné en texte JSON (réglages [inputs] form_texts) ; POST /estimates/create_subscription_for_items : customer.exemption_details donné en texte JSON (réglages [inputs] form_texts) ; POST /estimates/gift_subscription_for_items : propriétés du corps non reprises (réglages [inputs.body_omitted]) : payment_intent ; POST /gifts/create_for_items : meta_data donné en un seul texte (réglages [inputs] form_texts) ; POST /gifts/create_for_items : propriétés du corps non reprises (réglages [inputs.body_omitted]) : payment_intent ; POST /invoices/create_for_charge_items_and_charges : propriétés du corps non reprises (réglages [inputs.body_omitted]) : bank_account, card, payment_intent, payment_method, token_id ; POST /item_prices : metadata donné en un seul texte (réglages [inputs] form_texts) ; POST /item_prices/{item-price-id} : metadata donné en un seul texte (réglages [inputs] form_texts) ; POST /item_prices/{item-price-id}/differential_prices : parent_periods.period donné en texte JSON (réglages [inputs] form_texts) ; POST /items : metadata donné en un seul texte (réglages [inputs] form_texts) ; POST /items/{item-id} : metadata donné en un seul texte (réglages [inputs] form_texts) ; POST /ledger_operations/allocate : metadata donné en un seul texte (réglages [inputs] form_texts) ; POST /ledger_operations/authorize : metadata donné en un seul texte (réglages [inputs] form_texts) ; POST /ledger_operations/capture : metadata donné en un seul texte (réglages [inputs] form_texts) ; POST /ledger_operations/capture_authorization : metadata donné en un seul texte (réglages [inputs] form_texts) ; POST /ledger_operations/release_authorization : metadata donné en un seul texte (réglages [inputs] form_texts) ; POST /metered_features/{metered-feature-id}/meter_configurations : meter_configurations.value donné en texte JSON (réglages [inputs] form_texts) ; POST /preferences : preferences.criteria donné en texte JSON (réglages [inputs] form_texts) ; POST /products : metadata donné en un seul texte (réglages [inputs] form_texts) ; POST /products/{product-id} : metadata donné en un seul texte (réglages [inputs] form_texts) ; POST /products/{product-id}/update_options : options.values donné en texte JSON (réglages [inputs] form_texts) ; POST /products/{product-id}/variants : metadata donné en un seul texte (réglages [inputs] form_texts) ; POST /promotional_grants : metadata donné en un seul texte (réglages [inputs] form_texts) ; POST /purchases : propriétés du corps non reprises (réglages [inputs.body_omitted]) : payment_intent ; POST /purchases : subscription_info.meta_data donné en texte JSON (réglages [inputs] form_texts) ; POST /purchases/estimate : customer.exemption_details donné en texte JSON (réglages [inputs] form_texts) ; POST /subscriptions/{subscription-id}/reactivate : propriétés du corps non reprises (réglages [inputs.body_omitted]) : payment_intent ; POST /subscriptions/{subscription-id}/resume : propriétés du corps non reprises (réglages [inputs.body_omitted]) : payment_intent ; POST /subscriptions/{subscription-id}/update_for_items : meta_data donné en un seul texte (réglages [inputs] form_texts) ; POST /subscriptions/{subscription-id}/update_for_items : propriétés du corps non reprises (réglages [inputs.body_omitted]) : card, payment_intent, payment_method, token_id ; POST /variants/{product-variant-id} : metadata donné en un seul texte (réglages [inputs] form_texts) ; address_create.phone : règle phone déduite du nom ; alert_create.currency_code : règle currency_code déduite du nom ; collections_payment_promise_create.currency_code : règle currency_code déduite du nom ; coupon_create.currency_code : règle currency_code déduite du nom ; coupon_update.currency_code : règle currency_code déduite du nom ; credit_note_create.currency_code : règle currency_code déduite du nom ; credit_note_import.currency_code : règle currency_code déduite du nom ; credit_note_list : amount_allocated[gt] non repris (réglages [inputs] query_omitted) ; credit_note_list : amount_allocated[is_not] non repris (réglages [inputs] query_omitted) ; credit_note_list : amount_allocated[lt] non repris (réglages [inputs] query_omitted) ; credit_note_list : amount_available[gt] non repris (réglages [inputs] query_omitted) ; credit_note_list : amount_available[is_not] non repris (réglages [inputs] query_omitted) ; credit_note_list : amount_available[lt] non repris (réglages [inputs] query_omitted) ; credit_note_list : amount_refunded[gt] non repris (réglages [inputs] query_omitted) ; credit_note_list : amount_refunded[is_not] non repris (réglages [inputs] query_omitted) ; credit_note_list : amount_refunded[lt] non repris (réglages [inputs] query_omitted) ; credit_note_list : channel[is_not] non repris (réglages [inputs] query_omitted) ; credit_note_list : channel[not_in] non repris (réglages [inputs] query_omitted) ; credit_note_list : create_reason_code[is_not] non repris (réglages [inputs] query_omitted) ; credit_note_list : create_reason_code[not_in] non repris (réglages [inputs] query_omitted) ; credit_note_list : customer_id[is_not] non repris (réglages [inputs] query_omitted) ; credit_note_list : customer_id[not_in] non repris (réglages [inputs] query_omitted) ; credit_note_list : date[on] non repris (réglages [inputs] query_omitted) ; credit_note_list : id[is_not] non repris (réglages [inputs] query_omitted) ; credit_note_list : id[not_in] non repris (réglages [inputs] query_omitted) ; credit_note_list : membre einvoice[status] non simple non repris ; credit_note_list : price_type[is_not] non repris (réglages [inputs] query_omitted) ; credit_note_list : price_type[not_in] non repris (réglages [inputs] query_omitted) ; credit_note_list : reason_code[is_not] non repris (réglages [inputs] query_omitted) ; credit_note_list : reason_code[not_in] non repris (réglages [inputs] query_omitted) ; credit_note_list : reference_invoice_id[is_not] non repris (réglages [inputs] query_omitted) ; credit_note_list : reference_invoice_id[not_in] non repris (réglages [inputs] query_omitted) ; credit_note_list : status[is_not] non repris (réglages [inputs] query_omitted) ; credit_note_list : status[not_in] non repris (réglages [inputs] query_omitted) ; credit_note_list : subscription_id[is_not] non repris (réglages [inputs] query_omitted) ; credit_note_list : subscription_id[not_in] non repris (réglages [inputs] query_omitted) ; credit_note_list : total[gt] non repris (réglages [inputs] query_omitted) ; credit_note_list : total[is_not] non repris (réglages [inputs] query_omitted) ; credit_note_list : total[lt] non repris (réglages [inputs] query_omitted) ; credit_note_list : type[is_not] non repris (réglages [inputs] query_omitted) ; credit_note_list : type[not_in] non repris (réglages [inputs] query_omitted) ; credit_note_list : updated_at[on] non repris (réglages [inputs] query_omitted) ; credit_note_list : voided_at[on] non repris (réglages [inputs] query_omitted) ; currency_create.currency_code : règle currency_code déduite du nom ; customer_add_contact.contact.phone : règle phone déduite du nom ; customer_create.billing_address.phone : règle phone déduite du nom ; customer_create.phone : règle phone déduite du nom ; customer_create.preferred_currency_code : règle currency_code déduite du nom ; customer_list : membre relationship[invoice_owner_id] non simple non repris ; customer_list : membre relationship[parent_id] non simple non repris ; customer_list : membre relationship[payment_owner_id] non simple non repris ; customer_record_excess_payment.transaction.currency_code : règle currency_code déduite du nom ; customer_subscription_create.shipping_address.phone : règle phone déduite du nom ; customer_subscription_import.shipping_address.phone : règle phone déduite du nom ; customer_subscription_quote_create.billing_address.phone : règle phone déduite du nom ; customer_subscription_quote_create.shipping_address.phone : règle phone déduite du nom ; customer_update.phone : règle phone déduite du nom ; customer_update.preferred_currency_code : règle currency_code déduite du nom ; customer_update_billing_info.billing_address.phone : règle phone déduite du nom ; customer_update_contact.contact.phone : règle phone déduite du nom ; en-tête chargebee-event-actions non repris (réglages [inputs] headers_omitted) ; en-tête chargebee-event-email non repris (réglages [inputs] headers_omitted) ; en-tête chargebee-event-webhook non repris (réglages [inputs] headers_omitted) ; en-tête chargebee-request-origin-device non repris (réglages [inputs] headers_omitted) ; en-tête chargebee-request-origin-ip non repris (réglages [inputs] headers_omitted) ; en-tête chargebee-request-origin-user non repris (réglages [inputs] headers_omitted) ; en-tête chargebee-request-origin-user-encoded non repris (réglages [inputs] headers_omitted) ; estimate_gift_create.shipping_address.phone : règle phone déduite du nom ; estimate_invoice_create.currency_code : règle currency_code déduite du nom ; estimate_invoice_create.shipping_address.phone : règle phone déduite du nom ; gift_create.shipping_address.phone : règle phone déduite du nom ; gift_list : membre gift_receiver[customer_id] non simple non repris ; gift_list : membre gift_receiver[email] non simple non repris ; gift_list : membre gifter[customer_id] non simple non repris ; invoice_create.currency_code : règle currency_code déduite du nom ; invoice_create.shipping_address.phone : règle phone déduite du nom ; invoice_import.billing_address.phone : règle phone déduite du nom ; invoice_import.currency_code : règle currency_code déduite du nom ; invoice_import.line_item_addresses.phone[] : règle phone déduite du nom ; invoice_import.shipping_address.phone : règle phone déduite du nom ; invoice_list : amount_adjusted[gt] non repris (réglages [inputs] query_omitted) ; invoice_list : amount_adjusted[is_not] non repris (réglages [inputs] query_omitted) ; invoice_list : amount_adjusted[lt] non repris (réglages [inputs] query_omitted) ; invoice_list : amount_due[gt] non repris (réglages [inputs] query_omitted) ; invoice_list : amount_due[is_not] non repris (réglages [inputs] query_omitted) ; invoice_list : amount_due[lt] non repris (réglages [inputs] query_omitted) ; invoice_list : amount_paid[gt] non repris (réglages [inputs] query_omitted) ; invoice_list : amount_paid[is_not] non repris (réglages [inputs] query_omitted) ; invoice_list : amount_paid[lt] non repris (réglages [inputs] query_omitted) ; invoice_list : channel[is_not] non repris (réglages [inputs] query_omitted) ; invoice_list : channel[not_in] non repris (réglages [inputs] query_omitted) ; invoice_list : credits_applied[gt] non repris (réglages [inputs] query_omitted) ; invoice_list : credits_applied[is_not] non repris (réglages [inputs] query_omitted) ; invoice_list : credits_applied[lt] non repris (réglages [inputs] query_omitted) ; invoice_list : customer_id[is_not] non repris (réglages [inputs] query_omitted) ; invoice_list : customer_id[not_in] non repris (réglages [inputs] query_omitted) ; invoice_list : date[on] non repris (réglages [inputs] query_omitted) ; invoice_list : dunning_status[is_not] non repris (réglages [inputs] query_omitted) ; invoice_list : dunning_status[not_in] non repris (réglages [inputs] query_omitted) ; invoice_list : id[is_not] non repris (réglages [inputs] query_omitted) ; invoice_list : id[not_in] non repris (réglages [inputs] query_omitted) ; invoice_list : membre einvoice[status] non simple non repris ; invoice_list : paid_at[on] non repris (réglages [inputs] query_omitted) ; invoice_list : payment_owner[is_not] non repris (réglages [inputs] query_omitted) ; invoice_list : payment_owner[not_in] non repris (réglages [inputs] query_omitted) ; invoice_list : price_type[is_not] non repris (réglages [inputs] query_omitted) ; invoice_list : price_type[not_in] non repris (réglages [inputs] query_omitted) ; invoice_list : status[is_not] non repris (réglages [inputs] query_omitted) ; invoice_list : status[not_in] non repris (réglages [inputs] query_omitted) ; invoice_list : subscription_id[is_not] non repris (réglages [inputs] query_omitted) ; invoice_list : subscription_id[not_in] non repris (réglages [inputs] query_omitted) ; invoice_list : total[gt] non repris (réglages [inputs] query_omitted) ; invoice_list : total[is_not] non repris (réglages [inputs] query_omitted) ; invoice_list : total[lt] non repris (réglages [inputs] query_omitted) ; invoice_list : updated_at[on] non repris (réglages [inputs] query_omitted) ; invoice_list : void_reason_code[is_not] non repris (réglages [inputs] query_omitted) ; invoice_list : void_reason_code[not_in] non repris (réglages [inputs] query_omitted) ; invoice_list : voided_at[on] non repris (réglages [inputs] query_omitted) ; invoice_payment_reference_number_list : membre payment_reference_number[number] non simple non repris ; invoice_retry_context_list : membre invoice[dunning_status] non simple non repris ; invoice_update_details.billing_address.phone : règle phone déduite du nom ; invoice_update_details.shipping_address.phone : règle phone déduite du nom ; item_list : membre bundle_configuration[type] non simple non repris ; item_price_create.currency_code : règle currency_code déduite du nom ; item_price_list : channel[is_not] non repris (réglages [inputs] query_omitted) ; item_price_list : channel[not_in] non repris (réglages [inputs] query_omitted) ; item_price_list : currency_code[is_not] non repris (réglages [inputs] query_omitted) ; item_price_list : currency_code[not_in] non repris (réglages [inputs] query_omitted) ; item_price_list : id[is_not] non repris (réglages [inputs] query_omitted) ; item_price_list : id[not_in] non repris (réglages [inputs] query_omitted) ; item_price_list : item_family_id[is_not] non repris (réglages [inputs] query_omitted) ; item_price_list : item_family_id[not_in] non repris (réglages [inputs] query_omitted) ; item_price_list : item_id[is_not] non repris (réglages [inputs] query_omitted) ; item_price_list : item_id[not_in] non repris (réglages [inputs] query_omitted) ; item_price_list : item_type[is_not] non repris (réglages [inputs] query_omitted) ; item_price_list : item_type[not_in] non repris (réglages [inputs] query_omitted) ; item_price_list : name[is_not] non repris (réglages [inputs] query_omitted) ; item_price_list : name[not_in] non repris (réglages [inputs] query_omitted) ; item_price_list : period[is_not] non repris (réglages [inputs] query_omitted) ; item_price_list : period_unit[is_not] non repris (réglages [inputs] query_omitted) ; item_price_list : period_unit[not_in] non repris (réglages [inputs] query_omitted) ; item_price_list : price_variant_id[is_not] non repris (réglages [inputs] query_omitted) ; item_price_list : price_variant_id[not_in] non repris (réglages [inputs] query_omitted) ; item_price_list : pricing_model[is_not] non repris (réglages [inputs] query_omitted) ; item_price_list : pricing_model[not_in] non repris (réglages [inputs] query_omitted) ; item_price_list : status[is_not] non repris (réglages [inputs] query_omitted) ; item_price_list : status[not_in] non repris (réglages [inputs] query_omitted) ; item_price_list : trial_period[is_not] non repris (réglages [inputs] query_omitted) ; item_price_list : trial_period_unit[is_not] non repris (réglages [inputs] query_omitted) ; item_price_list : trial_period_unit[not_in] non repris (réglages [inputs] query_omitted) ; item_price_update.currency_code : règle currency_code déduite du nom ; omnichannel_subscription_list : membre omnichannel_subscription_item[item_id_at_source] non simple non repris ; omnichannel_subscription_list : membre omnichannel_subscription_item[status] non simple non repris ; order_import.billing_address.phone : règle phone déduite du nom ; order_import.shipping_address.phone : règle phone déduite du nom ; order_update.shipping_address.phone : règle phone déduite du nom ; organization_detail_create.phone : règle phone déduite du nom ; paramètre attributes non repris (réglages [inputs] query_omitted) ; promotional_credit_add.currency_code : règle currency_code déduite du nom ; promotional_credit_deduct.currency_code : règle currency_code déduite du nom ; promotional_credit_set.currency_code : règle currency_code déduite du nom ; purchase_create.shipping_addresses.phone[] : règle phone déduite du nom ; purchase_estimate.shipping_addresses.phone[] : règle phone déduite du nom ; quote_create.billing_address.phone : règle phone déduite du nom ; quote_create.currency_code : règle currency_code déduite du nom ; quote_create.shipping_address.phone : règle phone déduite du nom ; quote_edit.billing_address.phone : règle phone déduite du nom ; quote_edit.currency_code : règle currency_code déduite du nom ; quote_edit.shipping_address.phone : règle phone déduite du nom ; quote_subscription_create_edit.billing_address.phone : règle phone déduite du nom ; quote_subscription_create_edit.shipping_address.phone : règle phone déduite du nom ; quote_subscription_update_create.billing_address.phone : règle phone déduite du nom ; quote_subscription_update_create.shipping_address.phone : règle phone déduite du nom ; quote_subscription_update_edit.billing_address.phone : règle phone déduite du nom ; quote_subscription_update_edit.shipping_address.phone : règle phone déduite du nom ; subscription_list : cancel_reason[is_not] non repris (réglages [inputs] query_omitted) ; subscription_list : cancel_reason[not_in] non repris (réglages [inputs] query_omitted) ; subscription_list : cancel_reason_code[is_not] non repris (réglages [inputs] query_omitted) ; subscription_list : cancel_reason_code[not_in] non repris (réglages [inputs] query_omitted) ; subscription_list : channel[is_not] non repris (réglages [inputs] query_omitted) ; subscription_list : channel[not_in] non repris (réglages [inputs] query_omitted) ; subscription_list : customer_id[is_not] non repris (réglages [inputs] query_omitted) ; subscription_list : customer_id[not_in] non repris (réglages [inputs] query_omitted) ; subscription_list : id[is_not] non repris (réglages [inputs] query_omitted) ; subscription_list : id[not_in] non repris (réglages [inputs] query_omitted) ; subscription_list : item_id[is_not] non repris (réglages [inputs] query_omitted) ; subscription_list : item_id[not_in] non repris (réglages [inputs] query_omitted) ; subscription_list : item_price_id[is_not] non repris (réglages [inputs] query_omitted) ; subscription_list : item_price_id[not_in] non repris (réglages [inputs] query_omitted) ; subscription_list : offline_payment_method[is_not] non repris (réglages [inputs] query_omitted) ; subscription_list : offline_payment_method[not_in] non repris (réglages [inputs] query_omitted) ; subscription_list : remaining_billing_cycles[is_not] non repris (réglages [inputs] query_omitted) ; subscription_list : status[is_not] non repris (réglages [inputs] query_omitted) ; subscription_list : status[not_in] non repris (réglages [inputs] query_omitted) ; subscription_update.billing_address.phone : règle phone déduite du nom ; subscription_update.shipping_address.phone : règle phone déduite du nom ; transaction_create_authorization.currency_code : règle currency_code déduite du nom ; transaction_list : amount[is_not] non repris (réglages [inputs] query_omitted) ; transaction_list : amount_capturable[is_not] non repris (réglages [inputs] query_omitted) ; transaction_list : customer_id[is_not] non repris (réglages [inputs] query_omitted) ; transaction_list : customer_id[not_in] non repris (réglages [inputs] query_omitted) ; transaction_list : gateway[is_not] non repris (réglages [inputs] query_omitted) ; transaction_list : gateway[not_in] non repris (réglages [inputs] query_omitted) ; transaction_list : gateway_account_id[is_not] non repris (réglages [inputs] query_omitted) ; transaction_list : gateway_account_id[not_in] non repris (réglages [inputs] query_omitted) ; transaction_list : id[is_not] non repris (réglages [inputs] query_omitted) ; transaction_list : id[not_in] non repris (réglages [inputs] query_omitted) ; transaction_list : id_at_gateway[is_not] non repris (réglages [inputs] query_omitted) ; transaction_list : payment_method[is_not] non repris (réglages [inputs] query_omitted) ; transaction_list : payment_method[not_in] non repris (réglages [inputs] query_omitted) ; transaction_list : payment_source_id[is_not] non repris (réglages [inputs] query_omitted) ; transaction_list : payment_source_id[not_in] non repris (réglages [inputs] query_omitted) ; transaction_list : reference_number[is_not] non repris (réglages [inputs] query_omitted) ; transaction_list : status[is_not] non repris (réglages [inputs] query_omitted) ; transaction_list : status[not_in] non repris (réglages [inputs] query_omitted) ; transaction_list : subscription_id[is_not] non repris (réglages [inputs] query_omitted) ; transaction_list : subscription_id[not_in] non repris (réglages [inputs] query_omitted) ; transaction_list : type[is_not] non repris (réglages [inputs] query_omitted) ; transaction_list : type[not_in] non repris (réglages [inputs] query_omitted) ; unbilled_charge_create.currency_code : règle currency_code déduite du nom
- [x] `license` : licence de la spécification : MIT (Copyright (c) 2023 - Chargebee, Inc.), recopiée avec sa licence dans crates/lyxal_connect/specs/chargebee/LICENSE
- [x] `pagination` : configuration_list : liste sans pagination reconnue (none) ; customer_hierarchy_get : liste sans pagination reconnue (none) ; invoice_payment_schedule_list : liste sans pagination reconnue (none) ; preference_definition_list : liste sans pagination reconnue (none) ; preference_list : liste sans pagination reconnue (none) ; subscription_advance_invoice_schedule_get : liste sans pagination reconnue (none)
- [x] `rate_limit` : débit déclaré : {"level": "connection", "per_second": 2} (documentation du service) et limites des réponses (4 Mio)
- [x] `secrets` : champs secrets retirés des réponses (output.redact) : /**/payment_method/reference_id (56), bank_account (2), card (29), content (2), destination_url (28), gateway_metadata (18), iin (47), last4 (47), masked_card_number (18), payment_method_details (18), payment_source (2), referral_urls (40), three_d_secure (18), webhooks (2)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : alert_delete, attached_item_delete, business_entity_transfer, business_rule_delete, business_rule_delete_draft, business_ruleset_delete, collections_payment_promise_cancel, collections_payment_promise_create, collections_payment_promise_update, comment_delete, coupon_delete, coupon_set_delete, coupon_set_delete_unused_codes, credit_note_delete, credit_note_record_refund, credit_note_refund, credit_note_remove_tax_withheld_refund, credit_note_void, customer_assign_payment_role, customer_clear_personal_data, customer_collect_payment, customer_delete, customer_delete_contact, customer_delete_relationship, customer_merge, customer_record_excess_payment, customer_subscription_create, differential_price_delete, feature_delete, gift_cancel, gift_create, invoice_add_charge, invoice_add_charge_item, invoice_apply_credits, invoice_apply_payment_schedule_scheme, invoice_apply_payments, invoice_close, invoice_collect_payment, invoice_create, invoice_delete, invoice_delete_line_items, invoice_record_payment, invoice_record_refund, invoice_refund, invoice_remove_credit_note, invoice_remove_payment, invoice_remove_payment_schedule_scheme, invoice_void, invoice_void_before_capture, invoice_write_off, item_delete, item_family_delete, item_price_delete, ledger_account_balance_update_overdraft_limit, ledger_operation_allocate, ledger_operation_authorize, ledger_operation_capture, ledger_operation_capture_authorization, ledger_operation_release_authorization, metered_feature_delete, omnichannel_subscription_move, order_cancel, order_create_refundable_credit_note, order_delete, payment_schedule_scheme_create, payment_schedule_scheme_delete, preference_set, price_ramp_delete, price_variant_delete, product_delete, product_variant_delete, promotional_credit_add, promotional_credit_deduct, promotional_credit_set, promotional_grant_create, purchase_create, quote_convert, quote_create, quote_delete, quote_edit, ramp_delete, subscription_add_charge_at_term_end, subscription_cancel, subscription_change_term_end, subscription_charge_future_renewals, subscription_delete, subscription_import_unbilled_charges, subscription_move, subscription_override_billing_profile, subscription_pause, subscription_reactivate, subscription_regenerate_invoice, subscription_resume, subscription_update, subscription_usage_delete, transaction_create_authorization, transaction_delete_offline, transaction_record_refund, transaction_refund, transaction_void, unbilled_charge_create, unbilled_charge_delete, unbilled_charge_invoice
- [x] `webhooks` : webhooks lus (vérification, poignée de main et cycle de vie à écrire à la main, CONNECTORS.md §14) : add_usages_reminder, alert_status_changed, attached_item_created, attached_item_deleted, attached_item_updated, authorization_succeeded, authorization_voided, business_entity_created, business_entity_deleted, business_entity_updated, business_rule_activated, business_rule_created, business_rule_deactivated, business_rule_deleted, business_rule_released, business_rule_updated, business_ruleset_activated, business_ruleset_created, business_ruleset_deactivated, business_ruleset_deleted, business_ruleset_updated, card_added, card_deleted, card_expired, card_expiry_reminder, card_updated, chargeback_initiated, chargeback_lost, chargeback_won, collections_dispute_created, collections_dispute_resolved, collections_dispute_updated, collections_dispute_withdrawn, collections_payment_promise_broken, collections_payment_promise_cancelled, collections_payment_promise_created, collections_payment_promise_fulfilled, collections_payment_promise_updated, collections_reminder_sequence_completed, collections_reminder_sequence_created, collections_reminder_sequence_paused, collections_reminder_sequence_resumed, contract_term_cancelled, contract_term_completed, contract_term_created, contract_term_renewed, contract_term_terminated, coupon_codes_added, coupon_codes_deleted, coupon_codes_updated, coupon_created, coupon_deleted, coupon_set_created, coupon_set_deleted, coupon_set_updated, coupon_updated, credit_note_created, credit_note_created_with_backdating, credit_note_deleted, credit_note_updated, customer_business_entity_changed, customer_changed, customer_created, customer_deleted, customer_entitlements_updated, customer_moved_in, customer_moved_out, differential_price_created, differential_price_deleted, differential_price_updated, dunning_updated, einvoice_created, einvoice_updated, email_message_received, entitlement_overrides_auto_removed, entitlement_overrides_removed, entitlement_overrides_updated, feature_activated, feature_archived, feature_created, feature_deleted, feature_reactivated, feature_updated, gift_cancelled, gift_claimed, gift_expired, gift_scheduled, gift_unclaimed, gift_updated, grant_blocks_created, grant_blocks_updated, hierarchy_created, hierarchy_deleted, invoice_deleted, invoice_generated, invoice_generated_with_backdating, invoice_updated, item_created, item_deleted, item_entitlements_removed, item_entitlements_updated, item_family_created, item_family_deleted, item_family_updated, item_price_created, item_price_deleted, item_price_entitlements_removed, item_price_entitlements_updated, item_price_updated, item_updated, ledger_account_balance_updated, ledger_updated, mrr_updated, netd_payment_due_reminder, omnichannel_one_time_order_created, omnichannel_one_time_order_item_cancelled, omnichannel_subscription_created, omnichannel_subscription_imported, omnichannel_subscription_item_cancellation_scheduled, omnichannel_subscription_item_cancelled, omnichannel_subscription_item_change_scheduled, omnichannel_subscription_item_changed, omnichannel_subscription_item_downgrade_scheduled, omnichannel_subscription_item_downgraded, omnichannel_subscription_item_dunning_expired, omnichannel_subscription_item_dunning_started, omnichannel_subscription_item_expired, omnichannel_subscription_item_grace_period_expired, omnichannel_subscription_item_grace_period_started, omnichannel_subscription_item_mrr_updated, omnichannel_subscription_item_pause_scheduled, omnichannel_subscription_item_paused, omnichannel_subscription_item_reactivated, omnichannel_subscription_item_recovered, omnichannel_subscription_item_renewed, omnichannel_subscription_item_resubscribed, omnichannel_subscription_item_resumed, omnichannel_subscription_item_scheduled_cancellation_removed, omnichannel_subscription_item_scheduled_change_removed, omnichannel_subscription_item_scheduled_downgrade_removed, omnichannel_subscription_item_updated, omnichannel_subscription_item_upgraded, omnichannel_subscription_moved_in, omnichannel_transaction_created, order_cancelled, order_created, order_deleted, order_delivered, order_ready_to_process, order_ready_to_ship, order_resent, order_returned, order_updated, organization_details_created, organization_details_updated, payment_due_reminder, payment_failed, payment_initiated, payment_intent_created, payment_intent_updated, payment_refunded, payment_schedule_scheme_created, payment_schedule_scheme_deleted, payment_schedules_cancelled, payment_schedules_created, payment_schedules_updated, payment_source_added, payment_source_business_entity_changed, payment_source_deleted, payment_source_expired, payment_source_expiring, payment_source_locally_deleted, payment_source_updated, payment_succeeded, pending_invoice_created, pending_invoice_updated, price_ramp_created, price_ramp_deleted, price_ramp_updated, price_variant_created, price_variant_deleted, price_variant_updated, private_note_added, product_created, product_deleted, product_updated, promotional_credits_added, promotional_credits_deducted, purchase_created, quote_created, quote_deleted, quote_signature_cancelled, quote_signature_created, quote_signature_declined, quote_signature_signed, quote_signature_updated, quote_updated, record_purchase_failed, refund_failed, refund_initiated, retry_segment_assigned, rule_created, rule_deleted, rule_updated, sales_order_created, sales_order_updated, subscription_activated, subscription_activated_with_backdating, subscription_advance_invoice_schedule_added, subscription_advance_invoice_schedule_removed, subscription_advance_invoice_schedule_updated, subscription_business_entity_changed, subscription_canceled_with_backdating, subscription_cancellation_reminder, subscription_cancellation_scheduled, subscription_cancelled, subscription_changed, subscription_changed_with_backdating, subscription_changes_scheduled, subscription_created, subscription_created_with_backdating, subscription_deleted, subscription_entitlements_created, subscription_entitlements_updated, subscription_items_renewed, subscription_moved_in, subscription_moved_out, subscription_movement_failed, subscription_pause_scheduled, subscription_paused, subscription_ramp_applied, subscription_ramp_created, subscription_ramp_deleted, subscription_ramp_drafted, subscription_ramp_updated, subscription_reactivated, subscription_reactivated_with_backdating, subscription_renewal_reminder, subscription_renewed, subscription_resumed, subscription_resumption_scheduled, subscription_scheduled_cancellation_removed, subscription_scheduled_changes_removed, subscription_scheduled_pause_removed, subscription_scheduled_resumption_removed, subscription_shipping_address_updated, subscription_started, subscription_trial_end_reminder, subscription_trial_extended, tax_withheld_deleted, tax_withheld_recorded, tax_withheld_refunded, token_consumed, token_created, token_expired, transaction_created, transaction_deleted, transaction_updated, unbilled_charges_created, unbilled_charges_deleted, unbilled_charges_invoiced, unbilled_charges_voided, usage_file_ingested, variant_created, variant_deleted, variant_updated, vault_token_created, vault_token_deleted, vault_token_updated, virtual_bank_account_added, virtual_bank_account_deleted, virtual_bank_account_updated, voucher_create_failed, voucher_created, voucher_expired
