# Couverture du connecteur `systeme_io`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : Systeme.io Public API, version `1.0.0` (OpenAPI 3.1.0)
* Empreinte de la spécification : `sha256:9d51d8634b1ce02bf2ad8e5243b5857b7ea68729972531fb24a5428877de7592`
* Source : https://developer.systeme.io/reference (descriptions OpenAPI publiques, relevées en décembre 2026)
* Licence de la spécification : aucune licence déclarée par les descriptions : non recopiées dans le dépôt (sha256 du fichier réuni d4d6af364c1252bcb43811e938e8fc58b7a3262001a662b268e3b7809b2cd7c3), lues pour les noms, chemins et schémas
* Version du connecteur : `0.1.0`
* Opérations : 172 générées, 23 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `automation` | `automation_rule_create` | `POST /automation/rules` | write | — | http_status |
| `automation` | `automation_rule_delete` | `DELETE /automation/rules/{id}` | write | — | http_status |
| `automation` | `automation_rule_get` | `GET /automation/rules/{id}` | read | — | http_status |
| `automation` | `automation_rule_list` | `GET /automation/rules` | read | cursor_param | http_status |
| `automation` | `automation_rule_update` | `PATCH /automation/rules/{id}` | write | — | http_status |
| `booking_calendar` | `booking_list` | `GET /booking-calendar/bookings` | read | cursor_param | http_status |
| `booking_calendar` | `calendar_event_create` | `POST /booking-calendar/events` | write | — | http_status |
| `booking_calendar` | `calendar_event_delete` | `DELETE /booking-calendar/events/{eventId}` | write | — | http_status |
| `booking_calendar` | `calendar_event_get` | `GET /booking-calendar/events/{eventId}` | read | — | http_status |
| `booking_calendar` | `calendar_event_list` | `GET /booking-calendar/events` | read | cursor_param | http_status |
| `booking_calendar` | `calendar_event_update` | `PATCH /booking-calendar/events/{eventId}` | write | — | http_status |
| `booking_calendar` | `user_availability_create` | `POST /booking-calendar/user-availability` | write | — | http_status |
| `booking_calendar` | `user_availability_get` | `GET /booking-calendar/user-availability` | read | — | http_status |
| `booking_calendar` | `user_availability_update` | `PATCH /booking-calendar/user-availability` | write | — | http_status |
| `community` | `community_create` | `POST /community/communities` | write | — | http_status |
| `community` | `community_delete` | `DELETE /community/communities/{id}` | write | — | http_status |
| `community` | `community_get` | `GET /community/communities/{id}` | read | — | http_status |
| `community` | `community_list` | `GET /community/communities` | read | cursor_param | http_status |
| `community` | `community_membership_create` | `POST /community/communities/{communityId}/memberships` | write | — | http_status |
| `community` | `community_membership_delete` | `DELETE /community/memberships/{id}` | write | — | http_status |
| `community` | `community_membership_list` | `GET /community/memberships` | read | cursor_param | http_status |
| `community` | `community_post_attachment_create` | `POST /community/post-attachments` | write | — | http_status |
| `community` | `community_post_attachment_delete` | `DELETE /community/post-attachments/{attachmentId}` | write | — | http_status |
| `community` | `community_post_attachment_list` | `GET /community/posts/{postId}/attachments` | read | — | http_status |
| `community` | `community_post_attachment_update` | `PATCH /community/post-attachments/{attachmentId}` | write | — | http_status |
| `community` | `community_post_create` | `POST /community/communities/{communityId}/posts` | write | — | http_status |
| `community` | `community_post_delete` | `DELETE /community/posts/{postId}` | write | — | http_status |
| `community` | `community_post_get` | `GET /community/posts/{postId}` | read | — | http_status |
| `community` | `community_post_list` | `GET /community/communities/{communityId}/posts` | read | cursor_param | http_status |
| `community` | `community_post_pin` | `POST /community/posts/{postId}/pins/{source}` | write | — | http_status |
| `community` | `community_post_publish` | `POST /community/posts/{postId}/publish` | write | — | http_status |
| `community` | `community_post_unpin` | `DELETE /community/posts/{postId}/pins/{source}` | write | — | http_status |
| `community` | `community_post_update` | `PATCH /community/posts/{postId}` | write | — | http_status |
| `community` | `community_topic_create` | `POST /community/communities/{communityId}/topics` | write | — | http_status |
| `community` | `community_topic_delete` | `DELETE /community/topics/{topicId}` | write | — | http_status |
| `community` | `community_topic_get` | `GET /community/topics/{topicId}` | read | — | http_status |
| `community` | `community_topic_list` | `GET /community/communities/{communityId}/topics` | read | cursor_param | http_status |
| `community` | `community_topic_update` | `PATCH /community/topics/{topicId}` | write | — | http_status |
| `community` | `community_update` | `PATCH /community/communities/{id}` | write | — | http_status |
| `contact` | `contact_create` | `POST /contacts` | write | — | http_status |
| `contact` | `contact_delete` | `DELETE /contacts/{id}` | write | — | http_status |
| `contact` | `contact_get` | `GET /contacts/{id}` | read | — | http_status |
| `contact` | `contact_list` | `GET /contacts` | read | cursor_param | http_status |
| `contact` | `contact_tag_add` | `POST /contacts/{id}/tags` | write | — | http_status |
| `contact` | `contact_tag_remove` | `DELETE /contacts/{id}/tags/{tagId}` | write | — | http_status |
| `contact` | `contact_update` | `PATCH /contacts/{id}` | write | — | http_status |
| `contact_field` | `contact_field_create` | `POST /contact_fields` | write | — | http_status |
| `contact_field` | `contact_field_delete` | `DELETE /contact_fields/{slug}` | write | — | http_status |
| `contact_field` | `contact_field_list` | `GET /contact_fields` | read | — | http_status |
| `contact_field` | `contact_field_update` | `PATCH /contact_fields/{slug}` | write | — | http_status |
| `domains` | `domain_list` | `GET /domains` | read | cursor_param | http_status |
| `files` | `file_list` | `GET /files` | read | cursor_param | http_status |
| `funnels` | `funnel_create` | `POST /funnels` | write | — | http_status |
| `funnels` | `funnel_get` | `GET /funnels/{id}` | read | — | http_status |
| `funnels` | `funnel_list` | `GET /funnels` | read | cursor_param | http_status |
| `funnels` | `funnel_step_create` | `POST /funnels/{funnelId}/steps` | write | — | http_status |
| `funnels` | `funnel_step_get` | `GET /funnel-steps/{id}` | read | — | http_status |
| `funnels` | `funnel_step_list` | `GET /funnels/{funnelId}/steps` | read | cursor_param | http_status |
| `funnels` | `funnel_step_move` | `POST /funnel-steps/{id}/change-position` | write | — | http_status |
| `funnels` | `funnel_step_search` | `GET /funnels/steps` | read | cursor_param | http_status |
| `mailing` | `address_automation_email_create` | `POST /mailing/automation-emails-to-specific-address` | write | — | http_status |
| `mailing` | `address_automation_email_get` | `GET /mailing/automation-emails-to-specific-address/{id}` | read | — | http_status |
| `mailing` | `address_automation_email_list` | `GET /mailing/automation-emails-to-specific-address` | read | cursor_param | http_status |
| `mailing` | `address_automation_email_update` | `PATCH /mailing/automation-emails-to-specific-address/{id}` | write | — | http_status |
| `mailing` | `automation_email_create` | `POST /mailing/automation-emails` | write | — | http_status |
| `mailing` | `automation_email_get` | `GET /mailing/automation-emails/{id}` | read | — | http_status |
| `mailing` | `automation_email_list` | `GET /mailing/automation-emails` | read | cursor_param | http_status |
| `mailing` | `automation_email_recipient_list` | `GET /mailing/automation-emails/{id}/statistics/recipients` | read | cursor_param | http_status |
| `mailing` | `automation_email_statistics_get` | `GET /mailing/automation-emails/{id}/statistics` | read | — | http_status |
| `mailing` | `automation_email_statistics_list` | `GET /mailing/statistics/automation-emails` | read | cursor_param | http_status |
| `mailing` | `automation_email_statistics_summary_get` | `GET /mailing/statistics/automation-emails/summary` | read | — | http_status |
| `mailing` | `automation_email_update` | `PATCH /mailing/automation-emails/{id}` | write | — | http_status |
| `mailing` | `campaign_create` | `POST /mailing/campaigns` | write | — | http_status |
| `mailing` | `campaign_delete` | `DELETE /mailing/campaigns/{id}` | write | — | http_status |
| `mailing` | `campaign_get` | `GET /mailing/campaigns/{id}` | read | — | http_status |
| `mailing` | `campaign_list` | `GET /mailing/campaigns` | read | cursor_param | http_status |
| `mailing` | `campaign_step_create` | `POST /mailing/campaigns/{campaignId}/steps` | write | — | http_status |
| `mailing` | `campaign_step_delete` | `DELETE /mailing/campaign-steps/{id}` | write | — | http_status |
| `mailing` | `campaign_step_get` | `GET /mailing/campaign-steps/{id}` | read | — | http_status |
| `mailing` | `campaign_step_list` | `GET /mailing/campaigns/{campaignId}/steps` | read | — | http_status |
| `mailing` | `campaign_step_recipient_list` | `GET /mailing/campaign-steps/{id}/statistics/recipients` | read | cursor_param | http_status |
| `mailing` | `campaign_step_send_test` | `POST /mailing/campaign-steps/{id}/send-test` | write | — | http_status |
| `mailing` | `campaign_step_statistics_get` | `GET /mailing/campaign-steps/{id}/statistics` | read | — | http_status |
| `mailing` | `campaign_step_statistics_list` | `GET /mailing/statistics/campaign-steps` | read | cursor_param | http_status |
| `mailing` | `campaign_step_statistics_summary_get` | `GET /mailing/statistics/campaign-steps/summary` | read | — | http_status |
| `mailing` | `campaign_step_update` | `PATCH /mailing/campaign-steps/{id}` | write | — | http_status |
| `mailing` | `campaign_update` | `PATCH /mailing/campaigns/{id}` | write | — | http_status |
| `mailing` | `newsletter_create` | `POST /mailing/newsletters` | write | — | http_status |
| `mailing` | `newsletter_delete` | `DELETE /mailing/newsletters/{id}` | write | — | http_status |
| `mailing` | `newsletter_excluded_tag_list` | `GET /mailing/newsletters/{id}/excluded-tags` | read | cursor_param | http_status |
| `mailing` | `newsletter_excluded_tag_replace` | `PUT /mailing/newsletters/{id}/excluded-tags` | write | — | http_status |
| `mailing` | `newsletter_get` | `GET /mailing/newsletters/{id}` | read | — | http_status |
| `mailing` | `newsletter_included_tag_list` | `GET /mailing/newsletters/{id}/included-tags` | read | cursor_param | http_status |
| `mailing` | `newsletter_included_tag_replace` | `PUT /mailing/newsletters/{id}/included-tags` | write | — | http_status |
| `mailing` | `newsletter_list` | `GET /mailing/newsletters` | read | cursor_param | http_status |
| `mailing` | `newsletter_recipient_list` | `GET /mailing/newsletters/{id}/statistics/recipients` | read | cursor_param | http_status |
| `mailing` | `newsletter_schedule_get` | `GET /mailing/newsletters/{id}/schedule` | read | — | http_status |
| `mailing` | `newsletter_schedule_update` | `PUT /mailing/newsletters/{id}/schedule` | write | — | http_status |
| `mailing` | `newsletter_send` | `POST /mailing/newsletters/{id}/send` | write | — | http_status |
| `mailing` | `newsletter_send_test` | `POST /mailing/newsletters/{id}/send-test` | write | — | http_status |
| `mailing` | `newsletter_statistics_get` | `GET /mailing/newsletters/{id}/statistics` | read | — | http_status |
| `mailing` | `newsletter_statistics_list` | `GET /mailing/statistics/newsletters` | read | cursor_param | http_status |
| `mailing` | `newsletter_statistics_summary_get` | `GET /mailing/statistics/newsletters/summary` | read | — | http_status |
| `mailing` | `newsletter_update` | `PATCH /mailing/newsletters/{id}` | write | — | http_status |
| `payment` | `coupon_create` | `POST /payment/coupons` | write | — | http_status |
| `payment` | `coupon_delete` | `DELETE /payment/coupons/{id}` | write | — | http_status |
| `payment` | `coupon_get` | `GET /payment/coupons/{id}` | read | — | http_status |
| `payment` | `coupon_list` | `GET /payment/coupons` | read | cursor_param | http_status |
| `payment` | `coupon_update` | `PATCH /payment/coupons/{id}` | write | — | http_status |
| `payment` | `digital_product_create` | `POST /payment/digital-products` | write | — | http_status |
| `payment` | `digital_product_delete` | `DELETE /payment/digital-products/{id}` | write | — | http_status |
| `payment` | `digital_product_get` | `GET /payment/digital-products/{id}` | read | — | http_status |
| `payment` | `digital_product_list` | `GET /payment/digital-products` | read | cursor_param | http_status |
| `payment` | `digital_product_update` | `PATCH /payment/digital-products/{id}` | write | — | http_status |
| `payment` | `offer_create` | `POST /payment/offers` | write | — | http_status |
| `payment` | `offer_get` | `GET /payment/offers/{id}` | read | — | http_status |
| `payment` | `offer_update` | `PATCH /payment/offers/{id}` | write | — | http_status |
| `payment` | `payment_method_get` | `GET /payment/sale-settings/payment-methods/{currency}` | read | — | http_status |
| `payment` | `physical_product_create` | `POST /payment/physical-products` | write | — | http_status |
| `payment` | `physical_product_delete` | `DELETE /payment/physical-products/{id}` | write | — | http_status |
| `payment` | `physical_product_get` | `GET /payment/physical-products/{id}` | read | — | http_status |
| `payment` | `physical_product_list` | `GET /payment/physical-products` | read | cursor_param | http_status |
| `payment` | `physical_product_update` | `PATCH /payment/physical-products/{id}` | write | — | http_status |
| `payment` | `price_plan_create` | `POST /payment/price-plans` | write | — | http_status |
| `payment` | `price_plan_delete` | `DELETE /payment/price-plans/{id}` | write | — | http_status |
| `payment` | `price_plan_get` | `GET /payment/price-plans/{id}` | read | — | http_status |
| `payment` | `price_plan_list` | `GET /payment/price-plans` | read | cursor_param | http_status |
| `payment` | `price_plan_update` | `PATCH /payment/price-plans/{id}` | write | — | http_status |
| `payment` | `sale_setting_get` | `GET /payment/sale-settings/{externalId}` | read | — | http_status |
| `payment` | `sale_setting_update` | `PATCH /payment/sale-settings/{externalId}` | write | — | http_status |
| `payment` | `subscription_list` | `GET /payment/subscriptions` | read | cursor_param | http_status |
| `school` | `course_activate` | `POST /school/courses/{id}/activate` | write | — | http_status |
| `school` | `course_content_list` | `GET /school/courses/{courseId}/modules-with-lectures` | read | cursor_param | http_status |
| `school` | `course_create` | `POST /school/courses/classic` | write | — | http_status |
| `school` | `course_deactivate` | `POST /school/courses/{id}/deactivate` | write | — | http_status |
| `school` | `course_delete` | `DELETE /school/courses/{id}` | write | — | http_status |
| `school` | `course_get` | `GET /school/courses/{id}` | read | — | http_status |
| `school` | `course_list` | `GET /school/courses` | read | cursor_param | http_status |
| `school` | `course_module_create` | `POST /school/courses/{courseId}/modules` | write | — | http_status |
| `school` | `course_module_delete` | `DELETE /school/course-modules/{moduleId}` | write | — | http_status |
| `school` | `course_module_get` | `GET /school/course-modules/{moduleId}` | read | — | http_status |
| `school` | `course_module_list` | `GET /school/course-modules` | read | cursor_param | http_status |
| `school` | `course_module_update` | `PATCH /school/course-modules/{moduleId}` | write | — | http_status |
| `school` | `course_theme_list` | `GET /school/course-themes` | read | cursor_param | http_status |
| `school` | `course_update` | `PATCH /school/courses/{id}` | write | — | http_status |
| `school` | `enrollment_create` | `POST /school/courses/{courseId}/enrollments` | write | — | http_status |
| `school` | `enrollment_delete` | `DELETE /school/enrollments/{id}` | write | — | http_status |
| `school` | `enrollment_list` | `GET /school/enrollments` | read | cursor_param | http_status |
| `school` | `lecture_activate` | `POST /school/lectures/{lectureId}/activate` | write | — | http_status |
| `school` | `lecture_create` | `POST /school/modules/{moduleId}/classic-lectures` | write | — | http_status |
| `school` | `lecture_deactivate` | `POST /school/lectures/{lectureId}/deactivate` | write | — | http_status |
| `school` | `lecture_delete` | `DELETE /school/lectures/{lectureId}` | write | — | http_status |
| `school` | `lecture_get` | `GET /school/lectures/{lectureId}` | read | — | http_status |
| `school` | `lecture_update` | `PATCH /school/lectures/{lectureId}` | write | — | http_status |
| `sms` | `sms_message_service_list` | `GET /sms/message-services` | read | — | http_status |
| `sms` | `sms_phone_number_list` | `GET /sms/phone-numbers` | read | — | http_status |
| `sms` | `sms_template_create` | `POST /sms/templates` | write | — | http_status |
| `sms` | `sms_template_delete` | `DELETE /sms/templates/{templateId}` | write | — | http_status |
| `sms` | `sms_template_get` | `GET /sms/templates/{templateId}` | read | — | http_status |
| `sms` | `sms_template_list` | `GET /sms/templates` | read | cursor_param | http_status |
| `sms` | `sms_template_update` | `PATCH /sms/templates/{templateId}` | write | — | http_status |
| `subscription` | `subscription_cancel` | `POST /payment/subscriptions/{id}/cancel` | write | — | http_status |
| `tag` | `tag_create` | `POST /tags` | write | — | http_status |
| `tag` | `tag_delete` | `DELETE /tags/{id}` | write | — | http_status |
| `tag` | `tag_get` | `GET /tags/{id}` | read | — | http_status |
| `tag` | `tag_list` | `GET /tags` | read | cursor_param | http_status |
| `tag` | `tag_update` | `PUT /tags/{id}` | write | — | http_status |
| `workflows` | `workflow_step_create` | `POST /workflows/{workflowId}/steps` | write | — | http_status |
| `workflows` | `workflow_step_delete` | `DELETE /workflow-steps/{id}` | write | — | http_status |
| `workflows` | `workflow_step_list` | `GET /workflows/{workflowId}/steps` | read | cursor_param | http_status |
| `workflows` | `workflow_step_update` | `PUT /workflow-steps/{id}` | write | — | http_status |
| `workspace` | `workspace_member_list` | `GET /workspace/members` | read | — | http_status |

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `DELETE /webhooks/{id}` | webhooks réglés dans systeme.io | réglages |
| `GET /docs/ai-theme-schema` | documentation, pas une donnée | réglages |
| `GET /docs/courses` | documentation, pas une donnée | réglages |
| `GET /docs/email-template` | documentation, pas une donnée | réglages |
| `GET /docs/funnels` | documentation, pas une donnée | réglages |
| `GET /docs/mailing-html-guide` | documentation, pas une donnée | réglages |
| `GET /docs/mailing-json-schema` | documentation, pas une donnée | réglages |
| `GET /docs/page-content-guide` | documentation, pas une donnée | réglages |
| `GET /docs/page-edit-guide` | documentation, pas une donnée | réglages |
| `GET /docs/page-schema` | documentation, pas une donnée | réglages |
| `GET /docs/page-template` | documentation, pas une donnée | réglages |
| `GET /docs/payment` | documentation, pas une donnée | réglages |
| `GET /sms/twilio-account` | identifiant du compte Twilio relié | réglages |
| `GET /webhooks` | adresses de rappel : à voir dans systeme.io | réglages |
| `GET /webhooks/{id}` | adresse de rappel : à voir dans systeme.io | réglages |
| `PATCH /webhooks/{id}` | reçoit le secret de signature du webhook : à modifier dans systeme.io | réglages |
| `POST /page-editor/page-schema` | dépréciée par le service | réglages |
| `POST /page-editor/page-template` | éditeur de pages : contenu propre à l'interface de systeme.io | réglages |
| `POST /webhooks` | reçoit le secret de signature du webhook : à créer dans systeme.io | réglages |
| `PUT /mailing/newsletters/{id}` | dépréciée par le service (PATCH) | réglages |
| `PUT /page-editor/pages/{id}/save` | éditeur de pages : contenu propre à l'interface de systeme.io | réglages |
| `PUT /pages/{pageId}/content/from-template` | éditeur de pages : contenu propre à l'interface de systeme.io | réglages |
| `PUT /payment/coupons/{id}` | dépréciée par le service (PATCH) | réglages |

## Écarts depuis la génération précédente

Première génération (version `0.1.0`, spécification `1.0.0`).

## Points à relire

- [x] `auth` : moyens api_key_header : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai tag_list ; « qui suis-je » absent
- [x] `core` : règle manquante du Core (signalée au CTO, non ajoutée) : uuid en texte (la règle uuid du Core n'accepte qu'un UUID natif) : remplacé par regex
- [x] `i18n` : clés lyxal_i18n connect.systeme_io.name, connect.systeme_io.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : address_automation_email_create.content.bodyHtml : longueur admise 1000000 (réglages [inputs.text_lengths]) ; address_automation_email_update.content.bodyHtml : longueur admise 1000000 (réglages [inputs.text_lengths]) ; automation_email_create.content.bodyHtml : longueur admise 1000000 (réglages [inputs.text_lengths]) ; automation_email_update.content.bodyHtml : longueur admise 1000000 (réglages [inputs.text_lengths]) ; campaign_step_create.content.bodyHtml : longueur admise 1000000 (réglages [inputs.text_lengths]) ; campaign_step_update.content.bodyHtml : longueur admise 1000000 (réglages [inputs.text_lengths]) ; community_post_create.requests[].content : longueur admise 65536 (réglages [inputs.text_lengths]) ; course_update.description : longueur admise 65536 (réglages [inputs.text_lengths]) ; newsletter_create.content.bodyHtml : longueur admise 1000000 (réglages [inputs.text_lengths]) ; newsletter_update.content.bodyHtml : longueur admise 1000000 (réglages [inputs.text_lengths]) ; physical_product_create.description : longueur admise 65536 (réglages [inputs.text_lengths]) ; physical_product_update.description : longueur admise 65536 (réglages [inputs.text_lengths])
- [x] `license` : licence de la spécification : aucune licence déclarée par les descriptions : non recopiées dans le dépôt (sha256 du fichier réuni d4d6af364c1252bcb43811e938e8fc58b7a3262001a662b268e3b7809b2cd7c3), lues pour les noms, chemins et schémas
- [x] `output` : automation_email_statistics_summary_get : réponse entière (summary, timezone à côté de byDay) ; campaign_step_statistics_summary_get : réponse entière (summary, timezone à côté de byDay) ; newsletter_statistics_summary_get : réponse entière (summary, timezone à côté de byDay)
- [x] `pagination` : campaign_step_list : liste sans pagination reconnue (none) ; community_post_attachment_list : liste sans pagination reconnue (none) ; contact_field_list : liste sans pagination reconnue (none) ; sms_message_service_list : liste sans pagination reconnue (none) ; sms_phone_number_list : liste sans pagination reconnue (none) ; workspace_member_list : liste sans pagination reconnue (none)
- [x] `rate_limit` : débit non déclaré (documentation du service) et limites des réponses (4 Mio)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : automation_rule_create, automation_rule_delete, automation_rule_update, calendar_event_delete, campaign_delete, campaign_step_delete, campaign_step_send_test, community_delete, community_membership_create, community_membership_delete, community_post_attachment_delete, community_post_delete, community_post_unpin, community_topic_delete, contact_delete, contact_field_delete, contact_tag_remove, coupon_create, coupon_delete, coupon_update, course_delete, course_module_delete, digital_product_create, digital_product_delete, digital_product_update, enrollment_create, enrollment_delete, lecture_delete, newsletter_delete, newsletter_schedule_update, newsletter_send, newsletter_send_test, offer_create, offer_update, physical_product_create, physical_product_delete, physical_product_update, price_plan_create, price_plan_delete, price_plan_update, sale_setting_update, sms_template_delete, subscription_cancel, tag_delete, workflow_step_create, workflow_step_delete, workflow_step_update
