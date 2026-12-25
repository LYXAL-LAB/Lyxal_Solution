# Couverture du connecteur `pipedrive`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : 2 descriptions OpenAPI, version `1.0.0, 2.0.0` (OpenAPI en 2 fichiers)
* Empreinte de la spécification : `sha256:cde0c2c6c6a7237bea53f9fcaf18b634095435a226924f90604e2f40ca63ceef`
* Source : https://developers.pipedrive.com/docs/api/v1/openapi.yaml et openapi-v2.yaml (non recopiées)
* Licence de la spécification : aucune licence déclarée : non recopiée dans le dépôt, lue pour les noms, chemins et schémas
* Version du connecteur : `0.1.0`
* Opérations : 261 générées, 117 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `activities` | `activity_create` | `POST /v2/activities` | write | — | success_code |
| `activities` | `activity_delete` | `DELETE /v2/activities/{id}` | write | — | success_code |
| `activities` | `activity_field_get` | `GET /v2/activityFields/{field_code}` | read | — | success_code |
| `activities` | `activity_field_list` | `GET /v2/activityFields` | read | cursor_param | success_code |
| `activities` | `activity_get` | `GET /v2/activities/{id}` | read | — | success_code |
| `activities` | `activity_list` | `GET /v2/activities` | read | cursor_param | success_code |
| `activities` | `activity_type_create` | `POST /v1/activityTypes` | write | — | success_code |
| `activities` | `activity_type_delete` | `DELETE /v1/activityTypes/{id}` | write | — | success_code |
| `activities` | `activity_type_list` | `GET /v1/activityTypes` | read | — | success_code |
| `activities` | `activity_type_update` | `PUT /v1/activityTypes/{id}` | write | — | success_code |
| `activities` | `activity_update` | `PATCH /v2/activities/{id}` | write | — | success_code |
| `deal_fields` | `deal_field_create` | `POST /v2/dealFields` | write | — | success_code |
| `deal_fields` | `deal_field_delete` | `DELETE /v2/dealFields/{field_code}` | write | — | success_code |
| `deal_fields` | `deal_field_get` | `GET /v2/dealFields/{field_code}` | read | — | success_code |
| `deal_fields` | `deal_field_list` | `GET /v2/dealFields` | read | cursor_param | success_code |
| `deal_fields` | `deal_field_options_add` | `POST /v2/dealFields/{field_code}/options` | write | — | success_code |
| `deal_fields` | `deal_field_options_delete` | `DELETE /v2/dealFields/{field_code}/options` | write | — | success_code |
| `deal_fields` | `deal_field_options_update` | `PATCH /v2/dealFields/{field_code}/options` | write | — | success_code |
| `deal_fields` | `deal_field_update` | `PATCH /v2/dealFields/{field_code}` | write | — | success_code |
| `deal_fields` | `deal_product_field_create` | `POST /v2/dealProductFields` | write | — | success_code |
| `deal_fields` | `deal_product_field_delete` | `DELETE /v2/dealProductFields/{field_code}` | write | — | success_code |
| `deal_fields` | `deal_product_field_get` | `GET /v2/dealProductFields/{field_code}` | read | — | success_code |
| `deal_fields` | `deal_product_field_list` | `GET /v2/dealProductFields` | read | cursor_param | success_code |
| `deal_fields` | `deal_product_field_options_add` | `POST /v2/dealProductFields/{field_code}/options` | write | — | success_code |
| `deal_fields` | `deal_product_field_options_delete` | `DELETE /v2/dealProductFields/{field_code}/options` | write | — | success_code |
| `deal_fields` | `deal_product_field_options_update` | `PATCH /v2/dealProductFields/{field_code}/options` | write | — | success_code |
| `deal_fields` | `deal_product_field_update` | `PATCH /v2/dealProductFields/{field_code}` | write | — | success_code |
| `deals` | `deal_archived_list` | `GET /v2/deals/archived` | read | cursor_param | success_code |
| `deals` | `deal_changelog_list` | `GET /v1/deals/{id}/changelog` | read | cursor_param | success_code |
| `deals` | `deal_conversion_status_get` | `GET /v2/deals/{id}/convert/status/{conversion_id}` | read | — | success_code |
| `deals` | `deal_create` | `POST /v2/deals` | write | — | success_code |
| `deals` | `deal_delete` | `DELETE /v2/deals/{id}` | write | — | success_code |
| `deals` | `deal_discount_add` | `POST /v2/deals/{id}/discounts` | write | — | success_code |
| `deals` | `deal_discount_delete` | `DELETE /v2/deals/{id}/discounts/{discount_id}` | write | — | success_code |
| `deals` | `deal_discount_list` | `GET /v2/deals/{id}/discounts` | read | — | success_code |
| `deals` | `deal_discount_update` | `PATCH /v2/deals/{id}/discounts/{discount_id}` | write | — | success_code |
| `deals` | `deal_duplicate` | `POST /v1/deals/{id}/duplicate` | write | — | success_code |
| `deals` | `deal_file_list` | `GET /v1/deals/{id}/files` | read | cursor_param | success_code |
| `deals` | `deal_follower_add` | `POST /v2/deals/{id}/followers` | write | — | success_code |
| `deals` | `deal_follower_changelog_list` | `GET /v2/deals/{id}/followers/changelog` | read | cursor_param | success_code |
| `deals` | `deal_follower_delete` | `DELETE /v2/deals/{id}/followers/{follower_id}` | write | — | success_code |
| `deals` | `deal_follower_list` | `GET /v2/deals/{id}/followers` | read | cursor_param | success_code |
| `deals` | `deal_get` | `GET /v2/deals/{id}` | read | — | success_code |
| `deals` | `deal_installment_add` | `POST /v2/deals/{id}/installments` | write | — | success_code |
| `deals` | `deal_installment_delete` | `DELETE /v2/deals/{id}/installments/{installment_id}` | write | — | success_code |
| `deals` | `deal_installment_list` | `GET /v2/deals/installments` | read | cursor_param | success_code |
| `deals` | `deal_installment_update` | `PATCH /v2/deals/{id}/installments/{installment_id}` | write | — | success_code |
| `deals` | `deal_lead_convert` | `POST /v2/deals/{id}/convert/lead` | write | — | success_code |
| `deals` | `deal_list` | `GET /v2/deals` | read | cursor_param | success_code |
| `deals` | `deal_mail_message_list` | `GET /v1/deals/{id}/mailMessages` | read | cursor_param | success_code |
| `deals` | `deal_merge` | `PUT /v1/deals/{id}/merge` | write | — | success_code |
| `deals` | `deal_participant_add` | `POST /v1/deals/{id}/participants` | write | — | success_code |
| `deals` | `deal_participant_changelog_list` | `GET /v1/deals/{id}/participantsChangelog` | read | cursor_param | success_code |
| `deals` | `deal_participant_delete` | `DELETE /v1/deals/{id}/participants/{deal_participant_id}` | write | — | success_code |
| `deals` | `deal_participant_list` | `GET /v1/deals/{id}/participants` | read | cursor_param | success_code |
| `deals` | `deal_permitted_user_list` | `GET /v1/deals/{id}/permittedUsers` | read | — | success_code |
| `deals` | `deal_product_add` | `POST /v2/deals/{id}/products` | write | — | success_code |
| `deals` | `deal_product_delete` | `DELETE /v2/deals/{id}/products/{product_attachment_id}` | write | — | success_code |
| `deals` | `deal_product_list` | `GET /v2/deals/{id}/products` | read | cursor_param | success_code |
| `deals` | `deal_product_search` | `GET /v2/deals/products` | read | cursor_param | success_code |
| `deals` | `deal_product_update` | `PATCH /v2/deals/{id}/products/{product_attachment_id}` | write | — | success_code |
| `deals` | `deal_search` | `GET /v2/deals/search` | read | cursor_param | success_code |
| `deals` | `deal_summary_get` | `GET /v1/deals/summary` | read | — | success_code |
| `deals` | `deal_timeline_get` | `GET /v1/deals/timeline` | read | — | success_code |
| `deals` | `deal_update` | `PATCH /v2/deals/{id}` | write | — | success_code |
| `deals` | `deal_update_list` | `GET /v1/deals/{id}/flow` | read | cursor_param | success_code |
| `files` | `file_delete` | `DELETE /v1/files/{id}` | write | — | success_code |
| `files` | `file_download` | `GET /v1/files/{id}/download` | read | — | success_code |
| `files` | `file_get` | `GET /v1/files/{id}` | read | — | success_code |
| `files` | `file_list` | `GET /v1/files` | read | cursor_param | success_code |
| `files` | `file_remote_create` | `POST /v1/files/remote` | write | — | success_code |
| `files` | `file_remote_link` | `POST /v1/files/remoteLink` | write | — | success_code |
| `files` | `file_update` | `PUT /v1/files/{id}` | write | — | success_code |
| `filters` | `filter_create` | `POST /v1/filters` | write | — | success_code |
| `filters` | `filter_delete` | `DELETE /v1/filters/{id}` | write | — | success_code |
| `filters` | `filter_get` | `GET /v1/filters/{id}` | read | — | success_code |
| `filters` | `filter_helper_get` | `GET /v1/filters/helpers` | read | — | success_code |
| `filters` | `filter_list` | `GET /v1/filters` | read | — | success_code |
| `filters` | `filter_update` | `PUT /v1/filters/{id}` | write | — | success_code |
| `goals` | `goal_create` | `POST /v1/goals` | write | — | success_code |
| `goals` | `goal_delete` | `DELETE /v1/goals/{id}` | write | — | success_code |
| `goals` | `goal_result_get` | `GET /v1/goals/{id}/results` | read | — | success_code |
| `goals` | `goal_search` | `GET /v1/goals/find` | read | — | success_code |
| `goals` | `goal_update` | `PUT /v1/goals/{id}` | write | — | success_code |
| `leads` | `lead_archived_list` | `GET /v1/leads/archived` | read | cursor_param | success_code |
| `leads` | `lead_conversion_status_get` | `GET /v2/leads/{id}/convert/status/{conversion_id}` | read | — | success_code |
| `leads` | `lead_create` | `POST /v1/leads` | write | — | success_code |
| `leads` | `lead_deal_convert` | `POST /v2/leads/{id}/convert/deal` | write | — | success_code |
| `leads` | `lead_delete` | `DELETE /v1/leads/{id}` | write | — | success_code |
| `leads` | `lead_field_list` | `GET /v1/leadFields` | read | cursor_param | success_code |
| `leads` | `lead_get` | `GET /v1/leads/{id}` | read | — | success_code |
| `leads` | `lead_label_create` | `POST /v1/leadLabels` | write | — | success_code |
| `leads` | `lead_label_delete` | `DELETE /v1/leadLabels/{id}` | write | — | success_code |
| `leads` | `lead_label_list` | `GET /v1/leadLabels` | read | — | success_code |
| `leads` | `lead_label_update` | `PATCH /v1/leadLabels/{id}` | write | — | success_code |
| `leads` | `lead_list` | `GET /v1/leads` | read | cursor_param | success_code |
| `leads` | `lead_permitted_user_list` | `GET /v1/leads/{id}/permittedUsers` | read | — | success_code |
| `leads` | `lead_search` | `GET /v2/leads/search` | read | cursor_param | success_code |
| `leads` | `lead_source_list` | `GET /v1/leadSources` | read | — | success_code |
| `leads` | `lead_update` | `PATCH /v1/leads/{id}` | write | — | success_code |
| `mailbox` | `mail_message_get` | `GET /v1/mailbox/mailMessages/{id}` | read | — | success_code |
| `mailbox` | `mail_thread_delete` | `DELETE /v1/mailbox/mailThreads/{id}` | write | — | success_code |
| `mailbox` | `mail_thread_get` | `GET /v1/mailbox/mailThreads/{id}` | read | — | success_code |
| `mailbox` | `mail_thread_list` | `GET /v1/mailbox/mailThreads` | read | cursor_param | success_code |
| `mailbox` | `mail_thread_mail_message_list` | `GET /v1/mailbox/mailThreads/{id}/mailMessages` | read | — | success_code |
| `mailbox` | `mail_thread_update` | `PUT /v1/mailbox/mailThreads/{id}` | write | — | success_code |
| `notes` | `note_comment_add` | `POST /v1/notes/{id}/comments` | write | — | success_code |
| `notes` | `note_comment_delete` | `DELETE /v1/notes/{id}/comments/{commentId}` | write | — | success_code |
| `notes` | `note_comment_get` | `GET /v1/notes/{id}/comments/{commentId}` | read | — | success_code |
| `notes` | `note_comment_list` | `GET /v1/notes/{id}/comments` | read | cursor_param | success_code |
| `notes` | `note_comment_update` | `PUT /v1/notes/{id}/comments/{commentId}` | write | — | success_code |
| `notes` | `note_create` | `POST /v1/notes` | write | — | success_code |
| `notes` | `note_delete` | `DELETE /v1/notes/{id}` | write | — | success_code |
| `notes` | `note_get` | `GET /v1/notes/{id}` | read | — | success_code |
| `notes` | `note_list` | `GET /v1/notes` | read | cursor_param | success_code |
| `notes` | `note_update` | `PUT /v1/notes/{id}` | write | — | success_code |
| `organizations` | `organization_changelog_list` | `GET /v1/organizations/{id}/changelog` | read | cursor_param | success_code |
| `organizations` | `organization_create` | `POST /v2/organizations` | write | — | success_code |
| `organizations` | `organization_delete` | `DELETE /v2/organizations/{id}` | write | — | success_code |
| `organizations` | `organization_field_create` | `POST /v2/organizationFields` | write | — | success_code |
| `organizations` | `organization_field_delete` | `DELETE /v2/organizationFields/{field_code}` | write | — | success_code |
| `organizations` | `organization_field_get` | `GET /v2/organizationFields/{field_code}` | read | — | success_code |
| `organizations` | `organization_field_list` | `GET /v2/organizationFields` | read | cursor_param | success_code |
| `organizations` | `organization_field_options_add` | `POST /v2/organizationFields/{field_code}/options` | write | — | success_code |
| `organizations` | `organization_field_options_delete` | `DELETE /v2/organizationFields/{field_code}/options` | write | — | success_code |
| `organizations` | `organization_field_options_update` | `PATCH /v2/organizationFields/{field_code}/options` | write | — | success_code |
| `organizations` | `organization_field_update` | `PATCH /v2/organizationFields/{field_code}` | write | — | success_code |
| `organizations` | `organization_file_list` | `GET /v1/organizations/{id}/files` | read | cursor_param | success_code |
| `organizations` | `organization_follower_add` | `POST /v2/organizations/{id}/followers` | write | — | success_code |
| `organizations` | `organization_follower_changelog_list` | `GET /v2/organizations/{id}/followers/changelog` | read | cursor_param | success_code |
| `organizations` | `organization_follower_delete` | `DELETE /v2/organizations/{id}/followers/{follower_id}` | write | — | success_code |
| `organizations` | `organization_follower_list` | `GET /v2/organizations/{id}/followers` | read | cursor_param | success_code |
| `organizations` | `organization_get` | `GET /v2/organizations/{id}` | read | — | success_code |
| `organizations` | `organization_list` | `GET /v2/organizations` | read | cursor_param | success_code |
| `organizations` | `organization_mail_message_list` | `GET /v1/organizations/{id}/mailMessages` | read | cursor_param | success_code |
| `organizations` | `organization_merge` | `PUT /v1/organizations/{id}/merge` | write | — | success_code |
| `organizations` | `organization_permitted_user_list` | `GET /v1/organizations/{id}/permittedUsers` | read | — | success_code |
| `organizations` | `organization_relationship_create` | `POST /v1/organizationRelationships` | write | — | success_code |
| `organizations` | `organization_relationship_delete` | `DELETE /v1/organizationRelationships/{id}` | write | — | success_code |
| `organizations` | `organization_relationship_get` | `GET /v1/organizationRelationships/{id}` | read | — | success_code |
| `organizations` | `organization_relationship_list` | `GET /v1/organizationRelationships` | read | — | success_code |
| `organizations` | `organization_relationship_update` | `PUT /v1/organizationRelationships/{id}` | write | — | success_code |
| `organizations` | `organization_search` | `GET /v2/organizations/search` | read | cursor_param | success_code |
| `organizations` | `organization_update` | `PATCH /v2/organizations/{id}` | write | — | success_code |
| `organizations` | `organization_update_list` | `GET /v1/organizations/{id}/flow` | read | cursor_param | success_code |
| `persons` | `person_changelog_list` | `GET /v1/persons/{id}/changelog` | read | cursor_param | success_code |
| `persons` | `person_create` | `POST /v2/persons` | write | — | success_code |
| `persons` | `person_delete` | `DELETE /v2/persons/{id}` | write | — | success_code |
| `persons` | `person_field_create` | `POST /v2/personFields` | write | — | success_code |
| `persons` | `person_field_delete` | `DELETE /v2/personFields/{field_code}` | write | — | success_code |
| `persons` | `person_field_get` | `GET /v2/personFields/{field_code}` | read | — | success_code |
| `persons` | `person_field_list` | `GET /v2/personFields` | read | cursor_param | success_code |
| `persons` | `person_field_options_add` | `POST /v2/personFields/{field_code}/options` | write | — | success_code |
| `persons` | `person_field_options_delete` | `DELETE /v2/personFields/{field_code}/options` | write | — | success_code |
| `persons` | `person_field_options_update` | `PATCH /v2/personFields/{field_code}/options` | write | — | success_code |
| `persons` | `person_field_update` | `PATCH /v2/personFields/{field_code}` | write | — | success_code |
| `persons` | `person_file_list` | `GET /v1/persons/{id}/files` | read | cursor_param | success_code |
| `persons` | `person_follower_add` | `POST /v2/persons/{id}/followers` | write | — | success_code |
| `persons` | `person_follower_changelog_list` | `GET /v2/persons/{id}/followers/changelog` | read | cursor_param | success_code |
| `persons` | `person_follower_delete` | `DELETE /v2/persons/{id}/followers/{follower_id}` | write | — | success_code |
| `persons` | `person_follower_list` | `GET /v2/persons/{id}/followers` | read | cursor_param | success_code |
| `persons` | `person_get` | `GET /v2/persons/{id}` | read | — | success_code |
| `persons` | `person_list` | `GET /v2/persons` | read | cursor_param | success_code |
| `persons` | `person_mail_message_list` | `GET /v1/persons/{id}/mailMessages` | read | cursor_param | success_code |
| `persons` | `person_merge` | `PUT /v1/persons/{id}/merge` | write | — | success_code |
| `persons` | `person_permitted_user_list` | `GET /v1/persons/{id}/permittedUsers` | read | — | success_code |
| `persons` | `person_picture_delete` | `DELETE /v1/persons/{id}/picture` | write | — | success_code |
| `persons` | `person_product_list` | `GET /v1/persons/{id}/products` | read | cursor_param | success_code |
| `persons` | `person_search` | `GET /v2/persons/search` | read | cursor_param | success_code |
| `persons` | `person_update` | `PATCH /v2/persons/{id}` | write | — | success_code |
| `persons` | `person_update_list` | `GET /v1/persons/{id}/flow` | read | cursor_param | success_code |
| `pipelines` | `pipeline_conversion_statistics_get` | `GET /v1/pipelines/{id}/conversion_statistics` | read | — | success_code |
| `pipelines` | `pipeline_create` | `POST /v2/pipelines` | write | — | success_code |
| `pipelines` | `pipeline_delete` | `DELETE /v2/pipelines/{id}` | write | — | success_code |
| `pipelines` | `pipeline_get` | `GET /v2/pipelines/{id}` | read | — | success_code |
| `pipelines` | `pipeline_list` | `GET /v2/pipelines` | read | cursor_param | success_code |
| `pipelines` | `pipeline_movement_statistics_get` | `GET /v1/pipelines/{id}/movement_statistics` | read | — | success_code |
| `pipelines` | `pipeline_update` | `PATCH /v2/pipelines/{id}` | write | — | success_code |
| `pipelines` | `stage_create` | `POST /v2/stages` | write | — | success_code |
| `pipelines` | `stage_delete` | `DELETE /v2/stages/{id}` | write | — | success_code |
| `pipelines` | `stage_get` | `GET /v2/stages/{id}` | read | — | success_code |
| `pipelines` | `stage_list` | `GET /v2/stages` | read | cursor_param | success_code |
| `pipelines` | `stage_update` | `PATCH /v2/stages/{id}` | write | — | success_code |
| `products` | `product_create` | `POST /v2/products` | write | — | success_code |
| `products` | `product_deal_list` | `GET /v1/products/{id}/deals` | read | cursor_param | success_code |
| `products` | `product_delete` | `DELETE /v2/products/{id}` | write | — | success_code |
| `products` | `product_duplicate` | `POST /v2/products/{id}/duplicate` | write | — | success_code |
| `products` | `product_field_create` | `POST /v2/productFields` | write | — | success_code |
| `products` | `product_field_delete` | `DELETE /v2/productFields/{field_code}` | write | — | success_code |
| `products` | `product_field_get` | `GET /v2/productFields/{field_code}` | read | — | success_code |
| `products` | `product_field_list` | `GET /v2/productFields` | read | cursor_param | success_code |
| `products` | `product_field_options_add` | `POST /v2/productFields/{field_code}/options` | write | — | success_code |
| `products` | `product_field_options_delete` | `DELETE /v2/productFields/{field_code}/options` | write | — | success_code |
| `products` | `product_field_options_update` | `PATCH /v2/productFields/{field_code}/options` | write | — | success_code |
| `products` | `product_field_update` | `PATCH /v2/productFields/{field_code}` | write | — | success_code |
| `products` | `product_file_list` | `GET /v1/products/{id}/files` | read | cursor_param | success_code |
| `products` | `product_follower_add` | `POST /v2/products/{id}/followers` | write | — | success_code |
| `products` | `product_follower_changelog_list` | `GET /v2/products/{id}/followers/changelog` | read | cursor_param | success_code |
| `products` | `product_follower_delete` | `DELETE /v2/products/{id}/followers/{follower_id}` | write | — | success_code |
| `products` | `product_follower_list` | `GET /v2/products/{id}/followers` | read | cursor_param | success_code |
| `products` | `product_get` | `GET /v2/products/{id}` | read | — | success_code |
| `products` | `product_image_delete` | `DELETE /v2/products/{id}/images` | write | — | success_code |
| `products` | `product_list` | `GET /v2/products` | read | cursor_param | success_code |
| `products` | `product_permitted_user_list` | `GET /v1/products/{id}/permittedUsers` | read | — | success_code |
| `products` | `product_search` | `GET /v2/products/search` | read | cursor_param | success_code |
| `products` | `product_update` | `PATCH /v2/products/{id}` | write | — | success_code |
| `products` | `product_variation_add` | `POST /v2/products/{id}/variations` | write | — | success_code |
| `products` | `product_variation_delete` | `DELETE /v2/products/{id}/variations/{product_variation_id}` | write | — | success_code |
| `products` | `product_variation_list` | `GET /v2/products/{id}/variations` | read | cursor_param | success_code |
| `products` | `product_variation_update` | `PATCH /v2/products/{id}/variations/{product_variation_id}` | write | — | success_code |
| `projects` | `board_create` | `POST /v2/boards` | write | — | success_code |
| `projects` | `board_delete` | `DELETE /v2/boards/{id}` | write | — | success_code |
| `projects` | `board_get` | `GET /v2/boards/{id}` | read | — | success_code |
| `projects` | `board_list` | `GET /v2/boards` | read | — | success_code |
| `projects` | `board_update` | `PATCH /v2/boards/{id}` | write | — | success_code |
| `projects` | `phase_create` | `POST /v2/phases` | write | — | success_code |
| `projects` | `phase_delete` | `DELETE /v2/phases/{id}` | write | — | success_code |
| `projects` | `phase_get` | `GET /v2/phases/{id}` | read | — | success_code |
| `projects` | `phase_list` | `GET /v2/phases` | read | — | success_code |
| `projects` | `phase_update` | `PATCH /v2/phases/{id}` | write | — | success_code |
| `projects` | `project_activity_list` | `GET /v1/projects/{id}/activities` | read | — | success_code |
| `projects` | `project_archive` | `POST /v2/projects/{id}/archive` | write | — | success_code |
| `projects` | `project_archived_list` | `GET /v2/projects/archived` | read | cursor_param | success_code |
| `projects` | `project_changelog_list` | `GET /v2/projects/{id}/changelog` | read | cursor_param | success_code |
| `projects` | `project_create` | `POST /v2/projects` | write | — | success_code |
| `projects` | `project_delete` | `DELETE /v2/projects/{id}` | write | — | success_code |
| `projects` | `project_field_create` | `POST /v2/projectFields` | write | — | success_code |
| `projects` | `project_field_delete` | `DELETE /v2/projectFields/{field_code}` | write | — | success_code |
| `projects` | `project_field_get` | `GET /v2/projectFields/{field_code}` | read | — | success_code |
| `projects` | `project_field_list` | `GET /v2/projectFields` | read | cursor_param | success_code |
| `projects` | `project_field_options_add` | `POST /v2/projectFields/{field_code}/options` | write | — | success_code |
| `projects` | `project_field_options_delete` | `DELETE /v2/projectFields/{field_code}/options` | write | — | success_code |
| `projects` | `project_field_options_update` | `PATCH /v2/projectFields/{field_code}/options` | write | — | success_code |
| `projects` | `project_field_update` | `PATCH /v2/projectFields/{field_code}` | write | — | success_code |
| `projects` | `project_get` | `GET /v2/projects/{id}` | read | — | success_code |
| `projects` | `project_group_list` | `GET /v1/projects/{id}/groups` | read | — | success_code |
| `projects` | `project_list` | `GET /v2/projects` | read | cursor_param | success_code |
| `projects` | `project_permitted_user_list` | `GET /v2/projects/{id}/permittedUsers` | read | — | success_code |
| `projects` | `project_plan_activity_update` | `PUT /v1/projects/{id}/plan/activities/{activityId}` | write | — | success_code |
| `projects` | `project_plan_get` | `GET /v1/projects/{id}/plan` | read | — | success_code |
| `projects` | `project_plan_task_update` | `PUT /v1/projects/{id}/plan/tasks/{taskId}` | write | — | success_code |
| `projects` | `project_search` | `GET /v2/projects/search` | read | cursor_param | success_code |
| `projects` | `project_task_list` | `GET /v1/projects/{id}/tasks` | read | — | success_code |
| `projects` | `project_template_get` | `GET /v2/projectTemplates/{id}` | read | — | success_code |
| `projects` | `project_template_list` | `GET /v2/projectTemplates` | read | cursor_param | success_code |
| `projects` | `project_update` | `PATCH /v2/projects/{id}` | write | — | success_code |
| `projects` | `task_create` | `POST /v2/tasks` | write | — | success_code |
| `projects` | `task_delete` | `DELETE /v2/tasks/{id}` | write | — | success_code |
| `projects` | `task_get` | `GET /v2/tasks/{id}` | read | — | success_code |
| `projects` | `task_list` | `GET /v2/tasks` | read | cursor_param | success_code |
| `projects` | `task_update` | `PATCH /v2/tasks/{id}` | write | — | success_code |
| `search` | `item_field_search` | `GET /v2/itemSearch/field` | read | cursor_param | success_code |
| `search` | `item_search` | `GET /v2/itemSearch` | read | cursor_param | success_code |
| `search` | `recent_change_list` | `GET /v1/recents` | read | cursor_param | success_code |
| `users` | `currency_list` | `GET /v1/currencies` | read | — | success_code |
| `users` | `user_follower_list` | `GET /v2/users/{id}/followers` | read | cursor_param | success_code |
| `users` | `user_get` | `GET /v1/users/{id}` | read | — | success_code |
| `users` | `user_list` | `GET /v1/users` | read | — | success_code |
| `users` | `user_search` | `GET /v1/users/find` | read | — | success_code |
| `webhooks` | `webhook_delete` | `DELETE /v1/webhooks/{id}` | write | — | success_code |
| `webhooks` | `webhook_list` | `GET /v1/webhooks` | read | — | success_code |

Écrites à la main et gardées : `user_whoami`.

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `DELETE /v1/callLogs/{id}` | réservée aux applications de téléphonie de la place de marché (portée phone-integration) | réglages |
| `DELETE /v1/channels/{channel-id}/conversations/{conversation-id}` | réservée aux applications de messagerie de la place de marché (portée messengers-integration), dépréciée | réglages |
| `DELETE /v1/channels/{id}` | réservée aux applications de messagerie de la place de marché (portée messengers-integration), dépréciée | réglages |
| `DELETE /v1/dealFields` | champs personnalisés : opérations de la version 2 reprises | réglages |
| `DELETE /v1/dealFields/{id}` | même opération dans la version 2 de l'API, reprise (moins coûteuse en jetons du budget quotidien) | réglages |
| `DELETE /v1/deals/{id}/followers/{follower_id}` | même opération dans la version 2 de l'API, reprise (moins coûteuse en jetons du budget quotidien) | réglages |
| `DELETE /v1/filters` | suppression de plusieurs filtres à la fois, résultat rendu pour l'ensemble : suppression d'un seul filtre reprise | réglages |
| `DELETE /v1/legacyTeams/{id}/users` | équipes d'administration (ancienne forme) : hors du périmètre de la première version | réglages |
| `DELETE /v1/meetings/userProviderLinks/{id}` | réservée aux applications de visioconférence de la place de marché (portée video-calls) | réglages |
| `DELETE /v1/organizationFields` | champs personnalisés : opérations de la version 2 reprises | réglages |
| `DELETE /v1/organizationFields/{id}` | même opération dans la version 2 de l'API, reprise (moins coûteuse en jetons du budget quotidien) | réglages |
| `DELETE /v1/organizations/{id}/followers/{follower_id}` | même opération dans la version 2 de l'API, reprise (moins coûteuse en jetons du budget quotidien) | réglages |
| `DELETE /v1/personFields` | champs personnalisés : opérations de la version 2 reprises | réglages |
| `DELETE /v1/personFields/{id}` | même opération dans la version 2 de l'API, reprise (moins coûteuse en jetons du budget quotidien) | réglages |
| `DELETE /v1/persons/{id}/followers/{follower_id}` | même opération dans la version 2 de l'API, reprise (moins coûteuse en jetons du budget quotidien) | réglages |
| `DELETE /v1/productFields` | champs personnalisés : opérations de la version 2 reprises | réglages |
| `DELETE /v1/productFields/{id}` | même opération dans la version 2 de l'API, reprise (moins coûteuse en jetons du budget quotidien) | réglages |
| `DELETE /v1/products/{id}/followers/{follower_id}` | même opération dans la version 2 de l'API, reprise (moins coûteuse en jetons du budget quotidien) | réglages |
| `DELETE /v1/projects/{id}` | même opération dans la version 2 de l'API, reprise (moins coûteuse en jetons du budget quotidien) | réglages |
| `DELETE /v1/roles/{id}` | administration des rôles des utilisateurs : hors du périmètre de la première version | réglages |
| `DELETE /v1/roles/{id}/assignments` | administration des rôles des utilisateurs : hors du périmètre de la première version | réglages |
| `DELETE /v1/tasks/{id}` | même opération dans la version 2 de l'API, reprise (moins coûteuse en jetons du budget quotidien) | réglages |
| `DELETE /v2/deals/{id}/products` | plusieurs éléments à la fois, résultat rendu par élément : opération d'un seul élément reprise | réglages |
| `GET /v1/activityFields` | même opération dans la version 2 de l'API, reprise (moins coûteuse en jetons du budget quotidien) | réglages |
| `GET /v1/billing/subscriptions/addons` | abonnement de l'entreprise : hors du périmètre de la première version | réglages |
| `GET /v1/callLogs` | réservée aux applications de téléphonie de la place de marché (portée phone-integration) | réglages |
| `GET /v1/callLogs/{id}` | réservée aux applications de téléphonie de la place de marché (portée phone-integration) | réglages |
| `GET /v1/dealFields` | même opération dans la version 2 de l'API, reprise (moins coûteuse en jetons du budget quotidien) | réglages |
| `GET /v1/dealFields/{id}` | même opération dans la version 2 de l'API, reprise (moins coûteuse en jetons du budget quotidien) | réglages |
| `GET /v1/deals/archived` | dépréciée par la spécification | automatique |
| `GET /v1/deals/summary/archived` | dépréciée par la spécification | automatique |
| `GET /v1/deals/timeline/archived` | dépréciée par la spécification | automatique |
| `GET /v1/deals/{id}/followers` | même opération dans la version 2 de l'API, reprise (moins coûteuse en jetons du budget quotidien) | réglages |
| `GET /v1/leads/search` | même opération dans la version 2 de l'API, reprise (moins coûteuse en jetons du budget quotidien) | réglages |
| `GET /v1/legacyTeams` | équipes d'administration (ancienne forme) : hors du périmètre de la première version | réglages |
| `GET /v1/legacyTeams/user/{id}` | équipes d'administration (ancienne forme) : hors du périmètre de la première version | réglages |
| `GET /v1/legacyTeams/{id}` | équipes d'administration (ancienne forme) : hors du périmètre de la première version | réglages |
| `GET /v1/legacyTeams/{id}/users` | équipes d'administration (ancienne forme) : hors du périmètre de la première version | réglages |
| `GET /v1/noteFields` | description des champs fixes d'une note, sans usage | réglages |
| `GET /v1/oauth/authorize` | parcours d'autorisation OAuth, fait par lyxal_connect | réglages |
| `GET /v1/organizationFields` | même opération dans la version 2 de l'API, reprise (moins coûteuse en jetons du budget quotidien) | réglages |
| `GET /v1/organizationFields/{id}` | même opération dans la version 2 de l'API, reprise (moins coûteuse en jetons du budget quotidien) | réglages |
| `GET /v1/organizations/{id}/followers` | même opération dans la version 2 de l'API, reprise (moins coûteuse en jetons du budget quotidien) | réglages |
| `GET /v1/permissionSets` | administration des droits des utilisateurs : hors du périmètre de la première version | réglages |
| `GET /v1/permissionSets/{id}` | administration des droits des utilisateurs : hors du périmètre de la première version | réglages |
| `GET /v1/permissionSets/{id}/assignments` | administration des droits des utilisateurs : hors du périmètre de la première version | réglages |
| `GET /v1/personFields` | même opération dans la version 2 de l'API, reprise (moins coûteuse en jetons du budget quotidien) | réglages |
| `GET /v1/personFields/{id}` | même opération dans la version 2 de l'API, reprise (moins coûteuse en jetons du budget quotidien) | réglages |
| `GET /v1/persons/{id}/followers` | même opération dans la version 2 de l'API, reprise (moins coûteuse en jetons du budget quotidien) | réglages |
| `GET /v1/pipelines/{id}/deals` | dépréciée par la spécification | automatique |
| `GET /v1/productFields` | même opération dans la version 2 de l'API, reprise (moins coûteuse en jetons du budget quotidien) | réglages |
| `GET /v1/productFields/{id}` | même opération dans la version 2 de l'API, reprise (moins coûteuse en jetons du budget quotidien) | réglages |
| `GET /v1/products/{id}/followers` | même opération dans la version 2 de l'API, reprise (moins coûteuse en jetons du budget quotidien) | réglages |
| `GET /v1/projectTemplates` | même opération dans la version 2 de l'API, reprise (moins coûteuse en jetons du budget quotidien) | réglages |
| `GET /v1/projectTemplates/{id}` | même opération dans la version 2 de l'API, reprise (moins coûteuse en jetons du budget quotidien) | réglages |
| `GET /v1/projects` | même opération dans la version 2 de l'API, reprise (moins coûteuse en jetons du budget quotidien) | réglages |
| `GET /v1/projects/boards` | tableaux et phases des projets : opérations de la version 2 reprises | réglages |
| `GET /v1/projects/boards/{id}` | tableaux et phases des projets : opérations de la version 2 reprises | réglages |
| `GET /v1/projects/phases` | tableaux et phases des projets : opérations de la version 2 reprises | réglages |
| `GET /v1/projects/phases/{id}` | tableaux et phases des projets : opérations de la version 2 reprises | réglages |
| `GET /v1/projects/{id}` | même opération dans la version 2 de l'API, reprise (moins coûteuse en jetons du budget quotidien) | réglages |
| `GET /v1/roles` | administration des rôles des utilisateurs : hors du périmètre de la première version | réglages |
| `GET /v1/roles/{id}` | administration des rôles des utilisateurs : hors du périmètre de la première version | réglages |
| `GET /v1/roles/{id}/assignments` | administration des rôles des utilisateurs : hors du périmètre de la première version | réglages |
| `GET /v1/roles/{id}/pipelines` | administration des rôles des utilisateurs : hors du périmètre de la première version | réglages |
| `GET /v1/roles/{id}/settings` | administration des rôles des utilisateurs : hors du périmètre de la première version | réglages |
| `GET /v1/stages/{id}/deals` | dépréciée par la spécification | automatique |
| `GET /v1/tasks` | même opération dans la version 2 de l'API, reprise (moins coûteuse en jetons du budget quotidien) | réglages |
| `GET /v1/tasks/{id}` | même opération dans la version 2 de l'API, reprise (moins coûteuse en jetons du budget quotidien) | réglages |
| `GET /v1/userConnections` | droits et réglages d'un utilisateur : hors du périmètre de la première version | réglages |
| `GET /v1/userSettings` | droits et réglages d'un utilisateur : hors du périmètre de la première version | réglages |
| `GET /v1/users/me` | écrite à la main (user_whoami) | réglages |
| `GET /v1/users/{id}/followers` | même opération dans la version 2 de l'API, reprise (moins coûteuse en jetons du budget quotidien) | réglages |
| `GET /v1/users/{id}/permissions` | droits et réglages d'un utilisateur : hors du périmètre de la première version | réglages |
| `GET /v1/users/{id}/roleAssignments` | droits et réglages d'un utilisateur : hors du périmètre de la première version | réglages |
| `GET /v1/users/{id}/roleSettings` | droits et réglages d'un utilisateur : hors du périmètre de la première version | réglages |
| `GET /v2/persons/{id}/picture` | ne rend que des adresses d'image, ouvertes sans connexion (signée pour 7 jours pour un produit) : une adresse signée ne passe jamais par une opération | réglages |
| `GET /v2/products/{id}/images` | ne rend que des adresses d'image, ouvertes sans connexion (signée pour 7 jours pour un produit) : une adresse signée ne passe jamais par une opération | réglages |
| `POST /v1/callLogs` | réservée aux applications de téléphonie de la place de marché (portée phone-integration) | réglages |
| `POST /v1/callLogs/{id}/recordings` | réservée aux applications de téléphonie de la place de marché (portée phone-integration) | réglages |
| `POST /v1/channels` | réservée aux applications de messagerie de la place de marché (portée messengers-integration), dépréciée | réglages |
| `POST /v1/channels/messages/receive` | réservée aux applications de messagerie de la place de marché (portée messengers-integration), dépréciée | réglages |
| `POST /v1/dealFields` | même opération dans la version 2 de l'API, reprise (moins coûteuse en jetons du budget quotidien) | réglages |
| `POST /v1/deals/{id}/followers` | même opération dans la version 2 de l'API, reprise (moins coûteuse en jetons du budget quotidien) | réglages |
| `POST /v1/files` | envoi de fichier en multipart, non repris | réglages |
| `POST /v1/legacyTeams` | équipes d'administration (ancienne forme) : hors du périmètre de la première version | réglages |
| `POST /v1/legacyTeams/{id}/users` | équipes d'administration (ancienne forme) : hors du périmètre de la première version | réglages |
| `POST /v1/meetings/userProviderLinks` | réservée aux applications de visioconférence de la place de marché (portée video-calls) | réglages |
| `POST /v1/oauth/token` | parcours d'autorisation OAuth, fait par lyxal_connect | réglages |
| `POST /v1/organizationFields` | même opération dans la version 2 de l'API, reprise (moins coûteuse en jetons du budget quotidien) | réglages |
| `POST /v1/organizations/{id}/followers` | même opération dans la version 2 de l'API, reprise (moins coûteuse en jetons du budget quotidien) | réglages |
| `POST /v1/personFields` | même opération dans la version 2 de l'API, reprise (moins coûteuse en jetons du budget quotidien) | réglages |
| `POST /v1/persons/{id}/followers` | même opération dans la version 2 de l'API, reprise (moins coûteuse en jetons du budget quotidien) | réglages |
| `POST /v1/persons/{id}/picture` | envoi de fichier en multipart, non repris | réglages |
| `POST /v1/productFields` | même opération dans la version 2 de l'API, reprise (moins coûteuse en jetons du budget quotidien) | réglages |
| `POST /v1/products/{id}/followers` | même opération dans la version 2 de l'API, reprise (moins coûteuse en jetons du budget quotidien) | réglages |
| `POST /v1/projects` | même opération dans la version 2 de l'API, reprise (moins coûteuse en jetons du budget quotidien) | réglages |
| `POST /v1/projects/{id}/archive` | même opération dans la version 2 de l'API, reprise (moins coûteuse en jetons du budget quotidien) | réglages |
| `POST /v1/roles` | administration des rôles des utilisateurs : hors du périmètre de la première version | réglages |
| `POST /v1/roles/{id}/assignments` | administration des rôles des utilisateurs : hors du périmètre de la première version | réglages |
| `POST /v1/roles/{id}/settings` | administration des rôles des utilisateurs : hors du périmètre de la première version | réglages |
| `POST /v1/tasks` | même opération dans la version 2 de l'API, reprise (moins coûteuse en jetons du budget quotidien) | réglages |
| `POST /v1/users` | administration des utilisateurs de l'entreprise (invitation, désactivation) : hors du périmètre de la première version | réglages |
| `POST /v1/webhooks` | reçoit le mot de passe d'accès au point d'arrivée (http_auth_password) : un secret ne passe jamais par une opération | réglages |
| `POST /v2/deals/{id}/products/bulk` | plusieurs éléments à la fois, résultat rendu par élément : opération d'un seul élément reprise | réglages |
| `POST /v2/products/{id}/images` | envoi de fichier en multipart, non repris | réglages |
| `PUT /v1/dealFields/{id}` | même opération dans la version 2 de l'API, reprise (moins coûteuse en jetons du budget quotidien) | réglages |
| `PUT /v1/legacyTeams/{id}` | équipes d'administration (ancienne forme) : hors du périmètre de la première version | réglages |
| `PUT /v1/organizationFields/{id}` | même opération dans la version 2 de l'API, reprise (moins coûteuse en jetons du budget quotidien) | réglages |
| `PUT /v1/personFields/{id}` | même opération dans la version 2 de l'API, reprise (moins coûteuse en jetons du budget quotidien) | réglages |
| `PUT /v1/productFields/{id}` | même opération dans la version 2 de l'API, reprise (moins coûteuse en jetons du budget quotidien) | réglages |
| `PUT /v1/projects/{id}` | même opération dans la version 2 de l'API, reprise (moins coûteuse en jetons du budget quotidien) | réglages |
| `PUT /v1/roles/{id}` | administration des rôles des utilisateurs : hors du périmètre de la première version | réglages |
| `PUT /v1/roles/{id}/pipelines` | administration des rôles des utilisateurs : hors du périmètre de la première version | réglages |
| `PUT /v1/tasks/{id}` | même opération dans la version 2 de l'API, reprise (moins coûteuse en jetons du budget quotidien) | réglages |
| `PUT /v1/users/{id}` | administration des utilisateurs de l'entreprise (invitation, désactivation) : hors du périmètre de la première version | réglages |
| `PUT /v2/products/{id}/images` | envoi de fichier en multipart, non repris | réglages |

## Écarts depuis la génération précédente

Version `0.1.1` (spécification `1.0.0, 2.0.0`) : ajouts ou modifications compatibles.
* Modifiées : `activity_field_get`, `activity_field_list`, `activity_get`, `activity_list`, `deal_archived_list`, `deal_field_get`, `deal_field_list`, `deal_get`, `deal_list`, `deal_product_field_get`, `deal_product_field_list`, `deal_product_list`, `deal_product_search`, `deal_search`, `deal_update_list`, `item_search`, `lead_search`, `organization_field_get`, `organization_field_list`, `organization_get`, `organization_list`, `organization_search`, `organization_update_list`, `person_field_get`, `person_field_list`, `person_get`, `person_list`, `person_search`, `person_update_list`, `product_field_get`, `product_field_list`, `product_list`, `product_search`, `project_search`

## Points à relire

- [x] `auth` : moyens api_key_header, oauth2_code : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai user_whoami ; « qui suis-je » user_whoami
- [x] `cases` : textes d'exemple remplacés par des textes fictifs ([cases.replace]) : 26
- [x] `core` : règle manquante du Core (signalée au CTO, non ajoutée) : uuid en texte (la règle uuid du Core n'accepte qu'un UUID natif) : remplacé par regex
- [x] `excluded` : exclusions automatiques à confirmer (ou opérations à écrire à la main) : GET /v1/deals/archived, GET /v1/deals/summary/archived, GET /v1/deals/timeline/archived, GET /v1/pipelines/{id}/deals, GET /v1/stages/{id}/deals
- [x] `i18n` : clés lyxal_i18n connect.pipedrive.name, connect.pipedrive.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : activity_field_get.include_fields : liste sans explode lue comme un texte à virgules ; activity_field_list.include_fields : liste sans explode lue comme un texte à virgules ; activity_get.custom_fields : liste sans explode lue comme un texte à virgules ; activity_get.include_fields : liste sans explode lue comme un texte à virgules ; activity_list.custom_fields : liste sans explode lue comme un texte à virgules ; activity_list.ids : liste sans explode lue comme un texte à virgules ; activity_list.include_fields : liste sans explode lue comme un texte à virgules ; deal_archived_list.custom_fields : liste sans explode lue comme un texte à virgules ; deal_archived_list.ids : liste sans explode lue comme un texte à virgules ; deal_archived_list.include_fields : liste sans explode lue comme un texte à virgules ; deal_archived_list.status : liste sans explode lue comme un texte à virgules ; deal_create.currency : règle currency_code déduite du nom ; deal_field_get.include_fields : liste sans explode lue comme un texte à virgules ; deal_field_list.include_fields : liste sans explode lue comme un texte à virgules ; deal_get.custom_fields : liste sans explode lue comme un texte à virgules ; deal_get.include_fields : liste sans explode lue comme un texte à virgules ; deal_list.custom_fields : liste sans explode lue comme un texte à virgules ; deal_list.ids : liste sans explode lue comme un texte à virgules ; deal_list.include_fields : liste sans explode lue comme un texte à virgules ; deal_list.status : liste sans explode lue comme un texte à virgules ; deal_product_field_get.include_fields : liste sans explode lue comme un texte à virgules ; deal_product_field_list.include_fields : liste sans explode lue comme un texte à virgules ; deal_product_list.custom_fields : liste sans explode lue comme un texte à virgules ; deal_product_search.custom_fields : liste sans explode lue comme un texte à virgules ; deal_product_search.deal_ids : liste sans explode lue comme un texte à virgules ; deal_search.fields : liste sans explode lue comme un texte à virgules ; deal_search.include_fields : liste sans explode lue comme un texte à virgules ; deal_update.currency : règle currency_code déduite du nom ; deal_update_list.items : liste sans explode lue comme un texte à virgules ; item_search.fields : liste sans explode lue comme un texte à virgules ; item_search.include_fields : liste sans explode lue comme un texte à virgules ; item_search.item_types : liste sans explode lue comme un texte à virgules ; lead_create.value.currency : règle currency_code déduite du nom ; lead_search.fields : liste sans explode lue comme un texte à virgules ; lead_search.include_fields : liste sans explode lue comme un texte à virgules ; lead_update.value.currency : règle currency_code déduite du nom ; organization_field_get.include_fields : liste sans explode lue comme un texte à virgules ; organization_field_list.include_fields : liste sans explode lue comme un texte à virgules ; organization_get.custom_fields : liste sans explode lue comme un texte à virgules ; organization_get.include_fields : liste sans explode lue comme un texte à virgules ; organization_list.custom_fields : liste sans explode lue comme un texte à virgules ; organization_list.ids : liste sans explode lue comme un texte à virgules ; organization_list.include_fields : liste sans explode lue comme un texte à virgules ; organization_search.fields : liste sans explode lue comme un texte à virgules ; organization_update_list.items : liste sans explode lue comme un texte à virgules ; person_field_get.include_fields : liste sans explode lue comme un texte à virgules ; person_field_list.include_fields : liste sans explode lue comme un texte à virgules ; person_get.custom_fields : liste sans explode lue comme un texte à virgules ; person_get.include_fields : liste sans explode lue comme un texte à virgules ; person_list.custom_fields : liste sans explode lue comme un texte à virgules ; person_list.ids : liste sans explode lue comme un texte à virgules ; person_list.include_fields : liste sans explode lue comme un texte à virgules ; person_search.fields : liste sans explode lue comme un texte à virgules ; person_search.include_fields : liste sans explode lue comme un texte à virgules ; person_update_list.items : liste sans explode lue comme un texte à virgules ; product_create.prices[].currency : règle currency_code déduite du nom ; product_field_get.include_fields : liste sans explode lue comme un texte à virgules ; product_field_list.include_fields : liste sans explode lue comme un texte à virgules ; product_list.custom_fields : liste sans explode lue comme un texte à virgules ; product_list.ids : liste sans explode lue comme un texte à virgules ; product_search.fields : liste sans explode lue comme un texte à virgules ; product_search.include_fields : liste sans explode lue comme un texte à virgules ; product_update.prices[].currency : règle currency_code déduite du nom ; product_variation_add.prices[].currency : règle currency_code déduite du nom ; product_variation_update.prices[].currency : règle currency_code déduite du nom ; project_search.fields : liste sans explode lue comme un texte à virgules
- [x] `license` : licence de la spécification : aucune licence déclarée : non recopiée dans le dépôt, lue pour les noms, chemins et schémas
- [x] `merge` : POST /v1/oauth/token : aussi décrite par openapi-v1.json, gardée de openapi-v1.json
- [x] `output` : board_list : réponse entière (additional_data à côté de data) ; file_download : réponse binaire, rendue { size, content_type, content_base64 } ; organization_relationship_list : réponse entière (additional_data, related_objects à côté de data) ; phase_list : réponse entière (additional_data à côté de data) ; project_activity_list : réponse entière (additional_data à côté de data) ; project_group_list : réponse entière (additional_data à côté de data) ; project_plan_get : réponse entière (additional_data à côté de data) ; project_task_list : réponse entière (additional_data à côté de data) ; webhook_list : réponse entière (status à côté de data)
- [x] `pagination` : activity_type_list : liste sans pagination reconnue (none) ; currency_list : liste sans pagination reconnue (none) ; deal_discount_list : liste sans pagination reconnue (none) ; filter_list : liste sans pagination reconnue (none) ; lead_label_list : liste sans pagination reconnue (none) ; lead_permitted_user_list : liste sans pagination reconnue (none) ; lead_source_list : liste sans pagination reconnue (none) ; mail_thread_mail_message_list : liste sans pagination reconnue (none) ; organization_permitted_user_list : liste sans pagination reconnue (none) ; person_permitted_user_list : liste sans pagination reconnue (none) ; product_permitted_user_list : liste sans pagination reconnue (none) ; project_permitted_user_list : liste sans pagination reconnue (none) ; user_list : liste sans pagination reconnue (none) ; user_search : liste sans pagination reconnue (none)
- [x] `polling` : déclencheurs polling proposés (opération de liste à réponse propre { items, cursor }, CONNECTORS.md §15) : lead_list (updated_since); note_list (updated_since); activity_list (updated_since); deal_list (updated_since); deal_archived_list (updated_since); organization_list (updated_since); person_list (updated_since); product_list (updated_since)
- [x] `rate_limit` : débit déclaré : {"level": "connection", "per_second": 10} (documentation du service) et limites des réponses (4 Mio)
- [x] `scopes` : DELETE /v1/files/{id} : 3 exigences alternatives, portées communes seules exigées ; DELETE /v1/filters/{id} : 3 exigences alternatives, portées communes seules exigées ; DELETE /v1/notes/{id} : 2 exigences alternatives, portées communes seules exigées ; DELETE /v1/notes/{id}/comments/{commentId} : 2 exigences alternatives, portées communes seules exigées ; DELETE /v2/dealFields/{field_code} : 2 exigences alternatives, portées communes seules exigées ; DELETE /v2/dealFields/{field_code}/options : 3 exigences alternatives, portées communes seules exigées ; DELETE /v2/dealProductFields/{field_code} : 2 exigences alternatives, portées communes seules exigées ; DELETE /v2/dealProductFields/{field_code}/options : 2 exigences alternatives, portées communes seules exigées ; DELETE /v2/deals/{id}/products/{product_attachment_id} : 2 exigences alternatives, portées communes seules exigées ; DELETE /v2/organizationFields/{field_code} : 2 exigences alternatives, portées communes seules exigées ; DELETE /v2/organizationFields/{field_code}/options : 3 exigences alternatives, portées communes seules exigées ; DELETE /v2/personFields/{field_code} : 2 exigences alternatives, portées communes seules exigées ; DELETE /v2/personFields/{field_code}/options : 3 exigences alternatives, portées communes seules exigées ; DELETE /v2/productFields/{field_code} : 2 exigences alternatives, portées communes seules exigées ; DELETE /v2/productFields/{field_code}/options : 2 exigences alternatives, portées communes seules exigées ; GET /v1/activityTypes : 3 exigences alternatives, portées communes seules exigées ; GET /v1/deals/summary : 2 exigences alternatives, portées communes seules exigées ; GET /v1/deals/timeline : 2 exigences alternatives, portées communes seules exigées ; GET /v1/deals/{id}/files : 2 exigences alternatives, portées communes seules exigées ; GET /v1/deals/{id}/mailMessages : 2 exigences alternatives, portées communes seules exigées ; GET /v1/deals/{id}/participants : 2 exigences alternatives, portées communes seules exigées ; GET /v1/deals/{id}/participantsChangelog : 2 exigences alternatives, portées communes seules exigées ; GET /v1/deals/{id}/permittedUsers : 2 exigences alternatives, portées communes seules exigées ; GET /v1/files : 6 exigences alternatives, portées communes seules exigées ; GET /v1/files/{id} : 6 exigences alternatives, portées communes seules exigées ; GET /v1/files/{id}/download : 6 exigences alternatives, portées communes seules exigées ; GET /v1/filters : 6 exigences alternatives, portées communes seules exigées ; GET /v1/filters/helpers : 6 exigences alternatives, portées communes seules exigées ; GET /v1/filters/{id} : 6 exigences alternatives, portées communes seules exigées ; GET /v1/goals/find : 2 exigences alternatives, portées communes seules exigées ; GET /v1/goals/{id}/results : 2 exigences alternatives, portées communes seules exigées ; GET /v1/leadFields : 3 exigences alternatives, portées communes seules exigées ; GET /v1/leadLabels : 2 exigences alternatives, portées communes seules exigées ; GET /v1/leadSources : 2 exigences alternatives, portées communes seules exigées ; GET /v1/leads : 2 exigences alternatives, portées communes seules exigées ; GET /v1/leads/archived : 2 exigences alternatives, portées communes seules exigées ; GET /v1/leads/{id} : 2 exigences alternatives, portées communes seules exigées ; GET /v1/leads/{id}/permittedUsers : 2 exigences alternatives, portées communes seules exigées ; GET /v1/mailbox/mailMessages/{id} : 2 exigences alternatives, portées communes seules exigées ; GET /v1/mailbox/mailThreads : 2 exigences alternatives, portées communes seules exigées ; GET /v1/mailbox/mailThreads/{id} : 2 exigences alternatives, portées communes seules exigées ; GET /v1/mailbox/mailThreads/{id}/mailMessages : 2 exigences alternatives, portées communes seules exigées ; GET /v1/notes : 4 exigences alternatives, portées communes seules exigées ; GET /v1/notes/{id} : 4 exigences alternatives, portées communes seules exigées ; GET /v1/notes/{id}/comments : 4 exigences alternatives, portées communes seules exigées ; GET /v1/notes/{id}/comments/{commentId} : 4 exigences alternatives, portées communes seules exigées ; GET /v1/organizationRelationships : 2 exigences alternatives, portées communes seules exigées ; GET /v1/organizationRelationships/{id} : 2 exigences alternatives, portées communes seules exigées ; GET /v1/organizations/{id}/files : 2 exigences alternatives, portées communes seules exigées ; GET /v1/organizations/{id}/mailMessages : 2 exigences alternatives, portées communes seules exigées ; GET /v1/organizations/{id}/permittedUsers : 2 exigences alternatives, portées communes seules exigées ; GET /v1/persons/{id}/files : 2 exigences alternatives, portées communes seules exigées ; GET /v1/persons/{id}/mailMessages : 2 exigences alternatives, portées communes seules exigées ; GET /v1/persons/{id}/permittedUsers : 2 exigences alternatives, portées communes seules exigées ; GET /v1/persons/{id}/products : 2 exigences alternatives, portées communes seules exigées ; GET /v1/pipelines/{id}/conversion_statistics : 2 exigences alternatives, portées communes seules exigées ; GET /v1/pipelines/{id}/movement_statistics : 2 exigences alternatives, portées communes seules exigées ; GET /v1/products/{id}/deals : 2 exigences alternatives, portées communes seules exigées ; GET /v1/products/{id}/files : 2 exigences alternatives, portées communes seules exigées ; GET /v1/products/{id}/permittedUsers : 2 exigences alternatives, portées communes seules exigées ; GET /v1/projects/{id}/activities : 2 exigences alternatives, portées communes seules exigées ; GET /v1/projects/{id}/groups : 2 exigences alternatives, portées communes seules exigées ; GET /v1/projects/{id}/plan : 2 exigences alternatives, portées communes seules exigées ; GET /v1/projects/{id}/tasks : 2 exigences alternatives, portées communes seules exigées ; GET /v1/recents : 2 exigences alternatives, portées communes seules exigées ; GET /v2/activities : 2 exigences alternatives, portées communes seules exigées ; GET /v2/activities/{id} : 2 exigences alternatives, portées communes seules exigées ; GET /v2/boards : 2 exigences alternatives, portées communes seules exigées ; GET /v2/boards/{id} : 2 exigences alternatives, portées communes seules exigées ; GET /v2/dealFields : 4 exigences alternatives, portées communes seules exigées ; GET /v2/dealFields/{field_code} : 4 exigences alternatives, portées communes seules exigées ; GET /v2/dealProductFields : 3 exigences alternatives, portées communes seules exigées ; GET /v2/dealProductFields/{field_code} : 3 exigences alternatives, portées communes seules exigées ; GET /v2/deals : 2 exigences alternatives, portées communes seules exigées ; GET /v2/deals/archived : 2 exigences alternatives, portées communes seules exigées ; GET /v2/deals/installments : 2 exigences alternatives, portées communes seules exigées ; GET /v2/deals/products : 4 exigences alternatives, portées communes seules exigées ; GET /v2/deals/search : 3 exigences alternatives, portées communes seules exigées ; GET /v2/deals/{id} : 2 exigences alternatives, portées communes seules exigées ; GET /v2/deals/{id}/convert/status/{conversion_id} : 2 exigences alternatives, portées communes seules exigées ; GET /v2/deals/{id}/discounts : 2 exigences alternatives, portées communes seules exigées ; GET /v2/deals/{id}/followers : 2 exigences alternatives, portées communes seules exigées ; GET /v2/deals/{id}/followers/changelog : 2 exigences alternatives, portées communes seules exigées ; GET /v2/deals/{id}/products : 4 exigences alternatives, portées communes seules exigées ; GET /v2/leads/search : 3 exigences alternatives, portées communes seules exigées ; GET /v2/leads/{id}/convert/status/{conversion_id} : 2 exigences alternatives, portées communes seules exigées ; GET /v2/organizationFields : 4 exigences alternatives, portées communes seules exigées ; GET /v2/organizationFields/{field_code} : 4 exigences alternatives, portées communes seules exigées ; GET /v2/organizations : 2 exigences alternatives, portées communes seules exigées ; GET /v2/organizations/search : 3 exigences alternatives, portées communes seules exigées ; GET /v2/organizations/{id} : 2 exigences alternatives, portées communes seules exigées ; GET /v2/organizations/{id}/followers : 2 exigences alternatives, portées communes seules exigées ; GET /v2/organizations/{id}/followers/changelog : 2 exigences alternatives, portées communes seules exigées ; GET /v2/personFields : 4 exigences alternatives, portées communes seules exigées ; GET /v2/personFields/{field_code} : 4 exigences alternatives, portées communes seules exigées ; GET /v2/persons : 2 exigences alternatives, portées communes seules exigées ; GET /v2/persons/search : 3 exigences alternatives, portées communes seules exigées ; GET /v2/persons/{id} : 2 exigences alternatives, portées communes seules exigées ; GET /v2/persons/{id}/followers : 2 exigences alternatives, portées communes seules exigées ; GET /v2/persons/{id}/followers/changelog : 2 exigences alternatives, portées communes seules exigées ; GET /v2/phases : 2 exigences alternatives, portées communes seules exigées ; GET /v2/phases/{id} : 2 exigences alternatives, portées communes seules exigées ; GET /v2/pipelines : 3 exigences alternatives, portées communes seules exigées ; GET /v2/pipelines/{id} : 3 exigences alternatives, portées communes seules exigées ; GET /v2/productFields : 3 exigences alternatives, portées communes seules exigées ; GET /v2/productFields/{field_code} : 3 exigences alternatives, portées communes seules exigées ; GET /v2/products : 2 exigences alternatives, portées communes seules exigées ; GET /v2/products/search : 3 exigences alternatives, portées communes seules exigées ; GET /v2/products/{id} : 2 exigences alternatives, portées communes seules exigées ; GET /v2/products/{id}/followers : 2 exigences alternatives, portées communes seules exigées ; GET /v2/products/{id}/followers/changelog : 2 exigences alternatives, portées communes seules exigées ; GET /v2/products/{id}/variations : 2 exigences alternatives, portées communes seules exigées ; GET /v2/projectFields : 3 exigences alternatives, portées communes seules exigées ; GET /v2/projectFields/{field_code} : 3 exigences alternatives, portées communes seules exigées ; GET /v2/projectTemplates : 2 exigences alternatives, portées communes seules exigées ; GET /v2/projectTemplates/{id} : 2 exigences alternatives, portées communes seules exigées ; GET /v2/projects : 2 exigences alternatives, portées communes seules exigées ; GET /v2/projects/archived : 2 exigences alternatives, portées communes seules exigées ; GET /v2/projects/search : 3 exigences alternatives, portées communes seules exigées ; GET /v2/projects/{id} : 2 exigences alternatives, portées communes seules exigées ; GET /v2/projects/{id}/changelog : 2 exigences alternatives, portées communes seules exigées ; GET /v2/projects/{id}/permittedUsers : 2 exigences alternatives, portées communes seules exigées ; GET /v2/stages : 3 exigences alternatives, portées communes seules exigées ; GET /v2/stages/{id} : 3 exigences alternatives, portées communes seules exigées ; GET /v2/tasks : 2 exigences alternatives, portées communes seules exigées ; GET /v2/tasks/{id} : 2 exigences alternatives, portées communes seules exigées ; PATCH /v2/dealFields/{field_code} : 3 exigences alternatives, portées communes seules exigées ; PATCH /v2/dealFields/{field_code}/options : 3 exigences alternatives, portées communes seules exigées ; PATCH /v2/dealProductFields/{field_code} : 2 exigences alternatives, portées communes seules exigées ; PATCH /v2/dealProductFields/{field_code}/options : 2 exigences alternatives, portées communes seules exigées ; PATCH /v2/deals/{id}/products/{product_attachment_id} : 2 exigences alternatives, portées communes seules exigées ; PATCH /v2/organizationFields/{field_code} : 3 exigences alternatives, portées communes seules exigées ; PATCH /v2/organizationFields/{field_code}/options : 3 exigences alternatives, portées communes seules exigées ; PATCH /v2/personFields/{field_code} : 3 exigences alternatives, portées communes seules exigées ; PATCH /v2/personFields/{field_code}/options : 3 exigences alternatives, portées communes seules exigées ; PATCH /v2/productFields/{field_code} : 2 exigences alternatives, portées communes seules exigées ; PATCH /v2/productFields/{field_code}/options : 2 exigences alternatives, portées communes seules exigées ; POST /v1/files/remote : 3 exigences alternatives, portées communes seules exigées ; POST /v1/files/remoteLink : 3 exigences alternatives, portées communes seules exigées ; POST /v1/filters : 3 exigences alternatives, portées communes seules exigées ; POST /v1/notes : 2 exigences alternatives, portées communes seules exigées ; POST /v1/notes/{id}/comments : 2 exigences alternatives, portées communes seules exigées ; POST /v2/dealFields : 2 exigences alternatives, portées communes seules exigées ; POST /v2/dealFields/{field_code}/options : 3 exigences alternatives, portées communes seules exigées ; POST /v2/dealProductFields : 2 exigences alternatives, portées communes seules exigées ; POST /v2/dealProductFields/{field_code}/options : 2 exigences alternatives, portées communes seules exigées ; POST /v2/deals/{id}/products : 2 exigences alternatives, portées communes seules exigées ; POST /v2/organizationFields : 2 exigences alternatives, portées communes seules exigées ; POST /v2/organizationFields/{field_code}/options : 3 exigences alternatives, portées communes seules exigées ; POST /v2/personFields : 2 exigences alternatives, portées communes seules exigées ; POST /v2/personFields/{field_code}/options : 3 exigences alternatives, portées communes seules exigées ; POST /v2/productFields : 2 exigences alternatives, portées communes seules exigées ; POST /v2/productFields/{field_code}/options : 2 exigences alternatives, portées communes seules exigées ; PUT /v1/files/{id} : 3 exigences alternatives, portées communes seules exigées ; PUT /v1/filters/{id} : 3 exigences alternatives, portées communes seules exigées ; PUT /v1/notes/{id} : 2 exigences alternatives, portées communes seules exigées ; PUT /v1/notes/{id}/comments/{commentId} : 2 exigences alternatives, portées communes seules exigées ; moyen oauth2_code : 11 portées offertes à l'autorisation (offered_scopes), exigées par aucune opération
- [x] `secrets` : champs secrets retirés des réponses (output.redact) : body_url (8), cc_email (20), conference_meeting_url (9), deal_dropbox_bcc (4), http_auth_password (1), http_auth_user (1), person_dropbox_bcc (4), s3_bucket_path (6), smart_bcc_email (44), subscription_url (1)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : activity_delete, activity_type_delete, board_delete, deal_delete, deal_discount_delete, deal_field_delete, deal_field_options_delete, deal_field_update, deal_follower_delete, deal_installment_delete, deal_lead_convert, deal_merge, deal_participant_delete, deal_product_delete, deal_product_field_delete, deal_product_field_options_delete, deal_product_field_update, file_delete, filter_delete, goal_delete, lead_deal_convert, lead_delete, lead_label_delete, mail_thread_delete, note_comment_delete, note_delete, organization_delete, organization_field_delete, organization_field_options_delete, organization_field_update, organization_follower_delete, organization_merge, organization_relationship_delete, person_delete, person_field_delete, person_field_options_delete, person_field_update, person_follower_delete, person_merge, person_picture_delete, phase_delete, pipeline_delete, pipeline_update, product_delete, product_field_delete, product_field_options_delete, product_field_update, product_follower_delete, product_image_delete, product_variation_delete, project_delete, project_field_delete, project_field_options_delete, project_field_update, stage_delete, stage_update, task_delete, webhook_delete
