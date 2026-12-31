# Couverture du connecteur `hostaway`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : Hostaway Public API, version `v1` (OpenAPI 3.0.3)
* Empreinte de la spécification : `sha256:8effd7f51ee49182a898bd22efd910a9eef4da138e189ff2defdce157097e877`
* Source : https://api.hostaway.com/documentation
* Licence de la spécification : aucune : non recopiée dans le dépôt (empreinte dans coverage.md ; relevé de la page du 2026-12-30)
* Version du connecteur : `0.1.0`
* Opérations : 106 générées, 27 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `calendar` | `calendar_list` | `GET /listings/{listingId}/calendar` | read | — | success_code |
| `calendar` | `calendar_update` | `PUT /listings/{listingId}/calendar` | write | — | success_code |
| `conversations` | `conversation_get` | `GET /conversations/{conversationId}` | read | — | success_code |
| `conversations` | `conversation_list` | `GET /conversations` | read | offset_limit | success_code |
| `conversations` | `conversation_message_get` | `GET /conversations/{conversationId}/messages/{conversationMessageId}` | read | — | success_code |
| `conversations` | `conversation_message_list` | `GET /conversations/{conversationId}/messages` | read | offset_limit | success_code |
| `conversations` | `conversation_message_send` | `POST /conversations/{conversationId}/messages` | write | — | success_code |
| `conversations` | `message_template_get` | `GET /messageTemplates/{messageTemplateId}` | read | — | success_code |
| `conversations` | `message_template_list` | `GET /messageTemplates` | read | — | success_code |
| `conversations` | `reservation_conversation_list` | `GET /reservations/{reservationId}/conversations` | read | — | success_code |
| `conversations` | `reservation_message_template_get` | `GET /reservations/{reservationId}/messageTemplates/{messageTemplateId}` | read | — | success_code |
| `conversations` | `reservation_message_template_list` | `GET /reservations/{reservationId}/messageTemplates` | read | — | success_code |
| `finance` | `auto_payment_rule_list` | `GET /guestPayments/autoPayment` | read | — | success_code |
| `finance` | `expense_create` | `POST /expenses` | write | — | success_code |
| `finance` | `expense_delete` | `DELETE /expenses/{expenseId}` | write | — | success_code |
| `finance` | `expense_get` | `GET /expenses/{expenseId}` | read | — | success_code |
| `finance` | `expense_list` | `GET /expenses` | read | offset_limit | success_code |
| `finance` | `expense_update` | `PUT /expenses/{expenseId}` | write | — | success_code |
| `finance` | `finance_calculated_field_get` | `GET /financeCalculatedField/reservation/{reservationId}` | read | — | success_code |
| `finance` | `finance_calculated_report_get` | `POST /finance/report/calculated` | read | — | success_code |
| `finance` | `finance_consolidated_report_get` | `POST /finance/report/consolidated` | read | — | success_code |
| `finance` | `finance_formula_list` | `GET /financeCustomFormula` | read | — | success_code |
| `finance` | `finance_standard_field_get` | `GET /financeStandardField/reservation/{reservationId}` | read | — | success_code |
| `finance` | `finance_standard_report_get` | `POST /finance/report/standard` | read | — | success_code |
| `finance` | `guest_charge_get` | `GET /guestPayments/charges/{guestChargeId}` | read | — | success_code |
| `finance` | `guest_charge_list` | `GET /guestPayments/charges` | read | offset_limit | success_code |
| `finance` | `listing_financial_report_get` | `POST /finance/report/listingFinancials` | read | — | success_code |
| `finance` | `offline_charge_create` | `POST /guestPayments/charges/{reservationId}` | write | — | success_code |
| `finance` | `offline_charge_refund` | `POST /guestPayments/charges/{reservationId}/{chargeId}/refund` | write | — | success_code |
| `finance` | `offline_charge_update` | `PUT /guestPayments/charges/{reservationId}/{chargeId}` | write | — | success_code |
| `finance` | `owner_statement_get` | `GET /ownerStatement/{ownerStatementId}` | read | — | success_code |
| `finance` | `owner_statement_list` | `GET /ownerStatements` | read | — | success_code |
| `listing_settings` | `account_tax_list` | `GET /accountTaxSettings` | read | — | success_code |
| `listing_settings` | `airbnb_cancellation_policy_list` | `GET /cancellationPolicies/airbnb` | read | — | success_code |
| `listing_settings` | `booking_com_cancellation_policy_list` | `GET /cancellationPolicies/booking` | read | — | success_code |
| `listing_settings` | `cancellation_policy_create` | `POST /cancellationPolicies` | write | — | success_code |
| `listing_settings` | `cancellation_policy_delete` | `DELETE /cancellationPolicies/{cancellationPolicyId}` | write | — | success_code |
| `listing_settings` | `cancellation_policy_get` | `GET /cancellationPolicies/{cancellationPolicyId}` | read | — | success_code |
| `listing_settings` | `cancellation_policy_list` | `GET /cancellationPolicies` | read | — | success_code |
| `listing_settings` | `cancellation_policy_update` | `PUT /cancellationPolicies/{cancellationPolicyId}` | write | — | success_code |
| `listing_settings` | `listing_agreement_create` | `POST /listingAgreement/{listingId}` | write | — | success_code |
| `listing_settings` | `listing_agreement_delete` | `DELETE /listingAgreement/{listingId}` | write | — | success_code |
| `listing_settings` | `listing_agreement_duplicate` | `POST /listingAgreement/duplicate` | write | — | success_code |
| `listing_settings` | `listing_agreement_get` | `GET /listingAgreement/{listingId}` | read | — | success_code |
| `listing_settings` | `listing_agreement_update` | `PUT /listingAgreement/{listingId}` | write | — | success_code |
| `listing_settings` | `listing_fee_create` | `POST /listingFeeSettings/{listingId}` | write | — | success_code |
| `listing_settings` | `listing_fee_delete` | `DELETE /listingFeeSettings/{feeId}` | write | — | success_code |
| `listing_settings` | `listing_fee_list` | `GET /listingFeeSettings/{listingId}` | read | — | success_code |
| `listing_settings` | `listing_fee_update` | `PUT /listingFeeSettings/{listingId}/{feeId}` | write | — | success_code |
| `listing_settings` | `listing_price_setting_get` | `GET /listing/pricingSettings/{listingId}` | read | — | success_code |
| `listing_settings` | `listing_price_setting_update` | `PUT /listing/pricingSettings/{listingId}` | write | — | success_code |
| `listing_settings` | `listing_tax_list` | `GET /listingTaxSettings/{listingId}` | read | — | success_code |
| `listing_settings` | `listing_unit_list` | `GET /listingUnits/{listingMapId}` | read | — | success_code |
| `listing_settings` | `marriott_cancellation_policy_list` | `GET /cancellationPolicies/marriott` | read | — | success_code |
| `listing_settings` | `seasonal_rule_interval_list` | `GET /seasonalRules/intervals` | read | — | success_code |
| `listing_settings` | `seasonal_rule_list` | `GET /seasonalRules` | read | offset_limit | success_code |
| `listing_settings` | `vrbo_cancellation_policy_list` | `GET /cancellationPolicies/vrbo` | read | — | success_code |
| `listings` | `listing_airbnb_export` | `POST /listings/{listingId}/export/airbnb` | write | — | success_code |
| `listings` | `listing_create` | `POST /listings` | write | — | success_code |
| `listings` | `listing_delete` | `DELETE /listings/{listingId}` | write | — | success_code |
| `listings` | `listing_get` | `GET /listings/{listingId}` | read | — | success_code |
| `listings` | `listing_image_add` | `POST /listings/{listingId}/images` | write | — | success_code |
| `listings` | `listing_list` | `GET /listings` | read | offset_limit | success_code |
| `listings` | `listing_update` | `PUT /listings/{listingId}` | write | — | success_code |
| `references` | `amenity_list` | `GET /amenities` | read | — | success_code |
| `references` | `bed_type_list` | `GET /bedTypes` | read | — | success_code |
| `references` | `country_list` | `GET /countries` | read | — | success_code |
| `references` | `currency_list` | `GET /currencies` | read | — | success_code |
| `references` | `custom_field_create` | `POST /customFields` | write | — | success_code |
| `references` | `custom_field_delete` | `DELETE /customFields/{customFieldId}` | write | — | success_code |
| `references` | `custom_field_list` | `GET /customFields` | read | offset_limit | success_code |
| `references` | `custom_field_update` | `PUT /customFields/{customFieldId}` | write | — | success_code |
| `references` | `language_list` | `GET /languages` | read | — | success_code |
| `references` | `property_type_list` | `GET /propertyTypes` | read | — | success_code |
| `references` | `reservation_custom_field_list` | `GET /reservations/customFields` | read | — | success_code |
| `references` | `timezone_list` | `GET /timezones` | read | — | success_code |
| `reservations` | `coupon_list` | `GET /coupons` | read | — | success_code |
| `reservations` | `finance_field_list` | `GET /financeField/{reservationId}` | read | — | success_code |
| `reservations` | `finance_field_update` | `PUT /financeField/{reservationId}/{financeFieldId}` | write | — | success_code |
| `reservations` | `payment_card_report_invalid` | `PUT /paymentCards/{reservationId}/reportInvalidCard` | write | — | success_code |
| `reservations` | `payment_card_set_default` | `PUT /paymentCards/{reservationId}/defaultPaymentMethod/{paymentCardId}` | write | — | success_code |
| `reservations` | `payment_method_list` | `GET /reservations/paymentMethods` | read | — | success_code |
| `reservations` | `rental_agreement_get` | `GET /reservations/{reservationId}/rentalAgreement` | read | — | success_code |
| `reservations` | `reservation_cancel` | `PUT /reservations/{reservationId}/statuses/cancelled` | write | — | success_code |
| `reservations` | `reservation_cancel_invalid_card` | `DELETE /reservations/{reservationId}/statuses/cancelledDueToInvalidCreditCard` | write | — | success_code |
| `reservations` | `reservation_coupon_create` | `POST /reservationCoupons` | write | — | success_code |
| `reservations` | `reservation_coupon_list` | `GET /reservationCoupons` | read | — | success_code |
| `reservations` | `reservation_create` | `POST /reservations` | write | — | success_code |
| `reservations` | `reservation_delete` | `DELETE /reservations/{reservationId}` | write | — | success_code |
| `reservations` | `reservation_get` | `GET /reservations/{reservationId}` | read | — | success_code |
| `reservations` | `reservation_list` | `GET /reservations` | read | offset_limit | success_code |
| `reservations` | `reservation_log_list` | `GET /reservations/{reservationId}/logs` | read | offset_limit | success_code |
| `reservations` | `reservation_no_show_report` | `PUT /reservations/{reservationId}/statuses/noShow` | write | — | success_code |
| `reservations` | `reservation_price_calculate` | `POST /listings/{listingId}/calendar/priceDetails` | read | — | success_code |
| `reservations` | `reservation_update` | `PUT /reservations/{reservationId}` | write | — | success_code |
| `reviews` | `review_get` | `GET /reviews/{reviewId}` | read | — | success_code |
| `reviews` | `review_list` | `GET /reviews` | read | offset_limit | success_code |
| `reviews` | `review_respond` | `POST /reviews/{reviewId}/respond` | write | — | success_code |
| `tasks` | `task_create` | `POST /tasks` | write | — | success_code |
| `tasks` | `task_delete` | `DELETE /tasks/{taskId}` | write | — | success_code |
| `tasks` | `task_get` | `GET /tasks/{taskId}` | read | — | success_code |
| `tasks` | `task_list` | `GET /tasks` | read | offset_limit | success_code |
| `tasks` | `task_update` | `PUT /tasks/{taskId}` | write | — | success_code |
| `users` | `user_get` | `GET /user/{userId}` | read | — | success_code |
| `users` | `user_group_list` | `GET /userGroups` | read | — | success_code |
| `users` | `user_list` | `GET /users` | read | — | success_code |

Écrites à la main et gardées : `account_whoami`, `reservation_changes`.

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `DELETE /accessTokens` | révocation du jeton, qui passe dans l'adresse | réglages |
| `DELETE /webhooks/conversationMessages/{webhookId}` | les webhooks se gèrent dans Hostaway | réglages |
| `DELETE /webhooks/reservations/{webhookId}` | les webhooks se gèrent dans Hostaway | réglages |
| `DELETE /webhooks/unifiedWebhooks/{webhookId}` | les webhooks se gèrent dans Hostaway | réglages |
| `GET /conversationMessageWebhooklogs` | rend l'identifiant et le mot de passe des webhooks | réglages |
| `GET /reservationWebhooklogs` | rend l'identifiant et le mot de passe des webhooks | réglages |
| `GET /stripe/publishableKey` | clé Stripe d'un formulaire de paiement ; dépréciée | réglages |
| `GET /stripe/publishableKey/{listingMapId}` | clé Stripe d'un formulaire de paiement | réglages |
| `GET /unifiedWebhookId` | rend l'identifiant et le mot de passe des webhooks | réglages |
| `GET /webhooks/conversationMessages` | rend l'identifiant et le mot de passe des webhooks | réglages |
| `GET /webhooks/conversationMessages/{webhookId}` | rend l'identifiant et le mot de passe du webhook | réglages |
| `GET /webhooks/reservations` | rend l'identifiant et le mot de passe des webhooks | réglages |
| `GET /webhooks/reservations/{webhookId}` | rend l'identifiant et le mot de passe du webhook | réglages |
| `GET /webhooks/unifiedWebhooks` | rend l'identifiant et le mot de passe des webhooks | réglages |
| `GET /webhooks/unifiedWebhooks/{webhookId}` | rend l'identifiant et le mot de passe du webhook | réglages |
| `POST /accessTokens` | demande de jeton, tenue par lyxal_connect | réglages |
| `POST /paymentCards/{reservationId}` | reçoit le numéro et le code d'une carte bancaire | réglages |
| `POST /paymentCards/{reservationId}/addPaymentMethodId` | moyen de paiement créé dans le navigateur du voyageur par Stripe | réglages |
| `POST /stripe/createSetupIntent` | rend le secret d'un formulaire de paiement ; dépréciée | réglages |
| `POST /stripe/createSetupIntent/{listingMapId}` | rend le secret d'un formulaire de paiement | réglages |
| `POST /webhooks/conversationMessages` | reçoit un mot de passe et enverrait les messages vers une adresse libre | réglages |
| `POST /webhooks/reservations` | reçoit un mot de passe et enverrait les réservations vers une adresse libre | réglages |
| `POST /webhooks/unifiedWebhooks` | reçoit un mot de passe et enverrait les données vers une adresse libre | réglages |
| `PUT /listings/{listingId}/calendarIntervals` | jusqu'à 200 périodes par appel ; calendar_update modifie une période | réglages |
| `PUT /webhooks/conversationMessages/{webhookId}` | reçoit un mot de passe et enverrait les messages vers une adresse libre | réglages |
| `PUT /webhooks/reservations/{webhookId}` | reçoit un mot de passe et enverrait les réservations vers une adresse libre | réglages |
| `PUT /webhooks/unifiedWebhooks/{unifiedWebhookId}` | reçoit un mot de passe et enverrait les données vers une adresse libre | réglages |

## Écarts depuis la génération précédente

Version `0.1.1` (spécification `v1`) : ajouts ou modifications compatibles.
* Modifiées : `account_tax_list`, `airbnb_cancellation_policy_list`, `auto_payment_rule_list`, `booking_com_cancellation_policy_list`, `finance_calculated_report_get`, `finance_consolidated_report_get`, `finance_field_list`, `finance_formula_list`, `finance_standard_report_get`, `listing_agreement_get`, `listing_fee_list`, `listing_financial_report_get`, `listing_price_setting_get`, `listing_tax_list`, `listing_unit_list`, `marriott_cancellation_policy_list`, `reservation_price_calculate`, `vrbo_cancellation_policy_list`
* En-tête modifié (`connector.json`).

## Points à relire

- [x] `auth` : moyens oauth2_client_credentials : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai account_whoami ; « qui suis-je » account_whoami
- [x] `effects` : POST /finance/report/calculated : effet read imposé par les réglages ; POST /finance/report/consolidated : effet read imposé par les réglages ; POST /finance/report/listingFinancials : effet read imposé par les réglages ; POST /finance/report/standard : effet read imposé par les réglages ; POST /listings/{listingId}/calendar/priceDetails : effet read imposé par les réglages
- [x] `i18n` : clés lyxal_i18n connect.hostaway.name, connect.hostaway.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : POST /listings : propriétés du corps non reprises (réglages [inputs.body_omitted]) : doorSecurityCode, wifiPassword ; POST /reservations : propriétés du corps non reprises (réglages [inputs.body_omitted]) : doorCode, doorCodeInstruction ; PUT /listings/{listingId} : propriétés du corps non reprises (réglages [inputs.body_omitted]) : doorSecurityCode, wifiPassword ; PUT /reservations/{reservationId} : propriétés du corps non reprises (réglages [inputs.body_omitted]) : doorCode, doorCodeInstruction ; finance_calculated_report_get.format : valeur par défaut "csv" (réglages [inputs.defaults]) ; finance_consolidated_report_get.format : valeur par défaut "csv" (réglages [inputs.defaults]) ; finance_standard_report_get.format : valeur par défaut "csv" (réglages [inputs.defaults]) ; listing_financial_report_get.format : valeur par défaut "csv" (réglages [inputs.defaults]) ; reservation_create.currency : règle currency_code déduite du nom ; reservation_price_calculate.version : valeur par défaut 2 (réglages [inputs.defaults]) ; reservation_update.currency : règle currency_code déduite du nom
- [x] `license` : licence de la spécification : aucune : non recopiée dans le dépôt (empreinte dans coverage.md ; relevé de la page du 2026-12-30)
- [x] `output` : finance_calculated_report_get : réponse en texte (output.format) ; finance_consolidated_report_get : réponse en texte (output.format) ; finance_standard_report_get : réponse en texte (output.format) ; listing_financial_report_get : réponse en texte (output.format)
- [x] `pagination` : account_tax_list : liste sans pagination reconnue (none) ; airbnb_cancellation_policy_list : liste sans pagination reconnue (none) ; amenity_list : liste sans pagination reconnue (none) ; auto_payment_rule_list : liste sans pagination reconnue (none) ; bed_type_list : liste sans pagination reconnue (none) ; booking_com_cancellation_policy_list : liste sans pagination reconnue (none) ; calendar_list : liste sans pagination reconnue (none) ; cancellation_policy_list : liste sans pagination reconnue (none) ; coupon_list : liste sans pagination reconnue (none) ; finance_field_list : liste sans pagination reconnue (none) ; finance_formula_list : liste sans pagination reconnue (none) ; listing_agreement_get : liste sans pagination reconnue (none) ; listing_fee_list : liste sans pagination reconnue (none) ; listing_price_setting_get : liste sans pagination reconnue (none) ; listing_tax_list : liste sans pagination reconnue (none) ; listing_unit_list : liste sans pagination reconnue (none) ; marriott_cancellation_policy_list : liste sans pagination reconnue (none) ; message_template_list : liste sans pagination reconnue (none) ; owner_statement_list : liste sans pagination reconnue (none) ; property_type_list : liste sans pagination reconnue (none) ; reservation_conversation_list : liste sans pagination reconnue (none) ; reservation_coupon_list : liste sans pagination reconnue (none) ; reservation_custom_field_list : liste sans pagination reconnue (none) ; reservation_message_template_list : liste sans pagination reconnue (none) ; seasonal_rule_interval_list : liste sans pagination reconnue (none) ; user_group_list : liste sans pagination reconnue (none) ; user_list : liste sans pagination reconnue (none) ; vrbo_cancellation_policy_list : liste sans pagination reconnue (none)
- [x] `rate_limit` : débit déclaré : {"level": "connection", "per_second": 10} (documentation du service) et limites des réponses (4 Mio)
- [x] `secrets` : champs au nom secret acceptés avec leur raison ([secrets.exceptions]) : confirmationCode, doorCodeVendor ; champs secrets retirés des réponses (output.redact) : /result/*/attachments/*/url (1), /result/attachments/*/url (2), ccCvc (1), doorCode (13), doorCodeInstruction (13), doorSecurityCode (4), guestAuthHash (10), guestPortalUrl (10), icalKey (2), rentalAgreementFileUrl (10), verificationCode (2), wifiPassword (4) ; entrées au nom secret acceptées avec leur raison ([secrets.inputs]) : door_code_vendor
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : calendar_update, cancellation_policy_create, cancellation_policy_delete, cancellation_policy_update, conversation_message_send, custom_field_delete, expense_create, expense_delete, expense_update, finance_field_update, listing_agreement_create, listing_agreement_delete, listing_agreement_duplicate, listing_agreement_update, listing_airbnb_export, listing_create, listing_delete, listing_fee_create, listing_fee_delete, listing_fee_update, listing_price_setting_update, listing_update, offline_charge_create, offline_charge_refund, offline_charge_update, payment_card_report_invalid, payment_card_set_default, reservation_cancel, reservation_cancel_invalid_card, reservation_coupon_create, reservation_create, reservation_delete, reservation_no_show_report, reservation_update, review_respond, task_delete
