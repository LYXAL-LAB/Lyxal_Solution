# Couverture du connecteur `brevo`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : Brevo API, version `3.0.0` (OpenAPI 3.0.1)
* Empreinte de la spécification : `sha256:6b50b42102a900473776e316560c6d4ece8dd9d038437efd4cee1c7044db3195`
* Source : https://api.brevo.com/v3/swagger_definition_v3.yml (téléchargée le 2026-12-06, convertie en JSON, exemple de clé remplacé)
* Licence de la spécification : MIT (info.license de la description) ; recopiée dans specs/brevo/ en JSON, exemples de clé d'API xkeysib-… (deux occurrences) et de clé de suivi marketingAutomation.key (deux occurrences) remplacés par « jeton-exemple »
* Version du connecteur : `0.1.1`
* Opérations : 306 générées, 9 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `account` | `account_get` | `GET /account` | read | — | json_pointer |
| `account` | `organization_activity_list` | `GET /organization/activities` | read | offset_limit | json_pointer |
| `automation` | `automation_catalog_list` | `GET /automation/catalog` | read | — | json_pointer |
| `automation` | `automation_catalog_schema_get` | `GET /automation/catalog/{type}/schema` | read | — | json_pointer |
| `automation` | `automation_workflow_create` | `POST /automation/workflows` | write | — | json_pointer |
| `automation` | `automation_workflow_get` | `GET /automation/workflows/{workflowId}` | read | — | json_pointer |
| `automation` | `automation_workflow_list` | `GET /automation/workflows` | read | offset_limit | json_pointer |
| `automation` | `automation_workflow_metrics_get` | `GET /automation/workflows/{workflowId}/metrics` | read | — | json_pointer |
| `automation` | `automation_workflow_status_update` | `PUT /automation/workflows/{workflowId}/status` | write | — | json_pointer |
| `automation` | `automation_workflow_update` | `PUT /automation/workflows/{workflowId}` | write | — | json_pointer |
| `automation` | `automation_workflow_validate` | `POST /automation/workflows/validate` | read | — | json_pointer |
| `branding` | `branding_account_website_update` | `PUT /branding/account/website` | write | — | json_pointer |
| `branding` | `branding_brand_get` | `GET /branding/brand` | read | — | json_pointer |
| `branding` | `branding_brand_suggest` | `POST /branding/brand-fetch` | write | — | json_pointer |
| `branding` | `branding_brand_update` | `POST /branding/brand` | write | — | json_pointer |
| `branding` | `branding_social_icon_list` | `GET /branding/social-icons` | read | — | json_pointer |
| `branding` | `branding_social_icon_upsert` | `POST /branding/social-icons` | write | — | json_pointer |
| `companies` | `company_create` | `POST /companies` | write | — | json_pointer |
| `companies` | `company_delete` | `DELETE /companies/{id}` | write | — | json_pointer |
| `companies` | `company_get` | `GET /companies/{id}` | read | — | json_pointer |
| `companies` | `company_link_unlink` | `PATCH /companies/link-unlink/{id}` | write | — | json_pointer |
| `companies` | `company_list` | `GET /companies` | read | page_number | json_pointer |
| `companies` | `company_update` | `PATCH /companies/{id}` | write | — | json_pointer |
| `companies` | `crm_attribute_create` | `POST /crm/attributes` | write | — | json_pointer |
| `companies` | `crm_attribute_delete` | `DELETE /crm/attributes/{id}` | write | — | json_pointer |
| `companies` | `crm_attribute_update` | `PATCH /crm/attributes/{id}` | write | — | json_pointer |
| `companies` | `crm_company_attribute_list` | `GET /crm/attributes/companies` | read | — | json_pointer |
| `consent_groups` | `contact_consent_group_create` | `POST /contacts/consent-groups` | write | — | json_pointer |
| `consent_groups` | `contact_consent_group_delete` | `DELETE /contacts/consent-groups/{id}` | write | — | json_pointer |
| `consent_groups` | `contact_consent_group_get` | `GET /contacts/consent-groups/{id}` | read | — | json_pointer |
| `consent_groups` | `contact_consent_group_list` | `GET /contacts/consent-groups` | read | offset_limit | json_pointer |
| `consent_groups` | `contact_consent_group_update` | `PUT /contacts/consent-groups/{id}` | write | — | json_pointer |
| `contacts` | `contact_attribute_create` | `POST /contacts/attributes/{attributeCategory}/{attributeName}` | write | — | json_pointer |
| `contacts` | `contact_attribute_delete` | `DELETE /contacts/attributes/{attributeCategory}/{attributeName}` | write | — | json_pointer |
| `contacts` | `contact_attribute_list` | `GET /contacts/attributes` | read | — | json_pointer |
| `contacts` | `contact_attribute_option_delete` | `DELETE /contacts/attributes/{attributeType}/{multipleChoiceAttribute}/{multipleChoiceAttributeOption}` | write | — | json_pointer |
| `contacts` | `contact_attribute_update` | `PUT /contacts/attributes/{attributeCategory}/{attributeName}` | write | — | json_pointer |
| `contacts` | `contact_batch_update` | `POST /contacts/batch` | write | — | json_pointer |
| `contacts` | `contact_campaign_stats_get` | `GET /contacts/{identifier}/campaignStats` | read | — | json_pointer |
| `contacts` | `contact_create` | `POST /contacts` | write | — | json_pointer |
| `contacts` | `contact_delete` | `DELETE /contacts/{identifier}` | write | — | json_pointer |
| `contacts` | `contact_double_optin_create` | `POST /contacts/doubleOptinConfirmation` | write | — | json_pointer |
| `contacts` | `contact_export` | `POST /contacts/export` | write | — | json_pointer |
| `contacts` | `contact_folder_create` | `POST /contacts/folders` | write | — | json_pointer |
| `contacts` | `contact_folder_delete` | `DELETE /contacts/folders/{folderId}` | write | — | json_pointer |
| `contacts` | `contact_folder_get` | `GET /contacts/folders/{folderId}` | read | — | json_pointer |
| `contacts` | `contact_folder_list` | `GET /contacts/folders` | read | offset_limit | json_pointer |
| `contacts` | `contact_folder_lists_list` | `GET /contacts/folders/{folderId}/lists` | read | offset_limit | json_pointer |
| `contacts` | `contact_folder_update` | `PUT /contacts/folders/{folderId}` | write | — | json_pointer |
| `contacts` | `contact_get` | `GET /contacts/{identifier}` | read | — | json_pointer |
| `contacts` | `contact_import` | `POST /contacts/import` | write | — | json_pointer |
| `contacts` | `contact_list` | `GET /contacts` | read | offset_limit | json_pointer |
| `contacts` | `contact_list_contacts_add` | `POST /contacts/lists/{listId}/contacts/add` | write | — | json_pointer |
| `contacts` | `contact_list_contacts_list` | `GET /contacts/lists/{listId}/contacts` | read | offset_limit | json_pointer |
| `contacts` | `contact_list_contacts_remove` | `POST /contacts/lists/{listId}/contacts/remove` | write | — | json_pointer |
| `contacts` | `contact_list_create` | `POST /contacts/lists` | write | — | json_pointer |
| `contacts` | `contact_list_delete` | `DELETE /contacts/lists/{listId}` | write | — | json_pointer |
| `contacts` | `contact_list_get` | `GET /contacts/lists/{listId}` | read | — | json_pointer |
| `contacts` | `contact_list_list` | `GET /contacts/lists` | read | offset_limit | json_pointer |
| `contacts` | `contact_list_update` | `PUT /contacts/lists/{listId}` | write | — | json_pointer |
| `contacts` | `contact_segment_list` | `GET /contacts/segments` | read | offset_limit | json_pointer |
| `contacts` | `contact_update` | `PUT /contacts/{identifier}` | write | — | json_pointer |
| `conversations` | `conversation_agent_online_ping` | `POST /conversations/agentOnlinePing` | write | — | json_pointer |
| `conversations` | `conversation_message_create` | `POST /conversations/messages` | write | — | json_pointer |
| `conversations` | `conversation_message_delete` | `DELETE /conversations/messages/{id}` | write | — | json_pointer |
| `conversations` | `conversation_message_get` | `GET /conversations/messages/{id}` | read | — | json_pointer |
| `conversations` | `conversation_message_update` | `PUT /conversations/messages/{id}` | write | — | json_pointer |
| `conversations` | `conversation_pushed_message_create` | `POST /conversations/pushedMessages` | write | — | json_pointer |
| `conversations` | `conversation_pushed_message_delete` | `DELETE /conversations/pushedMessages/{id}` | write | — | json_pointer |
| `conversations` | `conversation_pushed_message_get` | `GET /conversations/pushedMessages/{id}` | read | — | json_pointer |
| `conversations` | `conversation_pushed_message_update` | `PUT /conversations/pushedMessages/{id}` | write | — | json_pointer |
| `coupons` | `coupon_collection_create` | `POST /couponCollections` | write | — | json_pointer |
| `coupons` | `coupon_collection_get` | `GET /couponCollections/{id}` | read | — | json_pointer |
| `coupons` | `coupon_collection_list` | `GET /couponCollections` | read | offset_limit | json_pointer |
| `coupons` | `coupon_collection_update` | `PATCH /couponCollections/{id}` | write | — | json_pointer |
| `coupons` | `coupon_create` | `POST /coupons` | write | — | json_pointer |
| `custom_objects` | `object_associated_record_list` | `GET /objects/{object_type}/associated-records` | read | — | json_pointer |
| `custom_objects` | `object_record_batch_delete` | `POST /objects/{object_type}/batch/delete` | write | — | json_pointer |
| `custom_objects` | `object_record_batch_upsert` | `POST /objects/{object_type}/batch/upsert` | write | — | json_pointer |
| `custom_objects` | `object_record_list` | `GET /objects/{object_type}/records` | read | page_number | json_pointer |
| `deals` | `crm_deal_attribute_list` | `GET /crm/attributes/deals` | read | — | json_pointer |
| `deals` | `crm_deal_create` | `POST /crm/deals` | write | — | json_pointer |
| `deals` | `crm_deal_delete` | `DELETE /crm/deals/{id}` | write | — | json_pointer |
| `deals` | `crm_deal_get` | `GET /crm/deals/{id}` | read | — | json_pointer |
| `deals` | `crm_deal_link_unlink` | `PATCH /crm/deals/link-unlink/{id}` | write | — | json_pointer |
| `deals` | `crm_deal_list` | `GET /crm/deals` | read | offset_limit | json_pointer |
| `deals` | `crm_deal_update` | `PATCH /crm/deals/{id}` | write | — | json_pointer |
| `deals` | `crm_pipeline_get` | `GET /crm/pipeline/details/{pipelineID}` | read | — | json_pointer |
| `deals` | `crm_pipeline_list` | `GET /crm/pipeline/details/all` | read | — | json_pointer |
| `domains` | `sender_domain_authenticate` | `PUT /senders/domains/{domainName}/authenticate` | write | — | json_pointer |
| `domains` | `sender_domain_create` | `POST /senders/domains` | write | — | json_pointer |
| `domains` | `sender_domain_delete` | `DELETE /senders/domains/{domainName}` | write | — | json_pointer |
| `domains` | `sender_domain_get` | `GET /senders/domains/{domainName}` | read | — | json_pointer |
| `domains` | `sender_domain_list` | `GET /senders/domains` | read | — | json_pointer |
| `ecommerce` | `category_batch_create` | `POST /categories/batch` | write | — | json_pointer |
| `ecommerce` | `category_get` | `GET /categories/{id}` | read | — | json_pointer |
| `ecommerce` | `category_list` | `GET /categories` | read | offset_limit | json_pointer |
| `ecommerce` | `category_upsert` | `POST /categories` | write | — | json_pointer |
| `ecommerce` | `ecommerce_activate` | `POST /ecommerce/activate` | write | — | json_pointer |
| `ecommerce` | `ecommerce_attribution_metric_get` | `GET /ecommerce/attribution/metrics/{conversionSource}/{conversionSourceId}` | read | — | json_pointer |
| `ecommerce` | `ecommerce_attribution_metric_list` | `GET /ecommerce/attribution/metrics` | read | — | json_pointer |
| `ecommerce` | `ecommerce_attribution_product_get` | `GET /ecommerce/attribution/products/{conversionSource}/{conversionSourceId}` | read | — | json_pointer |
| `ecommerce` | `ecommerce_display_currency_get` | `GET /ecommerce/config/displayCurrency` | read | — | json_pointer |
| `ecommerce` | `ecommerce_display_currency_set` | `POST /ecommerce/config/displayCurrency` | write | — | json_pointer |
| `ecommerce` | `order_batch_upsert` | `POST /orders/status/batch` | write | — | json_pointer |
| `ecommerce` | `order_list` | `GET /orders` | read | offset_limit | json_pointer |
| `ecommerce` | `order_upsert` | `POST /orders/status` | write | — | json_pointer |
| `ecommerce` | `product_alert_create` | `POST /products/{id}/alerts/{type}` | write | — | json_pointer |
| `ecommerce` | `product_batch_create` | `POST /products/batch` | write | — | json_pointer |
| `ecommerce` | `product_get` | `GET /products/{id}` | read | — | json_pointer |
| `ecommerce` | `product_list` | `GET /products` | read | offset_limit | json_pointer |
| `ecommerce` | `product_upsert` | `POST /products` | write | — | json_pointer |
| `email_campaigns` | `email_campaign_ab_test_campaign_result_get` | `GET /emailCampaigns/{campaignId}/abTestCampaignResult` | read | — | json_pointer |
| `email_campaigns` | `email_campaign_create` | `POST /emailCampaigns` | write | — | json_pointer |
| `email_campaigns` | `email_campaign_delete` | `DELETE /emailCampaigns/{campaignId}` | write | — | json_pointer |
| `email_campaigns` | `email_campaign_export_recipients` | `POST /emailCampaigns/{campaignId}/exportRecipients` | write | — | json_pointer |
| `email_campaigns` | `email_campaign_get` | `GET /emailCampaigns/{campaignId}` | read | — | json_pointer |
| `email_campaigns` | `email_campaign_image_create` | `POST /emailCampaigns/images` | write | — | json_pointer |
| `email_campaigns` | `email_campaign_list` | `GET /emailCampaigns` | read | offset_limit | json_pointer |
| `email_campaigns` | `email_campaign_send_now` | `POST /emailCampaigns/{campaignId}/sendNow` | write | — | json_pointer |
| `email_campaigns` | `email_campaign_send_report` | `POST /emailCampaigns/{campaignId}/sendReport` | write | — | json_pointer |
| `email_campaigns` | `email_campaign_send_test` | `POST /emailCampaigns/{campaignId}/sendTest` | write | — | json_pointer |
| `email_campaigns` | `email_campaign_shared_url_get` | `GET /emailCampaigns/{campaignId}/sharedUrl` | read | — | json_pointer |
| `email_campaigns` | `email_campaign_status_update` | `PUT /emailCampaigns/{campaignId}/status` | write | — | json_pointer |
| `email_campaigns` | `email_campaign_update` | `PUT /emailCampaigns/{campaignId}` | write | — | json_pointer |
| `email_editor` | `smtp_template_convert_html` | `POST /smtp/template/convert-html` | write | — | json_pointer |
| `email_editor` | `smtp_template_user_template_create` | `POST /smtp/template/user-templates` | write | — | json_pointer |
| `email_editor` | `smtp_template_user_template_update` | `PUT /smtp/template/user-templates/{templateId}` | write | — | json_pointer |
| `events` | `event_batch_create` | `POST /events/batch` | write | — | json_pointer |
| `events` | `event_create` | `POST /events` | write | — | json_pointer |
| `events` | `event_list` | `GET /events` | read | offset_limit | json_pointer |
| `external_feeds` | `feed_create` | `POST /feeds` | write | — | json_pointer |
| `external_feeds` | `feed_delete` | `DELETE /feeds/{uuid}` | write | — | json_pointer |
| `external_feeds` | `feed_get` | `GET /feeds/{uuid}` | read | — | json_pointer |
| `external_feeds` | `feed_list` | `GET /feeds` | read | offset_limit | json_pointer |
| `external_feeds` | `feed_update` | `PUT /feeds/{uuid}` | write | — | json_pointer |
| `files` | `crm_file_delete` | `DELETE /crm/files/{id}` | write | — | json_pointer |
| `files` | `crm_file_download` | `GET /crm/files/{id}` | read | — | json_pointer |
| `files` | `crm_file_get` | `GET /crm/files/{id}/data` | read | — | json_pointer |
| `files` | `crm_file_list` | `GET /crm/files` | read | offset_limit | json_pointer |
| `inbound_parsing` | `inbound_attachment_download` | `GET /inbound/attachments/{downloadToken}` | read | — | json_pointer |
| `inbound_parsing` | `inbound_event_get` | `GET /inbound/events/{uuid}` | read | — | json_pointer |
| `inbound_parsing` | `inbound_event_list` | `GET /inbound/events` | read | offset_limit | json_pointer |
| `loyalty_balance` | `loyalty_active_balance_get` | `GET /loyalty/balance/programs/{pid}/active-balance` | read | offset_limit | json_pointer |
| `loyalty_balance` | `loyalty_balance_definition_create` | `POST /loyalty/balance/programs/{pid}/balance-definitions` | write | — | json_pointer |
| `loyalty_balance` | `loyalty_balance_definition_delete` | `DELETE /loyalty/balance/programs/{pid}/balance-definitions/{bdid}` | write | — | json_pointer |
| `loyalty_balance` | `loyalty_balance_definition_get` | `GET /loyalty/balance/programs/{pid}/balance-definitions/{bdid}` | read | — | json_pointer |
| `loyalty_balance` | `loyalty_balance_definition_list` | `GET /loyalty/balance/programs/{pid}/balance-definitions` | read | offset_limit | json_pointer |
| `loyalty_balance` | `loyalty_balance_definition_update` | `PUT /loyalty/balance/programs/{pid}/balance-definitions/{bdid}` | write | — | json_pointer |
| `loyalty_balance` | `loyalty_balance_limit_create` | `POST /loyalty/balance/programs/{pid}/balance-definitions/{bdid}/limits` | write | — | json_pointer |
| `loyalty_balance` | `loyalty_balance_limit_delete` | `DELETE /loyalty/balance/programs/{pid}/balance-definitions/{bdid}/limits/{blid}` | write | — | json_pointer |
| `loyalty_balance` | `loyalty_balance_limit_get` | `GET /loyalty/balance/programs/{pid}/balance-definitions/{bdid}/limits/{blid}` | read | — | json_pointer |
| `loyalty_balance` | `loyalty_balance_limit_update` | `PUT /loyalty/balance/programs/{pid}/balance-definitions/{bdid}/limits/{blid}` | write | — | json_pointer |
| `loyalty_balance` | `loyalty_balance_order_create` | `POST /loyalty/balance/programs/{pid}/create-order` | write | — | json_pointer |
| `loyalty_balance` | `loyalty_contact_balance_list` | `GET /loyalty/balance/programs/{pid}/contact-balances` | read | offset_limit | json_pointer |
| `loyalty_balance` | `loyalty_subscription_balance_create` | `POST /loyalty/balance/programs/{pid}/subscriptions/{cid}/balances` | write | — | json_pointer |
| `loyalty_balance` | `loyalty_subscription_balance_list` | `GET /loyalty/balance/programs/{pid}/subscriptions/{cid}/balances` | read | — | json_pointer |
| `loyalty_balance` | `loyalty_transaction_cancel` | `POST /loyalty/balance/programs/{pid}/transactions/{tid}/cancel` | write | — | json_pointer |
| `loyalty_balance` | `loyalty_transaction_complete` | `POST /loyalty/balance/programs/{pid}/transactions/{tid}/complete` | write | — | json_pointer |
| `loyalty_balance` | `loyalty_transaction_create` | `POST /loyalty/balance/programs/{pid}/transactions` | write | — | json_pointer |
| `loyalty_balance` | `loyalty_transaction_history_list` | `GET /loyalty/balance/programs/{pid}/transaction-history` | read | offset_limit | json_pointer |
| `loyalty_programs` | `loyalty_program_create` | `POST /loyalty/config/programs` | write | — | json_pointer |
| `loyalty_programs` | `loyalty_program_delete` | `DELETE /loyalty/config/programs/{pid}` | write | — | json_pointer |
| `loyalty_programs` | `loyalty_program_get` | `GET /loyalty/config/programs/{pid}` | read | — | json_pointer |
| `loyalty_programs` | `loyalty_program_list` | `GET /loyalty/config/programs` | read | offset_limit | json_pointer |
| `loyalty_programs` | `loyalty_program_patch` | `PATCH /loyalty/config/programs/{pid}` | write | — | json_pointer |
| `loyalty_programs` | `loyalty_program_publish` | `POST /loyalty/config/programs/{pid}/publish` | write | — | json_pointer |
| `loyalty_programs` | `loyalty_program_subscription_create` | `POST /loyalty/config/programs/{pid}/subscriptions` | write | — | json_pointer |
| `loyalty_programs` | `loyalty_program_subscription_data_get` | `GET /loyalty/config/programs/{pid}/account-info` | read | — | json_pointer |
| `loyalty_programs` | `loyalty_program_subscription_delete` | `DELETE /loyalty/config/programs/{pid}/contact/{cid}` | write | — | json_pointer |
| `loyalty_programs` | `loyalty_program_subscription_member_create` | `POST /loyalty/config/programs/{pid}/subscription-members` | write | — | json_pointer |
| `loyalty_programs` | `loyalty_program_subscription_member_delete` | `DELETE /loyalty/config/programs/{pid}/subscription-members` | write | — | json_pointer |
| `loyalty_programs` | `loyalty_program_update` | `PUT /loyalty/config/programs/{pid}` | write | — | json_pointer |
| `loyalty_rewards` | `loyalty_code_pool_count_get` | `GET /loyalty/offer/programs/{pid}/code-pools/{cpid}/codes-count` | read | — | json_pointer |
| `loyalty_rewards` | `loyalty_redeem_complete` | `POST /loyalty/offer/programs/{pid}/rewards/redeem/{tid}/complete` | write | — | json_pointer |
| `loyalty_rewards` | `loyalty_redeem_create` | `POST /loyalty/offer/programs/{pid}/rewards/redeem` | write | — | json_pointer |
| `loyalty_rewards` | `loyalty_reward_create` | `POST /loyalty/offer/programs/{pid}/offers` | write | — | json_pointer |
| `loyalty_rewards` | `loyalty_reward_get` | `GET /loyalty/offer/programs/{pid}/rewards/{rid}` | read | — | json_pointer |
| `loyalty_rewards` | `loyalty_reward_list` | `GET /loyalty/offer/programs/{pid}/offers` | read | offset_limit | json_pointer |
| `loyalty_rewards` | `loyalty_reward_validate` | `POST /loyalty/offer/programs/{pid}/rewards/validate` | write | — | json_pointer |
| `loyalty_rewards` | `loyalty_voucher_create` | `POST /loyalty/offer/programs/{pid}/rewards/attribute` | write | — | json_pointer |
| `loyalty_rewards` | `loyalty_voucher_list` | `GET /loyalty/offer/programs/{pid}/vouchers` | read | offset_limit | json_pointer |
| `loyalty_rewards` | `loyalty_voucher_revoke` | `DELETE /loyalty/offer/programs/{pid}/rewards/revoke` | write | — | json_pointer |
| `loyalty_tiers` | `loyalty_tier_assign` | `POST /loyalty/tier/programs/{pid}/contacts/{cid}/tiers/{tid}` | write | — | json_pointer |
| `loyalty_tiers` | `loyalty_tier_create` | `POST /loyalty/tier/programs/{pid}/tier-groups/{gid}/tiers` | write | — | json_pointer |
| `loyalty_tiers` | `loyalty_tier_delete` | `DELETE /loyalty/tier/programs/{pid}/tiers/{tid}` | write | — | json_pointer |
| `loyalty_tiers` | `loyalty_tier_group_create` | `POST /loyalty/tier/programs/{pid}/tier-groups` | write | — | json_pointer |
| `loyalty_tiers` | `loyalty_tier_group_delete` | `DELETE /loyalty/tier/programs/{pid}/tier-groups/{gid}` | write | — | json_pointer |
| `loyalty_tiers` | `loyalty_tier_group_get` | `GET /loyalty/tier/programs/{pid}/tier-groups/{gid}` | read | — | json_pointer |
| `loyalty_tiers` | `loyalty_tier_group_list` | `GET /loyalty/tier/programs/{pid}/tier-groups` | read | — | json_pointer |
| `loyalty_tiers` | `loyalty_tier_group_update` | `PUT /loyalty/tier/programs/{pid}/tier-groups/{gid}` | write | — | json_pointer |
| `loyalty_tiers` | `loyalty_tier_list` | `GET /loyalty/tier/programs/{pid}/tiers` | read | — | json_pointer |
| `loyalty_tiers` | `loyalty_tier_update` | `PUT /loyalty/tier/programs/{pid}/tiers/{tid}` | write | — | json_pointer |
| `master_account` | `corporate_group_create` | `POST /corporate/group` | write | — | json_pointer |
| `master_account` | `corporate_group_delete` | `DELETE /corporate/group/{id}` | write | — | json_pointer |
| `master_account` | `corporate_group_get` | `GET /corporate/group/{id}` | read | — | json_pointer |
| `master_account` | `corporate_group_list` | `GET /corporate/groups` | read | — | json_pointer |
| `master_account` | `corporate_group_sub_account_unlink` | `PUT /corporate/group/unlink/{groupId}/subAccounts` | write | — | json_pointer |
| `master_account` | `corporate_group_update` | `PUT /corporate/group/{id}` | write | — | json_pointer |
| `master_account` | `corporate_invited_user_list` | `GET /corporate/invited/users` | read | offset_limit | json_pointer |
| `master_account` | `corporate_ip_list` | `GET /corporate/ip` | read | — | json_pointer |
| `master_account` | `corporate_master_account_get` | `GET /corporate/masterAccount` | read | — | json_pointer |
| `master_account` | `corporate_sub_account_application_toggle_update` | `PUT /corporate/subAccount/{id}/applications/toggle` | write | — | json_pointer |
| `master_account` | `corporate_sub_account_create` | `POST /corporate/subAccount` | write | — | json_pointer |
| `master_account` | `corporate_sub_account_delete` | `DELETE /corporate/subAccount/{id}` | write | — | json_pointer |
| `master_account` | `corporate_sub_account_get` | `GET /corporate/subAccount/{id}` | read | — | json_pointer |
| `master_account` | `corporate_sub_account_ip_associate` | `POST /corporate/subAccount/ip/associate` | write | — | json_pointer |
| `master_account` | `corporate_sub_account_ip_dissociate` | `PUT /corporate/subAccount/ip/dissociate` | write | — | json_pointer |
| `master_account` | `corporate_sub_account_list` | `GET /corporate/subAccount` | read | offset_limit | json_pointer |
| `master_account` | `corporate_sub_account_plan_update` | `PUT /corporate/subAccount/{id}/plan` | write | — | json_pointer |
| `master_account` | `corporate_sub_accounts_plan_update` | `PUT /corporate/subAccounts/plan` | write | — | json_pointer |
| `master_account` | `corporate_user_invitation_send` | `POST /corporate/user/invitation/send` | write | — | json_pointer |
| `master_account` | `corporate_user_invitation_update` | `PUT /corporate/user/invitation/{action}/{email}` | write | — | json_pointer |
| `master_account` | `corporate_user_permission_get` | `GET /corporate/user/{email}/permissions` | read | — | json_pointer |
| `master_account` | `corporate_user_permission_update` | `PUT /corporate/user/{email}/permissions` | write | — | json_pointer |
| `master_account` | `corporate_user_revoke_delete` | `DELETE /corporate/user/revoke/{email}` | write | — | json_pointer |
| `notes` | `crm_note_create` | `POST /crm/notes` | write | — | json_pointer |
| `notes` | `crm_note_delete` | `DELETE /crm/notes/{id}` | write | — | json_pointer |
| `notes` | `crm_note_get` | `GET /crm/notes/{id}` | read | — | json_pointer |
| `notes` | `crm_note_list` | `GET /crm/notes` | read | offset_limit | json_pointer |
| `notes` | `crm_note_update` | `PATCH /crm/notes/{id}` | write | — | json_pointer |
| `payments` | `payment_request_create` | `POST /payments/requests` | write | — | json_pointer |
| `payments` | `payment_request_delete` | `DELETE /payments/requests/{id}` | write | — | json_pointer |
| `payments` | `payment_request_get` | `GET /payments/requests/{id}` | read | — | json_pointer |
| `processes` | `process_get` | `GET /processes/{processId}` | read | — | json_pointer |
| `processes` | `process_list` | `GET /processes` | read | offset_limit | json_pointer |
| `senders` | `sender_create` | `POST /senders` | write | — | json_pointer |
| `senders` | `sender_delete` | `DELETE /senders/{senderId}` | write | — | json_pointer |
| `senders` | `sender_ip_list` | `GET /senders/ips` | read | — | json_pointer |
| `senders` | `sender_ip_list_for_sender` | `GET /senders/{senderId}/ips` | read | — | json_pointer |
| `senders` | `sender_list` | `GET /senders` | read | — | json_pointer |
| `senders` | `sender_update` | `PUT /senders/{senderId}` | write | — | json_pointer |
| `sms_campaigns` | `sms_campaign_create` | `POST /smsCampaigns` | write | — | json_pointer |
| `sms_campaigns` | `sms_campaign_delete` | `DELETE /smsCampaigns/{campaignId}` | write | — | json_pointer |
| `sms_campaigns` | `sms_campaign_export_recipients` | `POST /smsCampaigns/{campaignId}/exportRecipients` | write | — | json_pointer |
| `sms_campaigns` | `sms_campaign_get` | `GET /smsCampaigns/{campaignId}` | read | — | json_pointer |
| `sms_campaigns` | `sms_campaign_list` | `GET /smsCampaigns` | read | offset_limit | json_pointer |
| `sms_campaigns` | `sms_campaign_send_now` | `POST /smsCampaigns/{campaignId}/sendNow` | write | — | json_pointer |
| `sms_campaigns` | `sms_campaign_send_report` | `POST /smsCampaigns/{campaignId}/sendReport` | write | — | json_pointer |
| `sms_campaigns` | `sms_campaign_send_test` | `POST /smsCampaigns/{campaignId}/sendTest` | write | — | json_pointer |
| `sms_campaigns` | `sms_campaign_status_update` | `PUT /smsCampaigns/{campaignId}/status` | write | — | json_pointer |
| `sms_campaigns` | `sms_campaign_update` | `PUT /smsCampaigns/{campaignId}` | write | — | json_pointer |
| `sms_templates` | `sms_template_list` | `GET /transactionalSMS/templates` | read | offset_limit | json_pointer |
| `tasks` | `crm_task_create` | `POST /crm/tasks` | write | — | json_pointer |
| `tasks` | `crm_task_delete` | `DELETE /crm/tasks/{id}` | write | — | json_pointer |
| `tasks` | `crm_task_get` | `GET /crm/tasks/{id}` | read | — | json_pointer |
| `tasks` | `crm_task_list` | `GET /crm/tasks` | read | offset_limit | json_pointer |
| `tasks` | `crm_task_type_list` | `GET /crm/tasktypes` | read | — | json_pointer |
| `tasks` | `crm_task_update` | `PATCH /crm/tasks/{id}` | write | — | json_pointer |
| `transactional_emails` | `smtp_blocked_contact_delete` | `DELETE /smtp/blockedContacts/{email}` | write | — | json_pointer |
| `transactional_emails` | `smtp_blocked_contact_list` | `GET /smtp/blockedContacts` | read | offset_limit | json_pointer |
| `transactional_emails` | `smtp_blocked_domain_create` | `POST /smtp/blockedDomains` | write | — | json_pointer |
| `transactional_emails` | `smtp_blocked_domain_delete` | `DELETE /smtp/blockedDomains/{domain}` | write | — | json_pointer |
| `transactional_emails` | `smtp_blocked_domain_list` | `GET /smtp/blockedDomains` | read | — | json_pointer |
| `transactional_emails` | `smtp_email_create` | `POST /smtp/email` | write | — | json_pointer |
| `transactional_emails` | `smtp_email_delete` | `DELETE /smtp/email/{identifier}` | write | — | json_pointer |
| `transactional_emails` | `smtp_email_get` | `GET /smtp/emails/{uuid}` | read | — | json_pointer |
| `transactional_emails` | `smtp_email_list` | `GET /smtp/emails` | read | offset_limit | json_pointer |
| `transactional_emails` | `smtp_email_status_get` | `GET /smtp/emailStatus/{identifier}` | read | offset_limit | json_pointer |
| `transactional_emails` | `smtp_hardbounce_delete` | `POST /smtp/deleteHardbounces` | write | — | json_pointer |
| `transactional_emails` | `smtp_log_delete` | `DELETE /smtp/log/{identifier}` | write | — | json_pointer |
| `transactional_emails` | `smtp_statistic_aggregated_report_get` | `GET /smtp/statistics/aggregatedReport` | read | — | json_pointer |
| `transactional_emails` | `smtp_statistic_event_list` | `GET /smtp/statistics/events` | read | offset_limit | json_pointer |
| `transactional_emails` | `smtp_statistic_report_list` | `GET /smtp/statistics/reports` | read | offset_limit | json_pointer |
| `transactional_emails` | `smtp_template_create` | `POST /smtp/templates` | write | — | json_pointer |
| `transactional_emails` | `smtp_template_delete` | `DELETE /smtp/templates/{templateId}` | write | — | json_pointer |
| `transactional_emails` | `smtp_template_get` | `GET /smtp/templates/{templateId}` | read | — | json_pointer |
| `transactional_emails` | `smtp_template_list` | `GET /smtp/templates` | read | offset_limit | json_pointer |
| `transactional_emails` | `smtp_template_preview` | `POST /smtp/template/preview` | read | — | json_pointer |
| `transactional_emails` | `smtp_template_send_test` | `POST /smtp/templates/{templateId}/sendTest` | write | — | json_pointer |
| `transactional_emails` | `smtp_template_update` | `PUT /smtp/templates/{templateId}` | write | — | json_pointer |
| `transactional_sms` | `transactional_sms_aggregated_report_get` | `GET /transactionalSMS/statistics/aggregatedReport` | read | — | json_pointer |
| `transactional_sms` | `transactional_sms_event_list` | `GET /transactionalSMS/statistics/events` | read | offset_limit | json_pointer |
| `transactional_sms` | `transactional_sms_report_list` | `GET /transactionalSMS/statistics/reports` | read | — | json_pointer |
| `transactional_sms` | `transactional_sms_send` | `POST /transactionalSMS/sms` | write | — | json_pointer |
| `transactional_sms` | `transactional_sms_send_async` | `POST /transactionalSMS/send` | write | — | json_pointer |
| `transactional_whatsapp` | `whatsapp_event_list` | `GET /whatsapp/statistics/events` | read | offset_limit | json_pointer |
| `transactional_whatsapp` | `whatsapp_message_send` | `POST /whatsapp/sendMessage` | write | — | json_pointer |
| `users` | `organization_invited_user_list` | `GET /organization/invited/users` | read | — | json_pointer |
| `users` | `organization_role_create` | `POST /organization/roles` | write | — | json_pointer |
| `users` | `organization_role_delete` | `DELETE /organization/roles/{roleId}` | write | — | json_pointer |
| `users` | `organization_role_get` | `GET /organization/roles/{roleId}` | read | — | json_pointer |
| `users` | `organization_role_list` | `GET /organization/roles` | read | page_number | json_pointer |
| `users` | `organization_role_update` | `PUT /organization/roles/{roleId}` | write | — | json_pointer |
| `users` | `organization_user_invitation_send` | `POST /organization/user/invitation/send` | write | — | json_pointer |
| `users` | `organization_user_invitation_update` | `PUT /organization/user/invitation/{action}/{email}` | write | — | json_pointer |
| `users` | `organization_user_permission_get` | `GET /organization/user/{email}/permissions` | read | — | json_pointer |
| `users` | `organization_user_permission_revoke` | `PUT /organization/user/invitation/revoke/{email}` | write | — | json_pointer |
| `users` | `organization_user_permission_update` | `POST /organization/user/update/permissions` | write | — | json_pointer |
| `wallet` | `wallet_pass_install_url_get` | `GET /wallet/passes/{passId}/installUrl/{contactId}` | read | — | json_pointer |
| `wallet` | `wallet_pass_redeem` | `POST /wallet/passes/{installationId}/redeem` | write | — | json_pointer |
| `webhooks` | `webhook_create` | `POST /webhooks` | write | — | json_pointer |
| `webhooks` | `webhook_delete` | `DELETE /webhooks/{webhookId}` | write | — | json_pointer |
| `webhooks` | `webhook_export` | `POST /webhooks/export` | write | — | json_pointer |
| `webhooks` | `webhook_get` | `GET /webhooks/{webhookId}` | read | — | json_pointer |
| `webhooks` | `webhook_list` | `GET /webhooks` | read | — | json_pointer |
| `webhooks` | `webhook_update` | `PUT /webhooks/{webhookId}` | write | — | json_pointer |
| `whatsapp_campaigns` | `whatsapp_campaign_config_get` | `GET /whatsappCampaigns/config` | read | — | json_pointer |
| `whatsapp_campaigns` | `whatsapp_campaign_create` | `POST /whatsappCampaigns` | write | — | json_pointer |
| `whatsapp_campaigns` | `whatsapp_campaign_delete` | `DELETE /whatsappCampaigns/{campaignId}` | write | — | json_pointer |
| `whatsapp_campaigns` | `whatsapp_campaign_get` | `GET /whatsappCampaigns/{campaignId}` | read | — | json_pointer |
| `whatsapp_campaigns` | `whatsapp_campaign_list` | `GET /whatsappCampaigns` | read | offset_limit | json_pointer |
| `whatsapp_campaigns` | `whatsapp_campaign_template_approval_send` | `POST /whatsappCampaigns/template/approval/{templateId}` | write | — | json_pointer |
| `whatsapp_campaigns` | `whatsapp_campaign_template_create` | `POST /whatsappCampaigns/template` | write | — | json_pointer |
| `whatsapp_campaigns` | `whatsapp_campaign_template_list` | `GET /whatsappCampaigns/template-list` | read | offset_limit | json_pointer |
| `whatsapp_campaigns` | `whatsapp_campaign_update` | `PUT /whatsappCampaigns/{campaignId}` | write | — | json_pointer |

Écrites à la main et gardées : `account_whoami`, `conversation_visitor_group_update`, `crm_file_upload`, `email_event_changes`.

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `GET /crm/pipeline/details` | dépréciée par la spécification | automatique |
| `POST /companies/import` | import des entreprises par fichier CSV en multipart/form-data : reporté (entreprises créées une à une par company_create) | réglages |
| `POST /corporate/ssoToken` | rend un jeton de connexion unique (SSO) à l'interface de Brevo : secret de session, jamais par la sortie d'une opération | réglages |
| `POST /corporate/subAccount/key` | rend une clé d'API de sous-compte en clair : un secret ne passe jamais par la sortie d'une opération (lyxal_secrets) | réglages |
| `POST /corporate/subAccount/ssoToken` | rend un jeton de connexion unique (SSO) à l'interface d'un sous-compte : secret de session, jamais par la sortie d'une opération | réglages |
| `POST /crm/deals/import` | import des affaires par fichier CSV en multipart/form-data : reporté (affaires créées une à une par crm_deal_create) | réglages |
| `POST /crm/files` | écrite à la main (crm_file_upload) : fichier envoyé en multipart/form-data par l'encodeur multipart_form_data (corps de 4 Mio au plus) | réglages |
| `PUT /conversations/visitorGroup` | écrite à la main (conversation_visitor_group_update) : groupId sans type dans la spécification (texte, ou null pour retirer le visiteur), refusé en texte par la règle générée d'une valeur sans type | réglages |
| `PUT /senders/{senderId}/validate` | demande un code à usage unique, preuve d'identité de la personne : à saisir chez le fournisseur, jamais par une opération | réglages |

## Écarts depuis la génération précédente

Version `0.1.1` (spécification `3.0.0`) : rupture (opération retirée ou entrée obligatoire ajoutée).
* Retirées : `sender_validate`
* Modifiées : `feed_create`, `feed_update`, `webhook_create`, `webhook_update`

## Points à relire

- [x] `auth` : moyens api_key_header : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai account_whoami ; « qui suis-je » account_whoami
- [x] `cases` : corporate_user_invitation_send : entrées du cas fixées par les réglages (privileges) ; event_batch_create : entrées du cas fixées par les réglages (events) ; event_create : entrées du cas fixées par les réglages (identifiers) ; organization_user_invitation_send : entrées du cas fixées par les réglages (privileges) ; organization_user_permission_update : entrées du cas fixées par les réglages (privileges)
- [x] `core` : règle manquante du Core (signalée au CTO, non ajoutée) : uuid en texte (la règle uuid du Core n'accepte qu'un UUID natif) : remplacé par regex
- [x] `effects` : POST /automation/workflows/validate : effet read imposé par les réglages ; POST /smtp/template/preview : effet read imposé par les réglages
- [x] `excluded` : exclusions automatiques à confirmer (ou opérations à écrire à la main) : GET /crm/pipeline/details
- [x] `i18n` : clés lyxal_i18n connect.brevo.name, connect.brevo.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : POST /feeds : propriétés du corps non reprises (réglages [inputs.body_omitted]) : authType, headers, password, token, username ; POST /webhooks : propriétés du corps non reprises (réglages [inputs.body_omitted]) : auth, headers ; PUT /feeds/{uuid} : propriétés du corps non reprises (réglages [inputs.body_omitted]) : authType, headers, password, token, username ; PUT /webhooks/{webhookId} : propriétés du corps non reprises (réglages [inputs.body_omitted]) : auth, headers ; automation_workflow_update.steps[].id : anyOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; automation_workflow_update.steps[].next : anyOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; automation_workflow_update.triggers[].id : anyOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; automation_workflow_validate.steps[].id : anyOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; automation_workflow_validate.steps[].next : anyOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; automation_workflow_validate.triggers[].id : anyOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; contact_campaign_stats_get.identifier : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; contact_delete.identifier : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; contact_get.identifier : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; contact_update.identifier : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; email_campaign_create.html_content : longueur admise 1000000 (réglages [inputs.text_lengths]) ; email_campaign_update.html_content : longueur admise 1000000 (réglages [inputs.text_lengths]) ; event_batch_create.events[].identifiers.phone_id : règle phone déduite du nom ; event_create.identifiers.phone_id : règle phone déduite du nom ; object_record_batch_delete.identifiers : oneOf : forme la plus large (taille sérialisée bornée) ; object_record_batch_upsert.records[].associations[].records[] : objet de plus de 4 niveaux, taille sérialisée bornée ; order_batch_upsert.orders[].billing.phone : règle phone déduite du nom ; order_batch_upsert.orders[].identifiers.phone_id : règle phone déduite du nom ; order_upsert.billing.phone : règle phone déduite du nom ; order_upsert.identifiers.phone_id : règle phone déduite du nom ; smtp_blocked_contact_list.senders : liste sans explode lue comme un texte à virgules ; smtp_email_create.html_content : longueur admise 1000000 (réglages [inputs.text_lengths]) ; smtp_email_create.message_versions[].htmlContent : longueur admise 1000000 (réglages [inputs.text_lengths]) ; smtp_email_create.message_versions[].textContent : longueur admise 200000 (réglages [inputs.text_lengths]) ; smtp_email_create.text_content : longueur admise 200000 (réglages [inputs.text_lengths]) ; smtp_template_convert_html.html : longueur admise 1000000 (réglages [inputs.text_lengths]) ; smtp_template_create.html_content : longueur admise 1000000 (réglages [inputs.text_lengths]) ; smtp_template_get.template_id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; smtp_template_update.html_content : longueur admise 1000000 (réglages [inputs.text_lengths]) ; smtp_template_update.template_id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; smtp_template_user_template_create.html : longueur admise 1000000 (réglages [inputs.text_lengths]) ; smtp_template_user_template_update.html : longueur admise 1000000 (réglages [inputs.text_lengths]) ; transactional_sms_event_list.phone_number : règle phone déduite du nom ; transactional_sms_send.tag : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; transactional_sms_send_async.tag : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée)
- [x] `license` : licence de la spécification : MIT (info.license de la description) ; recopiée dans specs/brevo/ en JSON, exemples de clé d'API xkeysib-… (deux occurrences) et de clé de suivi marketingAutomation.key (deux occurrences) remplacés par « jeton-exemple »
- [x] `output` : 10 succès dont la description ne dit pas le contenu, rendus tels quels sauf une page HTML (output.format any) : contact_attribute_create, contact_double_optin_create, conversation_agent_online_ping, corporate_sub_accounts_plan_update, ecommerce_activate, loyalty_program_publish, sender_domain_delete, smtp_blocked_domain_create, smtp_hardbounce_delete, whatsapp_campaign_template_approval_send ; automation_catalog_schema_get : réponse entière (additionalProperties, description, properties, title, type, x-kind à côté de required) ; automation_workflow_metrics_get : réponse entière (channels, conversions, date_range, id, name, status… à côté de steps) ; corporate_user_permission_get : réponse entière (email, feature_access, status à côté de groups) ; ecommerce_attribution_metric_list : réponse entière (totals à côté de results) ; inbound_attachment_download : réponse binaire, rendue { size, content_type, content_base64 } ; loyalty_subscription_balance_list : réponse entière (contactId, loyaltyProgramId à côté de balance) ; organization_user_permission_get : réponse entière (email, status à côté de privileges) ; smtp_template_preview : réponse entière (fromEmail, fromName, html, previewText, subject à côté de usedFeedNames)
- [x] `pagination` : 8 listes sans maximum connu de taille de page, terminées sur une page vide : company_list, corporate_invited_user_list, corporate_sub_account_list, crm_deal_list, crm_file_list, crm_note_list, crm_task_list, loyalty_program_list ; branding_social_icon_list : liste sans pagination reconnue (none) ; contact_attribute_list : liste sans pagination reconnue (none) ; loyalty_tier_group_list : liste sans pagination reconnue (none) ; loyalty_tier_list : liste sans pagination reconnue (none) ; object_associated_record_list : liste sans pagination reconnue (none) ; organization_invited_user_list : liste sans pagination reconnue (none) ; sender_domain_list : liste sans pagination reconnue (none) ; sender_ip_list : liste sans pagination reconnue (none) ; sender_ip_list_for_sender : liste sans pagination reconnue (none) ; sender_list : liste sans pagination reconnue (none) ; smtp_blocked_domain_list : liste sans pagination reconnue (none) ; transactional_sms_report_list : liste sans pagination reconnue (none) ; webhook_list : liste sans pagination reconnue (none)
- [x] `polling` : déclencheurs polling proposés (opération de liste à réponse propre { items, cursor }, CONNECTORS.md §15) : category_list (modifiedSince, createdSince); company_list (modifiedSince, createdSince); contact_list (modifiedSince, createdSince); contact_list_contacts_list (modifiedSince); crm_deal_list (modifiedSince, createdSince); order_list (modifiedSince, createdSince); product_list (modifiedSince, createdSince)
- [x] `rate_limit` : débit déclaré : {"burst": 20, "level": "connection", "per_second": 10} (documentation du service) et limites des réponses (4 Mio)
- [x] `secrets` : champs au nom secret acceptés avec leur raison ([secrets.exceptions]) : api_keys ; champs secrets retirés des réponses (output.redact) : /headers/*/value (1), /webhooks/*/headers/*/value (1), password (4), token (4) ; entrées au nom secret acceptées avec leur raison ([secrets.inputs]) : inbound_attachment_download:download_token
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : company_delete, contact_attribute_delete, contact_attribute_option_delete, contact_consent_group_delete, contact_delete, contact_folder_delete, contact_list_delete, conversation_message_delete, conversation_pushed_message_delete, corporate_group_delete, corporate_sub_account_delete, corporate_user_revoke_delete, crm_attribute_delete, crm_deal_delete, crm_file_delete, crm_note_delete, crm_task_delete, email_campaign_delete, feed_delete, loyalty_balance_definition_delete, loyalty_balance_limit_delete, loyalty_program_delete, loyalty_program_subscription_delete, loyalty_program_subscription_member_delete, loyalty_tier_delete, loyalty_tier_group_delete, loyalty_voucher_revoke, organization_role_delete, payment_request_create, payment_request_delete, sender_delete, sender_domain_delete, sms_campaign_delete, smtp_blocked_contact_delete, smtp_blocked_domain_delete, smtp_email_delete, smtp_log_delete, smtp_template_delete, webhook_delete, whatsapp_campaign_delete
