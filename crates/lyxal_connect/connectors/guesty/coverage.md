# Couverture du connecteur `guesty`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : GUESTY OPEN API, version `1` (OpenAPI 3.0.3)
* Empreinte de la spécification : `sha256:f3c47bd7ed9e01076528d29d9f0b20f34d184eb804b323201f2bdd98fed00559`
* Source : https://open-api-docs.guesty.com/reference (blocs OpenAPI de la référence, lus le 2026-12-30)
* Licence de la spécification : aucune : non recopiée dans le dépôt (empreinte dans coverage.md)
* Version du connecteur : `0.1.0`
* Opérations : 333 générées, 52 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `account` | `account_custom_field_create` | `POST /accounts/{id}/custom-fields` | write | — | json_pointer |
| `account` | `account_custom_field_delete` | `DELETE /accounts/{id}/custom-fields/{field_id}` | write | — | json_pointer |
| `account` | `account_custom_field_get` | `GET /accounts/{id}/custom-fields/{field_id}` | read | — | json_pointer |
| `account` | `account_custom_field_list` | `GET /accounts/{id}/custom-fields` | read | — | json_pointer |
| `account` | `account_custom_field_update` | `PUT /accounts/{id}/custom-fields` | write | — | json_pointer |
| `account` | `account_get` | `GET /accounts/me` | read | — | json_pointer |
| `account` | `integration_get` | `GET /integrations/{id}` | read | — | json_pointer |
| `account` | `integration_list` | `GET /integrations` | read | offset_limit | json_pointer |
| `account` | `listing_brand_get` | `GET /account-brands/properties/{propertyId}` | read | — | json_pointer |
| `account` | `role_list` | `GET /roles` | read | — | json_pointer |
| `account` | `user_create` | `POST /users` | write | — | json_pointer |
| `account` | `user_delete` | `DELETE /users/{id}` | write | — | json_pointer |
| `account` | `user_get` | `GET /users/{id}` | read | — | json_pointer |
| `account` | `user_list` | `GET /users` | read | offset_limit | json_pointer |
| `account` | `user_role_assign` | `POST /roles/assign` | write | — | json_pointer |
| `account` | `user_role_get` | `GET /roles/{id}` | read | — | json_pointer |
| `account` | `user_scope_assign` | `POST /user-scope/assign` | write | — | json_pointer |
| `account` | `user_scope_get` | `GET /user-scope/{id}` | read | — | json_pointer |
| `account` | `user_update` | `PUT /users/{id}` | write | — | json_pointer |
| `account` | `view_create` | `POST /views` | write | — | json_pointer |
| `account` | `view_delete` | `DELETE /views/{id}` | write | — | json_pointer |
| `account` | `view_get` | `GET /views/{id}` | read | — | json_pointer |
| `account` | `view_list` | `GET /views` | read | — | json_pointer |
| `account` | `view_update` | `PUT /views/{id}` | write | — | json_pointer |
| `accounting` | `accounting_category_list` | `GET /accounting-api/categories` | read | offset_limit | json_pointer |
| `accounting` | `accounting_expense_create` | `POST /business-models-api/transactions/expenses` | write | — | json_pointer |
| `accounting` | `accounting_listing_expense_create` | `POST /business-models-api/transactions/expenses-by-listing` | write | — | json_pointer |
| `accounting` | `business_model_assign` | `PUT /business-models-api/assignment/{businessModelId}` | write | — | json_pointer |
| `accounting` | `business_model_create` | `POST /business-models-api/v2/business-models` | write | — | json_pointer |
| `accounting` | `business_model_get` | `GET /business-models-api/v2/business-models/{businessModelId}` | read | — | json_pointer |
| `accounting` | `business_model_list` | `GET /business-models-api/v2/business-models` | read | cursor_param | json_pointer |
| `accounting` | `business_model_reservation_list` | `GET /business-models-api/v2/business-models/{businessModelId}/reservation-history` | read | cursor_param | json_pointer |
| `accounting` | `business_model_update` | `POST /business-models-api/v2/business-models/{businessModelId}` | write | — | json_pointer |
| `accounting` | `business_model_version_list` | `GET /business-models-api/v2/business-models/{businessModelId}/versions` | read | cursor_param | json_pointer |
| `accounting` | `business_pillar_get` | `GET /business-models-api/v2/pillars/{pillarId}` | read | — | json_pointer |
| `accounting` | `business_pillar_list` | `GET /business-models-api/v2/pillars` | read | — | json_pointer |
| `accounting` | `business_pillar_update` | `POST /business-models-api/v2/pillars/{pillarId}` | write | — | json_pointer |
| `accounting` | `disbursement_get` | `GET /accounting-api/disbursements/{disbursementId}` | read | — | json_pointer |
| `accounting` | `disbursement_list` | `GET /accounting-api/disbursements` | read | offset_limit | json_pointer |
| `accounting` | `expense_attachment_add` | `POST /expenses-api/expenses/{id}/attachments` | write | — | json_pointer |
| `accounting` | `expense_attachment_delete` | `DELETE /expenses-api/expenses/{id}/attachments/{attachmentId}` | write | — | json_pointer |
| `accounting` | `expense_cancel` | `POST /expenses-api/expenses/{id}/cancel` | write | — | json_pointer |
| `accounting` | `expense_create` | `POST /expenses-api/expenses` | write | — | json_pointer |
| `accounting` | `expense_get` | `GET /expenses-api/expenses/{id}` | read | — | json_pointer |
| `accounting` | `expense_list` | `GET /expenses-api/expenses` | read | offset_limit | json_pointer |
| `accounting` | `expense_rule_create` | `POST /expenses-api/expense-rules` | write | — | json_pointer |
| `accounting` | `expense_rule_get` | `GET /expenses-api/expense-rules/{id}` | read | — | json_pointer |
| `accounting` | `expense_rule_list` | `GET /expenses-api/expense-rules` | read | offset_limit | json_pointer |
| `accounting` | `journal_entry_list` | `GET /accounting-api/journal-entries` | read | offset_limit | json_pointer |
| `accounting` | `journal_entry_search` | `GET /accounting-api/journal-entries/all` | read | offset_limit | json_pointer |
| `accounting` | `light_business_model_list` | `GET /business-models-api/light-business-models` | read | offset_limit | json_pointer |
| `accounting` | `light_business_model_update` | `PATCH /business-models-api/light-business-models/{id}` | write | — | json_pointer |
| `accounting` | `listing_owner_charge_create` | `POST /business-models-api/transactions/owner-charges-by-listing` | write | — | json_pointer |
| `accounting` | `owner_charge_create` | `POST /business-models-api/transactions/owner-charges` | write | — | json_pointer |
| `accounting` | `owner_statement_list` | `GET /owner-statement-api/owner-statements` | read | offset_limit | json_pointer |
| `accounting` | `owner_working_capital_get` | `GET /accounting-api/owners/{ownerId}/working-capital` | read | — | json_pointer |
| `accounting` | `owner_working_capital_update` | `PUT /accounting-api/owners/{ownerId}/working-capital` | write | — | json_pointer |
| `accounting` | `reservation_balance_get` | `GET /accounting-api/reservations/{reservationId}/balance` | read | — | json_pointer |
| `accounting` | `reservation_business_model_get` | `GET /business-models-api/v2/reservations/{reservationId}` | read | — | json_pointer |
| `accounting` | `vendor_create` | `POST /vendors` | write | — | json_pointer |
| `accounting` | `vendor_get` | `GET /vendors/{id}` | read | — | json_pointer |
| `accounting` | `vendor_list` | `GET /vendors` | read | offset_limit | json_pointer |
| `accounting` | `vendor_update` | `PATCH /vendors/{id}` | write | — | json_pointer |
| `calendar` | `calendar_block_log_list` | `GET /api/block-logs` | read | — | json_pointer |
| `calendar` | `calendar_bulk_update` | `PUT /availability-pricing/api/calendar/listings` | write | — | json_pointer |
| `calendar` | `calendar_list` | `GET /availability-pricing/api/calendar/listings` | read | — | json_pointer |
| `calendar` | `imported_calendar_delete` | `DELETE /icalendar-api/imported-calendars/{importedCalendarId}` | write | — | json_pointer |
| `calendar` | `imported_calendar_get` | `GET /icalendar-api/imported-calendars/{importedCalendarId}` | read | — | json_pointer |
| `calendar` | `imported_calendar_list` | `GET /icalendar-api/imported-calendars` | read | — | json_pointer |
| `calendar` | `imported_calendar_pause` | `POST /icalendar-api/imported-calendars/{importedCalendarId}/pause` | write | — | json_pointer |
| `calendar` | `imported_calendar_resume` | `POST /icalendar-api/imported-calendars/{importedCalendarId}/resume` | write | — | json_pointer |
| `calendar` | `imported_calendar_update` | `PUT /icalendar-api/imported-calendars/{importedCalendarId}` | write | — | json_pointer |
| `calendar` | `listing_calendar_get` | `GET /availability-pricing/api/calendar/listings/{id}` | read | — | json_pointer |
| `calendar` | `listing_calendar_minified_get` | `GET /availability-pricing/api/calendar/listings/minified/{listingId}` | read | — | json_pointer |
| `calendar` | `listing_calendar_update` | `PUT /availability-pricing/api/calendar/listings/{id}` | write | — | json_pointer |
| `fees` | `account_channel_commission_list` | `GET /channel-commissions-v2/account` | read | — | json_pointer |
| `fees` | `account_channel_commission_update` | `PUT /channel-commissions-v2/account` | write | — | json_pointer |
| `fees` | `account_fee_create` | `POST /additional-fees/account` | write | — | json_pointer |
| `fees` | `account_fee_list` | `GET /additional-fees/account` | read | — | json_pointer |
| `fees` | `account_tax_list` | `GET /taxes/account` | read | — | json_pointer |
| `fees` | `basic_fee_delete` | `DELETE /basic-fees/listings/{listingId}` | write | — | json_pointer |
| `fees` | `basic_fee_get` | `GET /basic-fees/listings/{listingId}` | read | — | json_pointer |
| `fees` | `basic_fee_list` | `GET /basic-fees/listings` | read | — | json_pointer |
| `fees` | `basic_fee_update` | `PUT /basic-fees/listings/{listingId}` | write | — | json_pointer |
| `fees` | `channel_cleaning_fee_get` | `GET /basic-fees/listings/{listingId}/channels/{channel}` | read | — | json_pointer |
| `fees` | `channel_commission_create` | `POST /channel-commissions-v2` | write | — | json_pointer |
| `fees` | `channel_commission_delete` | `DELETE /channel-commissions-v2/{channelCommissionId}` | write | — | json_pointer |
| `fees` | `channel_commission_update` | `PATCH /channel-commissions-v2/{channelCommissionId}` | write | — | json_pointer |
| `fees` | `commission_level_setting_get` | `GET /channel-commissions-v2/unit-type/{unitTypeId}/level-configurations` | read | — | json_pointer |
| `fees` | `commission_level_setting_update` | `PUT /channel-commissions-v2/unit-type/{unitTypeId}/level-configurations` | write | — | json_pointer |
| `fees` | `fee_delete` | `DELETE /additional-fees/{additionalFeeId}` | write | — | json_pointer |
| `fees` | `fee_listing_assign` | `POST /additional-fees/{additionalFeeId}/listings/assign` | write | — | json_pointer |
| `fees` | `fee_listing_list` | `GET /additional-fees/{additionalFeeId}/listings` | read | — | json_pointer |
| `fees` | `fee_listing_unassign` | `POST /additional-fees/{additionalFeeId}/listings/unassign` | write | — | json_pointer |
| `fees` | `fee_update` | `PATCH /additional-fees/{additionalFeeId}` | write | — | json_pointer |
| `fees` | `inquiry_upsell_update` | `POST /additional-fees/inquiries/{inquiryId}/upsells` | write | — | json_pointer |
| `fees` | `listing_channel_commission_list` | `GET /channel-commissions-v2/unit-type/{unitTypeId}` | read | — | json_pointer |
| `fees` | `listing_channel_commission_update` | `PUT /channel-commissions-v2/unit-type/{unitTypeId}` | write | — | json_pointer |
| `fees` | `listing_effective_commission_list` | `GET /channel-commissions-v2/unit-type/{unitTypeId}/actual` | read | — | json_pointer |
| `fees` | `listing_effective_tax_list` | `GET /taxes/unit-type/{id}/actual` | read | — | json_pointer |
| `fees` | `listing_fee_create` | `POST /additional-fees/listing/{listingId}` | write | — | json_pointer |
| `fees` | `listing_fee_list` | `GET /additional-fees/listing/{listingId}` | read | — | json_pointer |
| `fees` | `listing_tax_list` | `GET /taxes/unit-type/{id}` | read | — | json_pointer |
| `fees` | `quote_fee_amount_get` | `POST /additional-fees/quotes/{quoteId}/amount` | read | — | json_pointer |
| `fees` | `reservation_channel_commission_update` | `PUT /channel-commissions-v2/reservations/{reservationId}` | write | — | json_pointer |
| `fees` | `tax_create` | `POST /taxes` | write | — | json_pointer |
| `fees` | `tax_delete` | `DELETE /taxes/{id}` | write | — | json_pointer |
| `fees` | `tax_level_setting_get` | `GET /taxes/level-configurations/unit-type/{id}` | read | — | json_pointer |
| `fees` | `tax_level_setting_update` | `PUT /taxes/level-configurations` | write | — | json_pointer |
| `fees` | `tax_update` | `PATCH /taxes/{id}` | write | — | json_pointer |
| `guests` | `contact_create` | `POST /contacts` | write | — | json_pointer |
| `guests` | `contact_delete` | `DELETE /contacts/{contactId}` | write | — | json_pointer |
| `guests` | `contact_get` | `GET /contacts/{contactId}` | read | — | json_pointer |
| `guests` | `contact_list` | `GET /contacts` | read | offset_limit | json_pointer |
| `guests` | `contact_update` | `PUT /contacts/{contactId}` | write | — | json_pointer |
| `guests` | `guest_app_form_get` | `GET /guest-app-api/guest-app-runtime/{reservationId}/module/{moduleType}/summary` | read | — | json_pointer |
| `guests` | `guest_create` | `POST /guests-crud` | write | — | json_pointer |
| `guests` | `guest_get` | `GET /guests-crud/{guestId}` | read | — | json_pointer |
| `guests` | `guest_list` | `GET /guests-crud` | read | — | json_pointer |
| `guests` | `guest_payment_method_list` | `GET /guests/{id}/payment-methods` | read | — | json_pointer |
| `guests` | `guest_update` | `PUT /guests-crud/{guestId}` | write | — | json_pointer |
| `inbox` | `conversation_get` | `GET /communication/conversations/{conversationId}` | read | — | json_pointer |
| `inbox` | `conversation_list` | `GET /communication/conversations` | read | — | json_pointer |
| `inbox` | `conversation_message_send` | `POST /communication/conversations/{conversationId}/send-message` | write | — | json_pointer |
| `inbox` | `conversation_post_create` | `POST /communication/conversations/{conversationId}/posts` | write | — | json_pointer |
| `inbox` | `conversation_post_list` | `GET /communication/conversations/{conversationId}/posts` | read | — | json_pointer |
| `inbox` | `listing_saved_reply_list` | `GET /saved-replies/listing/{listingId}` | read | offset_limit | json_pointer |
| `inbox` | `saved_reply_create` | `POST /saved-replies` | write | — | json_pointer |
| `inbox` | `saved_reply_delete` | `DELETE /saved-replies/{replyId}` | write | — | json_pointer |
| `inbox` | `saved_reply_get` | `GET /saved-replies/{replyId}` | read | — | json_pointer |
| `inbox` | `saved_reply_list` | `GET /saved-replies` | read | offset_limit | json_pointer |
| `inbox` | `saved_reply_update` | `PUT /saved-replies/{replyId}` | write | — | json_pointer |
| `listings` | `address_geocode` | `POST /address/geocode` | read | — | json_pointer |
| `listings` | `airbnb_listing_expectation_get` | `GET /airbnb-resource-service/listing-expectations/{id}` | read | — | json_pointer |
| `listings` | `airbnb_listing_expectation_update` | `PUT /airbnb-resource-service/listing-expectations/{id}` | write | — | json_pointer |
| `listings` | `amenity_group_list` | `GET /properties-api/amenities/groups` | read | — | json_pointer |
| `listings` | `bed_type_list` | `GET /properties/spaces/bed-types` | read | — | json_pointer |
| `listings` | `channel_marketing_field_list` | `GET /marketing/fields/{id}/channels/{channel}` | read | — | json_pointer |
| `listings` | `complex_address_update` | `PUT /address/{id}/update/complex` | write | — | json_pointer |
| `listings` | `complex_create` | `POST /properties-api/complexes` | write | — | json_pointer |
| `listings` | `complex_delete` | `DELETE /properties-api/complexes/{id}` | write | — | json_pointer |
| `listings` | `complex_get` | `GET /properties-api/complexes/{id}` | read | — | json_pointer |
| `listings` | `complex_list` | `GET /properties-api/complexes` | read | — | json_pointer |
| `listings` | `complex_listing_assign` | `PUT /properties-api/complexes/{id}/assign` | write | — | json_pointer |
| `listings` | `complex_listing_unassign` | `PUT /properties-api/complexes/{id}/unassign` | write | — | json_pointer |
| `listings` | `complex_space_list` | `GET /properties/spaces/complex/{complexId}` | read | — | json_pointer |
| `listings` | `complex_update` | `PUT /properties-api/complexes/{id}` | write | — | json_pointer |
| `listings` | `description_set_create` | `POST /marketing/description-sets` | write | — | json_pointer |
| `listings` | `description_set_delete` | `DELETE /marketing/description-sets/{id}` | write | — | json_pointer |
| `listings` | `description_set_field_list` | `GET /marketing/fields/{id}/description-sets/{descriptionSetId}` | read | — | json_pointer |
| `listings` | `description_set_list` | `GET /marketing/description-sets/{listingId}` | read | — | json_pointer |
| `listings` | `description_set_update` | `PUT /marketing/description-sets/{id}` | write | — | json_pointer |
| `listings` | `house_rule_bulk_update` | `POST /properties/house-rules` | write | — | json_pointer |
| `listings` | `house_rule_get` | `GET /properties/house-rules/unit-type/{unitTypeId}` | read | — | json_pointer |
| `listings` | `house_rule_list` | `GET /properties/house-rules` | read | — | json_pointer |
| `listings` | `house_rule_update` | `PUT /properties/house-rules/unit-type/{unitTypeId}` | write | — | json_pointer |
| `listings` | `listing_address_get` | `GET /address/{id}` | read | — | json_pointer |
| `listings` | `listing_address_update` | `PUT /address/{id}/update` | write | — | json_pointer |
| `listings` | `listing_amenity_get` | `GET /properties-api/amenities/{propertyId}` | read | — | json_pointer |
| `listings` | `listing_amenity_update` | `PUT /properties-api/amenities/{propertyId}` | write | — | json_pointer |
| `listings` | `listing_availability_setting_update` | `PUT /listings/{id}/availability-settings` | write | — | json_pointer |
| `listings` | `listing_city_list` | `GET /listings/cities` | read | — | json_pointer |
| `listings` | `listing_create` | `POST /listings` | write | — | json_pointer |
| `listings` | `listing_custom_field_delete` | `DELETE /properties-api/custom-fields/{propertyId}/{fieldId}` | write | — | json_pointer |
| `listings` | `listing_custom_field_get` | `GET /properties-api/custom-fields/{propertyId}/{fieldId}` | read | — | json_pointer |
| `listings` | `listing_custom_field_list` | `GET /properties-api/custom-fields/{propertyId}` | read | — | json_pointer |
| `listings` | `listing_custom_field_update` | `PUT /properties-api/custom-fields/{propertyId}` | write | — | json_pointer |
| `listings` | `listing_delete` | `DELETE /listings/{id}` | write | — | json_pointer |
| `listings` | `listing_financial_get` | `GET /financials/listing/{id}` | read | — | json_pointer |
| `listings` | `listing_financial_update` | `PUT /financials/listing/{id}` | write | — | json_pointer |
| `listings` | `listing_get` | `GET /listings/{id}` | read | — | json_pointer |
| `listings` | `listing_group_create` | `POST /properties-api/groups/group` | write | — | json_pointer |
| `listings` | `listing_group_delete` | `DELETE /properties-api/groups/group/{id}` | write | — | json_pointer |
| `listings` | `listing_group_get` | `GET /properties-api/groups/group/{id}` | read | — | json_pointer |
| `listings` | `listing_group_list` | `GET /properties-api/groups/group` | read | offset_limit | json_pointer |
| `listings` | `listing_group_update` | `PATCH /properties-api/groups/group/{id}` | write | — | json_pointer |
| `listings` | `listing_language_list` | `GET /marketing/languages/{id}` | read | — | json_pointer |
| `listings` | `listing_language_update` | `PUT /marketing/languages/{id}` | write | — | json_pointer |
| `listings` | `listing_link_create` | `POST /properties-api/listing-settings/external-links/{propertyId}` | write | — | json_pointer |
| `listings` | `listing_link_delete` | `DELETE /properties-api/listing-settings/external-links/{propertyId}/{linkId}` | write | — | json_pointer |
| `listings` | `listing_link_list` | `GET /properties-api/listing-settings/external-links/{propertyId}` | read | — | json_pointer |
| `listings` | `listing_link_reorder` | `PUT /properties-api/listing-settings/external-links/{propertyId}/order` | write | — | json_pointer |
| `listings` | `listing_link_update` | `PUT /properties-api/listing-settings/external-links/{propertyId}/{linkId}` | write | — | json_pointer |
| `listings` | `listing_list` | `GET /listings` | read | offset_limit | json_pointer |
| `listings` | `listing_log_list` | `GET /property-logs/{id}` | read | offset_limit | json_pointer |
| `listings` | `listing_photo_add` | `POST /properties-api/property-photos/property-photos/{propertyId}` | write | — | json_pointer |
| `listings` | `listing_photo_delete` | `DELETE /properties-api/property-photos/property-photos/{propertyId}/{photoId}` | write | — | json_pointer |
| `listings` | `listing_photo_list` | `GET /properties-api/property-photos/property-photos/{propertyId}` | read | — | json_pointer |
| `listings` | `listing_photo_reorder` | `POST /properties-api/property-photos/property-photos/{propertyId}/order` | write | — | json_pointer |
| `listings` | `listing_photo_update` | `POST /properties-api/property-photos/property-photos/{propertyId}/{photoId}` | write | — | json_pointer |
| `listings` | `listing_tag_list` | `GET /listings/tags` | read | — | json_pointer |
| `listings` | `listing_update` | `PUT /listings/{id}` | write | — | json_pointer |
| `listings` | `marketing_channel_list` | `GET /marketing/channels` | read | — | json_pointer |
| `listings` | `marketing_field_list` | `GET /marketing/fields/{id}` | read | — | json_pointer |
| `listings` | `marketing_field_update` | `PUT /marketing/fields/{id}/upsert` | write | — | json_pointer |
| `listings` | `marketing_language_list` | `GET /marketing/languages` | read | — | json_pointer |
| `listings` | `room_photo_assign` | `PUT /properties-api/room-photos/photos/{photoId}/assign` | write | — | json_pointer |
| `listings` | `room_photo_get` | `GET /properties-api/room-photos/photos/{photoId}` | read | — | json_pointer |
| `listings` | `room_photo_list` | `GET /properties-api/room-photos/property/{propertyId}` | read | — | json_pointer |
| `listings` | `room_photo_unassign` | `PUT /properties-api/room-photos/photos/{photoId}/unassign` | write | — | json_pointer |
| `listings` | `room_type_list` | `GET /properties/spaces/room-types` | read | — | json_pointer |
| `listings` | `space_bed_update` | `POST /properties/spaces/space/{spaceId}/edit` | write | — | json_pointer |
| `listings` | `space_create` | `POST /properties/spaces/unit-type/{unitTypeId}/add` | write | — | json_pointer |
| `listings` | `space_delete` | `POST /properties/spaces/space/{spaceId}/remove` | write | — | json_pointer |
| `listings` | `space_list` | `GET /properties/spaces/unit-type/{unitTypeId}` | read | — | json_pointer |
| `listings` | `space_update` | `PATCH /properties/spaces/space/{spaceId}/details` | write | — | json_pointer |
| `listings` | `supported_amenity_list` | `GET /properties-api/amenities/supported` | read | — | json_pointer |
| `listings` | `virtual_tour_create` | `POST /properties-api/property-media/virtual-tour/{propertyId}` | write | — | json_pointer |
| `listings` | `virtual_tour_delete` | `DELETE /properties-api/property-media/virtual-tour/{propertyId}` | write | — | json_pointer |
| `listings` | `virtual_tour_get` | `GET /properties-api/property-media/virtual-tour/{propertyId}` | read | — | json_pointer |
| `listings` | `virtual_tour_update` | `PUT /properties-api/property-media/virtual-tour/{propertyId}` | write | — | json_pointer |
| `owners` | `listing_ownership_get` | `GET /owners/listings/{listingId}/ownerships` | read | — | json_pointer |
| `owners` | `listing_ownership_update` | `PUT /owners/listings/{listingId}/ownerships` | write | — | json_pointer |
| `owners` | `owner_bulk_create` | `POST /owners/bulk` | write | — | json_pointer |
| `owners` | `owner_create` | `POST /owners` | write | — | json_pointer |
| `owners` | `owner_delete` | `DELETE /owners/{ownerId}` | write | — | json_pointer |
| `owners` | `owner_document_delete` | `DELETE /owners/{ownerId}/documents/{documentId}` | write | — | json_pointer |
| `owners` | `owner_document_get` | `GET /owners/{ownerId}/documents/{documentId}` | read | — | json_pointer |
| `owners` | `owner_document_list` | `GET /owners/{ownerId}/documents` | read | offset_limit | json_pointer |
| `owners` | `owner_document_update` | `PATCH /owners/{ownerId}/documents/{documentId}` | write | — | json_pointer |
| `owners` | `owner_get` | `GET /owners/{ownerId}` | read | — | json_pointer |
| `owners` | `owner_guest_create` | `POST /owners/{ownerId}/guest` | write | — | json_pointer |
| `owners` | `owner_list` | `GET /owners` | read | offset_limit | json_pointer |
| `owners` | `owner_ownership_list` | `GET /owners/{ownerId}/ownerships` | read | — | json_pointer |
| `owners` | `owner_payout_method_bulk_create` | `POST /payouts/owners/bulk` | write | — | json_pointer |
| `owners` | `owner_payout_method_create` | `POST /payouts/owners/{ownerId}` | write | — | json_pointer |
| `owners` | `owner_payout_method_get` | `GET /payouts/owners/{ownerId}` | read | — | json_pointer |
| `owners` | `owner_payout_method_update` | `PUT /payouts/owners/{ownerId}` | write | — | json_pointer |
| `owners` | `owner_update` | `PUT /owners/{ownerId}` | write | — | json_pointer |
| `payments` | `default_payment_provider_get` | `GET /payment-providers/default` | read | — | json_pointer |
| `payments` | `listing_payment_provider_get` | `GET /payment-providers/provider-by-listing` | read | — | json_pointer |
| `payments` | `payment_cancel` | `POST /payments/{paymentId}/cancel` | write | — | json_pointer |
| `payments` | `payment_capture` | `POST /payments/{paymentId}/capture` | write | — | json_pointer |
| `payments` | `payment_charge` | `POST /payments/{paymentId}/pay` | write | — | json_pointer |
| `payments` | `payment_chargeback_record` | `POST /payments/{paymentId}/chargeback` | write | — | json_pointer |
| `payments` | `payment_create` | `POST /payments` | write | — | json_pointer |
| `payments` | `payment_get` | `GET /payments/{paymentId}` | read | — | json_pointer |
| `payments` | `payment_list` | `GET /payments` | read | — | json_pointer |
| `payments` | `payment_method_get` | `GET /payment-methods/{paymentMethodId}` | read | — | json_pointer |
| `payments` | `payment_method_list` | `GET /payment-methods` | read | — | json_pointer |
| `payments` | `payment_provider_get` | `GET /payment-providers/{providerId}` | read | — | json_pointer |
| `payments` | `payment_provider_listing_assign` | `POST /payment-providers/{id}/assign-listings` | write | — | json_pointer |
| `payments` | `payment_provider_stats_get` | `GET /payment-providers/stats` | read | — | json_pointer |
| `payments` | `payment_provider_summary_get` | `GET /payment-providers/summary` | read | — | json_pointer |
| `payments` | `payment_refund` | `POST /payments/{paymentId}/refund` | write | — | json_pointer |
| `payments` | `payment_transaction_list` | `GET /payment-transactions/reports` | read | offset_limit | json_pointer |
| `payments` | `payment_update` | `PATCH /payments/{paymentId}` | write | — | json_pointer |
| `payments` | `payout_reconciliation_list` | `GET /payment-transactions/reports/payouts-reconciliation` | read | offset_limit | json_pointer |
| `payments` | `recorded_payment_create` | `POST /payments/record` | write | — | json_pointer |
| `payments` | `recorded_payment_update` | `PATCH /payments/{paymentId}/record` | write | — | json_pointer |
| `payments` | `recorded_refund_create` | `POST /payments/{paymentId}/record/refund` | write | — | json_pointer |
| `payments` | `recorded_refund_update` | `PATCH /payments/{paymentId}/record/refund/{refundId}` | write | — | json_pointer |
| `rates` | `adjustable_line_item_list` | `GET /price-adjustments/adjustable-line-items/{reservationId}` | read | — | json_pointer |
| `rates` | `listing_base_price_update` | `PATCH /dynamic-pricing/listings/{listingId}/base-price` | write | — | json_pointer |
| `rates` | `listing_rate_plan_list` | `GET /rm-rate-plans-ext/rate-plans/listing/{listingId}` | read | offset_limit | json_pointer |
| `rates` | `listing_rate_strategy_get` | `GET /rm-rate-strategies-open-api/rate-strategies/unitType/{unitTypeId}` | read | — | json_pointer |
| `rates` | `price_adjustment_create` | `POST /price-adjustments/manual-total-amount` | write | — | json_pointer |
| `rates` | `price_adjustment_list` | `GET /price-adjustments/total-amount/{id}` | read | — | json_pointer |
| `rates` | `promotion_list` | `GET /rm-promotions/promotions` | read | — | json_pointer |
| `rates` | `promotion_listing_assign` | `PUT /rm-promotions/promotions/{promotionId}/assign` | write | — | json_pointer |
| `rates` | `promotion_listing_list` | `GET /rm-promotions/promotions/{promotionId}/listings` | read | — | json_pointer |
| `rates` | `promotion_listing_unassign` | `PUT /rm-promotions/promotions/{promotionId}/unassign` | write | — | json_pointer |
| `rates` | `rate_plan_calendar_get` | `GET /rm-rate-plans-ext/ari-calendar/listing/{listingId}/ratePlan/{ratePlanId}` | read | — | json_pointer |
| `rates` | `rate_plan_calendar_update` | `PUT /rm-rate-plans-ext/ari-calendar/listing/{listingId}/ratePlan/{ratePlanId}` | write | — | json_pointer |
| `rates` | `rate_plan_create` | `POST /rm-rate-plans-ext/rate-plans` | write | — | json_pointer |
| `rates` | `rate_plan_delete` | `DELETE /rm-rate-plans-ext/rate-plans/{ratePlanId}` | write | — | json_pointer |
| `rates` | `rate_plan_get` | `GET /rm-rate-plans-ext/rate-plans/{ratePlanId}` | read | — | json_pointer |
| `rates` | `rate_plan_list` | `GET /rm-rate-plans-ext/rate-plans` | read | offset_limit | json_pointer |
| `rates` | `rate_plan_listing_assign` | `PUT /rm-rate-plans-ext/rate-plans/{ratePlanId}/init-assign-listings` | write | — | json_pointer |
| `rates` | `rate_plan_listing_unassign` | `PUT /rm-rate-plans-ext/rate-plans/{ratePlanId}/init-unassign-listings` | write | — | json_pointer |
| `rates` | `rate_plan_replace` | `PUT /rm-rate-plans-ext/rate-plans/{ratePlanId}` | write | — | json_pointer |
| `rates` | `rate_plan_update` | `PATCH /rm-rate-plans-ext/rate-plans/{ratePlanId}` | write | — | json_pointer |
| `rates` | `rate_strategy_list` | `GET /rm-rate-strategies-open-api/rate-strategies` | read | — | json_pointer |
| `reservations` | `airbnb_inquiry_pre_approve` | `POST /reservations-api/reservations/{reservationId}/pre-approve` | write | — | json_pointer |
| `reservations` | `airbnb_resolution_list` | `GET /airbnb-resolutions-center/reservations/{guestyReservationId}/resolutions` | read | — | json_pointer |
| `reservations` | `folio_invoice_item_list` | `GET /guest-folio/invoice-items` | read | — | json_pointer |
| `reservations` | `folio_overview_list` | `GET /guest-folio/overview` | read | — | json_pointer |
| `reservations` | `folio_setting_list` | `GET /guest-folio/settings-snapshot` | read | — | json_pointer |
| `reservations` | `group_reservation_create` | `POST /reservations-v3/group` | write | — | json_pointer |
| `reservations` | `group_reservation_get` | `GET /reservations-v3/group/{groupId}` | read | — | json_pointer |
| `reservations` | `invoice_item_create` | `POST /invoice-items/reservation/{reservationId}` | write | — | json_pointer |
| `reservations` | `mid_stay_create` | `POST /reservations-v3/mid-stay` | write | — | json_pointer |
| `reservations` | `owner_reservation_create` | `POST /reservations-v3/owner/confirmed` | write | — | json_pointer |
| `reservations` | `quote_coupon_add` | `POST /quotes/{quoteId}/coupons` | write | — | json_pointer |
| `reservations` | `quote_create` | `POST /quotes` | write | — | json_pointer |
| `reservations` | `quote_get` | `GET /quotes/{quoteId}` | read | — | json_pointer |
| `reservations` | `quote_multiple_create` | `POST /quotes/multiple` | write | — | json_pointer |
| `reservations` | `reservation_approve` | `POST /reservations-v3/{reservationId}/approve` | write | — | json_pointer |
| `reservations` | `reservation_booking_date_update` | `PUT /reservations-v3/{reservationId}/booking-date` | write | — | json_pointer |
| `reservations` | `reservation_cancellation_request` | `POST /reservations-v3/{reservationId}/request-cancellation` | write | — | json_pointer |
| `reservations` | `reservation_comment_create` | `POST /reservations-v3/{reservationId}/comments` | write | — | json_pointer |
| `reservations` | `reservation_comment_delete` | `DELETE /reservations-v3/{reservationId}/comments/{commentId}` | write | — | json_pointer |
| `reservations` | `reservation_comment_list` | `GET /reservations-v3/{reservationId}/comments` | read | offset_limit | json_pointer |
| `reservations` | `reservation_comment_update` | `PATCH /reservations-v3/{reservationId}/comments/{commentId}` | write | — | json_pointer |
| `reservations` | `reservation_confirmation_code_update` | `PUT /reservations-v3/{reservationId}/confirmation-code` | write | — | json_pointer |
| `reservations` | `reservation_create` | `POST /reservations-v3` | write | — | json_pointer |
| `reservations` | `reservation_custom_field_delete` | `DELETE /reservations-v3/{reservationId}/custom-fields/{fieldId}` | write | — | json_pointer |
| `reservations` | `reservation_custom_field_get` | `GET /reservations-v3/{reservationId}/custom-fields/{fieldId}` | read | — | json_pointer |
| `reservations` | `reservation_custom_field_list` | `GET /reservations-v3/{reservationId}/custom-fields` | read | — | json_pointer |
| `reservations` | `reservation_custom_field_update` | `PUT /reservations-v3/{reservationId}/custom-fields` | write | — | json_pointer |
| `reservations` | `reservation_dates_update` | `PUT /reservations-v3/{reservationId}/dates` | write | — | json_pointer |
| `reservations` | `reservation_decline` | `POST /reservations-v3/{reservationId}/decline` | write | — | json_pointer |
| `reservations` | `reservation_from_quote_create` | `POST /reservations-v3/quote` | write | — | json_pointer |
| `reservations` | `reservation_get` | `GET /reservations-v3` | read | — | json_pointer |
| `reservations` | `reservation_guest_assign` | `PUT /reservations-v3/{reservationId}/guests/assign` | write | — | json_pointer |
| `reservations` | `reservation_guest_count_update` | `PUT /reservations-v3/{reservationId}/guests` | write | — | json_pointer |
| `reservations` | `reservation_guest_list` | `GET /reservations-v3/{reservationId}/guests` | read | — | json_pointer |
| `reservations` | `reservation_guest_stay_update` | `PUT /reservations-v3/guest-stay` | write | — | json_pointer |
| `reservations` | `reservation_guest_unassign` | `PUT /reservations-v3/{reservationId}/guests/unassign` | write | — | json_pointer |
| `reservations` | `reservation_listing_lock` | `POST /reservations-v3/{reservationId}/property-lock` | write | — | json_pointer |
| `reservations` | `reservation_listing_unlock` | `DELETE /reservations-v3/{reservationId}/property-lock` | write | — | json_pointer |
| `reservations` | `reservation_log_list` | `GET /reservation-logs/{reservationId}` | read | cursor_param | json_pointer |
| `reservations` | `reservation_note_update` | `PUT /reservations-v3/{reservationId}/notes` | write | — | json_pointer |
| `reservations` | `reservation_pre_approve` | `POST /reservations-v3/{reservationId}/pre-approve` | write | — | json_pointer |
| `reservations` | `reservation_relocate` | `PUT /reservations-v3/{reservationId}/relocate` | write | — | json_pointer |
| `reservations` | `reservation_report_get` | `GET /reservations-reports/{viewId}` | read | offset_limit | json_pointer |
| `reservations` | `reservation_report_search` | `GET /reservations-reports/reservations/search` | read | offset_limit | json_pointer |
| `reservations` | `reservation_search` | `GET /reservations-v3/search` | read | offset_limit | json_pointer |
| `reservations` | `reservation_source_update` | `PUT /reservations-v3/{reservationId}/source` | write | — | json_pointer |
| `reservations` | `reservation_status_update` | `PUT /reservations-v3/{reservationId}/status` | write | — | json_pointer |
| `reservations` | `reservation_travel_update` | `PUT /reservations-v3/{reservationId}/travel-information` | write | — | json_pointer |
| `reviews` | `review_average_list` | `GET /reviews/listings-average` | read | — | json_pointer |
| `reviews` | `review_channel_create` | `POST /reviews/custom-channels` | write | — | json_pointer |
| `reviews` | `review_channel_list` | `GET /reviews/custom-channels` | read | — | json_pointer |
| `reviews` | `review_get` | `GET /reviews/{reviewId}` | read | — | json_pointer |
| `reviews` | `review_list` | `GET /reviews` | read | — | json_pointer |
| `reviews` | `review_publish` | `POST /reviews/custom-channel-reviews` | write | — | json_pointer |
| `reviews` | `review_reply` | `PUT /reviews/{reviewId}/reply` | write | — | json_pointer |
| `tasks` | `task_create` | `POST /tasks-open-api/create-single-task` | write | — | json_pointer |
| `tasks` | `task_delete` | `DELETE /tasks-open-api/{taskId}` | write | — | json_pointer |
| `tasks` | `task_get` | `GET /tasks-open-api/{taskId}` | read | — | json_pointer |
| `tasks` | `task_list` | `GET /tasks-open-api/tasks` | read | offset_limit | json_pointer |
| `tasks` | `task_update` | `PUT /tasks-open-api/{taskId}` | write | — | json_pointer |

Écrites à la main et gardées : `account_whoami`, `reservation_changes`.

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `DELETE /icalendar-api/exported-calendars/{exportedCalendarId}` | les liens d'agenda exportés se gèrent dans Guesty | réglages |
| `DELETE /listings/{listing_id}/custom-fields/{field_id}` | dépréciée par la spécification | automatique |
| `DELETE /reservations/{reservation_id}/custom-fields/{field_id}` | dépréciée par la spécification | automatique |
| `DELETE /webhooks/{id}` | les abonnements se gèrent dans Guesty | réglages |
| `GET /channel-commission/account` | dépréciée par la spécification | automatique |
| `GET /channel-commission/listings` | dépréciée par la spécification | automatique |
| `GET /guest-code` | rend les codes des serrures | réglages |
| `GET /icalendar-api/exported-calendars` | rend un lien d'agenda ouvert sans connexion | réglages |
| `GET /icalendar-api/exported-calendars/{exportedCalendarId}` | rend un lien d'agenda ouvert sans connexion | réglages |
| `GET /listings/{id}/custom-fields` | dépréciée par la spécification | automatique |
| `GET /listings/{id}/custom-fields/{field_id}` | dépréciée par la spécification | automatique |
| `GET /owners-reservations` | dépréciée par la spécification | automatique |
| `GET /owners-reservations/{id}` | dépréciée par la spécification | automatique |
| `GET /owners/{ownerId}/documents/{documentId}/download` | rend une adresse de téléchargement signée | réglages |
| `GET /reservations` | dépréciée par la spécification | automatique |
| `GET /reservations-reports/{viewId}/csv` | export CSV, codes d'accès compris ; reservation_report_get rend les mêmes lignes | réglages |
| `GET /reservations/{id}` | dépréciée par la spécification | automatique |
| `GET /reservations/{id}/custom-fields` | dépréciée par la spécification | automatique |
| `GET /reservations/{id}/custom-fields/{field_id}` | dépréciée par la spécification | automatique |
| `GET /webhooks` | les abonnements se gèrent dans Guesty | réglages |
| `GET /webhooks-v2/secret` | rend le secret de signature des webhooks | réglages |
| `GET /webhooks/{id}` | les abonnements se gèrent dans Guesty | réglages |
| `PATCH /reservations/{id}/payments/{paymentId}/cancel` | dépréciée par la spécification | automatique |
| `POST /guests/{id}/payment-methods` | reçoit le jeton d'une carte bancaire | réglages |
| `POST /icalendar-api/exported-calendars` | rend un lien d'agenda ouvert sans connexion | réglages |
| `POST /icalendar-api/imported-calendars` | reçoit un lien d'agenda privé | réglages |
| `POST /integrations` | dépréciée par la spécification | automatique |
| `POST /listings.csv` | export CSV : listing_list rend les mêmes logements | réglages |
| `POST /listings.email` | envoie un rapport à une adresse électronique quelconque | réglages |
| `POST /owners/{ownerId}/documents` | fichier envoyé en multipart/form-data | réglages |
| `POST /payment-methods` | reçoit le jeton d'une carte bancaire | réglages |
| `POST /properties-api/property-photos/property-photos/{propertyId}/upload/blob` | fichier envoyé en multipart/form-data ; property_photo_add prend une adresse | réglages |
| `POST /reservations` | dépréciée par la spécification | automatique |
| `POST /reservations.csv` | dépréciée par la spécification | automatique |
| `POST /reservations.email` | dépréciée par la spécification | automatique |
| `POST /reservations/{id}/approve` | dépréciée par la spécification | automatique |
| `POST /reservations/{id}/decline` | dépréciée par la spécification | automatique |
| `POST /reservations/{id}/invoiceItems` | dépréciée par la spécification | automatique |
| `POST /reservations/{id}/payments` | dépréciée par la spécification | automatique |
| `POST /reservations/{id}/payments/{paymentId}/refund` | dépréciée par la spécification | automatique |
| `POST /reservations/{id}/request-cancellation-sync` | dépréciée par la spécification | automatique |
| `POST /webhooks` | enverrait les données des voyageurs vers une adresse libre ; l'abonnement se fait dans Guesty | réglages |
| `PUT /channel-commission/account` | dépréciée par la spécification | automatique |
| `PUT /channel-commission/listings` | dépréciée par la spécification | automatique |
| `PUT /icalendar-api/exported-calendars/{exportedCalendarId}` | rend un lien d'agenda ouvert sans connexion | réglages |
| `PUT /integrations/{id}` | dépréciée par la spécification | automatique |
| `PUT /listings/{id}/custom-fields` | dépréciée par la spécification | automatique |
| `PUT /owners-reservations/{id}` | dépréciée par la spécification | automatique |
| `PUT /reservations/{id}` | dépréciée par la spécification | automatique |
| `PUT /reservations/{id}/custom-fields` | dépréciée par la spécification | automatique |
| `PUT /reservations/{id}/payments/{paymentId}` | dépréciée par la spécification | automatique |
| `PUT /webhooks/{id}` | enverrait les données des voyageurs vers une adresse libre ; l'abonnement se fait dans Guesty | réglages |

## Écarts depuis la génération précédente

Version `0.1.1` (spécification `1`) : ajouts ou modifications compatibles.
* Modifiées : `business_model_assign`, `rate_plan_calendar_get`

## Points à relire

- [x] `auth` : moyens oauth2_client_credentials : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai account_whoami ; « qui suis-je » account_whoami
- [x] `cases` : airbnb_listing_expectation_update : entrées du cas fixées par les réglages (listing_expectations_for_guests) ; calendar_bulk_update : entrées du cas fixées par les réglages (body) ; calendar_list : exemple du paramètre ignoreInactiveChildAllotment contraire à son schéma, écarté ; calendar_list : exemple du paramètre ignoreUnlistedChildAllotment contraire à son schéma, écarté ; calendar_list : exemple du paramètre includeAllotment contraire à son schéma, écarté ; conversation_list : exemple du paramètre limit contraire à son schéma, écarté ; conversation_message_send : entrées du cas fixées par les réglages (module) ; house_rule_bulk_update : entrées du cas fixées par les réglages (body) ; listing_availability_setting_update : entrées du cas fixées par les réglages (calendar_rules) ; listing_calendar_get : exemple du paramètre ignoreInactiveChildAllotment contraire à son schéma, écarté ; listing_calendar_get : exemple du paramètre ignoreUnlistedChildAllotment contraire à son schéma, écarté ; listing_calendar_get : exemple du paramètre includeAllotment contraire à son schéma, écarté ; listing_calendar_minified_get : exemple du paramètre ignoreInactiveChildAllotment contraire à son schéma, écarté ; listing_calendar_minified_get : exemple du paramètre ignoreUnlistedChildAllotment contraire à son schéma, écarté ; listing_calendar_minified_get : exemple du paramètre includeAllotment contraire à son schéma, écarté ; listing_calendar_update : entrées du cas fixées par les réglages (cta, ctd, is_base_min_nights, is_base_price, min_nights, price, use_child_values) ; listing_log_list : entrées du cas fixées par les réglages (user) ; marketing_field_update : entrées du cas fixées par les réglages (description_set_id) ; reservation_dates_update : entrées du cas fixées par les réglages (early_check_in, late_check_out) ; reservation_note_update : entrées du cas fixées par les réglages (notes) ; reservation_report_get : exemple du paramètre limit contraire à son schéma, écarté ; reservation_report_get : exemple du paramètre skip contraire à son schéma, écarté ; task_create : entrées du cas fixées par les réglages (attachments, priority) ; task_list : exemple du paramètre limit contraire à son schéma, écarté ; task_update : entrées du cas fixées par les réglages (attachments, priority) ; vendor_list : entrées du cas fixées par les réglages (limit) ; vendor_update : entrées du cas fixées par les réglages (payout_method)
- [x] `core` : règle manquante du Core (signalée au CTO, non ajoutée) : uuid en texte (la règle uuid du Core n'accepte qu'un UUID natif) : remplacé par regex
- [x] `effects` : POST /additional-fees/quotes/{quoteId}/amount : effet read imposé par les réglages ; POST /address/geocode : effet read imposé par les réglages
- [x] `excluded` : exclusions automatiques à confirmer (ou opérations à écrire à la main) : DELETE /listings/{listing_id}/custom-fields/{field_id}, DELETE /reservations/{reservation_id}/custom-fields/{field_id}, GET /channel-commission/account, GET /channel-commission/listings, GET /listings/{id}/custom-fields, GET /listings/{id}/custom-fields/{field_id}, GET /owners-reservations, GET /owners-reservations/{id}, GET /reservations, GET /reservations/{id}, GET /reservations/{id}/custom-fields, GET /reservations/{id}/custom-fields/{field_id}, PATCH /reservations/{id}/payments/{paymentId}/cancel, POST /integrations, POST /reservations, POST /reservations.csv, POST /reservations.email, POST /reservations/{id}/approve, POST /reservations/{id}/decline, POST /reservations/{id}/invoiceItems, POST /reservations/{id}/payments, POST /reservations/{id}/payments/{paymentId}/refund, POST /reservations/{id}/request-cancellation-sync, PUT /channel-commission/account, PUT /channel-commission/listings, PUT /integrations/{id}, PUT /listings/{id}/custom-fields, PUT /owners-reservations/{id}, PUT /reservations/{id}, PUT /reservations/{id}/custom-fields, PUT /reservations/{id}/payments/{paymentId}
- [x] `i18n` : clés lyxal_i18n connect.guesty.name, connect.guesty.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : GET /rm-rate-plans-ext/ari-calendar/listing/{listingId}/ratePlan/{ratePlanId} : paramètre de chemin listingId sans schéma, lu comme un texte ; GET /rm-rate-plans-ext/ari-calendar/listing/{listingId}/ratePlan/{ratePlanId} : paramètre de chemin ratePlanId sans schéma, lu comme un texte ; POST /reservations-v3/owner/confirmed : propriétés du corps non reprises (réglages [inputs.body_omitted]) : notes/keyCode ; PUT /listings/{id} : propriétés du corps non reprises (réglages [inputs.body_omitted]) : wifiPassword ; PUT /reservations-v3/{reservationId}/notes : propriétés du corps non reprises (réglages [inputs.body_omitted]) : notes/keyCode ; PUT /rm-rate-plans-ext/ari-calendar/listing/{listingId}/ratePlan/{ratePlanId} : paramètre de chemin listingId sans schéma, lu comme un texte ; PUT /rm-rate-plans-ext/ari-calendar/listing/{listingId}/ratePlan/{ratePlanId} : paramètre de chemin ratePlanId sans schéma, lu comme un texte ; account_custom_field_create.custom_fields[] : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; account_fee_create.channel_configurations[].conditions[] : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; account_fee_create.conditions[] : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; account_fee_create.sources_configurations[].conditions[] : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; business_model_create.pillars[].defaultRule.splits[] : objet de plus de 4 niveaux, taille sérialisée bornée ; business_model_create.pillars[].defaultRule.vatOcConfigs[] : objet de plus de 4 niveaux, taille sérialisée bornée ; business_model_create.pillars[].rules[].splits[] : objet de plus de 4 niveaux, taille sérialisée bornée ; business_model_create.pillars[].rules[].vatOcConfigs[] : objet de plus de 4 niveaux, taille sérialisée bornée ; business_model_update.pillars[].defaultRule.splits[] : objet de plus de 4 niveaux, taille sérialisée bornée ; business_model_update.pillars[].defaultRule.vatOcConfigs[] : objet de plus de 4 niveaux, taille sérialisée bornée ; business_model_update.pillars[].rules[].splits[] : objet de plus de 4 niveaux, taille sérialisée bornée ; business_model_update.pillars[].rules[].vatOcConfigs[] : objet de plus de 4 niveaux, taille sérialisée bornée ; contact_list.ids : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; conversation_message_send.module.bcc[] : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; conversation_message_send.module.cc[] : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; conversation_message_send.module.to[] : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; expense_create.currency : règle currency_code déduite du nom ; fee_update.channel_configurations[].conditions[] : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; fee_update.conditions[] : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; fee_update.sources_configurations[].conditions[] : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; folio_invoice_item_list.fields : liste sans explode lue comme un texte à virgules ; folio_invoice_item_list.reservationIds : liste sans explode lue comme un texte à virgules ; folio_overview_list.fields : liste sans explode lue comme un texte à virgules ; folio_overview_list.reservationIds : liste sans explode lue comme un texte à virgules ; folio_setting_list.fields : liste sans explode lue comme un texte à virgules ; folio_setting_list.reservationIds : liste sans explode lue comme un texte à virgules ; house_rule_list.propertyIds : liste sans explode lue comme un texte à virgules ; journal_entry_list : paramètre objet transactionDate (deepObject) non repris ; journal_entry_search : paramètre objet transactionDate (deepObject) non repris ; listing_create.address.country : règle country_code_iso2 déduite du nom ; listing_create.pms.paymentProcessing.paymentProviders.stripe.payload : objet de plus de 4 niveaux, taille sérialisée bornée ; listing_create.prices.currency : règle currency_code déduite du nom ; listing_custom_field_update.custom_fields[].value : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; listing_fee_create.channel_configurations[].conditions[] : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; listing_fee_create.conditions[] : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; listing_fee_create.sources_configurations[].conditions[] : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; listing_financial_update.currency : règle currency_code déduite du nom ; listing_list : paramètre objet available (deepObject) non repris ; listing_update.address.country : règle country_code_iso2 déduite du nom ; listing_update.pms.paymentProcessing.paymentProviders.stripe.payload : objet de plus de 4 niveaux, taille sérialisée bornée ; owner_bulk_create.body[].businessInformation.address.country : règle country_code_iso2 déduite du nom ; owner_bulk_create.body[].personalAddress.country : règle country_code_iso2 déduite du nom ; owner_create.business_information.address.country : règle country_code_iso2 déduite du nom ; owner_create.personal_address.country : règle country_code_iso2 déduite du nom ; owner_payout_method_bulk_create.items[].payoutMethod.IBAN : règle iban déduite du nom ; owner_payout_method_bulk_create.items[].payoutMethod.address.country : règle country_code_iso2 déduite du nom ; owner_payout_method_create.address.country : règle country_code_iso2 déduite du nom ; owner_payout_method_create.iban : règle iban déduite du nom ; owner_payout_method_update.address.country : règle country_code_iso2 déduite du nom ; owner_payout_method_update.iban : règle iban déduite du nom ; owner_update.business_information.address.country : règle country_code_iso2 déduite du nom ; owner_update.personal_address.country : règle country_code_iso2 déduite du nom ; promotion_listing_assign.listings : éléments décrits en objets sans champ, textes selon l'exemple ; promotion_listing_unassign.listings : éléments décrits en objets sans champ, textes selon l'exemple ; rate_plan_calendar_get.fromDate : motif remplacé par les réglages ([inputs.patterns]) ; rate_plan_calendar_get.from_date : format date-time écarté (réglages [inputs] plain) ; rate_plan_calendar_get.toDate : motif remplacé par les réglages ([inputs.patterns]) ; rate_plan_calendar_get.to_date : format date-time écarté (réglages [inputs] plain) ; rate_plan_list.channel_id : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; reservation_channel_commission_update.realization_dates : oneOf : forme la plus large (taille sérialisée bornée) ; reservation_channel_commission_update.realization_dates : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; reservation_custom_field_update.custom_fields[].value : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; tax_create.conditional_overrides.rules[].nightRanges[] : objet de plus de 4 niveaux, taille sérialisée bornée ; tax_update.conditional_overrides.rules[].nightRanges[] : objet de plus de 4 niveaux, taille sérialisée bornée ; vendor_create.payout_method.businessAddress.country : règle country_code_iso2 déduite du nom ; vendor_update.payout_method.businessAddress.country : règle country_code_iso2 déduite du nom
- [x] `license` : licence de la spécification : aucune : non recopiée dans le dépôt (empreinte dans coverage.md)
- [x] `output` : 20 succès dont la description ne dit pas le contenu, rendus tels quels sauf une page HTML (output.format any) : accounting_expense_create, accounting_listing_expense_create, airbnb_resolution_list, default_payment_provider_get, description_set_delete, expense_cancel, house_rule_update, imported_calendar_delete, invoice_item_create, listing_owner_charge_create, owner_charge_create, payment_provider_summary_get, price_adjustment_create, reservation_approve, reservation_cancellation_request, reservation_decline, reservation_pre_approve, review_channel_create, tax_delete, user_role_assign ; calendar_list : réponse entière (allotment, blocks, cta, ctd, currency, date… à côté de blockRefs) ; fee_delete : réponse en texte (output.format) ; folio_invoice_item_list : réponse entière (notFound à côté de results) ; folio_overview_list : réponse entière (notFound à côté de results) ; folio_setting_list : réponse entière (notFound à côté de results) ; listing_ownership_get : réponse entière (accountId, createdAt, listingId, updatedAt à côté de ownerships) ; payment_list : réponse entière (balanceDue, currency, hostPayout, invalidCreditCard, isFullyPaid, isTouchedPayments… à côté de payments) ; payment_provider_stats_get : réponse entière (skip à côté de data) ; promotion_list : réponse entière (requestId, skip à côté de results) ; promotion_listing_list : réponse entière (promotionId, requestId, skip à côté de listingIds) ; rate_strategy_list : réponse entière (requestId, skip à côté de rateStrategies) ; reservation_balance_get : réponse entière (balance, currency à côté de ledgers) ; reservation_custom_field_list : réponse entière (reservationId à côté de customFields) ; saved_reply_delete : réponse en texte (output.format)
- [x] `pagination` : 10 listes sans maximum connu de taille de page, terminées sur une page vide : integration_list, light_business_model_list, listing_list, listing_rate_plan_list, owner_document_list, owner_list, rate_plan_list, reservation_comment_list, reservation_report_get, saved_reply_list ; fee_listing_list : liste sans pagination reconnue (none) ; payment_method_list : liste sans pagination reconnue (none) ; quote_fee_amount_get : liste sans pagination reconnue (none) ; review_channel_list : liste sans pagination reconnue (none) ; role_list : liste sans pagination reconnue (none)
- [x] `polling` : déclencheurs polling proposés (opération de liste à réponse propre { items, cursor }, CONNECTORS.md §15) : owner_statement_list (updatedSince)
- [x] `rate_limit` : débit déclaré : {"level": "connection", "per_second": 2} (documentation du service) et limites des réponses (4 Mio)
- [x] `secrets` : champs au nom secret acceptés avec leur raison ([secrets.exceptions]) : confirmationCode, paymentConfirmationCode, reservationConfirmationCode ; champs secrets retirés des réponses (output.redact) : /airbnb2/credentials/code (1), /integrations/*/airbnb2/credentials/code (4), /results/*/airbnb2/credentials/code (1), /results/*/integrations/*/airbnb2/credentials/code (1), accessToken (7), keyCode (3), pdfDownloadUrl (1), refreshToken (7), suggestedDoorCode (2) ; entrées au nom secret acceptées avec leur raison ([secrets.inputs]) : confirmation_code, filter_confirmation_code, filter_confirmation_code_eq, filter_confirmation_code_in, reservation_confirmation_code, reservation_confirmation_codes
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : account_channel_commission_update, account_custom_field_delete, account_fee_create, accounting_expense_create, accounting_listing_expense_create, airbnb_inquiry_pre_approve, basic_fee_delete, basic_fee_update, business_model_assign, business_model_create, business_model_update, business_pillar_update, calendar_bulk_update, channel_commission_create, channel_commission_delete, channel_commission_update, commission_level_setting_update, complex_delete, contact_delete, conversation_message_send, description_set_delete, expense_attachment_delete, expense_cancel, expense_create, expense_rule_create, fee_delete, fee_listing_assign, fee_listing_unassign, fee_update, group_reservation_create, imported_calendar_delete, inquiry_upsell_update, invoice_item_create, light_business_model_update, listing_availability_setting_update, listing_base_price_update, listing_calendar_update, listing_channel_commission_update, listing_create, listing_custom_field_delete, listing_delete, listing_fee_create, listing_financial_update, listing_group_delete, listing_link_delete, listing_owner_charge_create, listing_ownership_update, listing_photo_delete, listing_update, mid_stay_create, owner_bulk_create, owner_charge_create, owner_create, owner_delete, owner_document_delete, owner_document_update, owner_payout_method_bulk_create, owner_payout_method_create, owner_payout_method_update, owner_reservation_create, owner_update, owner_working_capital_update, payment_cancel, payment_capture, payment_charge, payment_chargeback_record, payment_create, payment_provider_listing_assign, payment_refund, payment_update, price_adjustment_create, promotion_listing_assign, promotion_listing_unassign, quote_coupon_add, rate_plan_calendar_update, rate_plan_create, rate_plan_delete, rate_plan_listing_assign, rate_plan_listing_unassign, rate_plan_replace, rate_plan_update, recorded_payment_create, recorded_payment_update, recorded_refund_create, recorded_refund_update, reservation_approve, reservation_cancellation_request, reservation_channel_commission_update, reservation_comment_delete, reservation_create, reservation_custom_field_delete, reservation_dates_update, reservation_decline, reservation_from_quote_create, reservation_guest_count_update, reservation_guest_stay_update, reservation_listing_unlock, reservation_pre_approve, reservation_relocate, reservation_source_update, reservation_status_update, review_publish, review_reply, saved_reply_delete, task_delete, tax_create, tax_delete, tax_level_setting_update, tax_update, user_create, user_delete, user_role_assign, user_scope_assign, user_update, vendor_create, vendor_update, view_delete, virtual_tour_delete
