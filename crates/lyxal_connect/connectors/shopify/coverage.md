# Couverture du connecteur `shopify`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : Shopify Admin API, version `2026-10` (GraphQL (introspection))
* Empreinte de la spécification : `sha256:11f13f397d808d55c87d04b21771c8dd88b1c414082245df6c76a0a7cf6552c8`
* Source : https://shopify.dev/docs/api/admin-graphql/2026-10 (schéma d'introspection de la version 2026-10, lu le 2026-12-06, non recopié)
* Licence de la spécification : aucune licence déclarée pour le schéma (conditions d'utilisation des API de Shopify seulement) : non recopié dans le dépôt, lu pour les noms, arguments et types
* Version du connecteur : `0.1.0`
* Opérations : 753 générées, 82 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `abandoned_checkouts` | `abandoned_checkout_list` | `query abandonedCheckouts` | read | graphql_cursor | graphql_errors |
| `abandoned_checkouts` | `abandoned_checkouts_count_get` | `query abandonedCheckoutsCount` | read | — | graphql_errors |
| `abandoned_checkouts` | `abandonment_by_abandoned_checkout_id_get` | `query abandonmentByAbandonedCheckoutId` | read | — | graphql_errors |
| `abandoned_checkouts` | `abandonment_get` | `query abandonment` | read | — | graphql_errors |
| `abandoned_checkouts` | `abandonment_update_activities_delivery_statuses` | `mutation abandonmentUpdateActivitiesDeliveryStatuses` | write | — | graphql_errors |
| `admin` | `event_get` | `query event` | read | — | graphql_errors |
| `admin` | `event_list` | `query events` | read | graphql_cursor | graphql_errors |
| `admin` | `events_count_get` | `query eventsCount` | read | — | graphql_errors |
| `admin` | `flow_trigger_receive` | `mutation flowTriggerReceive` | write | — | graphql_errors |
| `admin` | `node_get` | `query node` | read | — | graphql_errors |
| `admin` | `node_list` | `query nodes` | read | — | graphql_errors |
| `admin` | `rollout_get` | `query rollout` | read | — | graphql_errors |
| `admin` | `rollout_list` | `query rollouts` | read | graphql_cursor | graphql_errors |
| `admin` | `saved_search_create` | `mutation savedSearchCreate` | write | — | graphql_errors |
| `admin` | `saved_search_delete` | `mutation savedSearchDelete` | write | — | graphql_errors |
| `admin` | `saved_search_update` | `mutation savedSearchUpdate` | write | — | graphql_errors |
| `admin` | `storefront_access_token_delete` | `mutation storefrontAccessTokenDelete` | write | — | graphql_errors |
| `admin` | `tags_add` | `mutation tagsAdd` | write | — | graphql_errors |
| `admin` | `tags_remove` | `mutation tagsRemove` | write | — | graphql_errors |
| `analytics` | `analytics_annotation_create` | `mutation analyticsAnnotationCreate` | write | — | graphql_errors |
| `analytics` | `analytics_annotation_delete` | `mutation analyticsAnnotationDelete` | write | — | graphql_errors |
| `analytics` | `analytics_annotation_update` | `mutation analyticsAnnotationUpdate` | write | — | graphql_errors |
| `analytics` | `analytics_target_create` | `mutation analyticsTargetCreate` | write | — | graphql_errors |
| `analytics` | `analytics_target_list` | `query analyticsTargets` | read | graphql_cursor | graphql_errors |
| `analytics` | `analytics_target_update` | `mutation analyticsTargetUpdate` | write | — | graphql_errors |
| `analytics` | `analytics_targets_delete` | `mutation analyticsTargetsDelete` | write | — | graphql_errors |
| `analytics` | `shopifyql_query_run` | `query shopifyqlQuery` | read | — | graphql_errors |
| `apps` | `app_by_handle_get` | `query appByHandle` | read | — | graphql_errors |
| `apps` | `app_by_key_get` | `query appByKey` | read | — | graphql_errors |
| `apps` | `app_get` | `query app` | read | — | graphql_errors |
| `apps` | `app_installation_get` | `query appInstallation` | read | — | graphql_errors |
| `apps` | `app_installation_list` | `query appInstallations` | read | graphql_cursor | graphql_errors |
| `apps` | `app_purchase_one_time_create` | `mutation appPurchaseOneTimeCreate` | write | — | graphql_errors |
| `apps` | `app_revoke_access_scopes` | `mutation appRevokeAccessScopes` | write | — | graphql_errors |
| `apps` | `app_subscription_cancel` | `mutation appSubscriptionCancel` | write | — | graphql_errors |
| `apps` | `app_subscription_create` | `mutation appSubscriptionCreate` | write | — | graphql_errors |
| `apps` | `app_subscription_line_item_update` | `mutation appSubscriptionLineItemUpdate` | write | — | graphql_errors |
| `apps` | `app_subscription_trial_extend` | `mutation appSubscriptionTrialExtend` | write | — | graphql_errors |
| `apps` | `app_uninstall` | `mutation appUninstall` | write | — | graphql_errors |
| `apps` | `app_usage_record_create` | `mutation appUsageRecordCreate` | write | — | graphql_errors |
| `apps` | `current_app_installation_get` | `query currentAppInstallation` | read | — | graphql_errors |
| `apps` | `mobile_platform_application_create` | `mutation mobilePlatformApplicationCreate` | write | — | graphql_errors |
| `apps` | `mobile_platform_application_delete` | `mutation mobilePlatformApplicationDelete` | write | — | graphql_errors |
| `apps` | `mobile_platform_application_get` | `query mobilePlatformApplication` | read | — | graphql_errors |
| `apps` | `mobile_platform_application_list` | `query mobilePlatformApplications` | read | graphql_cursor | graphql_errors |
| `apps` | `mobile_platform_application_update` | `mutation mobilePlatformApplicationUpdate` | write | — | graphql_errors |
| `apps` | `preview_install` | `mutation previewInstall` | write | — | graphql_errors |
| `apps` | `public_api_version_list` | `query publicApiVersions` | read | — | graphql_errors |
| `bulk_operations` | `bulk_operation_cancel` | `mutation bulkOperationCancel` | write | — | graphql_errors |
| `bulk_operations` | `bulk_operation_get` | `query bulkOperation` | read | — | graphql_errors |
| `bulk_operations` | `bulk_operation_list` | `query bulkOperations` | read | graphql_cursor | graphql_errors |
| `bulk_operations` | `bulk_operation_run_mutation` | `mutation bulkOperationRunMutation` | write | — | graphql_errors |
| `bulk_operations` | `bulk_operation_run_query` | `mutation bulkOperationRunQuery` | write | — | graphql_errors |
| `bulk_operations` | `job_get` | `query job` | read | — | graphql_errors |
| `catalogs` | `catalog_context_update` | `mutation catalogContextUpdate` | write | — | graphql_errors |
| `catalogs` | `catalog_create` | `mutation catalogCreate` | write | — | graphql_errors |
| `catalogs` | `catalog_delete` | `mutation catalogDelete` | write | — | graphql_errors |
| `catalogs` | `catalog_get` | `query catalog` | read | — | graphql_errors |
| `catalogs` | `catalog_list` | `query catalogs` | read | graphql_cursor | graphql_errors |
| `catalogs` | `catalog_operation_list` | `query catalogOperations` | read | — | graphql_errors |
| `catalogs` | `catalog_update` | `mutation catalogUpdate` | write | — | graphql_errors |
| `catalogs` | `catalogs_count_get` | `query catalogsCount` | read | — | graphql_errors |
| `catalogs` | `price_list_create` | `mutation priceListCreate` | write | — | graphql_errors |
| `catalogs` | `price_list_delete` | `mutation priceListDelete` | write | — | graphql_errors |
| `catalogs` | `price_list_fixed_prices_add` | `mutation priceListFixedPricesAdd` | write | — | graphql_errors |
| `catalogs` | `price_list_fixed_prices_by_product_update` | `mutation priceListFixedPricesByProductUpdate` | write | — | graphql_errors |
| `catalogs` | `price_list_fixed_prices_delete` | `mutation priceListFixedPricesDelete` | write | — | graphql_errors |
| `catalogs` | `price_list_fixed_prices_update` | `mutation priceListFixedPricesUpdate` | write | — | graphql_errors |
| `catalogs` | `price_list_get` | `query priceList` | read | — | graphql_errors |
| `catalogs` | `price_list_list` | `query priceLists` | read | graphql_cursor | graphql_errors |
| `catalogs` | `price_list_update` | `mutation priceListUpdate` | write | — | graphql_errors |
| `catalogs` | `quantity_pricing_by_variant_update` | `mutation quantityPricingByVariantUpdate` | write | — | graphql_errors |
| `catalogs` | `quantity_rules_add` | `mutation quantityRulesAdd` | write | — | graphql_errors |
| `catalogs` | `quantity_rules_delete` | `mutation quantityRulesDelete` | write | — | graphql_errors |
| `collections` | `collection_by_identifier_get` | `query collectionByIdentifier` | read | — | graphql_errors |
| `collections` | `collection_condition_metafield_definition_list` | `query collectionConditionMetafieldDefinitions` | read | — | graphql_errors |
| `collections` | `collection_conditions_source_create` | `mutation collectionConditionsSourceCreate` | write | — | graphql_errors |
| `collections` | `collection_conditions_source_delete` | `mutation collectionConditionsSourceDelete` | write | — | graphql_errors |
| `collections` | `collection_conditions_source_list` | `query collectionConditionsSources` | read | graphql_cursor | graphql_errors |
| `collections` | `collection_conditions_source_update` | `mutation collectionConditionsSourceUpdate` | write | — | graphql_errors |
| `collections` | `collection_conditions_sources_by_app_list` | `query collectionConditionsSourcesByApp` | read | graphql_cursor | graphql_errors |
| `collections` | `collection_create` | `mutation collectionCreate` | write | — | graphql_errors |
| `collections` | `collection_delete` | `mutation collectionDelete` | write | — | graphql_errors |
| `collections` | `collection_duplicate` | `mutation collectionDuplicate` | write | — | graphql_errors |
| `collections` | `collection_get` | `query collection` | read | — | graphql_errors |
| `collections` | `collection_list` | `query collections` | read | graphql_cursor | graphql_errors |
| `collections` | `collection_reorder_products` | `mutation collectionReorderProducts` | write | — | graphql_errors |
| `collections` | `collection_saved_search_list` | `query collectionSavedSearches` | read | graphql_cursor | graphql_errors |
| `collections` | `collection_update` | `mutation collectionUpdate` | write | — | graphql_errors |
| `collections` | `collections_count_get` | `query collectionsCount` | read | — | graphql_errors |
| `companies` | `companies_count_get` | `query companiesCount` | read | — | graphql_errors |
| `companies` | `companies_delete` | `mutation companiesDelete` | write | — | graphql_errors |
| `companies` | `company_address_delete` | `mutation companyAddressDelete` | write | — | graphql_errors |
| `companies` | `company_assign_customer_as_contact` | `mutation companyAssignCustomerAsContact` | write | — | graphql_errors |
| `companies` | `company_assign_main_contact` | `mutation companyAssignMainContact` | write | — | graphql_errors |
| `companies` | `company_contact_assign_role` | `mutation companyContactAssignRole` | write | — | graphql_errors |
| `companies` | `company_contact_assign_roles` | `mutation companyContactAssignRoles` | write | — | graphql_errors |
| `companies` | `company_contact_create` | `mutation companyContactCreate` | write | — | graphql_errors |
| `companies` | `company_contact_delete` | `mutation companyContactDelete` | write | — | graphql_errors |
| `companies` | `company_contact_get` | `query companyContact` | read | — | graphql_errors |
| `companies` | `company_contact_remove_from_company` | `mutation companyContactRemoveFromCompany` | write | — | graphql_errors |
| `companies` | `company_contact_revoke_role` | `mutation companyContactRevokeRole` | write | — | graphql_errors |
| `companies` | `company_contact_revoke_roles` | `mutation companyContactRevokeRoles` | write | — | graphql_errors |
| `companies` | `company_contact_role_get` | `query companyContactRole` | read | — | graphql_errors |
| `companies` | `company_contact_send_welcome_email` | `mutation companyContactSendWelcomeEmail` | write | — | graphql_errors |
| `companies` | `company_contact_update` | `mutation companyContactUpdate` | write | — | graphql_errors |
| `companies` | `company_contacts_delete` | `mutation companyContactsDelete` | write | — | graphql_errors |
| `companies` | `company_create` | `mutation companyCreate` | write | — | graphql_errors |
| `companies` | `company_delete` | `mutation companyDelete` | write | — | graphql_errors |
| `companies` | `company_get` | `query company` | read | — | graphql_errors |
| `companies` | `company_list` | `query companies` | read | graphql_cursor | graphql_errors |
| `companies` | `company_location_assign_address` | `mutation companyLocationAssignAddress` | write | — | graphql_errors |
| `companies` | `company_location_assign_roles` | `mutation companyLocationAssignRoles` | write | — | graphql_errors |
| `companies` | `company_location_assign_staff_members` | `mutation companyLocationAssignStaffMembers` | write | — | graphql_errors |
| `companies` | `company_location_create` | `mutation companyLocationCreate` | write | — | graphql_errors |
| `companies` | `company_location_delete` | `mutation companyLocationDelete` | write | — | graphql_errors |
| `companies` | `company_location_get` | `query companyLocation` | read | — | graphql_errors |
| `companies` | `company_location_list` | `query companyLocations` | read | graphql_cursor | graphql_errors |
| `companies` | `company_location_remove_staff_members` | `mutation companyLocationRemoveStaffMembers` | write | — | graphql_errors |
| `companies` | `company_location_revoke_roles` | `mutation companyLocationRevokeRoles` | write | — | graphql_errors |
| `companies` | `company_location_tax_settings_update` | `mutation companyLocationTaxSettingsUpdate` | write | — | graphql_errors |
| `companies` | `company_location_update` | `mutation companyLocationUpdate` | write | — | graphql_errors |
| `companies` | `company_locations_delete` | `mutation companyLocationsDelete` | write | — | graphql_errors |
| `companies` | `company_revoke_main_contact` | `mutation companyRevokeMainContact` | write | — | graphql_errors |
| `companies` | `company_update` | `mutation companyUpdate` | write | — | graphql_errors |
| `customer_payment_methods` | `customer_payment_method_create_from_duplication_data` | `mutation customerPaymentMethodCreateFromDuplicationData` | write | — | graphql_errors |
| `customer_payment_methods` | `customer_payment_method_credit_card_create` | `mutation customerPaymentMethodCreditCardCreate` | write | — | graphql_errors |
| `customer_payment_methods` | `customer_payment_method_credit_card_update` | `mutation customerPaymentMethodCreditCardUpdate` | write | — | graphql_errors |
| `customer_payment_methods` | `customer_payment_method_get` | `query customerPaymentMethod` | read | — | graphql_errors |
| `customer_payment_methods` | `customer_payment_method_paypal_billing_agreement_create` | `mutation customerPaymentMethodPaypalBillingAgreementCreate` | write | — | graphql_errors |
| `customer_payment_methods` | `customer_payment_method_paypal_billing_agreement_update` | `mutation customerPaymentMethodPaypalBillingAgreementUpdate` | write | — | graphql_errors |
| `customer_payment_methods` | `customer_payment_method_remote_create` | `mutation customerPaymentMethodRemoteCreate` | write | — | graphql_errors |
| `customer_payment_methods` | `customer_payment_method_revoke` | `mutation customerPaymentMethodRevoke` | write | — | graphql_errors |
| `customer_payment_methods` | `customer_payment_method_send_update_email` | `mutation customerPaymentMethodSendUpdateEmail` | write | — | graphql_errors |
| `customer_payment_methods` | `payment_instrument_send_add_email` | `mutation paymentInstrumentSendAddEmail` | write | — | graphql_errors |
| `customers` | `customer_add_tax_exemptions` | `mutation customerAddTaxExemptions` | write | — | graphql_errors |
| `customers` | `customer_address_create` | `mutation customerAddressCreate` | write | — | graphql_errors |
| `customers` | `customer_address_delete` | `mutation customerAddressDelete` | write | — | graphql_errors |
| `customers` | `customer_address_update` | `mutation customerAddressUpdate` | write | — | graphql_errors |
| `customers` | `customer_by_identifier_get` | `query customerByIdentifier` | read | — | graphql_errors |
| `customers` | `customer_cancel_data_erasure` | `mutation customerCancelDataErasure` | write | — | graphql_errors |
| `customers` | `customer_create` | `mutation customerCreate` | write | — | graphql_errors |
| `customers` | `customer_delete` | `mutation customerDelete` | write | — | graphql_errors |
| `customers` | `customer_email_marketing_consent_update` | `mutation customerEmailMarketingConsentUpdate` | write | — | graphql_errors |
| `customers` | `customer_get` | `query customer` | read | — | graphql_errors |
| `customers` | `customer_list` | `query customers` | read | graphql_cursor | graphql_errors |
| `customers` | `customer_merge` | `mutation customerMerge` | write | — | graphql_errors |
| `customers` | `customer_merge_job_status_get` | `query customerMergeJobStatus` | read | — | graphql_errors |
| `customers` | `customer_merge_preview_get` | `query customerMergePreview` | read | — | graphql_errors |
| `customers` | `customer_remove_tax_exemptions` | `mutation customerRemoveTaxExemptions` | write | — | graphql_errors |
| `customers` | `customer_replace_tax_exemptions` | `mutation customerReplaceTaxExemptions` | write | — | graphql_errors |
| `customers` | `customer_request_data_erasure` | `mutation customerRequestDataErasure` | write | — | graphql_errors |
| `customers` | `customer_send_account_invite_email` | `mutation customerSendAccountInviteEmail` | write | — | graphql_errors |
| `customers` | `customer_set` | `mutation customerSet` | write | — | graphql_errors |
| `customers` | `customer_sms_marketing_consent_update` | `mutation customerSmsMarketingConsentUpdate` | write | — | graphql_errors |
| `customers` | `customer_update` | `mutation customerUpdate` | write | — | graphql_errors |
| `customers` | `customer_update_default_address` | `mutation customerUpdateDefaultAddress` | write | — | graphql_errors |
| `customers` | `customer_whats_app_marketing_consent_update` | `mutation customerWhatsAppMarketingConsentUpdate` | write | — | graphql_errors |
| `customers` | `customers_count_get` | `query customersCount` | read | — | graphql_errors |
| `customers` | `data_sale_opt_out` | `mutation dataSaleOptOut` | write | — | graphql_errors |
| `delivery` | `delivery_profile_create` | `mutation deliveryProfileCreate` | write | — | graphql_errors |
| `delivery` | `delivery_profile_get` | `query deliveryProfile` | read | — | graphql_errors |
| `delivery` | `delivery_profile_list` | `query deliveryProfiles` | read | graphql_cursor | graphql_errors |
| `delivery` | `delivery_profile_remove` | `mutation deliveryProfileRemove` | write | — | graphql_errors |
| `delivery` | `delivery_profile_update` | `mutation deliveryProfileUpdate` | write | — | graphql_errors |
| `delivery` | `delivery_promise_participant_list` | `query deliveryPromiseParticipants` | read | graphql_cursor | graphql_errors |
| `delivery` | `delivery_promise_participants_update` | `mutation deliveryPromiseParticipantsUpdate` | write | — | graphql_errors |
| `delivery` | `delivery_promise_provider_get` | `query deliveryPromiseProvider` | read | — | graphql_errors |
| `delivery` | `delivery_promise_provider_upsert` | `mutation deliveryPromiseProviderUpsert` | write | — | graphql_errors |
| `delivery` | `delivery_promise_settings_get` | `query deliveryPromiseSettings` | read | — | graphql_errors |
| `delivery` | `delivery_setting_update` | `mutation deliverySettingUpdate` | write | — | graphql_errors |
| `discounts` | `app_discount_type_get` | `query appDiscountType` | read | — | graphql_errors |
| `discounts` | `app_discount_type_list` | `query appDiscountTypes` | read | — | graphql_errors |
| `discounts` | `app_discount_types_node_list` | `query appDiscountTypesNodes` | read | graphql_cursor | graphql_errors |
| `discounts` | `automatic_discount_saved_search_list` | `query automaticDiscountSavedSearches` | read | graphql_cursor | graphql_errors |
| `discounts` | `code_discount_node_by_code_get` | `query codeDiscountNodeByCode` | read | — | graphql_errors |
| `discounts` | `code_discount_saved_search_list` | `query codeDiscountSavedSearches` | read | graphql_cursor | graphql_errors |
| `discounts` | `discount_automatic_activate` | `mutation discountAutomaticActivate` | write | — | graphql_errors |
| `discounts` | `discount_automatic_app_create` | `mutation discountAutomaticAppCreate` | write | — | graphql_errors |
| `discounts` | `discount_automatic_app_update` | `mutation discountAutomaticAppUpdate` | write | — | graphql_errors |
| `discounts` | `discount_automatic_basic_create` | `mutation discountAutomaticBasicCreate` | write | — | graphql_errors |
| `discounts` | `discount_automatic_basic_update` | `mutation discountAutomaticBasicUpdate` | write | — | graphql_errors |
| `discounts` | `discount_automatic_bulk_delete` | `mutation discountAutomaticBulkDelete` | write | — | graphql_errors |
| `discounts` | `discount_automatic_bxgy_create` | `mutation discountAutomaticBxgyCreate` | write | — | graphql_errors |
| `discounts` | `discount_automatic_bxgy_update` | `mutation discountAutomaticBxgyUpdate` | write | — | graphql_errors |
| `discounts` | `discount_automatic_deactivate` | `mutation discountAutomaticDeactivate` | write | — | graphql_errors |
| `discounts` | `discount_automatic_delete` | `mutation discountAutomaticDelete` | write | — | graphql_errors |
| `discounts` | `discount_automatic_free_shipping_create` | `mutation discountAutomaticFreeShippingCreate` | write | — | graphql_errors |
| `discounts` | `discount_automatic_free_shipping_update` | `mutation discountAutomaticFreeShippingUpdate` | write | — | graphql_errors |
| `discounts` | `discount_bulk_tags_add` | `mutation discountBulkTagsAdd` | write | — | graphql_errors |
| `discounts` | `discount_bulk_tags_remove` | `mutation discountBulkTagsRemove` | write | — | graphql_errors |
| `discounts` | `discount_code_activate` | `mutation discountCodeActivate` | write | — | graphql_errors |
| `discounts` | `discount_code_app_create` | `mutation discountCodeAppCreate` | write | — | graphql_errors |
| `discounts` | `discount_code_app_update` | `mutation discountCodeAppUpdate` | write | — | graphql_errors |
| `discounts` | `discount_code_basic_create` | `mutation discountCodeBasicCreate` | write | — | graphql_errors |
| `discounts` | `discount_code_basic_update` | `mutation discountCodeBasicUpdate` | write | — | graphql_errors |
| `discounts` | `discount_code_bulk_activate` | `mutation discountCodeBulkActivate` | write | — | graphql_errors |
| `discounts` | `discount_code_bulk_deactivate` | `mutation discountCodeBulkDeactivate` | write | — | graphql_errors |
| `discounts` | `discount_code_bulk_delete` | `mutation discountCodeBulkDelete` | write | — | graphql_errors |
| `discounts` | `discount_code_bxgy_create` | `mutation discountCodeBxgyCreate` | write | — | graphql_errors |
| `discounts` | `discount_code_bxgy_update` | `mutation discountCodeBxgyUpdate` | write | — | graphql_errors |
| `discounts` | `discount_code_deactivate` | `mutation discountCodeDeactivate` | write | — | graphql_errors |
| `discounts` | `discount_code_delete` | `mutation discountCodeDelete` | write | — | graphql_errors |
| `discounts` | `discount_code_free_shipping_create` | `mutation discountCodeFreeShippingCreate` | write | — | graphql_errors |
| `discounts` | `discount_code_free_shipping_update` | `mutation discountCodeFreeShippingUpdate` | write | — | graphql_errors |
| `discounts` | `discount_code_redeem_code_bulk_delete` | `mutation discountCodeRedeemCodeBulkDelete` | write | — | graphql_errors |
| `discounts` | `discount_codes_count_get` | `query discountCodesCount` | read | — | graphql_errors |
| `discounts` | `discount_node_get` | `query discountNode` | read | — | graphql_errors |
| `discounts` | `discount_node_list` | `query discountNodes` | read | graphql_cursor | graphql_errors |
| `discounts` | `discount_nodes_count_get` | `query discountNodesCount` | read | — | graphql_errors |
| `discounts` | `discount_redeem_code_bulk_add` | `mutation discountRedeemCodeBulkAdd` | write | — | graphql_errors |
| `discounts` | `discount_redeem_code_bulk_creation_get` | `query discountRedeemCodeBulkCreation` | read | — | graphql_errors |
| `discounts` | `discount_redeem_code_saved_search_list` | `query discountRedeemCodeSavedSearches` | read | graphql_cursor | graphql_errors |
| `discounts` | `discount_tag_list` | `query discountTags` | read | graphql_cursor | graphql_errors |
| `draft_orders` | `draft_order_available_delivery_options_get` | `query draftOrderAvailableDeliveryOptions` | read | — | graphql_errors |
| `draft_orders` | `draft_order_bulk_add_tags` | `mutation draftOrderBulkAddTags` | write | — | graphql_errors |
| `draft_orders` | `draft_order_bulk_delete` | `mutation draftOrderBulkDelete` | write | — | graphql_errors |
| `draft_orders` | `draft_order_bulk_remove_tags` | `mutation draftOrderBulkRemoveTags` | write | — | graphql_errors |
| `draft_orders` | `draft_order_calculate` | `mutation draftOrderCalculate` | write | — | graphql_errors |
| `draft_orders` | `draft_order_complete` | `mutation draftOrderComplete` | write | — | graphql_errors |
| `draft_orders` | `draft_order_create` | `mutation draftOrderCreate` | write | — | graphql_errors |
| `draft_orders` | `draft_order_create_from_order` | `mutation draftOrderCreateFromOrder` | write | — | graphql_errors |
| `draft_orders` | `draft_order_delete` | `mutation draftOrderDelete` | write | — | graphql_errors |
| `draft_orders` | `draft_order_duplicate` | `mutation draftOrderDuplicate` | write | — | graphql_errors |
| `draft_orders` | `draft_order_get` | `query draftOrder` | read | — | graphql_errors |
| `draft_orders` | `draft_order_invoice_preview` | `mutation draftOrderInvoicePreview` | write | — | graphql_errors |
| `draft_orders` | `draft_order_invoice_send` | `mutation draftOrderInvoiceSend` | write | — | graphql_errors |
| `draft_orders` | `draft_order_list` | `query draftOrders` | read | graphql_cursor | graphql_errors |
| `draft_orders` | `draft_order_saved_search_list` | `query draftOrderSavedSearches` | read | graphql_cursor | graphql_errors |
| `draft_orders` | `draft_order_tag_get` | `query draftOrderTag` | read | — | graphql_errors |
| `draft_orders` | `draft_order_update` | `mutation draftOrderUpdate` | write | — | graphql_errors |
| `draft_orders` | `draft_orders_count_get` | `query draftOrdersCount` | read | — | graphql_errors |
| `files` | `file_acknowledge_update_failed` | `mutation fileAcknowledgeUpdateFailed` | write | — | graphql_errors |
| `files` | `file_create` | `mutation fileCreate` | write | — | graphql_errors |
| `files` | `file_delete` | `mutation fileDelete` | write | — | graphql_errors |
| `files` | `file_list` | `query files` | read | graphql_cursor | graphql_errors |
| `files` | `file_saved_search_list` | `query fileSavedSearches` | read | graphql_cursor | graphql_errors |
| `files` | `file_update` | `mutation fileUpdate` | write | — | graphql_errors |
| `fulfillment_services` | `available_carrier_service_list` | `query availableCarrierServices` | read | — | graphql_errors |
| `fulfillment_services` | `carrier_service_create` | `mutation carrierServiceCreate` | write | — | graphql_errors |
| `fulfillment_services` | `carrier_service_delete` | `mutation carrierServiceDelete` | write | — | graphql_errors |
| `fulfillment_services` | `carrier_service_get` | `query carrierService` | read | — | graphql_errors |
| `fulfillment_services` | `carrier_service_list` | `query carrierServices` | read | graphql_cursor | graphql_errors |
| `fulfillment_services` | `carrier_service_update` | `mutation carrierServiceUpdate` | write | — | graphql_errors |
| `fulfillment_services` | `fulfillment_service_create` | `mutation fulfillmentServiceCreate` | write | — | graphql_errors |
| `fulfillment_services` | `fulfillment_service_delete` | `mutation fulfillmentServiceDelete` | write | — | graphql_errors |
| `fulfillment_services` | `fulfillment_service_get` | `query fulfillmentService` | read | — | graphql_errors |
| `fulfillment_services` | `fulfillment_service_update` | `mutation fulfillmentServiceUpdate` | write | — | graphql_errors |
| `fulfillments` | `assigned_fulfillment_order_list` | `query assignedFulfillmentOrders` | read | graphql_cursor | graphql_errors |
| `fulfillments` | `fulfillment_cancel` | `mutation fulfillmentCancel` | write | — | graphql_errors |
| `fulfillments` | `fulfillment_create` | `mutation fulfillmentCreate` | write | — | graphql_errors |
| `fulfillments` | `fulfillment_event_create` | `mutation fulfillmentEventCreate` | write | — | graphql_errors |
| `fulfillments` | `fulfillment_get` | `query fulfillment` | read | — | graphql_errors |
| `fulfillments` | `fulfillment_order_accept_cancellation_request` | `mutation fulfillmentOrderAcceptCancellationRequest` | write | — | graphql_errors |
| `fulfillments` | `fulfillment_order_accept_fulfillment_request` | `mutation fulfillmentOrderAcceptFulfillmentRequest` | write | — | graphql_errors |
| `fulfillments` | `fulfillment_order_cancel` | `mutation fulfillmentOrderCancel` | write | — | graphql_errors |
| `fulfillments` | `fulfillment_order_close` | `mutation fulfillmentOrderClose` | write | — | graphql_errors |
| `fulfillments` | `fulfillment_order_get` | `query fulfillmentOrder` | read | — | graphql_errors |
| `fulfillments` | `fulfillment_order_hold` | `mutation fulfillmentOrderHold` | write | — | graphql_errors |
| `fulfillments` | `fulfillment_order_line_items_prepared_for_pickup` | `mutation fulfillmentOrderLineItemsPreparedForPickup` | write | — | graphql_errors |
| `fulfillments` | `fulfillment_order_list` | `query fulfillmentOrders` | read | graphql_cursor | graphql_errors |
| `fulfillments` | `fulfillment_order_merge` | `mutation fulfillmentOrderMerge` | write | — | graphql_errors |
| `fulfillments` | `fulfillment_order_move` | `mutation fulfillmentOrderMove` | write | — | graphql_errors |
| `fulfillments` | `fulfillment_order_open` | `mutation fulfillmentOrderOpen` | write | — | graphql_errors |
| `fulfillments` | `fulfillment_order_reject_cancellation_request` | `mutation fulfillmentOrderRejectCancellationRequest` | write | — | graphql_errors |
| `fulfillments` | `fulfillment_order_reject_fulfillment_request` | `mutation fulfillmentOrderRejectFulfillmentRequest` | write | — | graphql_errors |
| `fulfillments` | `fulfillment_order_release_hold` | `mutation fulfillmentOrderReleaseHold` | write | — | graphql_errors |
| `fulfillments` | `fulfillment_order_report_progress` | `mutation fulfillmentOrderReportProgress` | write | — | graphql_errors |
| `fulfillments` | `fulfillment_order_reschedule` | `mutation fulfillmentOrderReschedule` | write | — | graphql_errors |
| `fulfillments` | `fulfillment_order_split` | `mutation fulfillmentOrderSplit` | write | — | graphql_errors |
| `fulfillments` | `fulfillment_order_submit_cancellation_request` | `mutation fulfillmentOrderSubmitCancellationRequest` | write | — | graphql_errors |
| `fulfillments` | `fulfillment_order_submit_fulfillment_request` | `mutation fulfillmentOrderSubmitFulfillmentRequest` | write | — | graphql_errors |
| `fulfillments` | `fulfillment_orders_reroute` | `mutation fulfillmentOrdersReroute` | write | — | graphql_errors |
| `fulfillments` | `fulfillment_orders_set_fulfillment_deadline` | `mutation fulfillmentOrdersSetFulfillmentDeadline` | write | — | graphql_errors |
| `fulfillments` | `fulfillment_tracking_info_update` | `mutation fulfillmentTrackingInfoUpdate` | write | — | graphql_errors |
| `fulfillments` | `manual_holds_fulfillment_order_list` | `query manualHoldsFulfillmentOrders` | read | graphql_cursor | graphql_errors |
| `fulfillments` | `shipping_label_get` | `query shippingLabel` | read | — | graphql_errors |
| `fulfillments` | `shipping_label_purchase` | `mutation shippingLabelPurchase` | write | — | graphql_errors |
| `fulfillments` | `shipping_package_delete` | `mutation shippingPackageDelete` | write | — | graphql_errors |
| `fulfillments` | `shipping_package_make_default` | `mutation shippingPackageMakeDefault` | write | — | graphql_errors |
| `fulfillments` | `shipping_package_update` | `mutation shippingPackageUpdate` | write | — | graphql_errors |
| `functions` | `cart_transform_create` | `mutation cartTransformCreate` | write | — | graphql_errors |
| `functions` | `cart_transform_delete` | `mutation cartTransformDelete` | write | — | graphql_errors |
| `functions` | `cart_transform_list` | `query cartTransforms` | read | graphql_cursor | graphql_errors |
| `functions` | `delivery_customization_activation` | `mutation deliveryCustomizationActivation` | write | — | graphql_errors |
| `functions` | `delivery_customization_create` | `mutation deliveryCustomizationCreate` | write | — | graphql_errors |
| `functions` | `delivery_customization_delete` | `mutation deliveryCustomizationDelete` | write | — | graphql_errors |
| `functions` | `delivery_customization_get` | `query deliveryCustomization` | read | — | graphql_errors |
| `functions` | `delivery_customization_list` | `query deliveryCustomizations` | read | graphql_cursor | graphql_errors |
| `functions` | `delivery_customization_update` | `mutation deliveryCustomizationUpdate` | write | — | graphql_errors |
| `functions` | `fulfillment_constraint_rule_create` | `mutation fulfillmentConstraintRuleCreate` | write | — | graphql_errors |
| `functions` | `fulfillment_constraint_rule_delete` | `mutation fulfillmentConstraintRuleDelete` | write | — | graphql_errors |
| `functions` | `fulfillment_constraint_rule_list` | `query fulfillmentConstraintRules` | read | — | graphql_errors |
| `functions` | `fulfillment_constraint_rule_update` | `mutation fulfillmentConstraintRuleUpdate` | write | — | graphql_errors |
| `functions` | `payment_customization_activation` | `mutation paymentCustomizationActivation` | write | — | graphql_errors |
| `functions` | `payment_customization_create` | `mutation paymentCustomizationCreate` | write | — | graphql_errors |
| `functions` | `payment_customization_delete` | `mutation paymentCustomizationDelete` | write | — | graphql_errors |
| `functions` | `payment_customization_get` | `query paymentCustomization` | read | — | graphql_errors |
| `functions` | `payment_customization_list` | `query paymentCustomizations` | read | graphql_cursor | graphql_errors |
| `functions` | `payment_customization_update` | `mutation paymentCustomizationUpdate` | write | — | graphql_errors |
| `functions` | `shopify_function_get` | `query shopifyFunction` | read | — | graphql_errors |
| `functions` | `shopify_function_list` | `query shopifyFunctions` | read | graphql_cursor | graphql_errors |
| `functions` | `validation_create` | `mutation validationCreate` | write | — | graphql_errors |
| `functions` | `validation_delete` | `mutation validationDelete` | write | — | graphql_errors |
| `functions` | `validation_get` | `query validation` | read | — | graphql_errors |
| `functions` | `validation_list` | `query validations` | read | graphql_cursor | graphql_errors |
| `functions` | `validation_update` | `mutation validationUpdate` | write | — | graphql_errors |
| `gift_cards` | `gift_card_configuration_get` | `query giftCardConfiguration` | read | — | graphql_errors |
| `gift_cards` | `gift_card_create` | `mutation giftCardCreate` | write | — | graphql_errors |
| `gift_cards` | `gift_card_credit` | `mutation giftCardCredit` | write | — | graphql_errors |
| `gift_cards` | `gift_card_deactivate` | `mutation giftCardDeactivate` | write | — | graphql_errors |
| `gift_cards` | `gift_card_debit` | `mutation giftCardDebit` | write | — | graphql_errors |
| `gift_cards` | `gift_card_get` | `query giftCard` | read | — | graphql_errors |
| `gift_cards` | `gift_card_list` | `query giftCards` | read | graphql_cursor | graphql_errors |
| `gift_cards` | `gift_card_product_set` | `mutation giftCardProductSet` | write | — | graphql_errors |
| `gift_cards` | `gift_card_send_notification_to_customer` | `mutation giftCardSendNotificationToCustomer` | write | — | graphql_errors |
| `gift_cards` | `gift_card_send_notification_to_recipient` | `mutation giftCardSendNotificationToRecipient` | write | — | graphql_errors |
| `gift_cards` | `gift_card_update` | `mutation giftCardUpdate` | write | — | graphql_errors |
| `gift_cards` | `gift_cards_count_get` | `query giftCardsCount` | read | — | graphql_errors |
| `inventory` | `inventory_activate` | `mutation inventoryActivate` | write | — | graphql_errors |
| `inventory` | `inventory_adjust_quantities` | `mutation inventoryAdjustQuantities` | write | — | graphql_errors |
| `inventory` | `inventory_bulk_toggle_activation` | `mutation inventoryBulkToggleActivation` | write | — | graphql_errors |
| `inventory` | `inventory_deactivate` | `mutation inventoryDeactivate` | write | — | graphql_errors |
| `inventory` | `inventory_item_get` | `query inventoryItem` | read | — | graphql_errors |
| `inventory` | `inventory_item_list` | `query inventoryItems` | read | graphql_cursor | graphql_errors |
| `inventory` | `inventory_item_update` | `mutation inventoryItemUpdate` | write | — | graphql_errors |
| `inventory` | `inventory_level_get` | `query inventoryLevel` | read | — | graphql_errors |
| `inventory` | `inventory_move_quantities` | `mutation inventoryMoveQuantities` | write | — | graphql_errors |
| `inventory` | `inventory_properties_get` | `query inventoryProperties` | read | — | graphql_errors |
| `inventory` | `inventory_purchase_order_get` | `query inventoryPurchaseOrder` | read | — | graphql_errors |
| `inventory` | `inventory_purchase_order_list` | `query inventoryPurchaseOrders` | read | graphql_cursor | graphql_errors |
| `inventory` | `inventory_set_quantities` | `mutation inventorySetQuantities` | write | — | graphql_errors |
| `inventory` | `inventory_shipment_add_items` | `mutation inventoryShipmentAddItems` | write | — | graphql_errors |
| `inventory` | `inventory_shipment_create` | `mutation inventoryShipmentCreate` | write | — | graphql_errors |
| `inventory` | `inventory_shipment_create_in_transit` | `mutation inventoryShipmentCreateInTransit` | write | — | graphql_errors |
| `inventory` | `inventory_shipment_delete` | `mutation inventoryShipmentDelete` | write | — | graphql_errors |
| `inventory` | `inventory_shipment_get` | `query inventoryShipment` | read | — | graphql_errors |
| `inventory` | `inventory_shipment_list` | `query inventoryShipments` | read | graphql_cursor | graphql_errors |
| `inventory` | `inventory_shipment_mark_in_transit` | `mutation inventoryShipmentMarkInTransit` | write | — | graphql_errors |
| `inventory` | `inventory_shipment_receive` | `mutation inventoryShipmentReceive` | write | — | graphql_errors |
| `inventory` | `inventory_shipment_remove_items` | `mutation inventoryShipmentRemoveItems` | write | — | graphql_errors |
| `inventory` | `inventory_shipment_set_barcode` | `mutation inventoryShipmentSetBarcode` | write | — | graphql_errors |
| `inventory` | `inventory_shipment_set_tracking` | `mutation inventoryShipmentSetTracking` | write | — | graphql_errors |
| `inventory` | `inventory_shipment_update_item_quantities` | `mutation inventoryShipmentUpdateItemQuantities` | write | — | graphql_errors |
| `inventory` | `inventory_transfer_cancel` | `mutation inventoryTransferCancel` | write | — | graphql_errors |
| `inventory` | `inventory_transfer_create` | `mutation inventoryTransferCreate` | write | — | graphql_errors |
| `inventory` | `inventory_transfer_create_as_ready_to_ship` | `mutation inventoryTransferCreateAsReadyToShip` | write | — | graphql_errors |
| `inventory` | `inventory_transfer_delete` | `mutation inventoryTransferDelete` | write | — | graphql_errors |
| `inventory` | `inventory_transfer_duplicate` | `mutation inventoryTransferDuplicate` | write | — | graphql_errors |
| `inventory` | `inventory_transfer_edit` | `mutation inventoryTransferEdit` | write | — | graphql_errors |
| `inventory` | `inventory_transfer_get` | `query inventoryTransfer` | read | — | graphql_errors |
| `inventory` | `inventory_transfer_list` | `query inventoryTransfers` | read | graphql_cursor | graphql_errors |
| `inventory` | `inventory_transfer_mark_as_ready_to_ship` | `mutation inventoryTransferMarkAsReadyToShip` | write | — | graphql_errors |
| `inventory` | `inventory_transfer_remove_items` | `mutation inventoryTransferRemoveItems` | write | — | graphql_errors |
| `inventory` | `inventory_transfer_set_items` | `mutation inventoryTransferSetItems` | write | — | graphql_errors |
| `locations` | `location_activate` | `mutation locationActivate` | write | — | graphql_errors |
| `locations` | `location_add` | `mutation locationAdd` | write | — | graphql_errors |
| `locations` | `location_available_for_delivery_profile_list` | `query locationsAvailableForDeliveryProfilesConnection` | read | graphql_cursor | graphql_errors |
| `locations` | `location_by_identifier_get` | `query locationByIdentifier` | read | — | graphql_errors |
| `locations` | `location_deactivate` | `mutation locationDeactivate` | write | — | graphql_errors |
| `locations` | `location_delete` | `mutation locationDelete` | write | — | graphql_errors |
| `locations` | `location_edit` | `mutation locationEdit` | write | — | graphql_errors |
| `locations` | `location_get` | `query location` | read | — | graphql_errors |
| `locations` | `location_list` | `query locations` | read | graphql_cursor | graphql_errors |
| `locations` | `location_local_pickup_disable` | `mutation locationLocalPickupDisable` | write | — | graphql_errors |
| `locations` | `location_local_pickup_enable` | `mutation locationLocalPickupEnable` | write | — | graphql_errors |
| `locations` | `locations_count_get` | `query locationsCount` | read | — | graphql_errors |
| `marketing` | `marketing_activities_delete_all_external` | `mutation marketingActivitiesDeleteAllExternal` | write | — | graphql_errors |
| `marketing` | `marketing_activity_create` | `mutation marketingActivityCreate` | write | — | graphql_errors |
| `marketing` | `marketing_activity_delete_external` | `mutation marketingActivityDeleteExternal` | write | — | graphql_errors |
| `marketing` | `marketing_activity_get` | `query marketingActivity` | read | — | graphql_errors |
| `marketing` | `marketing_activity_list` | `query marketingActivities` | read | graphql_cursor | graphql_errors |
| `marketing` | `marketing_activity_update` | `mutation marketingActivityUpdate` | write | — | graphql_errors |
| `marketing` | `marketing_activity_update_external` | `mutation marketingActivityUpdateExternal` | write | — | graphql_errors |
| `marketing` | `marketing_activity_upsert_external` | `mutation marketingActivityUpsertExternal` | write | — | graphql_errors |
| `marketing` | `marketing_engagement_create` | `mutation marketingEngagementCreate` | write | — | graphql_errors |
| `marketing` | `marketing_event_get` | `query marketingEvent` | read | — | graphql_errors |
| `marketing` | `marketing_event_list` | `query marketingEvents` | read | graphql_cursor | graphql_errors |
| `markets` | `available_backup_region_list` | `query availableBackupRegions` | read | — | graphql_errors |
| `markets` | `backup_region_get` | `query backupRegion` | read | — | graphql_errors |
| `markets` | `backup_region_update` | `mutation backupRegionUpdate` | write | — | graphql_errors |
| `markets` | `market_create` | `mutation marketCreate` | write | — | graphql_errors |
| `markets` | `market_delete` | `mutation marketDelete` | write | — | graphql_errors |
| `markets` | `market_get` | `query market` | read | — | graphql_errors |
| `markets` | `market_list` | `query markets` | read | graphql_cursor | graphql_errors |
| `markets` | `market_localizable_resource_get` | `query marketLocalizableResource` | read | — | graphql_errors |
| `markets` | `market_localizable_resource_list` | `query marketLocalizableResources` | read | graphql_cursor | graphql_errors |
| `markets` | `market_localizable_resources_by_id_list` | `query marketLocalizableResourcesByIds` | read | graphql_cursor | graphql_errors |
| `markets` | `market_localizations_register` | `mutation marketLocalizationsRegister` | write | — | graphql_errors |
| `markets` | `market_localizations_remove` | `mutation marketLocalizationsRemove` | write | — | graphql_errors |
| `markets` | `market_relationship_list` | `query marketRelationships` | read | graphql_cursor | graphql_errors |
| `markets` | `market_relationships_status_get` | `query marketRelationshipsStatus` | read | — | graphql_errors |
| `markets` | `market_update` | `mutation marketUpdate` | write | — | graphql_errors |
| `markets` | `markets_resolved_values_get` | `query marketsResolvedValues` | read | — | graphql_errors |
| `markets` | `web_presence_create` | `mutation webPresenceCreate` | write | — | graphql_errors |
| `markets` | `web_presence_delete` | `mutation webPresenceDelete` | write | — | graphql_errors |
| `markets` | `web_presence_list` | `query webPresences` | read | graphql_cursor | graphql_errors |
| `markets` | `web_presence_update` | `mutation webPresenceUpdate` | write | — | graphql_errors |
| `metafields` | `metafield_definition_create` | `mutation metafieldDefinitionCreate` | write | — | graphql_errors |
| `metafields` | `metafield_definition_delete` | `mutation metafieldDefinitionDelete` | write | — | graphql_errors |
| `metafields` | `metafield_definition_get` | `query metafieldDefinition` | read | — | graphql_errors |
| `metafields` | `metafield_definition_list` | `query metafieldDefinitions` | read | graphql_cursor | graphql_errors |
| `metafields` | `metafield_definition_pin` | `mutation metafieldDefinitionPin` | write | — | graphql_errors |
| `metafields` | `metafield_definition_type_list` | `query metafieldDefinitionTypes` | read | — | graphql_errors |
| `metafields` | `metafield_definition_unpin` | `mutation metafieldDefinitionUnpin` | write | — | graphql_errors |
| `metafields` | `metafield_definition_update` | `mutation metafieldDefinitionUpdate` | write | — | graphql_errors |
| `metafields` | `metafields_delete` | `mutation metafieldsDelete` | write | — | graphql_errors |
| `metafields` | `metafields_set` | `mutation metafieldsSet` | write | — | graphql_errors |
| `metafields` | `standard_metafield_definition_enable` | `mutation standardMetafieldDefinitionEnable` | write | — | graphql_errors |
| `metafields` | `standard_metafield_definition_template_list` | `query standardMetafieldDefinitionTemplates` | read | graphql_cursor | graphql_errors |
| `metaobjects` | `metaobject_bulk_delete` | `mutation metaobjectBulkDelete` | write | — | graphql_errors |
| `metaobjects` | `metaobject_by_handle_get` | `query metaobjectByHandle` | read | — | graphql_errors |
| `metaobjects` | `metaobject_create` | `mutation metaobjectCreate` | write | — | graphql_errors |
| `metaobjects` | `metaobject_definition_by_type_get` | `query metaobjectDefinitionByType` | read | — | graphql_errors |
| `metaobjects` | `metaobject_definition_create` | `mutation metaobjectDefinitionCreate` | write | — | graphql_errors |
| `metaobjects` | `metaobject_definition_delete` | `mutation metaobjectDefinitionDelete` | write | — | graphql_errors |
| `metaobjects` | `metaobject_definition_get` | `query metaobjectDefinition` | read | — | graphql_errors |
| `metaobjects` | `metaobject_definition_list` | `query metaobjectDefinitions` | read | graphql_cursor | graphql_errors |
| `metaobjects` | `metaobject_definition_update` | `mutation metaobjectDefinitionUpdate` | write | — | graphql_errors |
| `metaobjects` | `metaobject_delete` | `mutation metaobjectDelete` | write | — | graphql_errors |
| `metaobjects` | `metaobject_get` | `query metaobject` | read | — | graphql_errors |
| `metaobjects` | `metaobject_list` | `query metaobjects` | read | graphql_cursor | graphql_errors |
| `metaobjects` | `metaobject_update` | `mutation metaobjectUpdate` | write | — | graphql_errors |
| `metaobjects` | `metaobject_upsert` | `mutation metaobjectUpsert` | write | — | graphql_errors |
| `metaobjects` | `standard_metaobject_definition_enable` | `mutation standardMetaobjectDefinitionEnable` | write | — | graphql_errors |
| `online_store` | `article_author_list` | `query articleAuthors` | read | graphql_cursor | graphql_errors |
| `online_store` | `article_create` | `mutation articleCreate` | write | — | graphql_errors |
| `online_store` | `article_delete` | `mutation articleDelete` | write | — | graphql_errors |
| `online_store` | `article_get` | `query article` | read | — | graphql_errors |
| `online_store` | `article_list` | `query articles` | read | graphql_cursor | graphql_errors |
| `online_store` | `article_tag_list` | `query articleTags` | read | — | graphql_errors |
| `online_store` | `article_update` | `mutation articleUpdate` | write | — | graphql_errors |
| `online_store` | `blog_create` | `mutation blogCreate` | write | — | graphql_errors |
| `online_store` | `blog_delete` | `mutation blogDelete` | write | — | graphql_errors |
| `online_store` | `blog_get` | `query blog` | read | — | graphql_errors |
| `online_store` | `blog_list` | `query blogs` | read | graphql_cursor | graphql_errors |
| `online_store` | `blog_update` | `mutation blogUpdate` | write | — | graphql_errors |
| `online_store` | `blogs_count_get` | `query blogsCount` | read | — | graphql_errors |
| `online_store` | `comment_approve` | `mutation commentApprove` | write | — | graphql_errors |
| `online_store` | `comment_delete` | `mutation commentDelete` | write | — | graphql_errors |
| `online_store` | `comment_get` | `query comment` | read | — | graphql_errors |
| `online_store` | `comment_list` | `query comments` | read | graphql_cursor | graphql_errors |
| `online_store` | `comment_not_spam` | `mutation commentNotSpam` | write | — | graphql_errors |
| `online_store` | `comment_spam` | `mutation commentSpam` | write | — | graphql_errors |
| `online_store` | `customer_account_page_get` | `query customerAccountPage` | read | — | graphql_errors |
| `online_store` | `customer_account_page_list` | `query customerAccountPages` | read | graphql_cursor | graphql_errors |
| `online_store` | `menu_create` | `mutation menuCreate` | write | — | graphql_errors |
| `online_store` | `menu_delete` | `mutation menuDelete` | write | — | graphql_errors |
| `online_store` | `menu_get` | `query menu` | read | — | graphql_errors |
| `online_store` | `menu_list` | `query menus` | read | graphql_cursor | graphql_errors |
| `online_store` | `menu_update` | `mutation menuUpdate` | write | — | graphql_errors |
| `online_store` | `online_store_get` | `query onlineStore` | read | — | graphql_errors |
| `online_store` | `page_create` | `mutation pageCreate` | write | — | graphql_errors |
| `online_store` | `page_delete` | `mutation pageDelete` | write | — | graphql_errors |
| `online_store` | `page_get` | `query page` | read | — | graphql_errors |
| `online_store` | `page_list` | `query pages` | read | graphql_cursor | graphql_errors |
| `online_store` | `page_update` | `mutation pageUpdate` | write | — | graphql_errors |
| `online_store` | `pages_count_get` | `query pagesCount` | read | — | graphql_errors |
| `online_store` | `script_tag_create` | `mutation scriptTagCreate` | write | — | graphql_errors |
| `online_store` | `script_tag_delete` | `mutation scriptTagDelete` | write | — | graphql_errors |
| `online_store` | `script_tag_get` | `query scriptTag` | read | — | graphql_errors |
| `online_store` | `script_tag_list` | `query scriptTags` | read | graphql_cursor | graphql_errors |
| `online_store` | `script_tag_update` | `mutation scriptTagUpdate` | write | — | graphql_errors |
| `online_store` | `url_redirect_bulk_delete_all` | `mutation urlRedirectBulkDeleteAll` | write | — | graphql_errors |
| `online_store` | `url_redirect_bulk_delete_by_ids` | `mutation urlRedirectBulkDeleteByIds` | write | — | graphql_errors |
| `online_store` | `url_redirect_bulk_delete_by_saved_search` | `mutation urlRedirectBulkDeleteBySavedSearch` | write | — | graphql_errors |
| `online_store` | `url_redirect_bulk_delete_by_search` | `mutation urlRedirectBulkDeleteBySearch` | write | — | graphql_errors |
| `online_store` | `url_redirect_create` | `mutation urlRedirectCreate` | write | — | graphql_errors |
| `online_store` | `url_redirect_delete` | `mutation urlRedirectDelete` | write | — | graphql_errors |
| `online_store` | `url_redirect_get` | `query urlRedirect` | read | — | graphql_errors |
| `online_store` | `url_redirect_import_create` | `mutation urlRedirectImportCreate` | write | — | graphql_errors |
| `online_store` | `url_redirect_import_get` | `query urlRedirectImport` | read | — | graphql_errors |
| `online_store` | `url_redirect_import_submit` | `mutation urlRedirectImportSubmit` | write | — | graphql_errors |
| `online_store` | `url_redirect_list` | `query urlRedirects` | read | graphql_cursor | graphql_errors |
| `online_store` | `url_redirect_saved_search_list` | `query urlRedirectSavedSearches` | read | graphql_cursor | graphql_errors |
| `online_store` | `url_redirect_update` | `mutation urlRedirectUpdate` | write | — | graphql_errors |
| `online_store` | `url_redirects_count_get` | `query urlRedirectsCount` | read | — | graphql_errors |
| `order_edits` | `order_edit_add_custom_item` | `mutation orderEditAddCustomItem` | write | — | graphql_errors |
| `order_edits` | `order_edit_add_line_item_discount` | `mutation orderEditAddLineItemDiscount` | write | — | graphql_errors |
| `order_edits` | `order_edit_add_shipping_line` | `mutation orderEditAddShippingLine` | write | — | graphql_errors |
| `order_edits` | `order_edit_add_variant` | `mutation orderEditAddVariant` | write | — | graphql_errors |
| `order_edits` | `order_edit_begin` | `mutation orderEditBegin` | write | — | graphql_errors |
| `order_edits` | `order_edit_commit` | `mutation orderEditCommit` | write | — | graphql_errors |
| `order_edits` | `order_edit_remove_discount` | `mutation orderEditRemoveDiscount` | write | — | graphql_errors |
| `order_edits` | `order_edit_remove_shipping_line` | `mutation orderEditRemoveShippingLine` | write | — | graphql_errors |
| `order_edits` | `order_edit_session_get` | `query orderEditSession` | read | — | graphql_errors |
| `order_edits` | `order_edit_set_quantity` | `mutation orderEditSetQuantity` | write | — | graphql_errors |
| `order_edits` | `order_edit_update_discount` | `mutation orderEditUpdateDiscount` | write | — | graphql_errors |
| `order_edits` | `order_edit_update_shipping_line` | `mutation orderEditUpdateShippingLine` | write | — | graphql_errors |
| `order_edits` | `requested_order_edit_calculate_get` | `query requestedOrderEditCalculate` | read | — | graphql_errors |
| `order_edits` | `requested_order_edit_create` | `mutation requestedOrderEditCreate` | write | — | graphql_errors |
| `order_edits` | `requested_order_edit_decline` | `mutation requestedOrderEditDecline` | write | — | graphql_errors |
| `order_edits` | `requested_order_edit_resolve` | `mutation requestedOrderEditResolve` | write | — | graphql_errors |
| `orders` | `order_attribution_definition_delete` | `mutation orderAttributionDefinitionDelete` | write | — | graphql_errors |
| `orders` | `order_attribution_definition_list` | `query orderAttributionDefinitions` | read | graphql_cursor | graphql_errors |
| `orders` | `order_attribution_definition_upsert` | `mutation orderAttributionDefinitionUpsert` | write | — | graphql_errors |
| `orders` | `order_by_identifier_get` | `query orderByIdentifier` | read | — | graphql_errors |
| `orders` | `order_cancel` | `mutation orderCancel` | write | — | graphql_errors |
| `orders` | `order_capture` | `mutation orderCapture` | write | — | graphql_errors |
| `orders` | `order_close` | `mutation orderClose` | write | — | graphql_errors |
| `orders` | `order_create` | `mutation orderCreate` | write | — | graphql_errors |
| `orders` | `order_create_mandate_payment` | `mutation orderCreateMandatePayment` | write | — | graphql_errors |
| `orders` | `order_create_manual_payment` | `mutation orderCreateManualPayment` | write | — | graphql_errors |
| `orders` | `order_customer_remove` | `mutation orderCustomerRemove` | write | — | graphql_errors |
| `orders` | `order_customer_set` | `mutation orderCustomerSet` | write | — | graphql_errors |
| `orders` | `order_delete` | `mutation orderDelete` | write | — | graphql_errors |
| `orders` | `order_get` | `query order` | read | — | graphql_errors |
| `orders` | `order_invoice_send` | `mutation orderInvoiceSend` | write | — | graphql_errors |
| `orders` | `order_list` | `query orders` | read | graphql_cursor | graphql_errors |
| `orders` | `order_mark_as_paid` | `mutation orderMarkAsPaid` | write | — | graphql_errors |
| `orders` | `order_open` | `mutation orderOpen` | write | — | graphql_errors |
| `orders` | `order_payment_status_get` | `query orderPaymentStatus` | read | — | graphql_errors |
| `orders` | `order_risk_assessment_create` | `mutation orderRiskAssessmentCreate` | write | — | graphql_errors |
| `orders` | `order_saved_search_list` | `query orderSavedSearches` | read | graphql_cursor | graphql_errors |
| `orders` | `order_update` | `mutation orderUpdate` | write | — | graphql_errors |
| `orders` | `orders_count_get` | `query ordersCount` | read | — | graphql_errors |
| `orders` | `pending_orders_count_get` | `query pendingOrdersCount` | read | — | graphql_errors |
| `payments` | `dispute_evidence_get` | `query disputeEvidence` | read | — | graphql_errors |
| `payments` | `dispute_evidence_update` | `mutation disputeEvidenceUpdate` | write | — | graphql_errors |
| `payments` | `dispute_get` | `query dispute` | read | — | graphql_errors |
| `payments` | `dispute_list` | `query disputes` | read | graphql_cursor | graphql_errors |
| `payments` | `finance_app_access_policy_get` | `query financeAppAccessPolicy` | read | — | graphql_errors |
| `payments` | `finance_kyc_information_get` | `query financeKycInformation` | read | — | graphql_errors |
| `payments` | `payment_reminder_send` | `mutation paymentReminderSend` | write | — | graphql_errors |
| `payments` | `payment_schedule_capture` | `mutation paymentScheduleCapture` | write | — | graphql_errors |
| `payments` | `payment_terms_create` | `mutation paymentTermsCreate` | write | — | graphql_errors |
| `payments` | `payment_terms_delete` | `mutation paymentTermsDelete` | write | — | graphql_errors |
| `payments` | `payment_terms_template_list` | `query paymentTermsTemplates` | read | — | graphql_errors |
| `payments` | `payment_terms_update` | `mutation paymentTermsUpdate` | write | — | graphql_errors |
| `payments` | `shop_pay_payment_request_receipt_get` | `query shopPayPaymentRequestReceipt` | read | — | graphql_errors |
| `payments` | `shop_pay_payment_request_receipt_list` | `query shopPayPaymentRequestReceipts` | read | graphql_cursor | graphql_errors |
| `payments` | `shopify_payments_account_get` | `query shopifyPaymentsAccount` | read | — | graphql_errors |
| `payments` | `shopify_payments_payout_alternate_currency_create` | `mutation shopifyPaymentsPayoutAlternateCurrencyCreate` | write | — | graphql_errors |
| `payments` | `tender_transaction_list` | `query tenderTransactions` | read | graphql_cursor | graphql_errors |
| `payments` | `transaction_void` | `mutation transactionVoid` | write | — | graphql_errors |
| `pixels` | `server_pixel_create` | `mutation serverPixelCreate` | write | — | graphql_errors |
| `pixels` | `server_pixel_delete` | `mutation serverPixelDelete` | write | — | graphql_errors |
| `pixels` | `server_pixel_get` | `query serverPixel` | read | — | graphql_errors |
| `pixels` | `web_pixel_create` | `mutation webPixelCreate` | write | — | graphql_errors |
| `pixels` | `web_pixel_delete` | `mutation webPixelDelete` | write | — | graphql_errors |
| `pixels` | `web_pixel_get` | `query webPixel` | read | — | graphql_errors |
| `pixels` | `web_pixel_update` | `mutation webPixelUpdate` | write | — | graphql_errors |
| `point_of_sale` | `cash_drawer_create` | `mutation cashDrawerCreate` | write | — | graphql_errors |
| `point_of_sale` | `cash_drawer_find_or_create` | `mutation cashDrawerFindOrCreate` | write | — | graphql_errors |
| `point_of_sale` | `cash_drawer_get` | `query cashDrawer` | read | — | graphql_errors |
| `point_of_sale` | `cash_drawer_list` | `query cashDrawers` | read | graphql_cursor | graphql_errors |
| `point_of_sale` | `cash_drawer_update` | `mutation cashDrawerUpdate` | write | — | graphql_errors |
| `point_of_sale` | `cash_management_location_summary_get` | `query cashManagementLocationSummary` | read | — | graphql_errors |
| `point_of_sale` | `cash_management_reason_code_create` | `mutation cashManagementReasonCodeCreate` | write | — | graphql_errors |
| `point_of_sale` | `cash_management_reason_code_delete` | `mutation cashManagementReasonCodeDelete` | write | — | graphql_errors |
| `point_of_sale` | `cash_management_reason_code_list` | `query cashManagementReasonCodes` | read | graphql_cursor | graphql_errors |
| `point_of_sale` | `cash_management_shop_summary_get` | `query cashManagementShopSummary` | read | — | graphql_errors |
| `point_of_sale` | `cash_tracking_session_get` | `query cashTrackingSession` | read | — | graphql_errors |
| `point_of_sale` | `cash_tracking_session_list` | `query cashTrackingSessions` | read | graphql_cursor | graphql_errors |
| `point_of_sale` | `point_of_sale_device_assign_to_cash_drawer` | `mutation pointOfSaleDeviceAssignToCashDrawer` | write | — | graphql_errors |
| `point_of_sale` | `point_of_sale_device_get` | `query pointOfSaleDevice` | read | — | graphql_errors |
| `point_of_sale` | `point_of_sale_device_payment_session_adjust` | `mutation pointOfSaleDevicePaymentSessionAdjust` | write | — | graphql_errors |
| `point_of_sale` | `point_of_sale_device_payment_session_close` | `mutation pointOfSaleDevicePaymentSessionClose` | write | — | graphql_errors |
| `point_of_sale` | `point_of_sale_device_payment_session_count` | `mutation pointOfSaleDevicePaymentSessionCount` | write | — | graphql_errors |
| `point_of_sale` | `point_of_sale_device_payment_session_get` | `query pointOfSaleDevicePaymentSession` | read | — | graphql_errors |
| `point_of_sale` | `point_of_sale_device_payment_session_list` | `query pointOfSaleDevicePaymentSessions` | read | graphql_cursor | graphql_errors |
| `point_of_sale` | `point_of_sale_device_payment_session_open` | `mutation pointOfSaleDevicePaymentSessionOpen` | write | — | graphql_errors |
| `product_variants` | `product_variant_append_media` | `mutation productVariantAppendMedia` | write | — | graphql_errors |
| `product_variants` | `product_variant_by_identifier_get` | `query productVariantByIdentifier` | read | — | graphql_errors |
| `product_variants` | `product_variant_detach_media` | `mutation productVariantDetachMedia` | write | — | graphql_errors |
| `product_variants` | `product_variant_get` | `query productVariant` | read | — | graphql_errors |
| `product_variants` | `product_variant_join_selling_plan_groups` | `mutation productVariantJoinSellingPlanGroups` | write | — | graphql_errors |
| `product_variants` | `product_variant_leave_selling_plan_groups` | `mutation productVariantLeaveSellingPlanGroups` | write | — | graphql_errors |
| `product_variants` | `product_variant_list` | `query productVariants` | read | graphql_cursor | graphql_errors |
| `product_variants` | `product_variant_relationship_bulk_update` | `mutation productVariantRelationshipBulkUpdate` | write | — | graphql_errors |
| `product_variants` | `product_variants_bulk_create` | `mutation productVariantsBulkCreate` | write | — | graphql_errors |
| `product_variants` | `product_variants_bulk_delete` | `mutation productVariantsBulkDelete` | write | — | graphql_errors |
| `product_variants` | `product_variants_bulk_reorder` | `mutation productVariantsBulkReorder` | write | — | graphql_errors |
| `product_variants` | `product_variants_bulk_update` | `mutation productVariantsBulkUpdate` | write | — | graphql_errors |
| `product_variants` | `product_variants_count_get` | `query productVariantsCount` | read | — | graphql_errors |
| `products` | `combined_listing_update` | `mutation combinedListingUpdate` | write | — | graphql_errors |
| `products` | `product_bundle_create` | `mutation productBundleCreate` | write | — | graphql_errors |
| `products` | `product_bundle_update` | `mutation productBundleUpdate` | write | — | graphql_errors |
| `products` | `product_by_identifier_get` | `query productByIdentifier` | read | — | graphql_errors |
| `products` | `product_create` | `mutation productCreate` | write | — | graphql_errors |
| `products` | `product_delete` | `mutation productDelete` | write | — | graphql_errors |
| `products` | `product_duplicate` | `mutation productDuplicate` | write | — | graphql_errors |
| `products` | `product_duplicate_job_get` | `query productDuplicateJob` | read | — | graphql_errors |
| `products` | `product_get` | `query product` | read | — | graphql_errors |
| `products` | `product_list` | `query products` | read | graphql_cursor | graphql_errors |
| `products` | `product_operation_get` | `query productOperation` | read | — | graphql_errors |
| `products` | `product_option_update` | `mutation productOptionUpdate` | write | — | graphql_errors |
| `products` | `product_options_create` | `mutation productOptionsCreate` | write | — | graphql_errors |
| `products` | `product_options_delete` | `mutation productOptionsDelete` | write | — | graphql_errors |
| `products` | `product_options_reorder` | `mutation productOptionsReorder` | write | — | graphql_errors |
| `products` | `product_reorder_media` | `mutation productReorderMedia` | write | — | graphql_errors |
| `products` | `product_saved_search_list` | `query productSavedSearches` | read | graphql_cursor | graphql_errors |
| `products` | `product_set` | `mutation productSet` | write | — | graphql_errors |
| `products` | `product_tag_list` | `query productTags` | read | graphql_cursor | graphql_errors |
| `products` | `product_type_list` | `query productTypes` | read | graphql_cursor | graphql_errors |
| `products` | `product_update` | `mutation productUpdate` | write | — | graphql_errors |
| `products` | `product_vendor_list` | `query productVendors` | read | graphql_cursor | graphql_errors |
| `products` | `products_count_get` | `query productsCount` | read | — | graphql_errors |
| `returns` | `refund_create` | `mutation refundCreate` | write | — | graphql_errors |
| `returns` | `refund_get` | `query refund` | read | — | graphql_errors |
| `returns` | `remove_from_return` | `mutation removeFromReturn` | write | — | graphql_errors |
| `returns` | `return_approve_request` | `mutation returnApproveRequest` | write | — | graphql_errors |
| `returns` | `return_calculate_get` | `query returnCalculate` | read | — | graphql_errors |
| `returns` | `return_cancel` | `mutation returnCancel` | write | — | graphql_errors |
| `returns` | `return_close` | `mutation returnClose` | write | — | graphql_errors |
| `returns` | `return_create` | `mutation returnCreate` | write | — | graphql_errors |
| `returns` | `return_decline_request` | `mutation returnDeclineRequest` | write | — | graphql_errors |
| `returns` | `return_get` | `query return` | read | — | graphql_errors |
| `returns` | `return_policy_profile_get` | `query returnPolicyProfile` | read | — | graphql_errors |
| `returns` | `return_policy_profile_list` | `query returnPolicyProfiles` | read | graphql_cursor | graphql_errors |
| `returns` | `return_process` | `mutation returnProcess` | write | — | graphql_errors |
| `returns` | `return_reason_definition_list` | `query returnReasonDefinitions` | read | graphql_cursor | graphql_errors |
| `returns` | `return_reopen` | `mutation returnReopen` | write | — | graphql_errors |
| `returns` | `return_request` | `mutation returnRequest` | write | — | graphql_errors |
| `returns` | `returnable_fulfillment_get` | `query returnableFulfillment` | read | — | graphql_errors |
| `returns` | `returnable_fulfillment_list` | `query returnableFulfillments` | read | graphql_cursor | graphql_errors |
| `returns` | `reverse_delivery_create_with_shipping` | `mutation reverseDeliveryCreateWithShipping` | write | — | graphql_errors |
| `returns` | `reverse_delivery_get` | `query reverseDelivery` | read | — | graphql_errors |
| `returns` | `reverse_delivery_shipping_update` | `mutation reverseDeliveryShippingUpdate` | write | — | graphql_errors |
| `returns` | `reverse_fulfillment_order_dispose` | `mutation reverseFulfillmentOrderDispose` | write | — | graphql_errors |
| `returns` | `reverse_fulfillment_order_get` | `query reverseFulfillmentOrder` | read | — | graphql_errors |
| `sales_channels` | `bulk_product_resource_feedback_create` | `mutation bulkProductResourceFeedbackCreate` | write | — | graphql_errors |
| `sales_channels` | `channel_by_handle_get` | `query channelByHandle` | read | — | graphql_errors |
| `sales_channels` | `channel_create` | `mutation channelCreate` | write | — | graphql_errors |
| `sales_channels` | `channel_delete` | `mutation channelDelete` | write | — | graphql_errors |
| `sales_channels` | `channel_full_sync` | `mutation channelFullSync` | write | — | graphql_errors |
| `sales_channels` | `channel_get` | `query channel` | read | — | graphql_errors |
| `sales_channels` | `channel_list` | `query channels` | read | graphql_cursor | graphql_errors |
| `sales_channels` | `channel_update` | `mutation channelUpdate` | write | — | graphql_errors |
| `sales_channels` | `product_feed_create` | `mutation productFeedCreate` | write | — | graphql_errors |
| `sales_channels` | `product_feed_delete` | `mutation productFeedDelete` | write | — | graphql_errors |
| `sales_channels` | `product_feed_get` | `query productFeed` | read | — | graphql_errors |
| `sales_channels` | `product_feed_list` | `query productFeeds` | read | graphql_cursor | graphql_errors |
| `sales_channels` | `product_full_sync` | `mutation productFullSync` | write | — | graphql_errors |
| `sales_channels` | `product_resource_feedback_get` | `query productResourceFeedback` | read | — | graphql_errors |
| `sales_channels` | `publication_create` | `mutation publicationCreate` | write | — | graphql_errors |
| `sales_channels` | `publication_delete` | `mutation publicationDelete` | write | — | graphql_errors |
| `sales_channels` | `publication_get` | `query publication` | read | — | graphql_errors |
| `sales_channels` | `publication_list` | `query publications` | read | graphql_cursor | graphql_errors |
| `sales_channels` | `publication_update` | `mutation publicationUpdate` | write | — | graphql_errors |
| `sales_channels` | `publications_count_get` | `query publicationsCount` | read | — | graphql_errors |
| `sales_channels` | `publishable_publish` | `mutation publishablePublish` | write | — | graphql_errors |
| `sales_channels` | `publishable_unpublish` | `mutation publishableUnpublish` | write | — | graphql_errors |
| `sales_channels` | `published_products_count_get` | `query publishedProductsCount` | read | — | graphql_errors |
| `sales_channels` | `shop_resource_feedback_create` | `mutation shopResourceFeedbackCreate` | write | — | graphql_errors |
| `segments` | `customer_segment_member_list` | `query customerSegmentMembers` | read | graphql_cursor | graphql_errors |
| `segments` | `customer_segment_members_query_create` | `mutation customerSegmentMembersQueryCreate` | write | — | graphql_errors |
| `segments` | `customer_segment_members_query_get` | `query customerSegmentMembersQuery` | read | — | graphql_errors |
| `segments` | `customer_segment_membership_get` | `query customerSegmentMembership` | read | — | graphql_errors |
| `segments` | `segment_create` | `mutation segmentCreate` | write | — | graphql_errors |
| `segments` | `segment_delete` | `mutation segmentDelete` | write | — | graphql_errors |
| `segments` | `segment_filter_list` | `query segmentFilters` | read | graphql_cursor | graphql_errors |
| `segments` | `segment_filter_suggestion_list` | `query segmentFilterSuggestions` | read | graphql_cursor | graphql_errors |
| `segments` | `segment_get` | `query segment` | read | — | graphql_errors |
| `segments` | `segment_list` | `query segments` | read | graphql_cursor | graphql_errors |
| `segments` | `segment_update` | `mutation segmentUpdate` | write | — | graphql_errors |
| `segments` | `segment_value_suggestion_list` | `query segmentValueSuggestions` | read | graphql_cursor | graphql_errors |
| `segments` | `segments_count_get` | `query segmentsCount` | read | — | graphql_errors |
| `selling_plans` | `product_join_selling_plan_groups` | `mutation productJoinSellingPlanGroups` | write | — | graphql_errors |
| `selling_plans` | `product_leave_selling_plan_groups` | `mutation productLeaveSellingPlanGroups` | write | — | graphql_errors |
| `selling_plans` | `selling_plan_group_add_product_variants` | `mutation sellingPlanGroupAddProductVariants` | write | — | graphql_errors |
| `selling_plans` | `selling_plan_group_add_products` | `mutation sellingPlanGroupAddProducts` | write | — | graphql_errors |
| `selling_plans` | `selling_plan_group_create` | `mutation sellingPlanGroupCreate` | write | — | graphql_errors |
| `selling_plans` | `selling_plan_group_delete` | `mutation sellingPlanGroupDelete` | write | — | graphql_errors |
| `selling_plans` | `selling_plan_group_get` | `query sellingPlanGroup` | read | — | graphql_errors |
| `selling_plans` | `selling_plan_group_list` | `query sellingPlanGroups` | read | graphql_cursor | graphql_errors |
| `selling_plans` | `selling_plan_group_remove_product_variants` | `mutation sellingPlanGroupRemoveProductVariants` | write | — | graphql_errors |
| `selling_plans` | `selling_plan_group_remove_products` | `mutation sellingPlanGroupRemoveProducts` | write | — | graphql_errors |
| `selling_plans` | `selling_plan_group_update` | `mutation sellingPlanGroupUpdate` | write | — | graphql_errors |
| `shop` | `business_entity_get` | `query businessEntity` | read | — | graphql_errors |
| `shop` | `business_entity_list` | `query businessEntities` | read | — | graphql_errors |
| `shop` | `checkout_and_accounts_configuration_get` | `query checkoutAndAccountsConfiguration` | read | — | graphql_errors |
| `shop` | `checkout_and_accounts_configuration_list` | `query checkoutAndAccountsConfigurations` | read | graphql_cursor | graphql_errors |
| `shop` | `checkout_and_accounts_configuration_update` | `mutation checkoutAndAccountsConfigurationUpdate` | write | — | graphql_errors |
| `shop` | `consent_policy_list` | `query consentPolicy` | read | — | graphql_errors |
| `shop` | `consent_policy_region_list` | `query consentPolicyRegions` | read | — | graphql_errors |
| `shop` | `consent_policy_update` | `mutation consentPolicyUpdate` | write | — | graphql_errors |
| `shop` | `current_staff_member_get` | `query currentStaffMember` | read | — | graphql_errors |
| `shop` | `domain_get` | `query domain` | read | — | graphql_errors |
| `shop` | `privacy_features_disable` | `mutation privacyFeaturesDisable` | write | — | graphql_errors |
| `shop` | `privacy_settings_get` | `query privacySettings` | read | — | graphql_errors |
| `shop` | `shop_billing_preferences_get` | `query shopBillingPreferences` | read | — | graphql_errors |
| `shop` | `shop_get` | `query shop` | read | — | graphql_errors |
| `shop` | `shop_policy_update` | `mutation shopPolicyUpdate` | write | — | graphql_errors |
| `shop` | `staff_member_get` | `query staffMember` | read | — | graphql_errors |
| `shop` | `staff_member_list` | `query staffMembers` | read | graphql_cursor | graphql_errors |
| `shop` | `tax_app_configure` | `mutation taxAppConfigure` | write | — | graphql_errors |
| `shop` | `tax_summary_create` | `mutation taxSummaryCreate` | write | — | graphql_errors |
| `shop` | `taxonomy_get` | `query taxonomy` | read | — | graphql_errors |
| `store_credit` | `store_credit_account_credit` | `mutation storeCreditAccountCredit` | write | — | graphql_errors |
| `store_credit` | `store_credit_account_debit` | `mutation storeCreditAccountDebit` | write | — | graphql_errors |
| `store_credit` | `store_credit_account_get` | `query storeCreditAccount` | read | — | graphql_errors |
| `store_credit` | `store_credit_configuration_get` | `query storeCreditConfiguration` | read | — | graphql_errors |
| `subscription_contracts` | `subscription_billing_attempt_create` | `mutation subscriptionBillingAttemptCreate` | write | — | graphql_errors |
| `subscription_contracts` | `subscription_billing_attempt_get` | `query subscriptionBillingAttempt` | read | — | graphql_errors |
| `subscription_contracts` | `subscription_billing_attempt_list` | `query subscriptionBillingAttempts` | read | graphql_cursor | graphql_errors |
| `subscription_contracts` | `subscription_billing_cycle_bulk_charge` | `mutation subscriptionBillingCycleBulkCharge` | write | — | graphql_errors |
| `subscription_contracts` | `subscription_billing_cycle_bulk_result_list` | `query subscriptionBillingCycleBulkResults` | read | graphql_cursor | graphql_errors |
| `subscription_contracts` | `subscription_billing_cycle_bulk_search` | `mutation subscriptionBillingCycleBulkSearch` | write | — | graphql_errors |
| `subscription_contracts` | `subscription_billing_cycle_charge` | `mutation subscriptionBillingCycleCharge` | write | — | graphql_errors |
| `subscription_contracts` | `subscription_billing_cycle_contract_draft_commit` | `mutation subscriptionBillingCycleContractDraftCommit` | write | — | graphql_errors |
| `subscription_contracts` | `subscription_billing_cycle_contract_draft_concatenate` | `mutation subscriptionBillingCycleContractDraftConcatenate` | write | — | graphql_errors |
| `subscription_contracts` | `subscription_billing_cycle_contract_edit` | `mutation subscriptionBillingCycleContractEdit` | write | — | graphql_errors |
| `subscription_contracts` | `subscription_billing_cycle_contract_edit_calculate` | `mutation subscriptionBillingCycleContractEditCalculate` | write | — | graphql_errors |
| `subscription_contracts` | `subscription_billing_cycle_edit_delete` | `mutation subscriptionBillingCycleEditDelete` | write | — | graphql_errors |
| `subscription_contracts` | `subscription_billing_cycle_edits_delete` | `mutation subscriptionBillingCycleEditsDelete` | write | — | graphql_errors |
| `subscription_contracts` | `subscription_billing_cycle_get` | `query subscriptionBillingCycle` | read | — | graphql_errors |
| `subscription_contracts` | `subscription_billing_cycle_list` | `query subscriptionBillingCycles` | read | graphql_cursor | graphql_errors |
| `subscription_contracts` | `subscription_billing_cycle_schedule_edit` | `mutation subscriptionBillingCycleScheduleEdit` | write | — | graphql_errors |
| `subscription_contracts` | `subscription_billing_cycle_skip` | `mutation subscriptionBillingCycleSkip` | write | — | graphql_errors |
| `subscription_contracts` | `subscription_billing_cycle_unskip` | `mutation subscriptionBillingCycleUnskip` | write | — | graphql_errors |
| `subscription_contracts` | `subscription_contract_activate` | `mutation subscriptionContractActivate` | write | — | graphql_errors |
| `subscription_contracts` | `subscription_contract_atomic_create` | `mutation subscriptionContractAtomicCreate` | write | — | graphql_errors |
| `subscription_contracts` | `subscription_contract_calculation_commit` | `mutation subscriptionContractCalculationCommit` | write | — | graphql_errors |
| `subscription_contracts` | `subscription_contract_calculation_get` | `query subscriptionContractCalculation` | read | — | graphql_errors |
| `subscription_contracts` | `subscription_contract_cancel` | `mutation subscriptionContractCancel` | write | — | graphql_errors |
| `subscription_contracts` | `subscription_contract_create_calculate` | `mutation subscriptionContractCreateCalculate` | write | — | graphql_errors |
| `subscription_contracts` | `subscription_contract_expire` | `mutation subscriptionContractExpire` | write | — | graphql_errors |
| `subscription_contracts` | `subscription_contract_fail` | `mutation subscriptionContractFail` | write | — | graphql_errors |
| `subscription_contracts` | `subscription_contract_get` | `query subscriptionContract` | read | — | graphql_errors |
| `subscription_contracts` | `subscription_contract_list` | `query subscriptionContracts` | read | graphql_cursor | graphql_errors |
| `subscription_contracts` | `subscription_contract_pause` | `mutation subscriptionContractPause` | write | — | graphql_errors |
| `subscription_contracts` | `subscription_contract_product_change` | `mutation subscriptionContractProductChange` | write | — | graphql_errors |
| `subscription_contracts` | `subscription_contract_set_next_billing_date` | `mutation subscriptionContractSetNextBillingDate` | write | — | graphql_errors |
| `subscription_contracts` | `subscription_contract_update_calculate` | `mutation subscriptionContractUpdateCalculate` | write | — | graphql_errors |
| `themes` | `theme_create` | `mutation themeCreate` | write | — | graphql_errors |
| `themes` | `theme_delete` | `mutation themeDelete` | write | — | graphql_errors |
| `themes` | `theme_duplicate` | `mutation themeDuplicate` | write | — | graphql_errors |
| `themes` | `theme_files_copy` | `mutation themeFilesCopy` | write | — | graphql_errors |
| `themes` | `theme_files_delete` | `mutation themeFilesDelete` | write | — | graphql_errors |
| `themes` | `theme_files_upsert` | `mutation themeFilesUpsert` | write | — | graphql_errors |
| `themes` | `theme_get` | `query theme` | read | — | graphql_errors |
| `themes` | `theme_list` | `query themes` | read | graphql_cursor | graphql_errors |
| `themes` | `theme_publish` | `mutation themePublish` | write | — | graphql_errors |
| `themes` | `theme_update` | `mutation themeUpdate` | write | — | graphql_errors |
| `translations` | `available_locale_list` | `query availableLocales` | read | — | graphql_errors |
| `translations` | `shop_locale_disable` | `mutation shopLocaleDisable` | write | — | graphql_errors |
| `translations` | `shop_locale_enable` | `mutation shopLocaleEnable` | write | — | graphql_errors |
| `translations` | `shop_locale_list` | `query shopLocales` | read | — | graphql_errors |
| `translations` | `shop_locale_update` | `mutation shopLocaleUpdate` | write | — | graphql_errors |
| `translations` | `translatable_resource_get` | `query translatableResource` | read | — | graphql_errors |
| `translations` | `translatable_resource_list` | `query translatableResources` | read | graphql_cursor | graphql_errors |
| `translations` | `translatable_resources_by_id_list` | `query translatableResourcesByIds` | read | graphql_cursor | graphql_errors |
| `translations` | `translations_register` | `mutation translationsRegister` | write | — | graphql_errors |
| `translations` | `translations_remove` | `mutation translationsRemove` | write | — | graphql_errors |
| `webhooks` | `event_bridge_server_pixel_update` | `mutation eventBridgeServerPixelUpdate` | write | — | graphql_errors |
| `webhooks` | `pub_sub_server_pixel_update` | `mutation pubSubServerPixelUpdate` | write | — | graphql_errors |
| `webhooks` | `webhook_subscription_create` | `mutation webhookSubscriptionCreate` | write | — | graphql_errors |
| `webhooks` | `webhook_subscription_delete` | `mutation webhookSubscriptionDelete` | write | — | graphql_errors |
| `webhooks` | `webhook_subscription_get` | `query webhookSubscription` | read | — | graphql_errors |
| `webhooks` | `webhook_subscription_list` | `query webhookSubscriptions` | read | graphql_cursor | graphql_errors |
| `webhooks` | `webhook_subscription_update` | `mutation webhookSubscriptionUpdate` | write | — | graphql_errors |
| `webhooks` | `webhook_subscriptions_count_get` | `query webhookSubscriptionsCount` | read | — | graphql_errors |

Écrites à la main et gardées : `shop_whoami`.

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `mutation abandonmentEmailStateUpdate` | dépréciée par la spécification | automatique |
| `mutation checkoutBrandingUpsert` | dépréciée par la spécification | automatique |
| `mutation collectionAddProducts` | dépréciée par la spécification | automatique |
| `mutation collectionAddProductsV2` | dépréciée par la spécification | automatique |
| `mutation collectionPublish` | dépréciée par la spécification | automatique |
| `mutation collectionRemoveProducts` | dépréciée par la spécification | automatique |
| `mutation collectionUnpublish` | dépréciée par la spécification | automatique |
| `mutation companyLocationAssignTaxExemptions` | dépréciée par la spécification | automatique |
| `mutation companyLocationCreateTaxRegistration` | dépréciée par la spécification | automatique |
| `mutation companyLocationRevokeTaxExemptions` | dépréciée par la spécification | automatique |
| `mutation companyLocationRevokeTaxRegistration` | dépréciée par la spécification | automatique |
| `mutation customerGenerateAccountActivationUrl` | rend une adresse d'activation de compte à usage unique (secret de connexion), jamais par la sortie d'une opération | réglages |
| `mutation customerPaymentMethodGetDuplicationData` | rend les données chiffrées de duplication d'un moyen de paiement vers une autre boutique : donnée de paiement sensible, jamais par la sortie d'une opération | réglages |
| `mutation customerPaymentMethodGetUpdateUrl` | rend l'adresse sécurisée de mise à jour d'un moyen de paiement du client (lien à usage du client) : le courriel customer_payment_method_send_update_email la remet au client | réglages |
| `mutation delegateAccessTokenCreate` | rend un jeton d'accès délégué : secret, jamais par la sortie d'une opération | réglages |
| `mutation delegateAccessTokenDestroy` | demande un secret, sans quoi l'opération ne sert à rien : un secret ne passe jamais par une opération | réglages |
| `mutation deliveryShippingOriginAssign` | dépréciée par la spécification | automatique |
| `mutation eventBridgeWebhookSubscriptionCreate` | dépréciée par la spécification | automatique |
| `mutation eventBridgeWebhookSubscriptionUpdate` | dépréciée par la spécification | automatique |
| `mutation flowGenerateSignature` | rend une signature faite avec la clé de la boutique, seul objet de l'opération : jamais par la sortie d'une opération | réglages |
| `mutation fulfillmentCreateV2` | dépréciée par la spécification | automatique |
| `mutation fulfillmentTrackingInfoUpdateV2` | dépréciée par la spécification | automatique |
| `mutation inventorySetOnHandQuantities` | dépréciée par la spécification | automatique |
| `mutation marketCurrencySettingsUpdate` | dépréciée par la spécification | automatique |
| `mutation marketRegionDelete` | dépréciée par la spécification | automatique |
| `mutation marketRegionsCreate` | dépréciée par la spécification | automatique |
| `mutation marketRegionsDelete` | dépréciée par la spécification | automatique |
| `mutation marketWebPresenceCreate` | dépréciée par la spécification | automatique |
| `mutation marketWebPresenceDelete` | dépréciée par la spécification | automatique |
| `mutation marketWebPresenceUpdate` | dépréciée par la spécification | automatique |
| `mutation marketingActivityCreateExternal` | dépréciée par la spécification | automatique |
| `mutation marketingEngagementsDelete` | dépréciée par la spécification | automatique |
| `mutation orderEditRemoveLineItemDiscount` | dépréciée par la spécification | automatique |
| `mutation productChangeStatus` | dépréciée par la spécification | automatique |
| `mutation productCreateMedia` | dépréciée par la spécification | automatique |
| `mutation productDeleteMedia` | dépréciée par la spécification | automatique |
| `mutation productPublish` | dépréciée par la spécification | automatique |
| `mutation productUnpublish` | dépréciée par la spécification | automatique |
| `mutation productUpdateMedia` | dépréciée par la spécification | automatique |
| `mutation pubSubWebhookSubscriptionCreate` | dépréciée par la spécification | automatique |
| `mutation pubSubWebhookSubscriptionUpdate` | dépréciée par la spécification | automatique |
| `mutation publishablePublishToCurrentChannel` | dépréciée par la spécification | automatique |
| `mutation publishableUnpublishToCurrentChannel` | dépréciée par la spécification | automatique |
| `mutation returnLineItemRemoveFromReturn` | dépréciée par la spécification | automatique |
| `mutation returnRefund` | dépréciée par la spécification | automatique |
| `mutation stagedUploadTargetGenerate` | dépréciée par la spécification | automatique |
| `mutation stagedUploadTargetsGenerate` | dépréciée par la spécification | automatique |
| `mutation stagedUploadsCreate` | adresse signée à durée courte, seul contenu utile de la réponse : un secret ne passe jamais par une opération déclarée (téléchargement ou téléversement par Rust à venir) | réglages |
| `mutation storefrontAccessTokenCreate` | rend un jeton d'accès de la vitrine : secret, jamais par la sortie d'une opération | réglages |
| `mutation subscriptionContractCreate` | dépréciée par la spécification | automatique |
| `mutation subscriptionContractUpdate` | dépréciée par la spécification | automatique |
| `mutation subscriptionDraftCommit` | dépréciée par la spécification | automatique |
| `mutation subscriptionDraftDiscountAdd` | dépréciée par la spécification | automatique |
| `mutation subscriptionDraftDiscountCodeApply` | dépréciée par la spécification | automatique |
| `mutation subscriptionDraftDiscountRemove` | dépréciée par la spécification | automatique |
| `mutation subscriptionDraftDiscountUpdate` | dépréciée par la spécification | automatique |
| `mutation subscriptionDraftFreeShippingDiscountAdd` | dépréciée par la spécification | automatique |
| `mutation subscriptionDraftFreeShippingDiscountUpdate` | dépréciée par la spécification | automatique |
| `mutation subscriptionDraftLineAdd` | dépréciée par la spécification | automatique |
| `mutation subscriptionDraftLineRemove` | dépréciée par la spécification | automatique |
| `mutation subscriptionDraftLineUpdate` | dépréciée par la spécification | automatique |
| `mutation subscriptionDraftUpdate` | dépréciée par la spécification | automatique |
| `query automaticDiscount` | dépréciée par la spécification | automatique |
| `query automaticDiscountNode` | dépréciée par la spécification | automatique |
| `query automaticDiscountNodes` | dépréciée par la spécification | automatique |
| `query automaticDiscounts` | dépréciée par la spécification | automatique |
| `query checkoutBranding` | dépréciée par la spécification | automatique |
| `query checkoutProfile` | dépréciée par la spécification | automatique |
| `query checkoutProfiles` | dépréciée par la spécification | automatique |
| `query codeDiscountNode` | dépréciée par la spécification | automatique |
| `query codeDiscountNodes` | dépréciée par la spécification | automatique |
| `query collectionByHandle` | dépréciée par la spécification | automatique |
| `query collectionRulesConditions` | dépréciée par la spécification | automatique |
| `query currentBulkOperation` | dépréciée par la spécification | automatique |
| `query customerSavedSearches` | dépréciée par la spécification | automatique |
| `query deletionEvents` | dépréciée par la spécification | automatique |
| `query locationsAvailableForDeliveryProfiles` | dépréciée par la spécification | automatique |
| `query marketByGeography` | dépréciée par la spécification | automatique |
| `query primaryMarket` | dépréciée par la spécification | automatique |
| `query productByHandle` | dépréciée par la spécification | automatique |
| `query segmentMigrations` | dépréciée par la spécification | automatique |
| `query subscriptionDraft` | dépréciée par la spécification | automatique |

## Écarts depuis la génération précédente

Première génération (version `0.1.0`, spécification `2026-10`).

## Points à relire

- [x] `auth` : moyens api_key_header, oauth2_code : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai shop_whoami ; « qui suis-je » shop_whoami
- [x] `cases` : cash_management_reason_code_list : exemple de réponse sans /data/cashManagementReasonCodes/nodes : liste vide ajoutée au cas ; mobile_platform_application_list : exemple de réponse sans /data/mobilePlatformApplications/nodes : liste vide ajoutée au cas
- [x] `excluded` : exclusions automatiques à confirmer (ou opérations à écrire à la main) : mutation abandonmentEmailStateUpdate, mutation checkoutBrandingUpsert, mutation collectionAddProducts, mutation collectionAddProductsV2, mutation collectionPublish, mutation collectionRemoveProducts, mutation collectionUnpublish, mutation companyLocationAssignTaxExemptions, mutation companyLocationCreateTaxRegistration, mutation companyLocationRevokeTaxExemptions, mutation companyLocationRevokeTaxRegistration, mutation deliveryShippingOriginAssign, mutation eventBridgeWebhookSubscriptionCreate, mutation eventBridgeWebhookSubscriptionUpdate, mutation fulfillmentCreateV2, mutation fulfillmentTrackingInfoUpdateV2, mutation inventorySetOnHandQuantities, mutation marketCurrencySettingsUpdate, mutation marketRegionDelete, mutation marketRegionsCreate, mutation marketRegionsDelete, mutation marketWebPresenceCreate, mutation marketWebPresenceDelete, mutation marketWebPresenceUpdate, mutation marketingActivityCreateExternal, mutation marketingEngagementsDelete, mutation orderEditRemoveLineItemDiscount, mutation productChangeStatus, mutation productCreateMedia, mutation productDeleteMedia, mutation productPublish, mutation productUnpublish, mutation productUpdateMedia, mutation pubSubWebhookSubscriptionCreate, mutation pubSubWebhookSubscriptionUpdate, mutation publishablePublishToCurrentChannel, mutation publishableUnpublishToCurrentChannel, mutation returnLineItemRemoveFromReturn, mutation returnRefund, mutation stagedUploadTargetGenerate, mutation stagedUploadTargetsGenerate, mutation subscriptionContractCreate, mutation subscriptionContractUpdate, mutation subscriptionDraftCommit, mutation subscriptionDraftDiscountAdd, mutation subscriptionDraftDiscountCodeApply, mutation subscriptionDraftDiscountRemove, mutation subscriptionDraftDiscountUpdate, mutation subscriptionDraftFreeShippingDiscountAdd, mutation subscriptionDraftFreeShippingDiscountUpdate, mutation subscriptionDraftLineAdd, mutation subscriptionDraftLineRemove, mutation subscriptionDraftLineUpdate, mutation subscriptionDraftUpdate, query automaticDiscount, query automaticDiscountNode, query automaticDiscountNodes, query automaticDiscounts, query checkoutBranding, query checkoutProfile, query checkoutProfiles, query codeDiscountNode, query codeDiscountNodes, query collectionByHandle, query collectionRulesConditions, query currentBulkOperation, query customerSavedSearches, query deletionEvents, query locationsAvailableForDeliveryProfiles, query marketByGeography, query primaryMarket, query productByHandle, query segmentMigrations, query subscriptionDraft
- [x] `graphql` : connexions imbriquées non sélectionnées ([graphql] skip_connections) : 172 types, à lire par leur propre requête ; documents GraphQL générés (champs scalaires et identifiants des objets liés, profondeur 2) : sélection à relire, champs à arguments obligatoires omis ; taille de page par défaut des connexions : first = 50 ([graphql] page_size) ; unions GraphQL non développées (fragments à écrire à la main) : BuyerExperienceConfiguration.deposit, CalculatedDraftOrder.deposit, CalculatedDraftOrder.purchasingEntity, CalculatedLineItem.stagedChanges, CashManagementReasonCodeConnection.nodes, CashManagementReasonCodeEdge.node, CollectionRuleConditions.ruleObject, CustomerPaymentMethod.instrument, DeliveryPromiseParticipant.owner, DiscountAutomaticApp.context, DiscountAutomaticConnection.nodes, DiscountAutomaticEdge.node, DiscountAutomaticNode.automaticDiscount, DiscountCodeApp.context, DiscountCodeNode.codeDiscount, DiscountNode.discount, DraftOrder.deposit, DraftOrder.purchasingEntity, Metafield.reference, MetaobjectField.reference, MobilePlatformApplicationConnection.nodes, MobilePlatformApplicationCreatePayload.mobilePlatformApplication, MobilePlatformApplicationEdge.node, MobilePlatformApplicationUpdatePayload.mobilePlatformApplication, Order.purchasingEntity, OrderStagedChangeAddLineItemDiscount.value, OrderTransaction.paymentDetails, Publication.operation, ReverseDelivery.deliverable, StoreCreditAccountCreditTransaction.origin, StoreCreditAccountDebitTransaction.origin, SubscriptionBillingAttempt.state, SubscriptionBillingCycleContractEditCalculatePayload.subscriptionContractCalculation, SubscriptionBillingCycleEditedContract.deliveryMethod, SubscriptionContract.deliveryMethod, SubscriptionContractCalculationCommitPayload.contract, SubscriptionContractCreateCalculatePayload.subscriptionContractCalculation, SubscriptionContractUpdateCalculatePayload.subscriptionContractCalculation, SubscriptionDraft.deliveryMethod, SubscriptionDraft.deliveryOptions, SubscriptionDraftDiscountRemovePayload.discountRemoved, SubscriptionManualDiscount.value, TenderTransaction.transactionDetails, query.automaticDiscount, query.mobilePlatformApplication, query.subscriptionContractCalculation
- [x] `i18n` : clés lyxal_i18n connect.shopify.name, connect.shopify.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : app_subscription_create.line_items[].plan.appRecurringPricingDetails.discount : objet de plus de 4 niveaux, taille sérialisée bornée ; app_subscription_create.line_items[].plan.appRecurringPricingDetails.price : objet de plus de 4 niveaux, taille sérialisée bornée ; app_subscription_create.line_items[].plan.appUsagePricingDetails.cappedAmount : objet de plus de 4 niveaux, taille sérialisée bornée ; checkout_and_accounts_configuration_update.configuration.branding.components.choiceList.group : objet de plus de 4 niveaux, taille sérialisée bornée ; checkout_and_accounts_configuration_update.configuration.branding.components.footer.colors : objet de plus de 4 niveaux, taille sérialisée bornée ; checkout_and_accounts_configuration_update.configuration.branding.components.footer.content : objet de plus de 4 niveaux, taille sérialisée bornée ; checkout_and_accounts_configuration_update.configuration.branding.components.header.colors : objet de plus de 4 niveaux, taille sérialisée bornée ; checkout_and_accounts_configuration_update.configuration.branding.components.header.logo : objet de plus de 4 niveaux, taille sérialisée bornée ; checkout_and_accounts_configuration_update.configuration.branding.components.headingLevel1.typography : objet de plus de 4 niveaux, taille sérialisée bornée ; checkout_and_accounts_configuration_update.configuration.branding.components.headingLevel2.typography : objet de plus de 4 niveaux, taille sérialisée bornée ; checkout_and_accounts_configuration_update.configuration.branding.components.headingLevel3.typography : objet de plus de 4 niveaux, taille sérialisée bornée ; checkout_and_accounts_configuration_update.configuration.branding.components.main.colors : objet de plus de 4 niveaux, taille sérialisée bornée ; checkout_and_accounts_configuration_update.configuration.branding.components.main.divider : objet de plus de 4 niveaux, taille sérialisée bornée ; checkout_and_accounts_configuration_update.configuration.branding.components.main.section : objet de plus de 4 niveaux, taille sérialisée bornée ; checkout_and_accounts_configuration_update.configuration.branding.components.merchandiseThumbnail.badge : objet de plus de 4 niveaux, taille sérialisée bornée ; checkout_and_accounts_configuration_update.configuration.branding.components.primaryButton.typography : objet de plus de 4 niveaux, taille sérialisée bornée ; checkout_and_accounts_configuration_update.configuration.branding.components.secondaryButton.typography : objet de plus de 4 niveaux, taille sérialisée bornée ; checkout_and_accounts_configuration_update.configuration.branding.components.select.typography : objet de plus de 4 niveaux, taille sérialisée bornée ; checkout_and_accounts_configuration_update.configuration.branding.components.shared.colors : objet de plus de 4 niveaux, taille sérialisée bornée ; checkout_and_accounts_configuration_update.configuration.branding.components.shared.typography : objet de plus de 4 niveaux, taille sérialisée bornée ; checkout_and_accounts_configuration_update.configuration.branding.components.textField.typography : objet de plus de 4 niveaux, taille sérialisée bornée ; checkout_and_accounts_configuration_update.configuration.branding.designTokens.colors.palette : objet de plus de 4 niveaux, taille sérialisée bornée ; checkout_and_accounts_configuration_update.configuration.branding.designTokens.typography.primary : objet de plus de 4 niveaux, taille sérialisée bornée ; checkout_and_accounts_configuration_update.configuration.branding.designTokens.typography.secondary : objet de plus de 4 niveaux, taille sérialisée bornée ; checkout_and_accounts_configuration_update.configuration.branding.designTokens.typography.size : objet de plus de 4 niveaux, taille sérialisée bornée ; checkout_and_accounts_configuration_update.configuration.branding.surfaces.checkout.components : objet de plus de 4 niveaux, taille sérialisée bornée ; checkout_and_accounts_configuration_update.configuration.branding.surfaces.customerAccounts.components : objet de plus de 4 niveaux, taille sérialisée bornée ; checkout_and_accounts_configuration_update.configuration.branding.surfaces.signIn.components : objet de plus de 4 niveaux, taille sérialisée bornée ; checkout_and_accounts_configuration_update.configuration.overrides[].branding.components : objet de plus de 4 niveaux, taille sérialisée bornée ; checkout_and_accounts_configuration_update.configuration.overrides[].branding.designTokens : objet de plus de 4 niveaux, taille sérialisée bornée ; checkout_and_accounts_configuration_update.configuration.overrides[].branding.surfaces : objet de plus de 4 niveaux, taille sérialisée bornée ; collection_conditions_source_create.input.exclusion.conditions[].collection : objet de plus de 4 niveaux, taille sérialisée bornée ; collection_conditions_source_create.input.exclusion.conditions[].productCategory : objet de plus de 4 niveaux, taille sérialisée bornée ; collection_conditions_source_create.input.exclusion.conditions[].productTag : objet de plus de 4 niveaux, taille sérialisée bornée ; collection_conditions_source_create.input.exclusion.conditions[].productType : objet de plus de 4 niveaux, taille sérialisée bornée ; collection_conditions_source_create.input.exclusion.conditions[].productVendor : objet de plus de 4 niveaux, taille sérialisée bornée ; collection_conditions_source_create.input.inclusion.conditions[].metafieldBoolean : objet de plus de 4 niveaux, taille sérialisée bornée ; collection_conditions_source_create.input.inclusion.conditions[].metafieldDecimal : objet de plus de 4 niveaux, taille sérialisée bornée ; collection_conditions_source_create.input.inclusion.conditions[].metafieldInt : objet de plus de 4 niveaux, taille sérialisée bornée ; collection_conditions_source_create.input.inclusion.conditions[].metafieldInteger : objet de plus de 4 niveaux, taille sérialisée bornée ; collection_conditions_source_create.input.inclusion.conditions[].metafieldMetaobject : objet de plus de 4 niveaux, taille sérialisée bornée ; collection_conditions_source_create.input.inclusion.conditions[].metafieldMetaobjectList : objet de plus de 4 niveaux, taille sérialisée bornée ; collection_conditions_source_create.input.inclusion.conditions[].metafieldString : objet de plus de 4 niveaux, taille sérialisée bornée ; collection_conditions_source_create.input.inclusion.conditions[].metafieldStringList : objet de plus de 4 niveaux, taille sérialisée bornée ; collection_conditions_source_create.input.inclusion.conditions[].productCategory : objet de plus de 4 niveaux, taille sérialisée bornée ; collection_conditions_source_create.input.inclusion.conditions[].productStatus : objet de plus de 4 niveaux, taille sérialisée bornée ; collection_conditions_source_create.input.inclusion.conditions[].productTag : objet de plus de 4 niveaux, taille sérialisée bornée ; collection_conditions_source_create.input.inclusion.conditions[].productTitle : objet de plus de 4 niveaux, taille sérialisée bornée ; collection_conditions_source_create.input.inclusion.conditions[].productType : objet de plus de 4 niveaux, taille sérialisée bornée ; collection_conditions_source_create.input.inclusion.conditions[].productVendor : objet de plus de 4 niveaux, taille sérialisée bornée ; collection_conditions_source_create.input.inclusion.conditions[].variantCompareAtPrice : objet de plus de 4 niveaux, taille sérialisée bornée ; collection_conditions_source_create.input.inclusion.conditions[].variantInventory : objet de plus de 4 niveaux, taille sérialisée bornée ; collection_conditions_source_create.input.inclusion.conditions[].variantPrice : objet de plus de 4 niveaux, taille sérialisée bornée ; collection_conditions_source_create.input.inclusion.conditions[].variantTitle : objet de plus de 4 niveaux, taille sérialisée bornée ; collection_conditions_source_create.input.inclusion.conditions[].variantWeight : objet de plus de 4 niveaux, taille sérialisée bornée ; collection_conditions_source_update.input.exclusion.conditionsToCreate[].collection : objet de plus de 4 niveaux, taille sérialisée bornée ; collection_conditions_source_update.input.exclusion.conditionsToCreate[].productCategory : objet de plus de 4 niveaux, taille sérialisée bornée ; collection_conditions_source_update.input.exclusion.conditionsToCreate[].productTag : objet de plus de 4 niveaux, taille sérialisée bornée ; collection_conditions_source_update.input.exclusion.conditionsToCreate[].productType : objet de plus de 4 niveaux, taille sérialisée bornée ; collection_conditions_source_update.input.exclusion.conditionsToCreate[].productVendor : objet de plus de 4 niveaux, taille sérialisée bornée ; collection_conditions_source_update.input.exclusion.conditionsToUpdate[].condition : objet de plus de 4 niveaux, taille sérialisée bornée ; collection_conditions_source_update.input.inclusion.conditionsToCreate[].metafieldBoolean : objet de plus de 4 niveaux, taille sérialisée bornée ; collection_conditions_source_update.input.inclusion.conditionsToCreate[].metafieldDecimal : objet de plus de 4 niveaux, taille sérialisée bornée ; collection_conditions_source_update.input.inclusion.conditionsToCreate[].metafieldInt : objet de plus de 4 niveaux, taille sérialisée bornée ; collection_conditions_source_update.input.inclusion.conditionsToCreate[].metafieldInteger : objet de plus de 4 niveaux, taille sérialisée bornée ; collection_conditions_source_update.input.inclusion.conditionsToCreate[].metafieldMetaobject : objet de plus de 4 niveaux, taille sérialisée bornée ; collection_conditions_source_update.input.inclusion.conditionsToCreate[].metafieldMetaobjectList : objet de plus de 4 niveaux, taille sérialisée bornée ; collection_conditions_source_update.input.inclusion.conditionsToCreate[].metafieldString : objet de plus de 4 niveaux, taille sérialisée bornée ; collection_conditions_source_update.input.inclusion.conditionsToCreate[].metafieldStringList : objet de plus de 4 niveaux, taille sérialisée bornée ; collection_conditions_source_update.input.inclusion.conditionsToCreate[].productCategory : objet de plus de 4 niveaux, taille sérialisée bornée ; collection_conditions_source_update.input.inclusion.conditionsToCreate[].productStatus : objet de plus de 4 niveaux, taille sérialisée bornée ; collection_conditions_source_update.input.inclusion.conditionsToCreate[].productTag : objet de plus de 4 niveaux, taille sérialisée bornée ; collection_conditions_source_update.input.inclusion.conditionsToCreate[].productTitle : objet de plus de 4 niveaux, taille sérialisée bornée ; collection_conditions_source_update.input.inclusion.conditionsToCreate[].productType : objet de plus de 4 niveaux, taille sérialisée bornée ; collection_conditions_source_update.input.inclusion.conditionsToCreate[].productVendor : objet de plus de 4 niveaux, taille sérialisée bornée ; collection_conditions_source_update.input.inclusion.conditionsToCreate[].variantCompareAtPrice : objet de plus de 4 niveaux, taille sérialisée bornée ; collection_conditions_source_update.input.inclusion.conditionsToCreate[].variantInventory : objet de plus de 4 niveaux, taille sérialisée bornée ; collection_conditions_source_update.input.inclusion.conditionsToCreate[].variantPrice : objet de plus de 4 niveaux, taille sérialisée bornée ; collection_conditions_source_update.input.inclusion.conditionsToCreate[].variantTitle : objet de plus de 4 niveaux, taille sérialisée bornée ; collection_conditions_source_update.input.inclusion.conditionsToCreate[].variantWeight : objet de plus de 4 niveaux, taille sérialisée bornée ; collection_conditions_source_update.input.inclusion.conditionsToUpdate[].condition : objet de plus de 4 niveaux, taille sérialisée bornée ; collection_create.collection.sources[].source.exclusion : objet de plus de 4 niveaux, taille sérialisée bornée ; collection_create.collection.sources[].source.inclusion : objet de plus de 4 niveaux, taille sérialisée bornée ; collection_update.collection.sourcesToCreate[].source.exclusion : objet de plus de 4 niveaux, taille sérialisée bornée ; collection_update.collection.sourcesToCreate[].source.inclusion : objet de plus de 4 niveaux, taille sérialisée bornée ; collection_update.collection.sourcesToUpdate[].condition.exclusion : objet de plus de 4 niveaux, taille sérialisée bornée ; collection_update.collection.sourcesToUpdate[].condition.inclusion : objet de plus de 4 niveaux, taille sérialisée bornée ; company_contact_create.input.phone : règle phone déduite du nom ; company_contact_update.input.phone : règle phone déduite du nom ; company_create.input.companyContact.phone : règle phone déduite du nom ; company_create.input.companyLocation.billingAddress.phone : règle phone déduite du nom ; company_create.input.companyLocation.phone : règle phone déduite du nom ; company_create.input.companyLocation.shippingAddress.phone : règle phone déduite du nom ; company_location_assign_address.address.phone : règle phone déduite du nom ; company_location_create.input.billingAddress.phone : règle phone déduite du nom ; company_location_create.input.phone : règle phone déduite du nom ; company_location_create.input.shippingAddress.phone : règle phone déduite du nom ; company_location_update.input.phone : règle phone déduite du nom ; customer_address_create.address.country : règle country_code_iso2 déduite du nom ; customer_address_create.address.phone : règle phone déduite du nom ; customer_address_update.address.country : règle country_code_iso2 déduite du nom ; customer_address_update.address.phone : règle phone déduite du nom ; customer_create.input.addresses[].country : règle country_code_iso2 déduite du nom ; customer_create.input.addresses[].phone : règle phone déduite du nom ; customer_create.input.phone : règle phone déduite du nom ; customer_payment_method_create_from_duplication_data.billing_address.country : règle country_code_iso2 déduite du nom ; customer_payment_method_create_from_duplication_data.billing_address.phone : règle phone déduite du nom ; customer_payment_method_credit_card_create.billing_address.country : règle country_code_iso2 déduite du nom ; customer_payment_method_credit_card_create.billing_address.phone : règle phone déduite du nom ; customer_payment_method_credit_card_update.billing_address.country : règle country_code_iso2 déduite du nom ; customer_payment_method_credit_card_update.billing_address.phone : règle phone déduite du nom ; customer_payment_method_paypal_billing_agreement_create.billing_address.country : règle country_code_iso2 déduite du nom ; customer_payment_method_paypal_billing_agreement_create.billing_address.phone : règle phone déduite du nom ; customer_payment_method_paypal_billing_agreement_update.billing_address.country : règle country_code_iso2 déduite du nom ; customer_payment_method_paypal_billing_agreement_update.billing_address.phone : règle phone déduite du nom ; customer_set.identifier.phone : règle phone déduite du nom ; customer_set.input.addresses[].country : règle country_code_iso2 déduite du nom ; customer_set.input.addresses[].phone : règle phone déduite du nom ; customer_set.input.phone : règle phone déduite du nom ; customer_update.input.addresses[].country : règle country_code_iso2 déduite du nom ; customer_update.input.addresses[].phone : règle phone déduite du nom ; customer_update.input.phone : règle phone déduite du nom ; delivery_profile_create.profile.locationGroupsToCreate[].zonesToCreate[] : objet de plus de 4 niveaux, taille sérialisée bornée ; delivery_profile_create.profile.locationGroupsToCreate[].zonesToUpdate[] : objet de plus de 4 niveaux, taille sérialisée bornée ; delivery_profile_create.profile.locationGroupsToUpdate[].zonesToCreate[] : objet de plus de 4 niveaux, taille sérialisée bornée ; delivery_profile_create.profile.locationGroupsToUpdate[].zonesToUpdate[] : objet de plus de 4 niveaux, taille sérialisée bornée ; delivery_profile_create.profile.profileLocationGroups[].zonesToCreate[] : objet de plus de 4 niveaux, taille sérialisée bornée ; delivery_profile_create.profile.profileLocationGroups[].zonesToUpdate[] : objet de plus de 4 niveaux, taille sérialisée bornée ; delivery_profile_update.profile.locationGroupsToCreate[].zonesToCreate[] : objet de plus de 4 niveaux, taille sérialisée bornée ; delivery_profile_update.profile.locationGroupsToCreate[].zonesToUpdate[] : objet de plus de 4 niveaux, taille sérialisée bornée ; delivery_profile_update.profile.locationGroupsToUpdate[].zonesToCreate[] : objet de plus de 4 niveaux, taille sérialisée bornée ; delivery_profile_update.profile.locationGroupsToUpdate[].zonesToUpdate[] : objet de plus de 4 niveaux, taille sérialisée bornée ; delivery_profile_update.profile.profileLocationGroups[].zonesToCreate[] : objet de plus de 4 niveaux, taille sérialisée bornée ; delivery_profile_update.profile.profileLocationGroups[].zonesToUpdate[] : objet de plus de 4 niveaux, taille sérialisée bornée ; discount_automatic_basic_create.automatic_basic_discount.customerGets.value.discountOnQuantity.effect : objet de plus de 4 niveaux, taille sérialisée bornée ; discount_automatic_basic_update.automatic_basic_discount.customerGets.value.discountOnQuantity.effect : objet de plus de 4 niveaux, taille sérialisée bornée ; discount_automatic_bxgy_create.automatic_bxgy_discount.customerGets.value.discountOnQuantity.effect : objet de plus de 4 niveaux, taille sérialisée bornée ; discount_automatic_bxgy_update.automatic_bxgy_discount.customerGets.value.discountOnQuantity.effect : objet de plus de 4 niveaux, taille sérialisée bornée ; discount_code_basic_create.basic_code_discount.customerGets.value.discountOnQuantity.effect : objet de plus de 4 niveaux, taille sérialisée bornée ; discount_code_basic_update.basic_code_discount.customerGets.value.discountOnQuantity.effect : objet de plus de 4 niveaux, taille sérialisée bornée ; discount_code_bxgy_create.bxgy_code_discount.customerGets.value.discountOnQuantity.effect : objet de plus de 4 niveaux, taille sérialisée bornée ; discount_code_bxgy_update.bxgy_code_discount.customerGets.value.discountOnQuantity.effect : objet de plus de 4 niveaux, taille sérialisée bornée ; dispute_evidence_update.input.shippingAddress.country : règle country_code_iso2 déduite du nom ; dispute_evidence_update.input.shippingAddress.phone : règle phone déduite du nom ; draft_order_available_delivery_options_get.input.lineItems[].appliedDiscount.amountWithCurrency : objet de plus de 4 niveaux, taille sérialisée bornée ; draft_order_available_delivery_options_get.input.lineItems[].bundleComponents[] : objet de plus de 4 niveaux, taille sérialisée bornée ; draft_order_available_delivery_options_get.input.lineItems[].components[] : objet de plus de 4 niveaux, taille sérialisée bornée ; draft_order_available_delivery_options_get.input.lineItems[].customAttributes[] : objet de plus de 4 niveaux, taille sérialisée bornée ; draft_order_available_delivery_options_get.input.shippingAddress.country : règle country_code_iso2 déduite du nom ; draft_order_available_delivery_options_get.input.shippingAddress.phone : règle phone déduite du nom ; draft_order_calculate.input.billingAddress.country : règle country_code_iso2 déduite du nom ; draft_order_calculate.input.billingAddress.phone : règle phone déduite du nom ; draft_order_calculate.input.lineItems[].appliedDiscount.amountWithCurrency : objet de plus de 4 niveaux, taille sérialisée bornée ; draft_order_calculate.input.lineItems[].bundleComponents[] : objet de plus de 4 niveaux, taille sérialisée bornée ; draft_order_calculate.input.lineItems[].components[] : objet de plus de 4 niveaux, taille sérialisée bornée ; draft_order_calculate.input.lineItems[].customAttributes[] : objet de plus de 4 niveaux, taille sérialisée bornée ; draft_order_calculate.input.phone : règle phone déduite du nom ; draft_order_calculate.input.shippingAddress.country : règle country_code_iso2 déduite du nom ; draft_order_calculate.input.shippingAddress.phone : règle phone déduite du nom ; draft_order_create.input.billingAddress.country : règle country_code_iso2 déduite du nom ; draft_order_create.input.billingAddress.phone : règle phone déduite du nom ; draft_order_create.input.lineItems[].appliedDiscount.amountWithCurrency : objet de plus de 4 niveaux, taille sérialisée bornée ; draft_order_create.input.lineItems[].bundleComponents[] : objet de plus de 4 niveaux, taille sérialisée bornée ; draft_order_create.input.lineItems[].components[] : objet de plus de 4 niveaux, taille sérialisée bornée ; draft_order_create.input.lineItems[].customAttributes[] : objet de plus de 4 niveaux, taille sérialisée bornée ; draft_order_create.input.phone : règle phone déduite du nom ; draft_order_create.input.shippingAddress.country : règle country_code_iso2 déduite du nom ; draft_order_create.input.shippingAddress.phone : règle phone déduite du nom ; draft_order_update.input.billingAddress.country : règle country_code_iso2 déduite du nom ; draft_order_update.input.billingAddress.phone : règle phone déduite du nom ; draft_order_update.input.lineItems[].appliedDiscount.amountWithCurrency : objet de plus de 4 niveaux, taille sérialisée bornée ; draft_order_update.input.lineItems[].bundleComponents[] : objet de plus de 4 niveaux, taille sérialisée bornée ; draft_order_update.input.lineItems[].components[] : objet de plus de 4 niveaux, taille sérialisée bornée ; draft_order_update.input.lineItems[].customAttributes[] : objet de plus de 4 niveaux, taille sérialisée bornée ; draft_order_update.input.phone : règle phone déduite du nom ; draft_order_update.input.shippingAddress.country : règle country_code_iso2 déduite du nom ; draft_order_update.input.shippingAddress.phone : règle phone déduite du nom ; fulfillment_create.fulfillment.lineItemsByFulfillmentOrder[].fulfillmentOrderLineItems[] : objet de plus de 4 niveaux, taille sérialisée bornée ; fulfillment_event_create.fulfillment_event.country : règle country_code_iso2 déduite du nom ; fulfillment_order_merge.fulfillment_order_merge_inputs[].mergeIntents[].fulfillmentOrderLineItems[] : objet de plus de 4 niveaux, taille sérialisée bornée ; gift_card_product_set.input.productOptions[].values[] : objet de plus de 4 niveaux, taille sérialisée bornée ; gift_card_product_set.input.variants[].barcodes[] : objet de plus de 4 niveaux, taille sérialisée bornée ; gift_card_product_set.input.variants[].metafields[] : objet de plus de 4 niveaux, taille sérialisée bornée ; gift_card_product_set.input.variants[].optionValues[] : objet de plus de 4 niveaux, taille sérialisée bornée ; location_add.input.address.phone : règle phone déduite du nom ; location_edit.input.address.phone : règle phone déduite du nom ; market_create.input.conditions.regionsCondition.regions[] : objet de plus de 4 niveaux, taille sérialisée bornée ; market_create.input.delivery.shipping.optionDefinitions[] : objet de plus de 4 niveaux, taille sérialisée bornée ; market_update.input.conditions.conditionsToAdd.regionsCondition.regions[] : objet de plus de 4 niveaux, taille sérialisée bornée ; market_update.input.conditions.conditionsToDelete.regionsCondition.regions[] : objet de plus de 4 niveaux, taille sérialisée bornée ; market_update.input.delivery.shipping.optionDefinitionsToCreate[] : objet de plus de 4 niveaux, taille sérialisée bornée ; market_update.input.delivery.shipping.optionDefinitionsToUpdate[] : objet de plus de 4 niveaux, taille sérialisée bornée ; menu_create.items[].items[].items[] : objet de plus de 4 niveaux, taille sérialisée bornée ; menu_update.items[].items[].items[] : objet de plus de 4 niveaux, taille sérialisée bornée ; metaobject_definition_create.definition.fieldDefinitions[].capabilities.adminFilterable : objet de plus de 4 niveaux, taille sérialisée bornée ; metaobject_definition_create.definition.fieldDefinitions[].validations[] : objet de plus de 4 niveaux, taille sérialisée bornée ; metaobject_definition_update.definition.fieldDefinitions[].create.capabilities : objet de plus de 4 niveaux, taille sérialisée bornée ; metaobject_definition_update.definition.fieldDefinitions[].create.validations[] : objet de plus de 4 niveaux, taille sérialisée bornée ; metaobject_definition_update.definition.fieldDefinitions[].update.capabilities : objet de plus de 4 niveaux, taille sérialisée bornée ; metaobject_definition_update.definition.fieldDefinitions[].update.validations[] : objet de plus de 4 niveaux, taille sérialisée bornée ; order_create.order.billingAddress.country : règle country_code_iso2 déduite du nom ; order_create.order.billingAddress.phone : règle phone déduite du nom ; order_create.order.customer.toUpsert.addresses[] : objet de plus de 4 niveaux, taille sérialisée bornée ; order_create.order.customer.toUpsert.phone : règle phone déduite du nom ; order_create.order.discountCode.itemFixedDiscountCode.amountSet.presentmentMoney : objet de plus de 4 niveaux, taille sérialisée bornée ; order_create.order.discountCode.itemFixedDiscountCode.amountSet.shopMoney : objet de plus de 4 niveaux, taille sérialisée bornée ; order_create.order.lineItems[].priceSet.presentmentMoney : objet de plus de 4 niveaux, taille sérialisée bornée ; order_create.order.lineItems[].priceSet.shopMoney : objet de plus de 4 niveaux, taille sérialisée bornée ; order_create.order.lineItems[].properties[] : objet de plus de 4 niveaux, taille sérialisée bornée ; order_create.order.lineItems[].taxLines[] : objet de plus de 4 niveaux, taille sérialisée bornée ; order_create.order.phone : règle phone déduite du nom ; order_create.order.shippingAddress.country : règle country_code_iso2 déduite du nom ; order_create.order.shippingAddress.phone : règle phone déduite du nom ; order_create.order.shippingLines[].priceSet.presentmentMoney : objet de plus de 4 niveaux, taille sérialisée bornée ; order_create.order.shippingLines[].priceSet.shopMoney : objet de plus de 4 niveaux, taille sérialisée bornée ; order_create.order.shippingLines[].taxLines[] : objet de plus de 4 niveaux, taille sérialisée bornée ; order_create.order.taxLines[].priceSet.presentmentMoney : objet de plus de 4 niveaux, taille sérialisée bornée ; order_create.order.taxLines[].priceSet.shopMoney : objet de plus de 4 niveaux, taille sérialisée bornée ; order_create.order.transactions[].amountSet.presentmentMoney : objet de plus de 4 niveaux, taille sérialisée bornée ; order_create.order.transactions[].amountSet.shopMoney : objet de plus de 4 niveaux, taille sérialisée bornée ; order_update.input.phone : règle phone déduite du nom ; order_update.input.shippingAddress.country : règle country_code_iso2 déduite du nom ; order_update.input.shippingAddress.phone : règle phone déduite du nom ; product_bundle_create.input.components[].optionSelections[] : objet de plus de 4 niveaux, taille sérialisée bornée ; product_bundle_create.input.components[].quantityOption.values[] : objet de plus de 4 niveaux, taille sérialisée bornée ; product_bundle_create.input.consolidatedOptions[].optionSelections[] : objet de plus de 4 niveaux, taille sérialisée bornée ; product_bundle_update.input.components[].optionSelections[] : objet de plus de 4 niveaux, taille sérialisée bornée ; product_bundle_update.input.components[].quantityOption.values[] : objet de plus de 4 niveaux, taille sérialisée bornée ; product_bundle_update.input.consolidatedOptions[].optionSelections[] : objet de plus de 4 niveaux, taille sérialisée bornée ; product_create.input.productOptions[].values[] : objet de plus de 4 niveaux, taille sérialisée bornée ; product_create.product.productOptions[].values[] : objet de plus de 4 niveaux, taille sérialisée bornée ; product_set.input.productOptions[].values[] : objet de plus de 4 niveaux, taille sérialisée bornée ; product_set.input.variants[].barcodes[] : objet de plus de 4 niveaux, taille sérialisée bornée ; product_set.input.variants[].inventoryItem.countryHarmonizedSystemCodes[] : objet de plus de 4 niveaux, taille sérialisée bornée ; product_set.input.variants[].inventoryItem.measurement : objet de plus de 4 niveaux, taille sérialisée bornée ; product_set.input.variants[].inventoryQuantities[] : objet de plus de 4 niveaux, taille sérialisée bornée ; product_set.input.variants[].metafields[] : objet de plus de 4 niveaux, taille sérialisée bornée ; product_set.input.variants[].optionValues[] : objet de plus de 4 niveaux, taille sérialisée bornée ; product_update.input.productOptions[].values[] : objet de plus de 4 niveaux, taille sérialisée bornée ; product_variants_bulk_create.variants[].inventoryItem.countryHarmonizedSystemCodes[] : objet de plus de 4 niveaux, taille sérialisée bornée ; product_variants_bulk_create.variants[].inventoryItem.measurement.weight : objet de plus de 4 niveaux, taille sérialisée bornée ; product_variants_bulk_update.variants[].inventoryItem.countryHarmonizedSystemCodes[] : objet de plus de 4 niveaux, taille sérialisée bornée ; product_variants_bulk_update.variants[].inventoryItem.measurement.weight : objet de plus de 4 niveaux, taille sérialisée bornée ; refund_create.input.refundMethods[].storeCreditRefund.amount : objet de plus de 4 niveaux, taille sérialisée bornée ; return_calculate_get.input.exchangeLineItems[].appliedDiscount.value : objet de plus de 4 niveaux, taille sérialisée bornée ; return_create.return_input.exchangeLineItems[].appliedDiscount.value : objet de plus de 4 niveaux, taille sérialisée bornée ; return_process.input.financialTransfer.issueRefund.orderTransactions[] : objet de plus de 4 niveaux, taille sérialisée bornée ; return_process.input.financialTransfer.issueRefund.refundMethods[] : objet de plus de 4 niveaux, taille sérialisée bornée ; return_process.input.returnLineItems[].dispositions[] : objet de plus de 4 niveaux, taille sérialisée bornée ; scalaires GraphQL sans règle connue (taille sérialisée bornée) : ARN, Decimal, HTML, JSON, Money, UnsignedInt64, UtcOffset ; selling_plan_group_create.input.sellingPlansToCreate[].billingPolicy.fixed : objet de plus de 4 niveaux, taille sérialisée bornée ; selling_plan_group_create.input.sellingPlansToCreate[].billingPolicy.recurring : objet de plus de 4 niveaux, taille sérialisée bornée ; selling_plan_group_create.input.sellingPlansToCreate[].deliveryPolicy.fixed : objet de plus de 4 niveaux, taille sérialisée bornée ; selling_plan_group_create.input.sellingPlansToCreate[].deliveryPolicy.recurring : objet de plus de 4 niveaux, taille sérialisée bornée ; selling_plan_group_create.input.sellingPlansToCreate[].metafields[] : objet de plus de 4 niveaux, taille sérialisée bornée ; selling_plan_group_create.input.sellingPlansToCreate[].pricingPolicies[] : objet de plus de 4 niveaux, taille sérialisée bornée ; selling_plan_group_create.input.sellingPlansToUpdate[].billingPolicy.fixed : objet de plus de 4 niveaux, taille sérialisée bornée ; selling_plan_group_create.input.sellingPlansToUpdate[].billingPolicy.recurring : objet de plus de 4 niveaux, taille sérialisée bornée ; selling_plan_group_create.input.sellingPlansToUpdate[].deliveryPolicy.fixed : objet de plus de 4 niveaux, taille sérialisée bornée ; selling_plan_group_create.input.sellingPlansToUpdate[].deliveryPolicy.recurring : objet de plus de 4 niveaux, taille sérialisée bornée ; selling_plan_group_create.input.sellingPlansToUpdate[].metafields[] : objet de plus de 4 niveaux, taille sérialisée bornée ; selling_plan_group_create.input.sellingPlansToUpdate[].pricingPolicies[] : objet de plus de 4 niveaux, taille sérialisée bornée ; selling_plan_group_update.input.sellingPlansToCreate[].billingPolicy.fixed : objet de plus de 4 niveaux, taille sérialisée bornée ; selling_plan_group_update.input.sellingPlansToCreate[].billingPolicy.recurring : objet de plus de 4 niveaux, taille sérialisée bornée ; selling_plan_group_update.input.sellingPlansToCreate[].deliveryPolicy.fixed : objet de plus de 4 niveaux, taille sérialisée bornée ; selling_plan_group_update.input.sellingPlansToCreate[].deliveryPolicy.recurring : objet de plus de 4 niveaux, taille sérialisée bornée ; selling_plan_group_update.input.sellingPlansToCreate[].metafields[] : objet de plus de 4 niveaux, taille sérialisée bornée ; selling_plan_group_update.input.sellingPlansToCreate[].pricingPolicies[] : objet de plus de 4 niveaux, taille sérialisée bornée ; selling_plan_group_update.input.sellingPlansToUpdate[].billingPolicy.fixed : objet de plus de 4 niveaux, taille sérialisée bornée ; selling_plan_group_update.input.sellingPlansToUpdate[].billingPolicy.recurring : objet de plus de 4 niveaux, taille sérialisée bornée ; selling_plan_group_update.input.sellingPlansToUpdate[].deliveryPolicy.fixed : objet de plus de 4 niveaux, taille sérialisée bornée ; selling_plan_group_update.input.sellingPlansToUpdate[].deliveryPolicy.recurring : objet de plus de 4 niveaux, taille sérialisée bornée ; selling_plan_group_update.input.sellingPlansToUpdate[].metafields[] : objet de plus de 4 niveaux, taille sérialisée bornée ; selling_plan_group_update.input.sellingPlansToUpdate[].pricingPolicies[] : objet de plus de 4 niveaux, taille sérialisée bornée ; shipping_label_purchase.shipping_label_purchase.originAddress.country : règle country_code_iso2 déduite du nom ; shipping_label_purchase.shipping_label_purchase.originAddress.phone : règle phone déduite du nom ; subscription_billing_cycle_contract_edit_calculate.billing_cycle_edit_input.deliveryMethod.fetchAvailableDeliveryOptions.address.country : règle country_code_iso2 déduite du nom ; subscription_billing_cycle_contract_edit_calculate.billing_cycle_edit_input.deliveryMethod.fetchAvailableDeliveryOptions.address.phone : règle phone déduite du nom ; subscription_billing_cycle_contract_edit_calculate.billing_cycle_edit_input.deliveryMethod.localDelivery.address.country : règle country_code_iso2 déduite du nom ; subscription_billing_cycle_contract_edit_calculate.billing_cycle_edit_input.deliveryMethod.localDelivery.address.phone : règle phone déduite du nom ; subscription_billing_cycle_contract_edit_calculate.billing_cycle_edit_input.deliveryMethod.localDelivery.phone : règle phone déduite du nom ; subscription_billing_cycle_contract_edit_calculate.billing_cycle_edit_input.deliveryMethod.shipping.address.country : règle country_code_iso2 déduite du nom ; subscription_billing_cycle_contract_edit_calculate.billing_cycle_edit_input.deliveryMethod.shipping.address.phone : règle phone déduite du nom ; subscription_billing_cycle_contract_edit_calculate.billing_cycle_edit_input.lines[].customLine.appManagedPricingPolicy : objet de plus de 4 niveaux, taille sérialisée bornée ; subscription_billing_cycle_contract_edit_calculate.billing_cycle_edit_input.lines[].customLine.customAttributes[] : objet de plus de 4 niveaux, taille sérialisée bornée ; subscription_billing_cycle_contract_edit_calculate.billing_cycle_edit_input.lines[].customLine.discounts[] : objet de plus de 4 niveaux, taille sérialisée bornée ; subscription_billing_cycle_contract_edit_calculate.billing_cycle_edit_input.lines[].customLine.price : objet de plus de 4 niveaux, taille sérialisée bornée ; subscription_billing_cycle_contract_edit_calculate.billing_cycle_edit_input.lines[].customLine.weight : objet de plus de 4 niveaux, taille sérialisée bornée ; subscription_billing_cycle_contract_edit_calculate.billing_cycle_edit_input.lines[].productVariantLine.appManagedPricingPolicy : objet de plus de 4 niveaux, taille sérialisée bornée ; subscription_billing_cycle_contract_edit_calculate.billing_cycle_edit_input.lines[].productVariantLine.customAttributes[] : objet de plus de 4 niveaux, taille sérialisée bornée ; subscription_billing_cycle_contract_edit_calculate.billing_cycle_edit_input.lines[].productVariantLine.discounts[] : objet de plus de 4 niveaux, taille sérialisée bornée ; subscription_billing_cycle_contract_edit_calculate.billing_cycle_edit_input.lines[].productVariantLine.priceOverride : objet de plus de 4 niveaux, taille sérialisée bornée ; subscription_billing_cycle_contract_edit_calculate.billing_cycle_edit_input.lines[].productVariantParentLine.components[] : objet de plus de 4 niveaux, taille sérialisée bornée ; subscription_billing_cycle_contract_edit_calculate.billing_cycle_edit_input.lines[].productVariantParentLine.customAttributes[] : objet de plus de 4 niveaux, taille sérialisée bornée ; subscription_billing_cycle_contract_edit_calculate.billing_cycle_edit_input.manualDiscounts[].deliveryDiscount.value : objet de plus de 4 niveaux, taille sérialisée bornée ; subscription_billing_cycle_contract_edit_calculate.billing_cycle_edit_input.manualDiscounts[].orderDiscount.value : objet de plus de 4 niveaux, taille sérialisée bornée ; subscription_contract_atomic_create.input.contract.billingPolicy.anchors[] : objet de plus de 4 niveaux, taille sérialisée bornée ; subscription_contract_atomic_create.input.contract.deliveryMethod.localDelivery.address : objet de plus de 4 niveaux, taille sérialisée bornée ; subscription_contract_atomic_create.input.contract.deliveryMethod.localDelivery.localDeliveryOption : objet de plus de 4 niveaux, taille sérialisée bornée ; subscription_contract_atomic_create.input.contract.deliveryMethod.pickup.pickupOption : objet de plus de 4 niveaux, taille sérialisée bornée ; subscription_contract_atomic_create.input.contract.deliveryMethod.shipping.address : objet de plus de 4 niveaux, taille sérialisée bornée ; subscription_contract_atomic_create.input.contract.deliveryMethod.shipping.shippingOption : objet de plus de 4 niveaux, taille sérialisée bornée ; subscription_contract_atomic_create.input.contract.deliveryPolicy.anchors[] : objet de plus de 4 niveaux, taille sérialisée bornée ; subscription_contract_atomic_create.input.lines[].discounts[] : objet de plus de 4 niveaux, taille sérialisée bornée ; subscription_contract_atomic_create.input.lines[].line.customAttributes[] : objet de plus de 4 niveaux, taille sérialisée bornée ; subscription_contract_atomic_create.input.lines[].line.pricingPolicy : objet de plus de 4 niveaux, taille sérialisée bornée ; subscription_contract_create_calculate.contract_create_input.billingPolicy.anchors[].monthday : objet de plus de 4 niveaux, taille sérialisée bornée ; subscription_contract_create_calculate.contract_create_input.billingPolicy.anchors[].weekday : objet de plus de 4 niveaux, taille sérialisée bornée ; subscription_contract_create_calculate.contract_create_input.billingPolicy.anchors[].yearday : objet de plus de 4 niveaux, taille sérialisée bornée ; subscription_contract_create_calculate.contract_create_input.deliveryMethod.fetchAvailableDeliveryOptions.address.country : règle country_code_iso2 déduite du nom ; subscription_contract_create_calculate.contract_create_input.deliveryMethod.fetchAvailableDeliveryOptions.address.phone : règle phone déduite du nom ; subscription_contract_create_calculate.contract_create_input.deliveryMethod.localDelivery.address.country : règle country_code_iso2 déduite du nom ; subscription_contract_create_calculate.contract_create_input.deliveryMethod.localDelivery.address.phone : règle phone déduite du nom ; subscription_contract_create_calculate.contract_create_input.deliveryMethod.localDelivery.phone : règle phone déduite du nom ; subscription_contract_create_calculate.contract_create_input.deliveryMethod.shipping.address.country : règle country_code_iso2 déduite du nom ; subscription_contract_create_calculate.contract_create_input.deliveryMethod.shipping.address.phone : règle phone déduite du nom ; subscription_contract_create_calculate.contract_create_input.deliveryPolicy.anchors[].monthday : objet de plus de 4 niveaux, taille sérialisée bornée ; subscription_contract_create_calculate.contract_create_input.deliveryPolicy.anchors[].weekday : objet de plus de 4 niveaux, taille sérialisée bornée ; subscription_contract_create_calculate.contract_create_input.deliveryPolicy.anchors[].yearday : objet de plus de 4 niveaux, taille sérialisée bornée ; subscription_contract_create_calculate.contract_create_input.lines[].customLine.appManagedPricingPolicy : objet de plus de 4 niveaux, taille sérialisée bornée ; subscription_contract_create_calculate.contract_create_input.lines[].customLine.customAttributes[] : objet de plus de 4 niveaux, taille sérialisée bornée ; subscription_contract_create_calculate.contract_create_input.lines[].customLine.discounts[] : objet de plus de 4 niveaux, taille sérialisée bornée ; subscription_contract_create_calculate.contract_create_input.lines[].customLine.price : objet de plus de 4 niveaux, taille sérialisée bornée ; subscription_contract_create_calculate.contract_create_input.lines[].customLine.weight : objet de plus de 4 niveaux, taille sérialisée bornée ; subscription_contract_create_calculate.contract_create_input.lines[].productVariantLine.appManagedPricingPolicy : objet de plus de 4 niveaux, taille sérialisée bornée ; subscription_contract_create_calculate.contract_create_input.lines[].productVariantLine.customAttributes[] : objet de plus de 4 niveaux, taille sérialisée bornée ; subscription_contract_create_calculate.contract_create_input.lines[].productVariantLine.discounts[] : objet de plus de 4 niveaux, taille sérialisée bornée ; subscription_contract_create_calculate.contract_create_input.lines[].productVariantLine.priceOverride : objet de plus de 4 niveaux, taille sérialisée bornée ; subscription_contract_create_calculate.contract_create_input.lines[].productVariantParentLine.components[] : objet de plus de 4 niveaux, taille sérialisée bornée ; subscription_contract_create_calculate.contract_create_input.lines[].productVariantParentLine.customAttributes[] : objet de plus de 4 niveaux, taille sérialisée bornée ; subscription_contract_create_calculate.contract_create_input.manualDiscounts[].deliveryDiscount.value : objet de plus de 4 niveaux, taille sérialisée bornée ; subscription_contract_create_calculate.contract_create_input.manualDiscounts[].orderDiscount.value : objet de plus de 4 niveaux, taille sérialisée bornée ; subscription_contract_update_calculate.contract_update_input.billingPolicy.anchors[].monthday : objet de plus de 4 niveaux, taille sérialisée bornée ; subscription_contract_update_calculate.contract_update_input.billingPolicy.anchors[].weekday : objet de plus de 4 niveaux, taille sérialisée bornée ; subscription_contract_update_calculate.contract_update_input.billingPolicy.anchors[].yearday : objet de plus de 4 niveaux, taille sérialisée bornée ; subscription_contract_update_calculate.contract_update_input.deliveryMethod.fetchAvailableDeliveryOptions.address.country : règle country_code_iso2 déduite du nom ; subscription_contract_update_calculate.contract_update_input.deliveryMethod.fetchAvailableDeliveryOptions.address.phone : règle phone déduite du nom ; subscription_contract_update_calculate.contract_update_input.deliveryMethod.localDelivery.address.country : règle country_code_iso2 déduite du nom ; subscription_contract_update_calculate.contract_update_input.deliveryMethod.localDelivery.address.phone : règle phone déduite du nom ; subscription_contract_update_calculate.contract_update_input.deliveryMethod.localDelivery.phone : règle phone déduite du nom ; subscription_contract_update_calculate.contract_update_input.deliveryMethod.shipping.address.country : règle country_code_iso2 déduite du nom ; subscription_contract_update_calculate.contract_update_input.deliveryMethod.shipping.address.phone : règle phone déduite du nom ; subscription_contract_update_calculate.contract_update_input.deliveryPolicy.anchors[].monthday : objet de plus de 4 niveaux, taille sérialisée bornée ; subscription_contract_update_calculate.contract_update_input.deliveryPolicy.anchors[].weekday : objet de plus de 4 niveaux, taille sérialisée bornée ; subscription_contract_update_calculate.contract_update_input.deliveryPolicy.anchors[].yearday : objet de plus de 4 niveaux, taille sérialisée bornée ; subscription_contract_update_calculate.contract_update_input.lines[].customLine.appManagedPricingPolicy : objet de plus de 4 niveaux, taille sérialisée bornée ; subscription_contract_update_calculate.contract_update_input.lines[].customLine.customAttributes[] : objet de plus de 4 niveaux, taille sérialisée bornée ; subscription_contract_update_calculate.contract_update_input.lines[].customLine.discounts[] : objet de plus de 4 niveaux, taille sérialisée bornée ; subscription_contract_update_calculate.contract_update_input.lines[].customLine.price : objet de plus de 4 niveaux, taille sérialisée bornée ; subscription_contract_update_calculate.contract_update_input.lines[].customLine.weight : objet de plus de 4 niveaux, taille sérialisée bornée ; subscription_contract_update_calculate.contract_update_input.lines[].productVariantLine.appManagedPricingPolicy : objet de plus de 4 niveaux, taille sérialisée bornée ; subscription_contract_update_calculate.contract_update_input.lines[].productVariantLine.customAttributes[] : objet de plus de 4 niveaux, taille sérialisée bornée ; subscription_contract_update_calculate.contract_update_input.lines[].productVariantLine.discounts[] : objet de plus de 4 niveaux, taille sérialisée bornée ; subscription_contract_update_calculate.contract_update_input.lines[].productVariantLine.priceOverride : objet de plus de 4 niveaux, taille sérialisée bornée ; subscription_contract_update_calculate.contract_update_input.lines[].productVariantParentLine.components[] : objet de plus de 4 niveaux, taille sérialisée bornée ; subscription_contract_update_calculate.contract_update_input.lines[].productVariantParentLine.customAttributes[] : objet de plus de 4 niveaux, taille sérialisée bornée ; subscription_contract_update_calculate.contract_update_input.manualDiscounts[].deliveryDiscount.value : objet de plus de 4 niveaux, taille sérialisée bornée ; subscription_contract_update_calculate.contract_update_input.manualDiscounts[].orderDiscount.value : objet de plus de 4 niveaux, taille sérialisée bornée ; corrigé à la main au lot C9 a (paquet non régénérable à l'identique) : last et before des 102 connexions paginées par after non repris (contraires au curseur)
- [x] `license` : licence de la spécification : aucune licence déclarée pour le schéma (conditions d'utilisation des API de Shopify seulement) : non recopié dans le dépôt, lu pour les noms, arguments et types
- [x] `rate_limit` : débit déclaré : {"burst": 20, "per_second": 10} (documentation du service) et limites des réponses (4 Mio)
- [x] `secrets` : champs au nom secret acceptés avec leur raison ([secrets.exceptions]) : apiKey, shop_pay_payment_request_receipt_*:token ; champs secrets retirés des réponses (output.redact) : /**/bulkOperation/partialDataUrl (4), /**/bulkOperation/url (4), /data/bulkOperations/nodes/*/partialDataUrl (1), /data/bulkOperations/nodes/*/url (1), cartToken (27), checkoutToken (27), giftCardCode (1) ; entrées au nom secret acceptées avec leur raison ([secrets.inputs]) : app_by_key_get:api_key, customer_payment_method_remote_create:remote_reference.braintreePaymentMethod.paymentMethodToken, designTokens, sessionToken, session_token, shop_pay_payment_request_receipt_get:token
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : analytics_annotation_delete, analytics_targets_delete, article_delete, blog_delete, carrier_service_delete, cart_transform_delete, cash_management_reason_code_delete, catalog_delete, channel_delete, collection_conditions_source_delete, collection_delete, comment_delete, companies_delete, company_address_delete, company_contact_delete, company_contact_remove_from_company, company_contacts_delete, company_delete, company_location_delete, company_location_remove_staff_members, company_locations_delete, customer_address_delete, customer_delete, customer_payment_method_create_from_duplication_data, customer_payment_method_credit_card_create, customer_payment_method_credit_card_update, customer_payment_method_paypal_billing_agreement_create, customer_payment_method_paypal_billing_agreement_update, customer_payment_method_remote_create, customer_payment_method_revoke, customer_payment_method_send_update_email, customer_remove_tax_exemptions, delegate_access_token_destroy, delivery_customization_delete, delivery_profile_remove, discount_automatic_bulk_delete, discount_automatic_delete, discount_bulk_tags_remove, discount_code_bulk_delete, discount_code_delete, discount_code_redeem_code_bulk_delete, draft_order_bulk_delete, draft_order_bulk_remove_tags, draft_order_delete, file_delete, fulfillment_constraint_rule_delete, fulfillment_service_delete, inventory_shipment_delete, inventory_shipment_remove_items, inventory_transfer_cancel, inventory_transfer_create, inventory_transfer_create_as_ready_to_ship, inventory_transfer_delete, inventory_transfer_duplicate, inventory_transfer_edit, inventory_transfer_mark_as_ready_to_ship, inventory_transfer_remove_items, inventory_transfer_set_items, location_delete, market_delete, market_localizations_remove, marketing_activities_delete_all_external, marketing_activity_delete_external, menu_delete, metafield_definition_delete, metafields_delete, metaobject_bulk_delete, metaobject_definition_delete, metaobject_delete, mobile_platform_application_delete, order_attribution_definition_delete, order_create_mandate_payment, order_create_manual_payment, order_customer_remove, order_delete, order_edit_remove_discount, order_edit_remove_shipping_line, page_delete, payment_customization_activation, payment_customization_create, payment_customization_delete, payment_customization_update, payment_instrument_send_add_email, payment_reminder_send, payment_schedule_capture, payment_terms_create, payment_terms_delete, payment_terms_update, point_of_sale_device_payment_session_adjust, point_of_sale_device_payment_session_close, point_of_sale_device_payment_session_count, point_of_sale_device_payment_session_open, price_list_delete, price_list_fixed_prices_delete, product_delete, product_feed_delete, product_options_delete, product_variants_bulk_delete, publication_delete, quantity_rules_delete, refund_create, remove_from_return, saved_search_delete, script_tag_delete, segment_delete, selling_plan_group_delete, selling_plan_group_remove_product_variants, selling_plan_group_remove_products, server_pixel_delete, shipping_package_delete, shopify_payments_payout_alternate_currency_create, storefront_access_token_delete, subscription_billing_cycle_bulk_charge, subscription_billing_cycle_charge, subscription_billing_cycle_edit_delete, subscription_billing_cycle_edits_delete, tags_remove, theme_delete, theme_files_delete, translations_remove, url_redirect_bulk_delete_all, url_redirect_bulk_delete_by_ids, url_redirect_bulk_delete_by_saved_search, url_redirect_bulk_delete_by_search, url_redirect_delete, validation_delete, web_pixel_delete, web_presence_delete, webhook_subscription_delete
