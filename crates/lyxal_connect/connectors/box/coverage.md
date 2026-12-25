# Couverture du connecteur `box`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : 3 descriptions OpenAPI, version `2024.0, 2025.0, 2026.0` (OpenAPI en 3 fichiers)
* Empreinte de la spécification : `sha256:489dbbac794a21387ac906ae2dd605548b6d065940c97542c0e13ef328ee8514`
* Source : https://github.com/box/box-openapi/tree/048831234d25bc6a096f783db76f394d92d0cdea (openapi.json, openapi/openapi-v2025.0.json, openapi/openapi-v2026.0.json, JSON resserré)
* Licence de la spécification : Apache 2.0 (texte recopié : specs/box/LICENSE)
* Version du connecteur : `0.1.0`
* Opérations : 194 générées, 189 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `ai` | `ai_agent_create` | `POST /ai_agents` | write | — | json_pointer |
| `ai` | `ai_agent_default_get` | `GET /ai_agent_default` | read | — | json_pointer |
| `ai` | `ai_agent_delete` | `DELETE /ai_agents/{agent_id}` | write | — | json_pointer |
| `ai` | `ai_agent_get` | `GET /ai_agents/{agent_id}` | read | — | json_pointer |
| `ai` | `ai_agent_list` | `GET /ai_agents` | read | cursor_param | json_pointer |
| `ai` | `ai_agent_update` | `PUT /ai_agents/{agent_id}` | write | — | json_pointer |
| `ai` | `ai_metadata_extract` | `POST /ai/extract` | write | — | json_pointer |
| `ai` | `ai_question_ask` | `POST /ai/ask` | write | — | json_pointer |
| `ai` | `ai_structured_extract` | `POST /ai/extract_structured` | write | — | json_pointer |
| `ai` | `ai_text_generate` | `POST /ai/text_gen` | write | — | json_pointer |
| `collaborations` | `collaboration_create` | `POST /collaborations` | write | — | json_pointer |
| `collaborations` | `collaboration_delete` | `DELETE /collaborations/{collaboration_id}` | write | — | json_pointer |
| `collaborations` | `collaboration_get` | `GET /collaborations/{collaboration_id}` | read | — | json_pointer |
| `collaborations` | `collaboration_update` | `PUT /collaborations/{collaboration_id}` | write | — | json_pointer |
| `collaborations` | `comment_create` | `POST /comments` | write | — | json_pointer |
| `collaborations` | `comment_delete` | `DELETE /comments/{comment_id}` | write | — | json_pointer |
| `collaborations` | `comment_get` | `GET /comments/{comment_id}` | read | — | json_pointer |
| `collaborations` | `comment_update` | `PUT /comments/{comment_id}` | write | — | json_pointer |
| `collaborations` | `pending_collaboration_list` | `GET /collaborations` | read | offset_limit | json_pointer |
| `collaborations` | `task_assignment_create` | `POST /task_assignments` | write | — | json_pointer |
| `collaborations` | `task_assignment_delete` | `DELETE /task_assignments/{task_assignment_id}` | write | — | json_pointer |
| `collaborations` | `task_assignment_get` | `GET /task_assignments/{task_assignment_id}` | read | — | json_pointer |
| `collaborations` | `task_assignment_list` | `GET /tasks/{task_id}/assignments` | read | — | json_pointer |
| `collaborations` | `task_assignment_update` | `PUT /task_assignments/{task_assignment_id}` | write | — | json_pointer |
| `collaborations` | `task_create` | `POST /tasks` | write | — | json_pointer |
| `collaborations` | `task_delete` | `DELETE /tasks/{task_id}` | write | — | json_pointer |
| `collaborations` | `task_get` | `GET /tasks/{task_id}` | read | — | json_pointer |
| `collaborations` | `task_update` | `PUT /tasks/{task_id}` | write | — | json_pointer |
| `enterprise` | `allowed_domain_create` | `POST /collaboration_whitelist_entries` | write | — | json_pointer |
| `enterprise` | `allowed_domain_delete` | `DELETE /collaboration_whitelist_entries/{collaboration_whitelist_entry_id}` | write | — | json_pointer |
| `enterprise` | `allowed_domain_get` | `GET /collaboration_whitelist_entries/{collaboration_whitelist_entry_id}` | read | — | json_pointer |
| `enterprise` | `allowed_domain_list` | `GET /collaboration_whitelist_entries` | read | cursor_param | json_pointer |
| `enterprise` | `device_pinner_delete` | `DELETE /device_pinners/{device_pinner_id}` | write | — | json_pointer |
| `enterprise` | `device_pinner_get` | `GET /device_pinners/{device_pinner_id}` | read | — | json_pointer |
| `enterprise` | `domain_exemption_create` | `POST /collaboration_whitelist_exempt_targets` | write | — | json_pointer |
| `enterprise` | `domain_exemption_delete` | `DELETE /collaboration_whitelist_exempt_targets/{collaboration_whitelist_exempt_target_id}` | write | — | json_pointer |
| `enterprise` | `domain_exemption_get` | `GET /collaboration_whitelist_exempt_targets/{collaboration_whitelist_exempt_target_id}` | read | — | json_pointer |
| `enterprise` | `domain_exemption_list` | `GET /collaboration_whitelist_exempt_targets` | read | cursor_param | json_pointer |
| `enterprise` | `enterprise_device_pinner_list` | `GET /enterprises/{enterprise_id}/device_pinners` | read | cursor_param | json_pointer |
| `enterprise` | `shield_list_create` | `POST /shield_lists` | write | — | json_pointer |
| `enterprise` | `shield_list_delete` | `DELETE /shield_lists/{shield_list_id}` | write | — | json_pointer |
| `enterprise` | `shield_list_get` | `GET /shield_lists/{shield_list_id}` | read | — | json_pointer |
| `enterprise` | `shield_list_list` | `GET /shield_lists` | read | — | json_pointer |
| `enterprise` | `shield_list_update` | `PUT /shield_lists/{shield_list_id}` | write | — | json_pointer |
| `enterprise` | `terms_of_service_create` | `POST /terms_of_services` | write | — | json_pointer |
| `enterprise` | `terms_of_service_get` | `GET /terms_of_services/{terms_of_service_id}` | read | — | json_pointer |
| `enterprise` | `terms_of_service_list` | `GET /terms_of_services` | read | — | json_pointer |
| `enterprise` | `terms_of_service_status_create` | `POST /terms_of_service_user_statuses` | write | — | json_pointer |
| `enterprise` | `terms_of_service_status_list` | `GET /terms_of_service_user_statuses` | read | — | json_pointer |
| `enterprise` | `terms_of_service_status_update` | `PUT /terms_of_service_user_statuses/{terms_of_service_user_status_id}` | write | — | json_pointer |
| `enterprise` | `terms_of_service_update` | `PUT /terms_of_services/{terms_of_service_id}` | write | — | json_pointer |
| `files` | `file_classification_add` | `POST /files/{file_id}/metadata/enterprise/securityClassification-6VMVochwUWo` | write | — | json_pointer |
| `files` | `file_classification_delete` | `DELETE /files/{file_id}/metadata/enterprise/securityClassification-6VMVochwUWo` | write | — | json_pointer |
| `files` | `file_classification_get` | `GET /files/{file_id}/metadata/enterprise/securityClassification-6VMVochwUWo` | read | — | json_pointer |
| `files` | `file_collaboration_list` | `GET /files/{file_id}/collaborations` | read | cursor_param | json_pointer |
| `files` | `file_comment_list` | `GET /files/{file_id}/comments` | read | offset_limit | json_pointer |
| `files` | `file_copy` | `POST /files/{file_id}/copy` | write | — | json_pointer |
| `files` | `file_delete` | `DELETE /files/{file_id}` | write | — | json_pointer |
| `files` | `file_get` | `GET /files/{file_id}` | read | — | json_pointer |
| `files` | `file_metadata_create` | `POST /files/{file_id}/metadata/{scope}/{template_key}` | write | — | json_pointer |
| `files` | `file_metadata_delete` | `DELETE /files/{file_id}/metadata/{scope}/{template_key}` | write | — | json_pointer |
| `files` | `file_metadata_get` | `GET /files/{file_id}/metadata/{scope}/{template_key}` | read | — | json_pointer |
| `files` | `file_metadata_list` | `GET /files/{file_id}/metadata` | read | — | json_pointer |
| `files` | `file_restore` | `POST /files/{file_id}` | write | — | json_pointer |
| `files` | `file_task_list` | `GET /files/{file_id}/tasks` | read | — | json_pointer |
| `files` | `file_trash_delete` | `DELETE /files/{file_id}/trash` | write | — | json_pointer |
| `files` | `file_trash_get` | `GET /files/{file_id}/trash` | read | — | json_pointer |
| `files` | `file_update` | `PUT /files/{file_id}` | write | — | json_pointer |
| `files` | `file_version_delete` | `DELETE /files/{file_id}/versions/{file_version_id}` | write | — | json_pointer |
| `files` | `file_version_get` | `GET /files/{file_id}/versions/{file_version_id}` | read | — | json_pointer |
| `files` | `file_version_list` | `GET /files/{file_id}/versions` | read | offset_limit | json_pointer |
| `files` | `file_version_promote` | `POST /files/{file_id}/versions/current` | write | — | json_pointer |
| `files` | `file_version_restore` | `PUT /files/{file_id}/versions/{file_version_id}` | write | — | json_pointer |
| `files` | `file_watermark_delete` | `DELETE /files/{file_id}/watermark` | write | — | json_pointer |
| `files` | `file_watermark_get` | `GET /files/{file_id}/watermark` | read | — | json_pointer |
| `files` | `file_watermark_set` | `PUT /files/{file_id}/watermark` | write | — | json_pointer |
| `folders` | `collection_get` | `GET /collections/{collection_id}` | read | — | json_pointer |
| `folders` | `collection_item_list` | `GET /collections/{collection_id}/items` | read | offset_limit | json_pointer |
| `folders` | `collection_list` | `GET /collections` | read | offset_limit | json_pointer |
| `folders` | `folder_classification_add` | `POST /folders/{folder_id}/metadata/enterprise/securityClassification-6VMVochwUWo` | write | — | json_pointer |
| `folders` | `folder_classification_delete` | `DELETE /folders/{folder_id}/metadata/enterprise/securityClassification-6VMVochwUWo` | write | — | json_pointer |
| `folders` | `folder_classification_get` | `GET /folders/{folder_id}/metadata/enterprise/securityClassification-6VMVochwUWo` | read | — | json_pointer |
| `folders` | `folder_collaboration_list` | `GET /folders/{folder_id}/collaborations` | read | cursor_param | json_pointer |
| `folders` | `folder_copy` | `POST /folders/{folder_id}/copy` | write | — | json_pointer |
| `folders` | `folder_create` | `POST /folders` | write | — | json_pointer |
| `folders` | `folder_delete` | `DELETE /folders/{folder_id}` | write | — | json_pointer |
| `folders` | `folder_get` | `GET /folders/{folder_id}` | read | — | json_pointer |
| `folders` | `folder_item_list` | `GET /folders/{folder_id}/items` | read | offset_limit | json_pointer |
| `folders` | `folder_lock_create` | `POST /folder_locks` | write | — | json_pointer |
| `folders` | `folder_lock_delete` | `DELETE /folder_locks/{folder_lock_id}` | write | — | json_pointer |
| `folders` | `folder_lock_list` | `GET /folder_locks` | read | — | json_pointer |
| `folders` | `folder_metadata_create` | `POST /folders/{folder_id}/metadata/{scope}/{template_key}` | write | — | json_pointer |
| `folders` | `folder_metadata_delete` | `DELETE /folders/{folder_id}/metadata/{scope}/{template_key}` | write | — | json_pointer |
| `folders` | `folder_metadata_get` | `GET /folders/{folder_id}/metadata/{scope}/{template_key}` | read | — | json_pointer |
| `folders` | `folder_metadata_list` | `GET /folders/{folder_id}/metadata` | read | — | json_pointer |
| `folders` | `folder_restore` | `POST /folders/{folder_id}` | write | — | json_pointer |
| `folders` | `folder_trash_delete` | `DELETE /folders/{folder_id}/trash` | write | — | json_pointer |
| `folders` | `folder_trash_get` | `GET /folders/{folder_id}/trash` | read | — | json_pointer |
| `folders` | `folder_update` | `PUT /folders/{folder_id}` | write | — | json_pointer |
| `folders` | `folder_watermark_delete` | `DELETE /folders/{folder_id}/watermark` | write | — | json_pointer |
| `folders` | `folder_watermark_get` | `GET /folders/{folder_id}/watermark` | read | — | json_pointer |
| `folders` | `folder_watermark_set` | `PUT /folders/{folder_id}/watermark` | write | — | json_pointer |
| `folders` | `recent_item_list` | `GET /recent_items` | read | cursor_param | json_pointer |
| `folders` | `trash_item_list` | `GET /folders/trash/items` | read | offset_limit | json_pointer |
| `folders` | `web_link_create` | `POST /web_links` | write | — | json_pointer |
| `folders` | `web_link_delete` | `DELETE /web_links/{web_link_id}` | write | — | json_pointer |
| `folders` | `web_link_get` | `GET /web_links/{web_link_id}` | read | — | json_pointer |
| `folders` | `web_link_restore` | `POST /web_links/{web_link_id}` | write | — | json_pointer |
| `folders` | `web_link_trash_delete` | `DELETE /web_links/{web_link_id}/trash` | write | — | json_pointer |
| `folders` | `web_link_trash_get` | `GET /web_links/{web_link_id}/trash` | read | — | json_pointer |
| `folders` | `web_link_update` | `PUT /web_links/{web_link_id}` | write | — | json_pointer |
| `hubs` | `hub_collaboration_create` | `POST /hub_collaborations` | write | — | json_pointer |
| `hubs` | `hub_collaboration_delete` | `DELETE /hub_collaborations/{hub_collaboration_id}` | write | — | json_pointer |
| `hubs` | `hub_collaboration_get` | `GET /hub_collaborations/{hub_collaboration_id}` | read | — | json_pointer |
| `hubs` | `hub_collaboration_list` | `GET /hub_collaborations` | read | cursor_param | json_pointer |
| `hubs` | `hub_collaboration_update` | `PUT /hub_collaborations/{hub_collaboration_id}` | write | — | json_pointer |
| `hubs` | `hub_copy` | `POST /hubs/{hub_id}/copy` | write | — | json_pointer |
| `hubs` | `hub_create` | `POST /hubs` | write | — | json_pointer |
| `hubs` | `hub_delete` | `DELETE /hubs/{hub_id}` | write | — | json_pointer |
| `hubs` | `hub_document_block_list` | `GET /hub_document_blocks` | read | cursor_param | json_pointer |
| `hubs` | `hub_document_page_list` | `GET /hub_document_pages` | read | cursor_param | json_pointer |
| `hubs` | `hub_get` | `GET /hubs/{hub_id}` | read | — | json_pointer |
| `hubs` | `hub_item_list` | `GET /hub_items` | read | cursor_param | json_pointer |
| `hubs` | `hub_list` | `GET /hubs` | read | cursor_param | json_pointer |
| `hubs` | `hub_update` | `PUT /hubs/{hub_id}` | write | — | json_pointer |
| `metadata` | `enterprise_metadata_template_list` | `GET /metadata_templates/enterprise` | read | cursor_param | json_pointer |
| `metadata` | `global_metadata_template_list` | `GET /metadata_templates/global` | read | cursor_param | json_pointer |
| `metadata` | `metadata_cascade_policy_apply` | `POST /metadata_cascade_policies/{metadata_cascade_policy_id}/apply` | write | — | json_pointer |
| `metadata` | `metadata_cascade_policy_create` | `POST /metadata_cascade_policies` | write | — | json_pointer |
| `metadata` | `metadata_cascade_policy_delete` | `DELETE /metadata_cascade_policies/{metadata_cascade_policy_id}` | write | — | json_pointer |
| `metadata` | `metadata_cascade_policy_get` | `GET /metadata_cascade_policies/{metadata_cascade_policy_id}` | read | — | json_pointer |
| `metadata` | `metadata_cascade_policy_list` | `GET /metadata_cascade_policies` | read | cursor_param | json_pointer |
| `metadata` | `metadata_taxonomy_create` | `POST /metadata_taxonomies` | write | — | json_pointer |
| `metadata` | `metadata_taxonomy_delete` | `DELETE /metadata_taxonomies/{namespace}/{taxonomy_key}` | write | — | json_pointer |
| `metadata` | `metadata_taxonomy_get` | `GET /metadata_taxonomies/{namespace}/{taxonomy_key}` | read | — | json_pointer |
| `metadata` | `metadata_taxonomy_level_append` | `POST /metadata_taxonomies/{namespace}/{taxonomy_key}/levels:append` | write | — | json_pointer |
| `metadata` | `metadata_taxonomy_level_create` | `POST /metadata_taxonomies/{namespace}/{taxonomy_key}/levels` | write | — | json_pointer |
| `metadata` | `metadata_taxonomy_level_trim` | `POST /metadata_taxonomies/{namespace}/{taxonomy_key}/levels:trim` | write | — | json_pointer |
| `metadata` | `metadata_taxonomy_level_update` | `PATCH /metadata_taxonomies/{namespace}/{taxonomy_key}/levels/{level_index}` | write | — | json_pointer |
| `metadata` | `metadata_taxonomy_list` | `GET /metadata_taxonomies/{namespace}` | read | cursor_param | json_pointer |
| `metadata` | `metadata_taxonomy_node_create` | `POST /metadata_taxonomies/{namespace}/{taxonomy_key}/nodes` | write | — | json_pointer |
| `metadata` | `metadata_taxonomy_node_delete` | `DELETE /metadata_taxonomies/{namespace}/{taxonomy_key}/nodes/{node_id}` | write | — | json_pointer |
| `metadata` | `metadata_taxonomy_node_get` | `GET /metadata_taxonomies/{namespace}/{taxonomy_key}/nodes/{node_id}` | read | — | json_pointer |
| `metadata` | `metadata_taxonomy_node_list` | `GET /metadata_taxonomies/{namespace}/{taxonomy_key}/nodes` | read | cursor_param | json_pointer |
| `metadata` | `metadata_taxonomy_node_update` | `PATCH /metadata_taxonomies/{namespace}/{taxonomy_key}/nodes/{node_id}` | write | — | json_pointer |
| `metadata` | `metadata_taxonomy_update` | `PATCH /metadata_taxonomies/{namespace}/{taxonomy_key}` | write | — | json_pointer |
| `metadata` | `metadata_template_by_instance_list` | `GET /metadata_templates` | read | cursor_param | json_pointer |
| `metadata` | `metadata_template_create` | `POST /metadata_templates/schema` | write | — | json_pointer |
| `metadata` | `metadata_template_delete` | `DELETE /metadata_templates/{scope}/{template_key}/schema` | write | — | json_pointer |
| `metadata` | `metadata_template_field_option_list` | `GET /metadata_templates/{namespace}/{template_key}/fields/{field_key}/options` | read | cursor_param | json_pointer |
| `metadata` | `metadata_template_find` | `GET /metadata_templates/{template_id}` | read | — | json_pointer |
| `metadata` | `metadata_template_get` | `GET /metadata_templates/{scope}/{template_key}/schema` | read | — | json_pointer |
| `search` | `content_query` | `POST /query` | read | body_cursor | json_pointer |
| `search` | `content_query_aggregate` | `POST /query_insights` | read | — | json_pointer |
| `search` | `content_search` | `GET /search` | read | offset_limit | json_pointer |
| `search` | `event_list` | `GET /events` | read | — | json_pointer |
| `search` | `metadata_search` | `POST /metadata_queries/execute_read` | read | body_cursor | json_pointer |
| `sign` | `sign_request_cancel` | `POST /sign_requests/{sign_request_id}/cancel` | write | — | json_pointer |
| `sign` | `sign_request_create` | `POST /sign_requests` | write | — | json_pointer |
| `sign` | `sign_request_get` | `GET /sign_requests/{sign_request_id}` | read | — | json_pointer |
| `sign` | `sign_request_list` | `GET /sign_requests` | read | cursor_param | json_pointer |
| `sign` | `sign_request_resend` | `POST /sign_requests/{sign_request_id}/resend` | write | — | json_pointer |
| `sign` | `sign_template_get` | `GET /sign_templates/{template_id}` | read | — | json_pointer |
| `sign` | `sign_template_list` | `GET /sign_templates` | read | cursor_param | json_pointer |
| `users` | `enterprise_invite_create` | `POST /invites` | write | — | json_pointer |
| `users` | `enterprise_invite_get` | `GET /invites/{invite_id}` | read | — | json_pointer |
| `users` | `group_collaboration_list` | `GET /groups/{group_id}/collaborations` | read | offset_limit | json_pointer |
| `users` | `group_create` | `POST /groups` | write | — | json_pointer |
| `users` | `group_delete` | `DELETE /groups/{group_id}` | write | — | json_pointer |
| `users` | `group_get` | `GET /groups/{group_id}` | read | — | json_pointer |
| `users` | `group_list` | `GET /groups` | read | offset_limit | json_pointer |
| `users` | `group_membership_create` | `POST /group_memberships` | write | — | json_pointer |
| `users` | `group_membership_delete` | `DELETE /group_memberships/{group_membership_id}` | write | — | json_pointer |
| `users` | `group_membership_get` | `GET /group_memberships/{group_membership_id}` | read | — | json_pointer |
| `users` | `group_membership_list` | `GET /groups/{group_id}/memberships` | read | offset_limit | json_pointer |
| `users` | `group_membership_update` | `PUT /group_memberships/{group_membership_id}` | write | — | json_pointer |
| `users` | `group_update` | `PUT /groups/{group_id}` | write | — | json_pointer |
| `users` | `user_avatar_delete` | `DELETE /users/{user_id}/avatar` | write | — | json_pointer |
| `users` | `user_content_transfer` | `PUT /users/{user_id}/folders/0` | write | — | json_pointer |
| `users` | `user_create` | `POST /users` | write | — | json_pointer |
| `users` | `user_delete` | `DELETE /users/{user_id}` | write | — | json_pointer |
| `users` | `user_email_alias_create` | `POST /users/{user_id}/email_aliases` | write | — | json_pointer |
| `users` | `user_email_alias_delete` | `DELETE /users/{user_id}/email_aliases/{email_alias_id}` | write | — | json_pointer |
| `users` | `user_email_alias_list` | `GET /users/{user_id}/email_aliases` | read | — | json_pointer |
| `users` | `user_get` | `GET /users/{user_id}` | read | — | json_pointer |
| `users` | `user_list` | `GET /users` | read | offset_limit | json_pointer |
| `users` | `user_membership_list` | `GET /users/{user_id}/memberships` | read | offset_limit | json_pointer |
| `users` | `user_update` | `PUT /users/{user_id}` | write | — | json_pointer |
| `workflows` | `document_split_create` | `POST /document_splits` | write | — | json_pointer |
| `workflows` | `document_split_get` | `GET /document_splits/{document_split_id}` | read | — | json_pointer |
| `workflows` | `document_split_list` | `GET /document_splits` | read | cursor_param | json_pointer |
| `workflows` | `note_convert` | `POST /notes/convert` | write | — | json_pointer |
| `workflows` | `workflow_list` | `GET /workflows` | read | cursor_param | json_pointer |
| `workflows` | `workflow_start` | `POST /workflows/{workflow_id}/start` | write | — | json_pointer |

Écrites à la main et gardées : `file_metadata_update`, `folder_metadata_update`, `metadata_template_update`, `user_whoami`.

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `DELETE /ai_sessions/{ai_session_id}` | historique des échanges d'une personne avec Box AI | réglages |
| `DELETE /archives/{archive_id}` | demande la portée enterprise_content, accordée sur demande et sans contrôle local fin | réglages |
| `DELETE /docgen_templates/{template_id}` | Box Doc Gen : nom OAuth de la portée exigée (« Manage Doc Gen ») non documenté | réglages |
| `DELETE /file_requests/{file_request_id}` | demande de fichiers : adresse publique de dépôt, tout l'objet de l'opération | réglages |
| `DELETE /files/upload_sessions/{upload_session_id}` | contenu d'un fichier : envoi en plusieurs parties sur un autre hôte, ou redirection vers une adresse de téléchargement signée, jamais suivie | réglages |
| `DELETE /files/{file_id}/metadata/global/boxSkillsCards` | cartes et jetons des Box Skills, extension propre à une application tierce | réglages |
| `DELETE /integration_mappings/slack/{integration_mapping_id}` | liaisons de Box avec Slack et Teams, réservées à leur application officielle | réglages |
| `DELETE /integration_mappings/teams/{integration_mapping_id}` | liaisons de Box avec Slack et Teams, réservées à leur application officielle | réglages |
| `DELETE /legal_hold_policies/{legal_hold_policy_id}` | conservation et gel juridique : portées accordées sur demande seulement, liées au droit de lire tout le contenu de l'entreprise (enterprise_content) | réglages |
| `DELETE /legal_hold_policy_assignments/{legal_hold_policy_assignment_id}` | conservation et gel juridique : portées accordées sur demande seulement, liées au droit de lire tout le contenu de l'entreprise (enterprise_content) | réglages |
| `DELETE /retention_policies/{retention_policy_id}` | conservation et gel juridique : portées accordées sur demande seulement, liées au droit de lire tout le contenu de l'entreprise (enterprise_content) | réglages |
| `DELETE /retention_policy_assignments/{retention_policy_assignment_id}` | conservation et gel juridique : portées accordées sur demande seulement, liées au droit de lire tout le contenu de l'entreprise (enterprise_content) | réglages |
| `DELETE /shield_information_barrier_segment_members/{shield_information_barrier_segment_member_id}` | barrières d'information Shield : portée non documentée | réglages |
| `DELETE /shield_information_barrier_segment_restrictions/{shield_information_barrier_segment_restriction_id}` | barrières d'information Shield : portée non documentée | réglages |
| `DELETE /shield_information_barrier_segments/{shield_information_barrier_segment_id}` | barrières d'information Shield : portée non documentée | réglages |
| `DELETE /shuttle_job_schedules/{shuttle_job_schedule_id}` | outil de migration de contenus (Box Shuttle), jeton d'enregistrement d'agent compris | réglages |
| `DELETE /shuttle_jobs/{shuttle_job_id}` | outil de migration de contenus (Box Shuttle), jeton d'enregistrement d'agent compris | réglages |
| `DELETE /shuttle_path_mappings/{shuttle_path_mapping_id}` | outil de migration de contenus (Box Shuttle), jeton d'enregistrement d'agent compris | réglages |
| `DELETE /shuttle_subject_mappings/{shuttle_subject_mapping_id}` | outil de migration de contenus (Box Shuttle), jeton d'enregistrement d'agent compris | réglages |
| `DELETE /shuttle_systems/{shuttle_system_id}` | outil de migration de contenus (Box Shuttle), jeton d'enregistrement d'agent compris | réglages |
| `DELETE /storage_policy_assignments/{storage_policy_assignment_id}` | régions de stockage des données (Box Zones) : administration de l'infrastructure | réglages |
| `DELETE /webhooks/{webhook_id}` | webhook dont la signature à deux clés n'est pas vérifiable par la réception de Lyxal (besoin signalé), adresse de rappel pouvant porter des identifiants | réglages |
| `GET /ai_sessions` | historique des échanges d'une personne avec Box AI | réglages |
| `GET /archives` | demande la portée enterprise_content, accordée sur demande et sans contrôle local fin | réglages |
| `GET /authorize` | échange de jeton : tenu par lyxal_connect | réglages |
| `GET /automate_workflows` | Box Automate : portée non documentée | réglages |
| `GET /docgen_batch_jobs/{batch_id}` | Box Doc Gen : nom OAuth de la portée exigée (« Manage Doc Gen ») non documenté | réglages |
| `GET /docgen_jobs` | Box Doc Gen : nom OAuth de la portée exigée (« Manage Doc Gen ») non documenté | réglages |
| `GET /docgen_jobs/{job_id}` | Box Doc Gen : nom OAuth de la portée exigée (« Manage Doc Gen ») non documenté | réglages |
| `GET /docgen_template_jobs/{template_id}` | Box Doc Gen : nom OAuth de la portée exigée (« Manage Doc Gen ») non documenté | réglages |
| `GET /docgen_templates` | Box Doc Gen : nom OAuth de la portée exigée (« Manage Doc Gen ») non documenté | réglages |
| `GET /docgen_templates/{template_id}` | Box Doc Gen : nom OAuth de la portée exigée (« Manage Doc Gen ») non documenté | réglages |
| `GET /docgen_templates/{template_id}/tags` | Box Doc Gen : nom OAuth de la portée exigée (« Manage Doc Gen ») non documenté | réglages |
| `GET /enterprise_configurations/{enterprise_id}` | réglages de sécurité de l'entreprise, adresses d'invitation comprises | réglages |
| `GET /enterprise_hubs` | demande la portée enterprise_content, accordée sur demande et sans contrôle local fin | réglages |
| `GET /file_requests/{file_request_id}` | demande de fichiers : adresse publique de dépôt, tout l'objet de l'opération | réglages |
| `GET /file_version_legal_holds` | conservation et gel juridique : portées accordées sur demande seulement, liées au droit de lire tout le contenu de l'entreprise (enterprise_content) | réglages |
| `GET /file_version_legal_holds/{file_version_legal_hold_id}` | conservation et gel juridique : portées accordées sur demande seulement, liées au droit de lire tout le contenu de l'entreprise (enterprise_content) | réglages |
| `GET /file_version_retentions` | conservation et gel juridique : portées accordées sur demande seulement, liées au droit de lire tout le contenu de l'entreprise (enterprise_content) | réglages |
| `GET /file_version_retentions/{file_version_retention_id}` | conservation et gel juridique : portées accordées sur demande seulement, liées au droit de lire tout le contenu de l'entreprise (enterprise_content) | réglages |
| `GET /files/upload_sessions/{upload_session_id}` | contenu d'un fichier : envoi en plusieurs parties sur un autre hôte, ou redirection vers une adresse de téléchargement signée, jamais suivie | réglages |
| `GET /files/upload_sessions/{upload_session_id}/parts` | contenu d'un fichier : envoi en plusieurs parties sur un autre hôte, ou redirection vers une adresse de téléchargement signée, jamais suivie | réglages |
| `GET /files/{file_id}#get_shared_link` | liens partagés : adresse et mot de passe d'accès, tout l'objet de l'opération | réglages |
| `GET /files/{file_id}/app_item_associations` | éléments d'applications Box, sans contenu lisible par l'API | réglages |
| `GET /files/{file_id}/content` | contenu d'un fichier : envoi en plusieurs parties sur un autre hôte, ou redirection vers une adresse de téléchargement signée, jamais suivie | réglages |
| `GET /files/{file_id}/metadata/global/boxSkillsCards` | cartes et jetons des Box Skills, extension propre à une application tierce | réglages |
| `GET /files/{file_id}/thumbnail.{extension}` | image rendue par une redirection ou une réponse d'attente 202, sans corps | réglages |
| `GET /folders/{folder_id}#get_shared_link` | liens partagés : adresse et mot de passe d'accès, tout l'objet de l'opération | réglages |
| `GET /folders/{folder_id}/app_item_associations` | éléments d'applications Box, sans contenu lisible par l'API | réglages |
| `GET /integration_mappings/slack` | liaisons de Box avec Slack et Teams, réservées à leur application officielle | réglages |
| `GET /integration_mappings/teams` | liaisons de Box avec Slack et Teams, réservées à leur application officielle | réglages |
| `GET /legal_hold_policies` | conservation et gel juridique : portées accordées sur demande seulement, liées au droit de lire tout le contenu de l'entreprise (enterprise_content) | réglages |
| `GET /legal_hold_policies/{legal_hold_policy_id}` | conservation et gel juridique : portées accordées sur demande seulement, liées au droit de lire tout le contenu de l'entreprise (enterprise_content) | réglages |
| `GET /legal_hold_policy_assignments` | conservation et gel juridique : portées accordées sur demande seulement, liées au droit de lire tout le contenu de l'entreprise (enterprise_content) | réglages |
| `GET /legal_hold_policy_assignments/{legal_hold_policy_assignment_id}` | conservation et gel juridique : portées accordées sur demande seulement, liées au droit de lire tout le contenu de l'entreprise (enterprise_content) | réglages |
| `GET /legal_hold_policy_assignments/{legal_hold_policy_assignment_id}/file_versions_on_hold` | conservation et gel juridique : portées accordées sur demande seulement, liées au droit de lire tout le contenu de l'entreprise (enterprise_content) | réglages |
| `GET /legal_hold_policy_assignments/{legal_hold_policy_assignment_id}/files_on_hold` | conservation et gel juridique : portées accordées sur demande seulement, liées au droit de lire tout le contenu de l'entreprise (enterprise_content) | réglages |
| `GET /metadata_templates/enterprise/securityClassification-6VMVochwUWo/schema` | variante du modèle de métadonnées des classements, lue et modifiée par les opérations des modèles | réglages |
| `GET /retention_policies` | conservation et gel juridique : portées accordées sur demande seulement, liées au droit de lire tout le contenu de l'entreprise (enterprise_content) | réglages |
| `GET /retention_policies/{retention_policy_id}` | conservation et gel juridique : portées accordées sur demande seulement, liées au droit de lire tout le contenu de l'entreprise (enterprise_content) | réglages |
| `GET /retention_policies/{retention_policy_id}/assignments` | conservation et gel juridique : portées accordées sur demande seulement, liées au droit de lire tout le contenu de l'entreprise (enterprise_content) | réglages |
| `GET /retention_policy_assignments/{retention_policy_assignment_id}` | conservation et gel juridique : portées accordées sur demande seulement, liées au droit de lire tout le contenu de l'entreprise (enterprise_content) | réglages |
| `GET /retention_policy_assignments/{retention_policy_assignment_id}/file_versions_under_retention` | conservation et gel juridique : portées accordées sur demande seulement, liées au droit de lire tout le contenu de l'entreprise (enterprise_content) | réglages |
| `GET /retention_policy_assignments/{retention_policy_assignment_id}/files_under_retention` | conservation et gel juridique : portées accordées sur demande seulement, liées au droit de lire tout le contenu de l'entreprise (enterprise_content) | réglages |
| `GET /shared_items` | liens partagés : adresse et mot de passe d'accès, tout l'objet de l'opération | réglages |
| `GET /shared_items#app_items` | liens partagés : adresse et mot de passe d'accès, tout l'objet de l'opération | réglages |
| `GET /shared_items#folders` | liens partagés : adresse et mot de passe d'accès, tout l'objet de l'opération | réglages |
| `GET /shared_items#web_links` | liens partagés : adresse et mot de passe d'accès, tout l'objet de l'opération | réglages |
| `GET /shield_information_barrier_reports` | barrières d'information Shield : portée non documentée | réglages |
| `GET /shield_information_barrier_reports/{shield_information_barrier_report_id}` | barrières d'information Shield : portée non documentée | réglages |
| `GET /shield_information_barrier_segment_members` | barrières d'information Shield : portée non documentée | réglages |
| `GET /shield_information_barrier_segment_members/{shield_information_barrier_segment_member_id}` | barrières d'information Shield : portée non documentée | réglages |
| `GET /shield_information_barrier_segment_restrictions` | barrières d'information Shield : portée non documentée | réglages |
| `GET /shield_information_barrier_segment_restrictions/{shield_information_barrier_segment_restriction_id}` | barrières d'information Shield : portée non documentée | réglages |
| `GET /shield_information_barrier_segments` | barrières d'information Shield : portée non documentée | réglages |
| `GET /shield_information_barrier_segments/{shield_information_barrier_segment_id}` | barrières d'information Shield : portée non documentée | réglages |
| `GET /shield_information_barriers` | barrières d'information Shield : portée non documentée | réglages |
| `GET /shield_information_barriers/{shield_information_barrier_id}` | barrières d'information Shield : portée non documentée | réglages |
| `GET /shuttle_discovered_subjects` | outil de migration de contenus (Box Shuttle), jeton d'enregistrement d'agent compris | réglages |
| `GET /shuttle_job_schedules` | outil de migration de contenus (Box Shuttle), jeton d'enregistrement d'agent compris | réglages |
| `GET /shuttle_job_schedules/{shuttle_job_schedule_id}` | outil de migration de contenus (Box Shuttle), jeton d'enregistrement d'agent compris | réglages |
| `GET /shuttle_jobs` | outil de migration de contenus (Box Shuttle), jeton d'enregistrement d'agent compris | réglages |
| `GET /shuttle_jobs/{shuttle_job_id}` | outil de migration de contenus (Box Shuttle), jeton d'enregistrement d'agent compris | réglages |
| `GET /shuttle_mapping_errors` | outil de migration de contenus (Box Shuttle), jeton d'enregistrement d'agent compris | réglages |
| `GET /shuttle_path_entries` | outil de migration de contenus (Box Shuttle), jeton d'enregistrement d'agent compris | réglages |
| `GET /shuttle_path_mappings` | outil de migration de contenus (Box Shuttle), jeton d'enregistrement d'agent compris | réglages |
| `GET /shuttle_path_mappings/{shuttle_path_mapping_id}` | outil de migration de contenus (Box Shuttle), jeton d'enregistrement d'agent compris | réglages |
| `GET /shuttle_reports` | outil de migration de contenus (Box Shuttle), jeton d'enregistrement d'agent compris | réglages |
| `GET /shuttle_reports/{shuttle_report_id}` | outil de migration de contenus (Box Shuttle), jeton d'enregistrement d'agent compris | réglages |
| `GET /shuttle_runs` | outil de migration de contenus (Box Shuttle), jeton d'enregistrement d'agent compris | réglages |
| `GET /shuttle_runs/{shuttle_run_id}` | outil de migration de contenus (Box Shuttle), jeton d'enregistrement d'agent compris | réglages |
| `GET /shuttle_subject_mappings` | outil de migration de contenus (Box Shuttle), jeton d'enregistrement d'agent compris | réglages |
| `GET /shuttle_subject_mappings/{shuttle_subject_mapping_id}` | outil de migration de contenus (Box Shuttle), jeton d'enregistrement d'agent compris | réglages |
| `GET /shuttle_systems` | outil de migration de contenus (Box Shuttle), jeton d'enregistrement d'agent compris | réglages |
| `GET /shuttle_systems/{shuttle_system_id}` | outil de migration de contenus (Box Shuttle), jeton d'enregistrement d'agent compris | réglages |
| `GET /storage_policies` | régions de stockage des données (Box Zones) : administration de l'infrastructure | réglages |
| `GET /storage_policies/{storage_policy_id}` | régions de stockage des données (Box Zones) : administration de l'infrastructure | réglages |
| `GET /storage_policy_assignments` | régions de stockage des données (Box Zones) : administration de l'infrastructure | réglages |
| `GET /storage_policy_assignments/{storage_policy_assignment_id}` | régions de stockage des données (Box Zones) : administration de l'infrastructure | réglages |
| `GET /users/me` | écrite à la main (user_whoami) : identifiant et nom seulement | réglages |
| `GET /users/{user_id}/avatar` | photographie d'une personne sans taille annoncée | réglages |
| `GET /web_links/{web_link_id}#get_shared_link` | liens partagés : adresse et mot de passe d'accès, tout l'objet de l'opération | réglages |
| `GET /webhooks` | webhook dont la signature à deux clés n'est pas vérifiable par la réception de Lyxal (besoin signalé), adresse de rappel pouvant porter des identifiants | réglages |
| `GET /webhooks/{webhook_id}` | webhook dont la signature à deux clés n'est pas vérifiable par la réception de Lyxal (besoin signalé), adresse de rappel pouvant porter des identifiants | réglages |
| `GET /zip_downloads/{zip_download_id}/content` | adresses signées de téléchargement et de suivi, tout l'objet de l'opération | réglages |
| `GET /zip_downloads/{zip_download_id}/status` | adresses signées de téléchargement et de suivi, tout l'objet de l'opération | réglages |
| `OPTIONS /events` | adresse d'un serveur d'attente longue | réglages |
| `OPTIONS /files/content` | contenu d'un fichier : envoi en plusieurs parties sur un autre hôte, ou redirection vers une adresse de téléchargement signée, jamais suivie | réglages |
| `POST /archives` | demande la portée enterprise_content, accordée sur demande et sans contrôle local fin | réglages |
| `POST /automate_workflows/{workflow_id}/start` | Box Automate : portée non documentée | réglages |
| `POST /docgen_batches` | Box Doc Gen : nom OAuth de la portée exigée (« Manage Doc Gen ») non documenté | réglages |
| `POST /docgen_templates` | Box Doc Gen : nom OAuth de la portée exigée (« Manage Doc Gen ») non documenté | réglages |
| `POST /external_users/submit_delete_job` | tâche de fond dont l'issue se lit élément par élément | réglages |
| `POST /file_requests/{file_request_id}/copy` | demande de fichiers : adresse publique de dépôt, tout l'objet de l'opération | réglages |
| `POST /files/content` | contenu d'un fichier : envoi en plusieurs parties sur un autre hôte, ou redirection vers une adresse de téléchargement signée, jamais suivie | réglages |
| `POST /files/upload_sessions` | contenu d'un fichier : envoi en plusieurs parties sur un autre hôte, ou redirection vers une adresse de téléchargement signée, jamais suivie | réglages |
| `POST /files/upload_sessions/{upload_session_id}/commit` | contenu d'un fichier : envoi en plusieurs parties sur un autre hôte, ou redirection vers une adresse de téléchargement signée, jamais suivie | réglages |
| `POST /files/upload_sessions/{upload_session_id}/plan` | contenu d'un fichier : envoi en plusieurs parties sur un autre hôte, ou redirection vers une adresse de téléchargement signée, jamais suivie | réglages |
| `POST /files/{file_id}/content` | contenu d'un fichier : envoi en plusieurs parties sur un autre hôte, ou redirection vers une adresse de téléchargement signée, jamais suivie | réglages |
| `POST /files/{file_id}/metadata/global/boxSkillsCards` | cartes et jetons des Box Skills, extension propre à une application tierce | réglages |
| `POST /files/{file_id}/upload_sessions` | contenu d'un fichier : envoi en plusieurs parties sur un autre hôte, ou redirection vers une adresse de téléchargement signée, jamais suivie | réglages |
| `POST /groups/terminate_sessions` | fermeture de sessions par une tâche de fond dont l'issue ne se lit pas | réglages |
| `POST /hubs/{hub_id}/manage_items` | action groupée dont l'issue se lit élément par élément (207) | réglages |
| `POST /integration_mappings/slack` | liaisons de Box avec Slack et Teams, réservées à leur application officielle | réglages |
| `POST /integration_mappings/teams` | liaisons de Box avec Slack et Teams, réservées à leur application officielle | réglages |
| `POST /legal_hold_policies` | conservation et gel juridique : portées accordées sur demande seulement, liées au droit de lire tout le contenu de l'entreprise (enterprise_content) | réglages |
| `POST /legal_hold_policy_assignments` | conservation et gel juridique : portées accordées sur demande seulement, liées au droit de lire tout le contenu de l'entreprise (enterprise_content) | réglages |
| `POST /metadata_templates/schema#classifications` | variante du modèle de métadonnées des classements, lue et modifiée par les opérations des modèles | réglages |
| `POST /oauth2/revoke` | échange de jeton : tenu par lyxal_connect | réglages |
| `POST /oauth2/token` | échange de jeton : tenu par lyxal_connect | réglages |
| `POST /oauth2/token#refresh` | échange de jeton : tenu par lyxal_connect | réglages |
| `POST /retention_policies` | conservation et gel juridique : portées accordées sur demande seulement, liées au droit de lire tout le contenu de l'entreprise (enterprise_content) | réglages |
| `POST /retention_policy_assignments` | conservation et gel juridique : portées accordées sur demande seulement, liées au droit de lire tout le contenu de l'entreprise (enterprise_content) | réglages |
| `POST /shield_information_barrier_reports` | barrières d'information Shield : portée non documentée | réglages |
| `POST /shield_information_barrier_segment_members` | barrières d'information Shield : portée non documentée | réglages |
| `POST /shield_information_barrier_segment_restrictions` | barrières d'information Shield : portée non documentée | réglages |
| `POST /shield_information_barrier_segments` | barrières d'information Shield : portée non documentée | réglages |
| `POST /shield_information_barriers` | barrières d'information Shield : portée non documentée | réglages |
| `POST /shield_information_barriers/change_status` | barrières d'information Shield : portée non documentée | réglages |
| `POST /shuttle_job_schedules` | outil de migration de contenus (Box Shuttle), jeton d'enregistrement d'agent compris | réglages |
| `POST /shuttle_jobs` | outil de migration de contenus (Box Shuttle), jeton d'enregistrement d'agent compris | réglages |
| `POST /shuttle_jobs/{shuttle_job_id}/prepare_migration` | outil de migration de contenus (Box Shuttle), jeton d'enregistrement d'agent compris | réglages |
| `POST /shuttle_jobs/{shuttle_job_id}/start` | outil de migration de contenus (Box Shuttle), jeton d'enregistrement d'agent compris | réglages |
| `POST /shuttle_jobs/{shuttle_job_id}/stop` | outil de migration de contenus (Box Shuttle), jeton d'enregistrement d'agent compris | réglages |
| `POST /shuttle_path_mapping_imports` | outil de migration de contenus (Box Shuttle), jeton d'enregistrement d'agent compris | réglages |
| `POST /shuttle_path_mappings` | outil de migration de contenus (Box Shuttle), jeton d'enregistrement d'agent compris | réglages |
| `POST /shuttle_reports` | outil de migration de contenus (Box Shuttle), jeton d'enregistrement d'agent compris | réglages |
| `POST /shuttle_subject_mapping_imports` | outil de migration de contenus (Box Shuttle), jeton d'enregistrement d'agent compris | réglages |
| `POST /shuttle_subject_mappings` | outil de migration de contenus (Box Shuttle), jeton d'enregistrement d'agent compris | réglages |
| `POST /shuttle_systems` | outil de migration de contenus (Box Shuttle), jeton d'enregistrement d'agent compris | réglages |
| `POST /shuttle_systems/{shuttle_system_id}/issue_registration_token` | outil de migration de contenus (Box Shuttle), jeton d'enregistrement d'agent compris | réglages |
| `POST /storage_policy_assignments` | régions de stockage des données (Box Zones) : administration de l'infrastructure | réglages |
| `POST /users/terminate_sessions` | fermeture de sessions par une tâche de fond dont l'issue ne se lit pas | réglages |
| `POST /users/{user_id}/avatar` | envoi en multipart/form-data | réglages |
| `POST /webhooks` | webhook dont la signature à deux clés n'est pas vérifiable par la réception de Lyxal (besoin signalé), adresse de rappel pouvant porter des identifiants | réglages |
| `POST /zip_downloads` | adresses signées de téléchargement et de suivi, tout l'objet de l'opération | réglages |
| `PUT /archives/{archive_id}` | demande la portée enterprise_content, accordée sur demande et sans contrôle local fin | réglages |
| `PUT /file_requests/{file_request_id}` | demande de fichiers : adresse publique de dépôt, tout l'objet de l'opération | réglages |
| `PUT /files/upload_sessions/{upload_session_id}` | contenu d'un fichier : envoi en plusieurs parties sur un autre hôte, ou redirection vers une adresse de téléchargement signée, jamais suivie | réglages |
| `PUT /files/{file_id}#add_shared_link` | liens partagés : adresse et mot de passe d'accès, tout l'objet de l'opération | réglages |
| `PUT /files/{file_id}#remove_shared_link` | liens partagés : adresse et mot de passe d'accès, tout l'objet de l'opération | réglages |
| `PUT /files/{file_id}#update_shared_link` | liens partagés : adresse et mot de passe d'accès, tout l'objet de l'opération | réglages |
| `PUT /files/{file_id}/metadata/enterprise/securityClassification-6VMVochwUWo` | modification en JSON Patch : le classement se retire puis se repose | réglages |
| `PUT /files/{file_id}/metadata/global/boxSkillsCards` | cartes et jetons des Box Skills, extension propre à une application tierce | réglages |
| `PUT /files/{file_id}/metadata/{scope}/{template_key}` | écrite à la main (file_metadata_update) : type de contenu application/json-patch+json déclaré par un en-tête | réglages |
| `PUT /folders/{folder_id}#add_shared_link` | liens partagés : adresse et mot de passe d'accès, tout l'objet de l'opération | réglages |
| `PUT /folders/{folder_id}#remove_shared_link` | liens partagés : adresse et mot de passe d'accès, tout l'objet de l'opération | réglages |
| `PUT /folders/{folder_id}#update_shared_link` | liens partagés : adresse et mot de passe d'accès, tout l'objet de l'opération | réglages |
| `PUT /folders/{folder_id}/metadata/enterprise/securityClassification-6VMVochwUWo` | modification en JSON Patch : le classement se retire puis se repose | réglages |
| `PUT /folders/{folder_id}/metadata/{scope}/{template_key}` | écrite à la main (folder_metadata_update) : type de contenu application/json-patch+json déclaré par un en-tête | réglages |
| `PUT /integration_mappings/slack/{integration_mapping_id}` | liaisons de Box avec Slack et Teams, réservées à leur application officielle | réglages |
| `PUT /integration_mappings/teams/{integration_mapping_id}` | liaisons de Box avec Slack et Teams, réservées à leur application officielle | réglages |
| `PUT /legal_hold_policies/{legal_hold_policy_id}` | conservation et gel juridique : portées accordées sur demande seulement, liées au droit de lire tout le contenu de l'entreprise (enterprise_content) | réglages |
| `PUT /metadata_templates/enterprise/securityClassification-6VMVochwUWo/schema#add` | variante du modèle de métadonnées des classements, lue et modifiée par les opérations des modèles | réglages |
| `PUT /metadata_templates/enterprise/securityClassification-6VMVochwUWo/schema#update` | variante du modèle de métadonnées des classements, lue et modifiée par les opérations des modèles | réglages |
| `PUT /metadata_templates/{scope}/{template_key}/schema` | écrite à la main (metadata_template_update) : type de contenu application/json-patch+json déclaré par un en-tête | réglages |
| `PUT /retention_policies/{retention_policy_id}` | conservation et gel juridique : portées accordées sur demande seulement, liées au droit de lire tout le contenu de l'entreprise (enterprise_content) | réglages |
| `PUT /shield_information_barrier_segments/{shield_information_barrier_segment_id}` | barrières d'information Shield : portée non documentée | réglages |
| `PUT /shuttle_job_schedules/{shuttle_job_schedule_id}` | outil de migration de contenus (Box Shuttle), jeton d'enregistrement d'agent compris | réglages |
| `PUT /shuttle_jobs/{shuttle_job_id}` | outil de migration de contenus (Box Shuttle), jeton d'enregistrement d'agent compris | réglages |
| `PUT /shuttle_path_mappings/{shuttle_path_mapping_id}` | outil de migration de contenus (Box Shuttle), jeton d'enregistrement d'agent compris | réglages |
| `PUT /shuttle_subject_mappings/{shuttle_subject_mapping_id}` | outil de migration de contenus (Box Shuttle), jeton d'enregistrement d'agent compris | réglages |
| `PUT /shuttle_systems/{shuttle_system_id}` | outil de migration de contenus (Box Shuttle), jeton d'enregistrement d'agent compris | réglages |
| `PUT /skill_invocations/{skill_id}` | cartes et jetons des Box Skills, extension propre à une application tierce | réglages |
| `PUT /storage_policy_assignments/{storage_policy_assignment_id}` | régions de stockage des données (Box Zones) : administration de l'infrastructure | réglages |
| `PUT /web_links/{web_link_id}#add_shared_link` | liens partagés : adresse et mot de passe d'accès, tout l'objet de l'opération | réglages |
| `PUT /web_links/{web_link_id}#remove_shared_link` | liens partagés : adresse et mot de passe d'accès, tout l'objet de l'opération | réglages |
| `PUT /web_links/{web_link_id}#update_shared_link` | liens partagés : adresse et mot de passe d'accès, tout l'objet de l'opération | réglages |
| `PUT /webhooks/{webhook_id}` | webhook dont la signature à deux clés n'est pas vérifiable par la réception de Lyxal (besoin signalé), adresse de rappel pouvant porter des identifiants | réglages |

## Écarts depuis la génération précédente

Version `0.1.1` (spécification `2024.0, 2025.0, 2026.0`) : ajouts ou modifications compatibles.
* Modifiées : `metadata_cascade_policy_apply`, `sign_request_resend`

## Points à relire

- [x] `auth` : moyens oauth2_code : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai user_whoami ; « qui suis-je » user_whoami
- [x] `cases` : content_search : entrées du cas fixées par les réglages (ancestor_folder_ids, created_at_range, file_extensions, limit, query, type) ; metadata_taxonomy_node_list : entrées du cas fixées par les réglages (level, limit, namespace, taxonomy_key) ; shield_list_delete : entrées du cas fixées par les réglages (shield_list_id) ; shield_list_get : entrées du cas fixées par les réglages (shield_list_id) ; shield_list_update : entrées du cas fixées par les réglages (shield_list_id) ; sign_request_create : entrées du cas fixées par les réglages (signers) ; textes d'exemple remplacés par des textes fictifs ([cases.replace]) : 1 ; user_create : entrées du cas fixées par les réglages (phone) ; user_update : entrées du cas fixées par les réglages (phone)
- [x] `core` : règle manquante du Core (signalée au CTO, non ajoutée) : uuid en texte (la règle uuid du Core n'accepte qu'un UUID natif) : remplacé par regex
- [x] `effects` : POST /metadata_queries/execute_read : effet read imposé par les réglages ; POST /query : effet read imposé par les réglages ; POST /query_insights : effet read imposé par les réglages
- [x] `i18n` : clés lyxal_i18n connect.box.name, connect.box.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : POST /folders : propriétés du corps non reprises (réglages [inputs.body_omitted]) : folder_upload_email ; POST /sign_requests : propriétés du corps non reprises (réglages [inputs.body_omitted]) : is_document_preparation_needed, signers/embed_url_external_user_id, signers/password ; PUT /files/{file_id} : propriétés du corps non reprises (réglages [inputs.body_omitted]) : shared_link ; PUT /folders/{folder_id} : propriétés du corps non reprises (réglages [inputs.body_omitted]) : folder_upload_email, shared_link ; PUT /web_links/{web_link_id} : propriétés du corps non reprises (réglages [inputs.body_omitted]) : shared_link ; ai_agent_create.ask.basic_image.llm_endpoint_params : oneOf : formes au choix, propriétés de toutes les formes admises ; ai_agent_create.ask.basic_image_multi.llm_endpoint_params : oneOf : formes au choix, propriétés de toutes les formes admises ; ai_agent_create.ask.basic_text.llm_endpoint_params : oneOf : formes au choix, propriétés de toutes les formes admises ; ai_agent_create.ask.basic_text_multi.llm_endpoint_params : oneOf : formes au choix, propriétés de toutes les formes admises ; ai_agent_create.ask.long_text.llm_endpoint_params : oneOf : formes au choix, propriétés de toutes les formes admises ; ai_agent_create.ask.long_text_multi.llm_endpoint_params : oneOf : formes au choix, propriétés de toutes les formes admises ; ai_agent_create.ask.spreadsheet.llm_endpoint_params : oneOf : formes au choix, propriétés de toutes les formes admises ; ai_agent_create.extract.basic_image.llm_endpoint_params : oneOf : formes au choix, propriétés de toutes les formes admises ; ai_agent_create.extract.basic_text.llm_endpoint_params : oneOf : formes au choix, propriétés de toutes les formes admises ; ai_agent_create.extract.long_text.llm_endpoint_params : oneOf : formes au choix, propriétés de toutes les formes admises ; ai_agent_create.text_gen.basic_gen.llm_endpoint_params : oneOf : formes au choix, propriétés de toutes les formes admises ; ai_agent_get.fields : liste sans explode lue comme un texte à virgules ; ai_agent_list.agent_state : liste sans explode lue comme un texte à virgules ; ai_agent_list.fields : liste sans explode lue comme un texte à virgules ; ai_agent_list.mode : liste sans explode lue comme un texte à virgules ; ai_agent_update.ask.basic_image.llm_endpoint_params : oneOf : formes au choix, propriétés de toutes les formes admises ; ai_agent_update.ask.basic_image_multi.llm_endpoint_params : oneOf : formes au choix, propriétés de toutes les formes admises ; ai_agent_update.ask.basic_text.llm_endpoint_params : oneOf : formes au choix, propriétés de toutes les formes admises ; ai_agent_update.ask.basic_text_multi.llm_endpoint_params : oneOf : formes au choix, propriétés de toutes les formes admises ; ai_agent_update.ask.long_text.llm_endpoint_params : oneOf : formes au choix, propriétés de toutes les formes admises ; ai_agent_update.ask.long_text_multi.llm_endpoint_params : oneOf : formes au choix, propriétés de toutes les formes admises ; ai_agent_update.ask.spreadsheet.llm_endpoint_params : oneOf : formes au choix, propriétés de toutes les formes admises ; ai_agent_update.extract.basic_image.llm_endpoint_params : oneOf : formes au choix, propriétés de toutes les formes admises ; ai_agent_update.extract.basic_text.llm_endpoint_params : oneOf : formes au choix, propriétés de toutes les formes admises ; ai_agent_update.extract.long_text.llm_endpoint_params : oneOf : formes au choix, propriétés de toutes les formes admises ; ai_agent_update.text_gen.basic_gen.llm_endpoint_params : oneOf : formes au choix, propriétés de toutes les formes admises ; ai_metadata_extract.ai_agent : oneOf : formes au choix, propriétés de toutes les formes admises ; ai_metadata_extract.ai_agent.basic_image.llm_endpoint_params : oneOf : formes au choix, propriétés de toutes les formes admises ; ai_metadata_extract.ai_agent.basic_text.llm_endpoint_params : oneOf : formes au choix, propriétés de toutes les formes admises ; ai_metadata_extract.ai_agent.long_text.llm_endpoint_params : oneOf : formes au choix, propriétés de toutes les formes admises ; ai_question_ask.ai_agent : oneOf : formes au choix, propriétés de toutes les formes admises ; ai_question_ask.ai_agent.basic_image.llm_endpoint_params : oneOf : formes au choix, propriétés de toutes les formes admises ; ai_question_ask.ai_agent.basic_image_multi.llm_endpoint_params : oneOf : formes au choix, propriétés de toutes les formes admises ; ai_question_ask.ai_agent.basic_text.llm_endpoint_params : oneOf : formes au choix, propriétés de toutes les formes admises ; ai_question_ask.ai_agent.basic_text_multi.llm_endpoint_params : oneOf : formes au choix, propriétés de toutes les formes admises ; ai_question_ask.ai_agent.long_text.llm_endpoint_params : oneOf : formes au choix, propriétés de toutes les formes admises ; ai_question_ask.ai_agent.long_text_multi.llm_endpoint_params : oneOf : formes au choix, propriétés de toutes les formes admises ; ai_question_ask.ai_agent.spreadsheet.llm_endpoint_params : oneOf : formes au choix, propriétés de toutes les formes admises ; ai_structured_extract.ai_agent : oneOf : formes au choix, propriétés de toutes les formes admises ; ai_structured_extract.ai_agent.basic_image.llm_endpoint_params : oneOf : formes au choix, propriétés de toutes les formes admises ; ai_structured_extract.ai_agent.basic_text.llm_endpoint_params : oneOf : formes au choix, propriétés de toutes les formes admises ; ai_structured_extract.ai_agent.long_text.llm_endpoint_params : oneOf : formes au choix, propriétés de toutes les formes admises ; ai_structured_extract.fields[].fields[].options[] : objet de plus de 4 niveaux, taille sérialisée bornée ; ai_text_generate.ai_agent : oneOf : formes au choix, propriétés de toutes les formes admises ; ai_text_generate.ai_agent.basic_gen.llm_endpoint_params : oneOf : formes au choix, propriétés de toutes les formes admises ; collaboration_create.fields : liste sans explode lue comme un texte à virgules ; collaboration_get.fields : liste sans explode lue comme un texte à virgules ; collection_item_list.fields : liste sans explode lue comme un texte à virgules ; collection_list.fields : liste sans explode lue comme un texte à virgules ; comment_create.fields : liste sans explode lue comme un texte à virgules ; comment_get.fields : liste sans explode lue comme un texte à virgules ; comment_update.fields : liste sans explode lue comme un texte à virgules ; content_query.box_version : valeur par défaut "2026.0" (réglages [inputs.defaults]) ; content_query_aggregate.box_version : valeur par défaut "2026.0" (réglages [inputs.defaults]) ; content_search.ancestor_folder_ids : liste sans explode lue comme un texte à virgules ; content_search.content_types : liste sans explode lue comme un texte à virgules ; content_search.created_at_range : liste sans explode lue comme un texte à virgules ; content_search.fields : liste sans explode lue comme un texte à virgules ; content_search.file_extensions : liste sans explode lue comme un texte à virgules ; content_search.owner_user_ids : liste sans explode lue comme un texte à virgules ; content_search.recent_updater_user_ids : liste sans explode lue comme un texte à virgules ; content_search.size_range : liste sans explode lue comme un texte à virgules ; content_search.updated_at_range : liste sans explode lue comme un texte à virgules ; document_split_create.box_version : valeur par défaut "2026.0" (réglages [inputs.defaults]) ; document_split_create.split_input : oneOf : formes au choix, propriétés de toutes les formes admises ; document_split_create.split_input.page_selection[].segments[] : objet de plus de 4 niveaux, taille sérialisée bornée ; document_split_get.box_version : valeur par défaut "2026.0" (réglages [inputs.defaults]) ; document_split_list.box_version : valeur par défaut "2026.0" (réglages [inputs.defaults]) ; en-tête boxapi non repris (réglages [inputs] headers_omitted) ; en-tête if-none-match non repris (réglages [inputs] headers_omitted) ; en-tête x-rep-hints non repris (réglages [inputs] headers_omitted) ; enterprise_invite_create.fields : liste sans explode lue comme un texte à virgules ; enterprise_invite_get.fields : liste sans explode lue comme un texte à virgules ; event_list.event_type : liste sans explode lue comme un texte à virgules ; file_collaboration_list.fields : liste sans explode lue comme un texte à virgules ; file_comment_list.fields : liste sans explode lue comme un texte à virgules ; file_copy.fields : liste sans explode lue comme un texte à virgules ; file_get.fields : liste sans explode lue comme un texte à virgules ; file_restore.fields : liste sans explode lue comme un texte à virgules ; file_trash_get.fields : liste sans explode lue comme un texte à virgules ; file_update.fields : liste sans explode lue comme un texte à virgules ; file_version_get.fields : liste sans explode lue comme un texte à virgules ; file_version_list.fields : liste sans explode lue comme un texte à virgules ; file_version_promote.fields : liste sans explode lue comme un texte à virgules ; folder_collaboration_list.fields : liste sans explode lue comme un texte à virgules ; folder_copy.fields : liste sans explode lue comme un texte à virgules ; folder_create.fields : liste sans explode lue comme un texte à virgules ; folder_get.fields : liste sans explode lue comme un texte à virgules ; folder_item_list.fields : liste sans explode lue comme un texte à virgules ; folder_restore.fields : liste sans explode lue comme un texte à virgules ; folder_trash_get.fields : liste sans explode lue comme un texte à virgules ; folder_update.fields : liste sans explode lue comme un texte à virgules ; group_create.fields : liste sans explode lue comme un texte à virgules ; group_get.fields : liste sans explode lue comme un texte à virgules ; group_list.fields : liste sans explode lue comme un texte à virgules ; group_membership_create.fields : liste sans explode lue comme un texte à virgules ; group_membership_get.fields : liste sans explode lue comme un texte à virgules ; group_membership_update.fields : liste sans explode lue comme un texte à virgules ; group_update.fields : liste sans explode lue comme un texte à virgules ; hub_collaboration_create.box_version : valeur par défaut "2025.0" (réglages [inputs.defaults]) ; hub_collaboration_delete.box_version : valeur par défaut "2025.0" (réglages [inputs.defaults]) ; hub_collaboration_get.box_version : valeur par défaut "2025.0" (réglages [inputs.defaults]) ; hub_collaboration_list.box_version : valeur par défaut "2025.0" (réglages [inputs.defaults]) ; hub_collaboration_update.box_version : valeur par défaut "2025.0" (réglages [inputs.defaults]) ; hub_copy.box_version : valeur par défaut "2025.0" (réglages [inputs.defaults]) ; hub_create.box_version : valeur par défaut "2025.0" (réglages [inputs.defaults]) ; hub_delete.box_version : valeur par défaut "2025.0" (réglages [inputs.defaults]) ; hub_document_block_list.box_version : valeur par défaut "2025.0" (réglages [inputs.defaults]) ; hub_document_page_list.box_version : valeur par défaut "2025.0" (réglages [inputs.defaults]) ; hub_get.box_version : valeur par défaut "2025.0" (réglages [inputs.defaults]) ; hub_item_list.box_version : valeur par défaut "2025.0" (réglages [inputs.defaults]) ; hub_list.box_version : valeur par défaut "2025.0" (réglages [inputs.defaults]) ; hub_update.box_version : valeur par défaut "2025.0" (réglages [inputs.defaults]) ; note_convert.box_version : valeur par défaut "2026.0" (réglages [inputs.defaults]) ; paramètre deleted_at_range non repris (réglages [inputs] query_omitted) ; paramètre deleter_user_ids non repris (réglages [inputs] query_omitted) ; paramètre include_recent_shared_links non repris (réglages [inputs] query_omitted) ; paramètre mdfilters non repris (réglages [inputs] query_omitted) ; paramètre usemarker non repris (réglages [inputs] query_omitted) ; pending_collaboration_list.fields : liste sans explode lue comme un texte à virgules ; recent_item_list.fields : liste sans explode lue comme un texte à virgules ; shield_list_create.box_version : valeur par défaut "2025.0" (réglages [inputs.defaults]) ; shield_list_create.content : oneOf : formes au choix, propriétés de toutes les formes admises ; shield_list_create.content.country_codes[] : règle country_code_iso2 déduite du nom ; shield_list_delete.box_version : valeur par défaut "2025.0" (réglages [inputs.defaults]) ; shield_list_get.box_version : valeur par défaut "2025.0" (réglages [inputs.defaults]) ; shield_list_list.box_version : valeur par défaut "2025.0" (réglages [inputs.defaults]) ; shield_list_update.box_version : valeur par défaut "2025.0" (réglages [inputs.defaults]) ; shield_list_update.content : oneOf : formes au choix, propriétés de toutes les formes admises ; shield_list_update.content.country_codes[] : règle country_code_iso2 déduite du nom ; sign_request_create.signers[].verification_method : anyOf : formes au choix, propriétés de toutes les formes admises ; sign_request_create.signers[].verification_method.phone_number : règle phone déduite du nom ; sign_request_create.signers[].verification_phone_number : règle phone déduite du nom ; trash_item_list.fields : liste sans explode lue comme un texte à virgules ; user_content_transfer.fields : liste sans explode lue comme un texte à virgules ; user_create.fields : liste sans explode lue comme un texte à virgules ; user_create.phone : règle phone déduite du nom ; user_get.fields : liste sans explode lue comme un texte à virgules ; user_list.fields : liste sans explode lue comme un texte à virgules ; user_update.fields : liste sans explode lue comme un texte à virgules ; user_update.phone : règle phone déduite du nom ; web_link_restore.fields : liste sans explode lue comme un texte à virgules ; web_link_trash_get.fields : liste sans explode lue comme un texte à virgules ; workflow_start.outcomes[].collaborators.variable_value[] : objet de plus de 4 niveaux, taille sérialisée bornée ; workflow_start.outcomes[].task_collaborators.variable_value[] : objet de plus de 4 niveaux, taille sérialisée bornée
- [x] `license` : licence de la spécification : Apache 2.0 (texte recopié : specs/box/LICENSE)
- [x] `output` : 2 succès dont la description ne dit pas le contenu, rendus tels quels sauf une page HTML (output.format any) : metadata_cascade_policy_apply, sign_request_resend ; event_list : réponse entière (chunk_size, next_stream_position à côté de entries) ; folder_lock_list : réponse entière (next_marker à côté de entries) ; metadata_template_get : réponse entière (copyInstanceOnItemCopy, displayName, hidden, id, scope, templateKey… à côté de fields)
- [x] `pagination` : content_query_aggregate : liste sans pagination reconnue (none) ; file_metadata_list : liste sans pagination reconnue (none) ; file_task_list : liste sans pagination reconnue (none) ; folder_metadata_list : liste sans pagination reconnue (none) ; shield_list_list : liste sans pagination reconnue (none) ; task_assignment_list : liste sans pagination reconnue (none) ; terms_of_service_list : liste sans pagination reconnue (none) ; terms_of_service_status_list : liste sans pagination reconnue (none) ; user_email_alias_list : liste sans pagination reconnue (none)
- [x] `rate_limit` : débit déclaré : {"level": "connection", "per_second": 10} (documentation du service) et limites des réponses (4 Mio)
- [x] `secrets` : champs au nom secret acceptés avec leur raison ([secrets.exceptions]) : url ; champs secrets retirés des réponses (output.redact) : access_token (15), accessible_via_shared_link (1), authenticated_download_url (15), download_url (18), embed_url (4), expiring_embed_link (15), folder_upload_email (11), iframeable_embed_url (4), interaction_shared_link (1), one_time_passcode (18), password (4), prepare_url (4), ready_sign_link (2), representations (15), shared_link (24), vanity_name (18), vanity_url (18)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : ai_agent_delete, allowed_domain_delete, collaboration_delete, comment_delete, device_pinner_delete, domain_exemption_delete, file_classification_delete, file_delete, file_metadata_delete, file_trash_delete, file_version_delete, file_watermark_delete, folder_classification_delete, folder_delete, folder_lock_delete, folder_metadata_delete, folder_trash_delete, folder_watermark_delete, group_delete, group_membership_delete, hub_collaboration_delete, hub_delete, metadata_cascade_policy_delete, metadata_taxonomy_delete, metadata_taxonomy_level_trim, metadata_taxonomy_node_delete, metadata_template_delete, shield_list_delete, task_assignment_delete, task_delete, user_avatar_delete, user_content_transfer, user_delete, user_email_alias_delete, web_link_delete, web_link_trash_delete
