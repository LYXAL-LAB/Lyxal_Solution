# Couverture du connecteur `recruitee`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : Recruitee, version `1` (OpenAPI 3.0.3)
* Empreinte de la spécification : `sha256:026ef04d7106bf93a5f607568965cc4bdfab867f701f532bfa663cbc8d8687d5`
* Source : https://apidocs.recruitee.com (page lue le 2026-12-30 ; groupes du recrutement)
* Licence de la spécification : aucune : non recopiée dans le dépôt (empreinte dans coverage.md), lue pour les noms, chemins et champs
* Version du connecteur : `0.1.0`
* Opérations : 227 générées, 48 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `candidates` | `activity_list` | `GET /tracking/activities` | read | — | json_pointer |
| `candidates` | `attachment_delete` | `DELETE /attachments/{id}` | write | — | json_pointer |
| `candidates` | `candidate_activity_list` | `GET /tracking/candidates/{candidate_id}/activities` | read | — | json_pointer |
| `candidates` | `candidate_attachment_list` | `GET /candidates/{candidate_id}/attachments` | read | — | json_pointer |
| `candidates` | `candidate_bulk_add_sources` | `PATCH /bulk/candidates/sources` | write | — | json_pointer |
| `candidates` | `candidate_bulk_add_tags` | `PATCH /bulk/candidates/tags` | write | — | json_pointer |
| `candidates` | `candidate_bulk_add_task` | `PATCH /bulk/candidates/task` | write | — | json_pointer |
| `candidates` | `candidate_bulk_assign` | `PATCH /bulk/candidates/assign` | write | — | json_pointer |
| `candidates` | `candidate_bulk_change_stage` | `PATCH /bulk/candidates/change_stage` | write | — | json_pointer |
| `candidates` | `candidate_bulk_delete` | `PATCH /bulk/candidates/destroy` | write | — | json_pointer |
| `candidates` | `candidate_bulk_disqualify` | `PATCH /bulk/candidates/disqualify` | write | — | json_pointer |
| `candidates` | `candidate_bulk_follow` | `PATCH /bulk/candidates/follow` | write | — | json_pointer |
| `candidates` | `candidate_bulk_requalify` | `PATCH /bulk/candidates/requalify` | write | — | json_pointer |
| `candidates` | `candidate_bulk_restore` | `PATCH /bulk/candidates/retrieve` | write | — | json_pointer |
| `candidates` | `candidate_bulk_set_expiry` | `PATCH /bulk/candidates/set_gdpr_custom_expires_at` | write | — | json_pointer |
| `candidates` | `candidate_bulk_unassign` | `PATCH /bulk/candidates/unassign` | write | — | json_pointer |
| `candidates` | `candidate_bulk_unfollow` | `PATCH /bulk/candidates/unfollow` | write | — | json_pointer |
| `candidates` | `candidate_conceal` | `PATCH /candidates/{id}/conceal` | write | — | json_pointer |
| `candidates` | `candidate_cover_letter_delete` | `DELETE /candidates/{id}/delete_cover_letter` | write | — | json_pointer |
| `candidates` | `candidate_cover_letter_set` | `PATCH /candidates/{id}/set_as_cover_letter/{attachment_id}` | write | — | json_pointer |
| `candidates` | `candidate_create` | `POST /candidates` | write | — | json_pointer |
| `candidates` | `candidate_cv_delete` | `DELETE /candidates/{id}/delete_cv` | write | — | json_pointer |
| `candidates` | `candidate_cv_parse` | `POST /candidates/{id}/parse_cv` | write | — | json_pointer |
| `candidates` | `candidate_cv_set` | `PATCH /candidates/{id}/set_as_cv/{attachment_id}` | write | — | json_pointer |
| `candidates` | `candidate_cv_text_get` | `GET /candidates/{id}/parsed_cv` | read | — | json_pointer |
| `candidates` | `candidate_delete` | `DELETE /candidates/{id}` | write | — | json_pointer |
| `candidates` | `candidate_duplicate_list` | `GET /candidates/{id}/duplicates` | read | — | json_pointer |
| `candidates` | `candidate_field_create` | `POST /custom_fields/candidates/{candidate_id}/fields` | write | — | json_pointer |
| `candidates` | `candidate_field_delete` | `DELETE /custom_fields/candidates/fields` | write | — | json_pointer |
| `candidates` | `candidate_field_list` | `GET /custom_fields/fields/searchable` | read | — | json_pointer |
| `candidates` | `candidate_field_update` | `PATCH /custom_fields/candidates/fields/{id}` | write | — | json_pointer |
| `candidates` | `candidate_follow` | `PATCH /candidates/{id}/follow` | write | — | json_pointer |
| `candidates` | `candidate_follower_add` | `POST /candidates/{id}/followers` | write | — | json_pointer |
| `candidates` | `candidate_follower_remove` | `DELETE /candidates/{id}/followers` | write | — | json_pointer |
| `candidates` | `candidate_get` | `GET /candidates/{id}` | read | — | json_pointer |
| `candidates` | `candidate_list` | `GET /candidates` | read | offset_limit | json_pointer |
| `candidates` | `candidate_merge` | `PATCH /candidates/{id}/merge` | write | — | json_pointer |
| `candidates` | `candidate_note_create` | `POST /candidates/{candidate_id}/notes` | write | — | json_pointer |
| `candidates` | `candidate_note_list` | `GET /candidates/{candidate_id}/notes` | read | — | json_pointer |
| `candidates` | `candidate_photo_remove` | `PATCH /candidates/{id}/remove_photo` | write | — | json_pointer |
| `candidates` | `candidate_presence_get` | `GET /candidates/check_presence` | read | — | json_pointer |
| `candidates` | `candidate_restore` | `POST /candidates/{id}/retrieve` | write | — | json_pointer |
| `candidates` | `candidate_reveal` | `PATCH /candidates/{id}/reveal` | write | — | json_pointer |
| `candidates` | `candidate_search` | `GET /search/new/candidates` | read | page_number | json_pointer |
| `candidates` | `candidate_similar_get` | `GET /candidates/similar` | read | — | json_pointer |
| `candidates` | `candidate_source_add` | `POST /candidates/{candidate_id}/sources` | write | — | json_pointer |
| `candidates` | `candidate_source_remove` | `DELETE /candidates/{candidate_id}/sources` | write | — | json_pointer |
| `candidates` | `candidate_tag_add` | `POST /candidates/{candidate_id}/tags` | write | — | json_pointer |
| `candidates` | `candidate_tag_remove` | `DELETE /candidates/{candidate_id}/tags` | write | — | json_pointer |
| `candidates` | `candidate_task_list` | `GET /candidates/{candidate_id}/tasks` | read | — | json_pointer |
| `candidates` | `candidate_unfollow` | `PATCH /candidates/{id}/unfollow` | write | — | json_pointer |
| `candidates` | `candidate_update` | `PATCH /candidates/{id}` | write | — | json_pointer |
| `candidates` | `note_checklist_update` | `PATCH /notes/{id}/checklist` | write | — | json_pointer |
| `candidates` | `note_delete` | `DELETE /notes/{id}` | write | — | json_pointer |
| `candidates` | `note_pin` | `PATCH /notes/{id}/pin` | write | — | json_pointer |
| `candidates` | `note_unpin` | `PATCH /notes/{id}/unpin` | write | — | json_pointer |
| `candidates` | `note_update` | `PATCH /notes/{id}` | write | — | json_pointer |
| `candidates` | `offer_activity_list` | `GET /tracking/offers/{offer_id}/activities` | read | — | json_pointer |
| `candidates` | `offer_attachment_list` | `GET /offers/{offer_id}/attachments` | read | — | json_pointer |
| `candidates` | `offer_note_create` | `POST /offers/{offer_id}/notes` | write | — | json_pointer |
| `candidates` | `offer_note_list` | `GET /offers/{offer_id}/notes` | read | — | json_pointer |
| `candidates` | `quick_search_get` | `GET /search/new/quick` | read | — | json_pointer |
| `candidates` | `requisition_activity_list` | `GET /tracking/requisitions/{requisition_id}/activities` | read | — | json_pointer |
| `candidates` | `requisition_attachment_list` | `GET /requisitions/{requisition_id}/attachments` | read | — | json_pointer |
| `candidates` | `requisition_note_create` | `POST /requisitions/{requisition_id}/notes` | write | — | json_pointer |
| `candidates` | `requisition_note_list` | `GET /requisitions/{requisition_id}/notes` | read | — | json_pointer |
| `candidates` | `source_bulk_merge` | `PATCH /sources/merge` | write | — | json_pointer |
| `candidates` | `source_create` | `POST /sources` | write | — | json_pointer |
| `candidates` | `source_delete` | `DELETE /sources` | write | — | json_pointer |
| `candidates` | `source_list` | `GET /sources` | read | — | json_pointer |
| `candidates` | `source_merge` | `PATCH /sources/{id}/merge` | write | — | json_pointer |
| `candidates` | `source_update` | `PATCH /sources/{id}` | write | — | json_pointer |
| `candidates` | `tag_bulk_merge` | `PATCH /tags/merge` | write | — | json_pointer |
| `candidates` | `tag_create` | `POST /tags` | write | — | json_pointer |
| `candidates` | `tag_delete` | `DELETE /tags` | write | — | json_pointer |
| `candidates` | `tag_list` | `GET /tags` | read | — | json_pointer |
| `candidates` | `tag_merge` | `PATCH /tags/{id}/merge` | write | — | json_pointer |
| `candidates` | `tag_update` | `PATCH /tags/{id}` | write | — | json_pointer |
| `candidates` | `talent_pool_activity_list` | `GET /tracking/talent_pools/{talent_pool_id}/activities` | read | — | json_pointer |
| `candidates` | `talent_pool_attachment_list` | `GET /talent_pools/{talent_pool_id}/attachments` | read | — | json_pointer |
| `candidates` | `talent_pool_note_create` | `POST /talent_pools/{talent_pool_id}/notes` | write | — | json_pointer |
| `candidates` | `talent_pool_note_list` | `GET /talent_pools/{talent_pool_id}/notes` | read | — | json_pointer |
| `candidates` | `task_complete` | `PATCH /tasks/{id}/completion` | write | — | json_pointer |
| `candidates` | `task_create` | `POST /tasks` | write | — | json_pointer |
| `candidates` | `task_delete` | `DELETE /tasks/{id}` | write | — | json_pointer |
| `candidates` | `task_get` | `GET /tasks/{id}` | read | — | json_pointer |
| `candidates` | `task_list` | `GET /tasks` | read | page_number | json_pointer |
| `candidates` | `task_update` | `PATCH /tasks/{id}` | write | — | json_pointer |
| `company` | `department_bulk_delete` | `DELETE /departments` | write | — | json_pointer |
| `company` | `department_bulk_merge` | `PATCH /departments/merge` | write | — | json_pointer |
| `company` | `department_create` | `POST /departments` | write | — | json_pointer |
| `company` | `department_delete` | `DELETE /departments/{id}` | write | — | json_pointer |
| `company` | `department_get` | `GET /departments/{id}` | read | — | json_pointer |
| `company` | `department_list` | `GET /departments` | read | — | json_pointer |
| `company` | `department_merge` | `PATCH /departments/{id}/merge` | write | — | json_pointer |
| `company` | `department_update` | `PATCH /departments/{id}` | write | — | json_pointer |
| `company` | `location_archive` | `PATCH /locations/{id}/archive` | write | — | json_pointer |
| `company` | `location_create` | `POST /locations` | write | — | json_pointer |
| `company` | `location_delete` | `DELETE /locations/{id}` | write | — | json_pointer |
| `company` | `location_duplicate` | `PATCH /locations/{id}/duplicate` | write | — | json_pointer |
| `company` | `location_get` | `GET /locations/{id}` | read | — | json_pointer |
| `company` | `location_list` | `GET /locations` | read | page_number | json_pointer |
| `company` | `location_offer_list` | `GET /locations/{id}/offers` | read | — | json_pointer |
| `company` | `location_restore` | `PATCH /locations/{id}/retrieve` | write | — | json_pointer |
| `company` | `location_update` | `PATCH /locations/{id}` | write | — | json_pointer |
| `company` | `membership_list` | `GET /memberships` | read | page_number | json_pointer |
| `company` | `role_ability_list` | `GET /roles/abilities` | read | — | json_pointer |
| `company` | `role_get` | `GET /roles/{id}` | read | — | json_pointer |
| `company` | `role_list` | `GET /roles` | read | page_number | json_pointer |
| `interviews` | `candidate_evaluation_scope_get` | `GET /interview/candidates/{candidate_id}/results/scopes` | read | — | json_pointer |
| `interviews` | `candidate_evaluation_summary_get` | `GET /interview/candidates/{candidate_id}/results/aggregated` | read | — | json_pointer |
| `interviews` | `candidate_hidden_evaluation_list` | `GET /interview/candidates/{candidate_id}/results/hidden` | read | page_number | json_pointer |
| `interviews` | `candidate_scorecard_get` | `GET /interview/candidates/{candidate_id}/results/scorecards` | read | — | json_pointer |
| `interviews` | `interview_candidate_template_list` | `GET /interview/candidates/{candidate_id}/templates` | read | — | json_pointer |
| `interviews` | `interview_event_create` | `POST /interview/candidates/{candidate_id}/events` | write | — | json_pointer |
| `interviews` | `interview_event_delete` | `DELETE /interview/events/{id}` | write | — | json_pointer |
| `interviews` | `interview_event_get` | `GET /interview/events/{id}` | read | — | json_pointer |
| `interviews` | `interview_event_list` | `GET /interview/events` | read | page_number | json_pointer |
| `interviews` | `interview_event_location_list` | `GET /interview/events/locations` | read | — | json_pointer |
| `interviews` | `interview_event_reschedule` | `PATCH /interview/events/{id}/schedule` | write | — | json_pointer |
| `interviews` | `interview_event_schedule` | `POST /interview/events/{id}/schedule` | write | — | json_pointer |
| `interviews` | `interview_event_update` | `PATCH /interview/events/{id}` | write | — | json_pointer |
| `interviews` | `interview_event_video_provider_list` | `GET /interview/events/video_providers` | read | — | json_pointer |
| `interviews` | `interview_result_create` | `POST /interview/candidates/{candidate_id}/results` | write | — | json_pointer |
| `interviews` | `interview_result_delete` | `DELETE /interview/results/{id}` | write | — | json_pointer |
| `interviews` | `interview_result_get` | `GET /interview/results/{id}` | read | — | json_pointer |
| `interviews` | `interview_result_list` | `GET /interview/results` | read | page_number | json_pointer |
| `interviews` | `interview_result_request_bulk_dismiss` | `PATCH /interview/result_requests/dismiss` | write | — | json_pointer |
| `interviews` | `interview_result_request_create` | `POST /interview/candidates/{candidate_id}/result_requests` | write | — | json_pointer |
| `interviews` | `interview_result_request_delete` | `DELETE /interview/result_requests/{id}` | write | — | json_pointer |
| `interviews` | `interview_result_request_dismiss` | `PATCH /interview/result_requests/{id}/dismiss` | write | — | json_pointer |
| `interviews` | `interview_result_request_list` | `GET /interview/result_requests` | read | page_number | json_pointer |
| `interviews` | `interview_result_request_restore` | `PATCH /interview/result_requests/{id}/revert` | write | — | json_pointer |
| `interviews` | `interview_result_update` | `PATCH /interview/results/{id}` | write | — | json_pointer |
| `interviews` | `interview_template_category_list` | `GET /interview/templates/categories` | read | — | json_pointer |
| `interviews` | `interview_template_create` | `POST /interview/templates` | write | — | json_pointer |
| `interviews` | `interview_template_delete` | `DELETE /interview/templates/{id}` | write | — | json_pointer |
| `interviews` | `interview_template_duplicate` | `POST /interview/templates/{source_id}` | write | — | json_pointer |
| `interviews` | `interview_template_list` | `GET /interview/templates` | read | — | json_pointer |
| `interviews` | `interview_template_update` | `PATCH /interview/templates/{id}` | write | — | json_pointer |
| `jobs` | `offer_archive` | `PATCH /offers/{id}/archive` | write | — | json_pointer |
| `jobs` | `offer_bulk_delete_archived` | `PATCH /bulk/offers/delete_archived` | write | — | json_pointer |
| `jobs` | `offer_bulk_disable_referral` | `PATCH /bulk/offers/disable_referral_program` | write | — | json_pointer |
| `jobs` | `offer_bulk_enable_referral` | `PATCH /bulk/offers/enable_referral_program` | write | — | json_pointer |
| `jobs` | `offer_bulk_follow` | `PATCH /bulk/offers/follow` | write | — | json_pointer |
| `jobs` | `offer_bulk_restore` | `PATCH /bulk/offers/retrieve_archived` | write | — | json_pointer |
| `jobs` | `offer_bulk_unfollow` | `PATCH /bulk/offers/unfollow` | write | — | json_pointer |
| `jobs` | `offer_close` | `PATCH /offers/{id}/close` | write | — | json_pointer |
| `jobs` | `offer_create` | `POST /offers` | write | — | json_pointer |
| `jobs` | `offer_delete` | `DELETE /offers/{id}` | write | — | json_pointer |
| `jobs` | `offer_draft` | `PATCH /offers/{id}/draft` | write | — | json_pointer |
| `jobs` | `offer_duplicate` | `PATCH /offers/{id}/duplicate` | write | — | json_pointer |
| `jobs` | `offer_follow` | `PATCH /offers/{id}/follow` | write | — | json_pointer |
| `jobs` | `offer_get` | `GET /offers/{id}` | read | — | json_pointer |
| `jobs` | `offer_list` | `GET /offers` | read | page_number | json_pointer |
| `jobs` | `offer_publish` | `PATCH /offers/{id}/publish` | write | — | json_pointer |
| `jobs` | `offer_slug_update` | `PATCH /offers/{id}/change_slug` | write | — | json_pointer |
| `jobs` | `offer_tag_add` | `POST /offers/{offer_id}/offer_tags` | write | — | json_pointer |
| `jobs` | `offer_tag_bulk_merge` | `PATCH /offer_tags/merge` | write | — | json_pointer |
| `jobs` | `offer_tag_create` | `POST /offer_tags` | write | — | json_pointer |
| `jobs` | `offer_tag_delete` | `DELETE /offer_tags` | write | — | json_pointer |
| `jobs` | `offer_tag_list` | `GET /offer_tags` | read | — | json_pointer |
| `jobs` | `offer_tag_merge` | `PATCH /offer_tags/{id}/merge` | write | — | json_pointer |
| `jobs` | `offer_tag_remove` | `DELETE /offers/{offer_id}/offer_tags` | write | — | json_pointer |
| `jobs` | `offer_tag_update` | `PATCH /offer_tags/{id}` | write | — | json_pointer |
| `jobs` | `offer_unarchive` | `PATCH /offers/{id}/unarchive` | write | — | json_pointer |
| `jobs` | `offer_unfollow` | `PATCH /offers/{id}/unfollow` | write | — | json_pointer |
| `jobs` | `offer_unpublish` | `PATCH /offers/{id}/unpublish` | write | — | json_pointer |
| `jobs` | `offer_update` | `PATCH /offers/{id}` | write | — | json_pointer |
| `jobs` | `talent_pool_archive` | `PATCH /talent_pools/{id}/archive` | write | — | json_pointer |
| `jobs` | `talent_pool_create` | `POST /talent_pools` | write | — | json_pointer |
| `jobs` | `talent_pool_delete` | `DELETE /talent_pools/{id}` | write | — | json_pointer |
| `jobs` | `talent_pool_draft` | `PATCH /talent_pools/{id}/draft` | write | — | json_pointer |
| `jobs` | `talent_pool_duplicate` | `PATCH /talent_pools/{id}/duplicate` | write | — | json_pointer |
| `jobs` | `talent_pool_follow` | `PATCH /talent_pools/{id}/follow` | write | — | json_pointer |
| `jobs` | `talent_pool_get` | `GET /talent_pools/{id}` | read | — | json_pointer |
| `jobs` | `talent_pool_list` | `GET /talent_pools` | read | offset_limit | json_pointer |
| `jobs` | `talent_pool_unfollow` | `PATCH /talent_pools/{id}/unfollow` | write | — | json_pointer |
| `jobs` | `talent_pool_update` | `PATCH /talent_pools/{id}` | write | — | json_pointer |
| `offer_letters` | `candidate_offer_letter_list` | `GET /offer_letters/candidates/{candidate_id}/offer_letters` | read | — | json_pointer |
| `offer_letters` | `offer_letter_create` | `POST /offer_letters` | write | — | json_pointer |
| `offer_letters` | `offer_letter_deactivate` | `PATCH /offer_letters/{id}/deactivate` | write | — | json_pointer |
| `offer_letters` | `offer_letter_delete` | `DELETE /offer_letters/{id}` | write | — | json_pointer |
| `offer_letters` | `offer_letter_get` | `GET /offer_letters/{id}` | read | — | json_pointer |
| `offer_letters` | `offer_letter_reactivate` | `PATCH /offer_letters/{id}/reactivate` | write | — | json_pointer |
| `offer_letters` | `offer_letter_send` | `POST /offer_letters/{id}/send` | write | — | json_pointer |
| `offer_letters` | `offer_letter_update` | `PATCH /offer_letters/{id}` | write | — | json_pointer |
| `pipelines` | `candidate_placement_get` | `GET /offers/{offer_id}/candidates/{candidate_id}/placement` | read | — | json_pointer |
| `pipelines` | `disqualify_reason_create` | `POST /disqualify_reasons` | write | — | json_pointer |
| `pipelines` | `disqualify_reason_delete` | `DELETE /disqualify_reasons/{id}` | write | — | json_pointer |
| `pipelines` | `disqualify_reason_list` | `GET /disqualify_reasons` | read | — | json_pointer |
| `pipelines` | `disqualify_reason_update` | `PATCH /disqualify_reasons/{id}` | write | — | json_pointer |
| `pipelines` | `offer_placement_list` | `GET /offers/{offer_id}/placements` | read | — | json_pointer |
| `pipelines` | `offer_stage_placement_list` | `GET /offers/{offer_id}/stages/{stage_id}/placements` | read | page_number | json_pointer |
| `pipelines` | `pipeline_template_assigned_offer_list` | `GET /pipeline_templates/{id}/assigned_offers` | read | page_number | json_pointer |
| `pipelines` | `pipeline_template_assigned_offer_template_list` | `GET /pipeline_templates/{id}/assigned_offer_templates` | read | page_number | json_pointer |
| `pipelines` | `pipeline_template_create` | `POST /pipeline_templates` | write | — | json_pointer |
| `pipelines` | `pipeline_template_delete` | `DELETE /pipeline_templates/{id}` | write | — | json_pointer |
| `pipelines` | `pipeline_template_duplicate` | `POST /pipeline_templates/{id}/duplicate` | write | — | json_pointer |
| `pipelines` | `pipeline_template_get` | `GET /pipeline_templates/{id}` | read | — | json_pointer |
| `pipelines` | `pipeline_template_list` | `GET /pipeline_templates` | read | — | json_pointer |
| `pipelines` | `pipeline_template_set_default` | `PATCH /pipeline_templates/set_default` | write | — | json_pointer |
| `pipelines` | `placement_change_position` | `PATCH /placements/{id}/change_position` | write | — | json_pointer |
| `pipelines` | `placement_change_stage` | `PATCH /placements/{id}/change_stage` | write | — | json_pointer |
| `pipelines` | `placement_create` | `POST /placements` | write | — | json_pointer |
| `pipelines` | `placement_delete` | `DELETE /placements/{id}` | write | — | json_pointer |
| `pipelines` | `placement_disqualify` | `PATCH /placements/{id}/disqualify` | write | — | json_pointer |
| `pipelines` | `placement_hiring_details_get` | `GET /placements/{id}/hiring_details` | read | — | json_pointer |
| `pipelines` | `placement_hiring_details_update` | `PATCH /placements/{id}/hiring_details` | write | — | json_pointer |
| `pipelines` | `placement_hiring_options_get` | `GET /placements/{id}/hiring_details/options` | read | — | json_pointer |
| `pipelines` | `placement_requalify` | `PATCH /placements/{id}/requalify` | write | — | json_pointer |
| `pipelines` | `stage_create` | `POST /pipeline_templates/{pipeline_template_id}/stages` | write | — | json_pointer |
| `pipelines` | `stage_delete` | `PATCH /pipeline_templates/{pipeline_template_id}/stages/delete_and_move_placements/{id}` | write | — | json_pointer |
| `pipelines` | `stage_reorder` | `PATCH /pipeline_templates/{pipeline_template_id}/stages/update_positions` | write | — | json_pointer |
| `pipelines` | `stage_update` | `PATCH /pipeline_templates/{pipeline_template_id}/stages/{id}` | write | — | json_pointer |
| `requisitions` | `requisition_approved_list` | `GET /requisitions/approved` | read | — | json_pointer |
| `requisitions` | `requisition_archive` | `PATCH /requisitions/{requisition_id}/archive` | write | — | json_pointer |
| `requisitions` | `requisition_cancel` | `PATCH /requisitions/{requisition_id}/cancel` | write | — | json_pointer |
| `requisitions` | `requisition_create` | `POST /requisitions` | write | — | json_pointer |
| `requisitions` | `requisition_delete` | `DELETE /requisitions/{requisition_id}` | write | — | json_pointer |
| `requisitions` | `requisition_duplicate` | `POST /requisitions/{requisition_id}/duplicate` | write | — | json_pointer |
| `requisitions` | `requisition_follow` | `PATCH /requisitions/{requisition_id}/follow` | write | — | json_pointer |
| `requisitions` | `requisition_get` | `GET /requisitions/{requisition_id}` | read | — | json_pointer |
| `requisitions` | `requisition_offer_list` | `GET /requisitions/{requisition_id}/offers` | read | — | json_pointer |
| `requisitions` | `requisition_restore` | `PATCH /requisitions/{requisition_id}/retrieve` | write | — | json_pointer |
| `requisitions` | `requisition_unfollow` | `PATCH /requisitions/{requisition_id}/unfollow` | write | — | json_pointer |
| `requisitions` | `requisition_update` | `PATCH /requisitions/{requisition_id}` | write | — | json_pointer |

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `DELETE /roles/{id}` | rôles et accès des personnes : à changer dans l'application de Recruitee | réglages |
| `GET /candidates/counters` | réglage ou affichage de l'application web, sans usage par l'API | réglages |
| `GET /candidates/messages_counters` | réglage ou affichage de l'application web, sans usage par l'API | réglages |
| `GET /interview/events/counters` | réglage ou affichage de l'application web, sans usage par l'API | réglages |
| `GET /interview/templates/` | chemin incomplet dans la documentation (identifiant absent) | réglages |
| `GET /locations/counters` | réglage ou affichage de l'application web, sans usage par l'API | réglages |
| `GET /locations/translation_counters` | réglage ou affichage de l'application web, sans usage par l'API | réglages |
| `GET /requisitions` | dépréciée par le fournisseur | réglages |
| `GET /requisitions/counters` | dépréciée par le fournisseur | réglages |
| `GET /search/new/candidates/export` | export CSV : la recherche paginée rend les mêmes candidats | réglages |
| `PATCH /bulk/offers/switch_wysiwyg_editors` | réglage ou affichage de l'application web, sans usage par l'API | réglages |
| `PATCH /candidates/{id}/copy_to_company` | copie vers une autre entreprise que celle de la connexion | réglages |
| `PATCH /candidates/{id}/update_cover_letter` | fichier envoyé en multipart/form-data dont la forme n'est pas décrite par la documentation | réglages |
| `PATCH /candidates/{id}/update_cv` | fichier envoyé en multipart/form-data dont la forme n'est pas décrite par la documentation | réglages |
| `PATCH /candidates/{id}/view` | réglage ou affichage de l'application web, sans usage par l'API | réglages |
| `PATCH /companies/{id}/leave` | rôles et accès des personnes : à changer dans l'application de Recruitee | réglages |
| `PATCH /company` | rôles et accès des personnes : à changer dans l'application de Recruitee | réglages |
| `PATCH /disqualify_reasons/update_positions` | réglage ou affichage de l'application web, sans usage par l'API | réglages |
| `PATCH /interview/templates/update_positions` | réglage ou affichage de l'application web, sans usage par l'API | réglages |
| `PATCH /memberships/{id}` | rôles et accès des personnes : à changer dans l'application de Recruitee | réglages |
| `PATCH /offer_letters/{id}/preview` | réglage ou affichage de l'application web, sans usage par l'API | réglages |
| `PATCH /offers/update_positions` | réglage ou affichage de l'application web, sans usage par l'API | réglages |
| `PATCH /offers/{id}/preview` | réglage ou affichage de l'application web, sans usage par l'API | réglages |
| `PATCH /offers/{id}/upload_sharing_image` | fichier envoyé en multipart/form-data dont la forme n'est pas décrite par la documentation | réglages |
| `PATCH /pipeline_templates/` | chemin incomplet dans la documentation (identifiant absent) | réglages |
| `PATCH /pipeline_templates/update_positions` | réglage ou affichage de l'application web, sans usage par l'API | réglages |
| `PATCH /placements/update_candidate_positions` | réglage ou affichage de l'application web, sans usage par l'API | réglages |
| `PATCH /placements/update_positions` | réglage ou affichage de l'application web, sans usage par l'API | réglages |
| `PATCH /roles/update_positions` | réglage ou affichage de l'application web, sans usage par l'API | réglages |
| `PATCH /roles/{id}` | rôles et accès des personnes : à changer dans l'application de Recruitee | réglages |
| `PATCH /roles/{id}/duplicate` | rôles et accès des personnes : à changer dans l'application de Recruitee | réglages |
| `PATCH /talent_pools/update_positions` | réglage ou affichage de l'application web, sans usage par l'API | réglages |
| `PATCH /toggle_academy_button` | réglage ou affichage de l'application web, sans usage par l'API | réglages |
| `POST /attachments` | fichier envoyé en multipart/form-data dont la forme n'est pas décrite par la documentation | réglages |
| `POST /candidates/import` | fichier envoyé en multipart/form-data dont la forme n'est pas décrite par la documentation | réglages |
| `POST /companies` | création d'une autre entreprise que celle de la connexion | réglages |
| `POST /interview/events/{id}/destroy` | même suppression que DELETE /interview/events/{id}, par un autre chemin | réglages |
| `POST /interview/events/{id}/meeting_capture/send_again` | réglage ou affichage de l'application web, sans usage par l'API | réglages |
| `POST /offer_letters/careers/embedded-code` | rend un code d'autorisation de l'éditeur intégré (secret) | réglages |
| `POST /offers/preview` | réglage ou affichage de l'application web, sans usage par l'API | réglages |
| `POST /offers/{id}/upload_cover_image` | fichier envoyé en multipart/form-data dont la forme n'est pas décrite par la documentation | réglages |
| `POST /offers/{offer_id}/candidates` | même création que POST /candidates | réglages |
| `POST /roles` | rôles et accès des personnes : à changer dans l'application de Recruitee | réglages |
| `POST /search/new/candidates` | même recherche que GET /search/new/candidates | réglages |
| `POST /search/new/candidates/export` | export CSV : la recherche paginée rend les mêmes candidats | réglages |
| `POST /search/new/fs_counts` | réglage ou affichage de l'application web, sans usage par l'API | réglages |
| `POST /talent_pools/candidates` | même création que POST /candidates | réglages |
| `PUT /roles/{id}` | rôles et accès des personnes : à changer dans l'application de Recruitee | réglages |

## Écarts depuis la génération précédente

Version `0.1.1` (spécification `1`) : ajouts ou modifications compatibles.
* Modifiées : `candidate_hidden_evaluation_list`, `candidate_list`, `candidate_search`, `interview_event_list`, `interview_result_list`, `interview_result_request_list`, `location_list`, `membership_list`, `offer_list`, `offer_stage_placement_list`, `pipeline_template_assigned_offer_list`, `pipeline_template_assigned_offer_template_list`, `role_list`, `talent_pool_list`, `task_list`

## Points à relire

- [x] `auth` : moyens bearer : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai department_list ; « qui suis-je » absent
- [x] `cases` : offer_create : entrées du cas fixées par les réglages (offer) ; tag_create : entrées du cas fixées par les réglages (tags) ; talent_pool_update : entrées du cas fixées par les réglages (id, talent_pool)
- [x] `i18n` : clés lyxal_i18n connect.recruitee.name, connect.recruitee.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : candidate_hidden_evaluation_list.limit : valeur par défaut 100 (réglages [inputs.defaults]) ; candidate_list.limit : valeur par défaut 100 (réglages [inputs.defaults]) ; candidate_note_create.note.body_json.doc.content[] : objet de plus de 4 niveaux, taille sérialisée bornée ; candidate_search.limit : valeur par défaut 100 (réglages [inputs.defaults]) ; interview_event_list.limit : valeur par défaut 100 (réglages [inputs.defaults]) ; interview_result_list.limit : valeur par défaut 100 (réglages [inputs.defaults]) ; interview_result_request_list.limit : valeur par défaut 100 (réglages [inputs.defaults]) ; interview_template_update.interview_template.interview_questions[].interview_question_options[] : objet de plus de 4 niveaux, taille sérialisée bornée ; listes de requête écrites à crochets (réglages [inputs] bracket_lists) : admin_ids[], aggs[], candidate_ids[], candidates[], categories[], department_ids[], educations[], email[], employment_types[], events[], experiences[], hiring_manager_ids[], ids[], include[], lang_codes[], location_ids[], offer_ids[], offer_tags[], offers[], priorities[], recruiter_ids[], requisitions[], sources[], statuses[], tag_ids[], tags[], talent_pools[] ; location_create.location.country_code : règle country_code_iso2 déduite du nom ; location_list.limit : valeur par défaut 100 (réglages [inputs.defaults]) ; location_update.location.country_code : règle country_code_iso2 déduite du nom ; membership_list.limit : valeur par défaut 100 (réglages [inputs.defaults]) ; note_checklist_update.note.body_json.doc.content[] : objet de plus de 4 niveaux, taille sérialisée bornée ; offer_letter_update.offer_letter.disclaimer.description_json.doc.content[] : objet de plus de 4 niveaux, taille sérialisée bornée ; offer_letter_update.offer_letter.salary.currency : règle currency_code déduite du nom ; offer_list.limit : valeur par défaut 100 (réglages [inputs.defaults]) ; offer_stage_placement_list.limit : valeur par défaut 100 (réglages [inputs.defaults]) ; pipeline_template_assigned_offer_list.limit : valeur par défaut 100 (réglages [inputs.defaults]) ; pipeline_template_assigned_offer_template_list.limit : valeur par défaut 100 (réglages [inputs.defaults]) ; requisition_update.requisition.approval_request.body_json.doc.content[] : objet de plus de 4 niveaux, taille sérialisée bornée ; role_list.limit : valeur par défaut 100 (réglages [inputs.defaults]) ; stage_create.stage.action_templates[].data.body_json : objet de plus de 4 niveaux, taille sérialisée bornée ; stage_create.stage.action_templates[].data.visibility : objet de plus de 4 niveaux, taille sérialisée bornée ; stage_update.stage.action_templates[].data.body_json : objet de plus de 4 niveaux, taille sérialisée bornée ; stage_update.stage.action_templates[].data.visibility : objet de plus de 4 niveaux, taille sérialisée bornée ; talent_pool_list.limit : valeur par défaut 100 (réglages [inputs.defaults]) ; task_list.limit : valeur par défaut 100 (réglages [inputs.defaults])
- [x] `license` : licence de la spécification : aucune : non recopiée dans le dépôt (empreinte dans coverage.md), lue pour les noms, chemins et champs
- [x] `output` : 49 succès dont la description ne dit pas le contenu, rendus tels quels sauf une page HTML (output.format any) : activity_list, candidate_activity_list, candidate_bulk_change_stage, candidate_bulk_restore, candidate_conceal, candidate_duplicate_list, candidate_evaluation_scope_get, candidate_field_create, candidate_merge, candidate_offer_letter_list, candidate_reveal, department_bulk_delete, department_bulk_merge, department_delete, department_merge, interview_event_delete, interview_event_video_provider_list, interview_result_request_delete, interview_result_request_restore, note_delete, note_pin, note_update, offer_activity_list, offer_bulk_delete_archived, offer_bulk_disable_referral, offer_bulk_enable_referral, offer_bulk_follow, offer_bulk_restore, offer_bulk_unfollow, offer_draft, offer_slug_update, offer_tag_bulk_merge, offer_tag_delete, offer_tag_update, pipeline_template_delete, requisition_activity_list, requisition_delete, requisition_note_create, requisition_update, role_get, source_bulk_merge, source_delete, stage_create, tag_bulk_merge, tag_delete, tag_merge, tag_update, talent_pool_activity_list, talent_pool_note_create ; placement_hiring_details_get : réponse entière (placement à côté de references)
- [x] `pagination` : candidate_field_list : liste sans pagination reconnue (none) ; candidate_scorecard_get : liste sans pagination reconnue (none) ; department_list : liste sans pagination reconnue (none) ; disqualify_reason_list : liste sans pagination reconnue (none) ; interview_event_location_list : liste sans pagination reconnue (none) ; interview_template_category_list : liste sans pagination reconnue (none) ; location_offer_list : liste sans pagination reconnue (none) ; offer_placement_list : liste sans pagination reconnue (none) ; offer_tag_list : liste sans pagination reconnue (none) ; pipeline_template_list : liste sans pagination reconnue (none) ; requisition_approved_list : liste sans pagination reconnue (none) ; requisition_offer_list : liste sans pagination reconnue (none) ; source_list : liste sans pagination reconnue (none) ; tag_list : liste sans pagination reconnue (none)
- [x] `rate_limit` : débit déclaré : {"level": "connection", "per_second": 10} (documentation du service) et limites des réponses (4 Mio)
- [x] `secrets` : champs secrets retirés des réponses (output.redact) : cover_letter_file_original_url (12), cover_letter_file_url (12), cv_original_url (12), cv_url (13), event_url (6), file_url (7), google_calendar_url (6), image_thumbnail_url (6), image_url (6), mailbox_email (42), photo_normal_url (49), photo_thumb_url (77), photo_url (12), sync_url (6), token (20), yahoo_calendar_url (6)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : attachment_delete, candidate_bulk_change_stage, candidate_bulk_delete, candidate_bulk_disqualify, candidate_bulk_set_expiry, candidate_cover_letter_delete, candidate_cv_delete, candidate_delete, candidate_field_delete, candidate_follower_remove, candidate_merge, candidate_reveal, candidate_source_remove, candidate_tag_remove, department_bulk_delete, department_bulk_merge, department_delete, department_merge, disqualify_reason_delete, interview_event_create, interview_event_delete, interview_event_reschedule, interview_event_schedule, interview_result_delete, interview_result_request_create, interview_result_request_delete, interview_template_delete, location_delete, note_delete, offer_archive, offer_bulk_delete_archived, offer_close, offer_delete, offer_draft, offer_letter_delete, offer_letter_send, offer_publish, offer_tag_delete, offer_tag_remove, offer_unpublish, pipeline_template_delete, placement_change_stage, placement_delete, placement_disqualify, placement_hiring_details_update, requisition_delete, source_bulk_merge, source_delete, source_merge, stage_delete, tag_bulk_merge, tag_delete, tag_merge, talent_pool_delete, task_delete
