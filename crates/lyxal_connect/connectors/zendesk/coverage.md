# Couverture du connecteur `zendesk`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : Support API, version `2.0.0` (OpenAPI 3.0.3)
* Empreinte de la spécification : `sha256:7bea5ecf0a62caf7d6bb67e283de68b1bcfddb701d05d5f567acca7ecc80b99d`
* Source : https://developer.zendesk.com/zendesk/oas.yaml (téléchargée le 2026-12-24)
* Licence de la spécification : aucune licence déclarée : description non recopiée
* Version du connecteur : `0.1.0`
* Opérations : 202 générées, 498 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `fields` | `brand_get` | `GET /api/v2/brands/{brand_id}` | read | — | json_pointer |
| `fields` | `brand_list` | `GET /api/v2/brands` | read | next_url | json_pointer |
| `fields` | `custom_status_get` | `GET /api/v2/custom_statuses/{custom_status_id}` | read | — | json_pointer |
| `fields` | `custom_status_list` | `GET /api/v2/custom_statuses` | read | — | json_pointer |
| `fields` | `locale_list` | `GET /api/v2/locales` | read | — | json_pointer |
| `fields` | `ticket_field_create` | `POST /api/v2/ticket_fields` | write | — | json_pointer |
| `fields` | `ticket_field_delete` | `DELETE /api/v2/ticket_fields/{ticket_field_id}` | write | — | json_pointer |
| `fields` | `ticket_field_get` | `GET /api/v2/ticket_fields/{ticket_field_id}` | read | — | json_pointer |
| `fields` | `ticket_field_list` | `GET /api/v2/ticket_fields` | read | — | json_pointer |
| `fields` | `ticket_field_option_delete` | `DELETE /api/v2/ticket_fields/{ticket_field_id}/options/{ticket_field_option_id}` | write | — | json_pointer |
| `fields` | `ticket_field_option_list` | `GET /api/v2/ticket_fields/{ticket_field_id}/options` | read | next_url | json_pointer |
| `fields` | `ticket_field_option_set` | `POST /api/v2/ticket_fields/{ticket_field_id}/options` | write | — | json_pointer |
| `fields` | `ticket_field_update` | `PUT /api/v2/ticket_fields/{ticket_field_id}` | write | — | json_pointer |
| `fields` | `ticket_form_create` | `POST /api/v2/ticket_forms` | write | — | json_pointer |
| `fields` | `ticket_form_delete` | `DELETE /api/v2/ticket_forms/{ticket_form_id}` | write | — | json_pointer |
| `fields` | `ticket_form_get` | `GET /api/v2/ticket_forms/{ticket_form_id}` | read | — | json_pointer |
| `fields` | `ticket_form_list` | `GET /api/v2/ticket_forms` | read | next_url | json_pointer |
| `fields` | `ticket_form_update` | `PUT /api/v2/ticket_forms/{ticket_form_id}` | write | — | json_pointer |
| `groups` | `group_assignable_list` | `GET /api/v2/groups/assignable` | read | next_url | json_pointer |
| `groups` | `group_create` | `POST /api/v2/groups` | write | — | json_pointer |
| `groups` | `group_delete` | `DELETE /api/v2/groups/{group_id}` | write | — | json_pointer |
| `groups` | `group_get` | `GET /api/v2/groups/{group_id}` | read | — | json_pointer |
| `groups` | `group_list` | `GET /api/v2/groups` | read | next_url | json_pointer |
| `groups` | `group_member_list` | `GET /api/v2/groups/{group_id}/memberships` | read | next_url | json_pointer |
| `groups` | `group_membership_create` | `POST /api/v2/group_memberships` | write | — | json_pointer |
| `groups` | `group_membership_delete` | `DELETE /api/v2/group_memberships/{group_membership_id}` | write | — | json_pointer |
| `groups` | `group_membership_get` | `GET /api/v2/group_memberships/{group_membership_id}` | read | — | json_pointer |
| `groups` | `group_membership_list` | `GET /api/v2/group_memberships` | read | next_url | json_pointer |
| `groups` | `group_update` | `PUT /api/v2/groups/{group_id}` | write | — | json_pointer |
| `groups` | `group_user_list` | `GET /api/v2/groups/{group_id}/users` | read | next_url | json_pointer |
| `groups` | `user_group_list` | `GET /api/v2/users/{user_id}/groups` | read | next_url | json_pointer |
| `groups` | `user_group_membership_list` | `GET /api/v2/users/{user_id}/group_memberships` | read | next_url | json_pointer |
| `organizations` | `organization_autocomplete` | `GET /api/v2/organizations/autocomplete` | read | next_url | json_pointer |
| `organizations` | `organization_count` | `GET /api/v2/organizations/count` | read | — | json_pointer |
| `organizations` | `organization_create` | `POST /api/v2/organizations` | write | — | json_pointer |
| `organizations` | `organization_create_many` | `POST /api/v2/organizations/create_many` | write | — | json_pointer |
| `organizations` | `organization_delete` | `DELETE /api/v2/organizations/{organization_id}` | write | — | json_pointer |
| `organizations` | `organization_delete_many` | `DELETE /api/v2/organizations/destroy_many` | write | — | json_pointer |
| `organizations` | `organization_field_create` | `POST /api/v2/organization_fields` | write | — | json_pointer |
| `organizations` | `organization_field_delete` | `DELETE /api/v2/organization_fields/{organization_field_id}` | write | — | json_pointer |
| `organizations` | `organization_field_get` | `GET /api/v2/organization_fields/{organization_field_id}` | read | — | json_pointer |
| `organizations` | `organization_field_list` | `GET /api/v2/organization_fields` | read | next_url | json_pointer |
| `organizations` | `organization_field_update` | `PUT /api/v2/organization_fields/{organization_field_id}` | write | — | json_pointer |
| `organizations` | `organization_get` | `GET /api/v2/organizations/{organization_id}` | read | — | json_pointer |
| `organizations` | `organization_get_many` | `GET /api/v2/organizations/show_many` | read | — | json_pointer |
| `organizations` | `organization_list` | `GET /api/v2/organizations` | read | next_url | json_pointer |
| `organizations` | `organization_member_list` | `GET /api/v2/organizations/{organization_id}/organization_memberships` | read | next_url | json_pointer |
| `organizations` | `organization_membership_create` | `POST /api/v2/organization_memberships` | write | — | json_pointer |
| `organizations` | `organization_membership_delete` | `DELETE /api/v2/organization_memberships/{organization_membership_id}` | write | — | json_pointer |
| `organizations` | `organization_membership_get` | `GET /api/v2/organization_memberships/{organization_membership_id}` | read | — | json_pointer |
| `organizations` | `organization_membership_list` | `GET /api/v2/organization_memberships` | read | next_url | json_pointer |
| `organizations` | `organization_merge` | `POST /api/v2/organizations/{organization_id}/merge` | write | — | json_pointer |
| `organizations` | `organization_merge_get` | `GET /api/v2/organization_merges/{organization_merge_id}` | read | — | json_pointer |
| `organizations` | `organization_related_get` | `GET /api/v2/organizations/{organization_id}/related` | read | — | json_pointer |
| `organizations` | `organization_search` | `GET /api/v2/organizations/search` | read | next_url | json_pointer |
| `organizations` | `organization_tag_add` | `PUT /api/v2/organizations/{organization_id}/tags` | write | — | json_pointer |
| `organizations` | `organization_tag_list` | `GET /api/v2/organizations/{organization_id}/tags` | read | — | json_pointer |
| `organizations` | `organization_tag_set` | `POST /api/v2/organizations/{organization_id}/tags` | write | — | json_pointer |
| `organizations` | `organization_update` | `PUT /api/v2/organizations/{organization_id}` | write | — | json_pointer |
| `organizations` | `organization_upsert` | `POST /api/v2/organizations/create_or_update` | write | — | json_pointer |
| `organizations` | `organization_user_list` | `GET /api/v2/organizations/{organization_id}/users` | read | next_url | json_pointer |
| `organizations` | `user_organization_list` | `GET /api/v2/users/{user_id}/organizations` | read | next_url | json_pointer |
| `organizations` | `user_organization_membership_list` | `GET /api/v2/users/{user_id}/organization_memberships` | read | next_url | json_pointer |
| `requests` | `organization_request_list` | `GET /api/v2/organizations/{organization_id}/requests` | read | next_url | json_pointer |
| `requests` | `request_comment_get` | `GET /api/v2/requests/{request_id}/comments/{ticket_comment_id}` | read | — | json_pointer |
| `requests` | `request_comment_list` | `GET /api/v2/requests/{request_id}/comments` | read | next_url | json_pointer |
| `requests` | `request_create` | `POST /api/v2/requests` | write | — | json_pointer |
| `requests` | `request_get` | `GET /api/v2/requests/{request_id}` | read | — | json_pointer |
| `requests` | `request_list` | `GET /api/v2/requests` | read | next_url | json_pointer |
| `requests` | `request_search` | `GET /api/v2/requests/search` | read | next_url | json_pointer |
| `requests` | `request_update` | `PUT /api/v2/requests/{request_id}` | write | — | json_pointer |
| `requests` | `user_request_list` | `GET /api/v2/users/{user_id}/requests` | read | next_url | json_pointer |
| `rules` | `automation_create` | `POST /api/v2/automations` | write | — | json_pointer |
| `rules` | `automation_delete` | `DELETE /api/v2/automations/{automation_id}` | write | — | json_pointer |
| `rules` | `automation_get` | `GET /api/v2/automations/{automation_id}` | read | — | json_pointer |
| `rules` | `automation_list` | `GET /api/v2/automations` | read | next_url | json_pointer |
| `rules` | `automation_search` | `GET /api/v2/automations/search` | read | next_url | json_pointer |
| `rules` | `automation_update` | `PUT /api/v2/automations/{automation_id}` | write | — | json_pointer |
| `rules` | `macro_create` | `POST /api/v2/macros` | write | — | json_pointer |
| `rules` | `macro_delete` | `DELETE /api/v2/macros/{macro_id}` | write | — | json_pointer |
| `rules` | `macro_get` | `GET /api/v2/macros/{macro_id}` | read | — | json_pointer |
| `rules` | `macro_list` | `GET /api/v2/macros` | read | next_url | json_pointer |
| `rules` | `macro_preview` | `GET /api/v2/macros/{macro_id}/apply` | read | — | json_pointer |
| `rules` | `macro_search` | `GET /api/v2/macros/search` | read | next_url | json_pointer |
| `rules` | `macro_update` | `PUT /api/v2/macros/{macro_id}` | write | — | json_pointer |
| `rules` | `sla_policy_create` | `POST /api/v2/slas/policies` | write | — | json_pointer |
| `rules` | `sla_policy_delete` | `DELETE /api/v2/slas/policies/{sla_policy_id}` | write | — | json_pointer |
| `rules` | `sla_policy_get` | `GET /api/v2/slas/policies/{sla_policy_id}` | read | — | json_pointer |
| `rules` | `sla_policy_list` | `GET /api/v2/slas/policies` | read | next_url | json_pointer |
| `rules` | `sla_policy_update` | `PUT /api/v2/slas/policies/{sla_policy_id}` | write | — | json_pointer |
| `rules` | `ticket_macro_preview` | `GET /api/v2/tickets/{ticket_id}/macros/{macro_id}/apply` | read | — | json_pointer |
| `rules` | `trigger_category_list` | `GET /api/v2/trigger_categories` | read | — | json_pointer |
| `rules` | `trigger_create` | `POST /api/v2/triggers` | write | — | json_pointer |
| `rules` | `trigger_delete` | `DELETE /api/v2/triggers/{trigger_id}` | write | — | json_pointer |
| `rules` | `trigger_get` | `GET /api/v2/triggers/{trigger_id}` | read | — | json_pointer |
| `rules` | `trigger_list` | `GET /api/v2/triggers` | read | next_url | json_pointer |
| `rules` | `trigger_search` | `GET /api/v2/triggers/search` | read | next_url | json_pointer |
| `rules` | `trigger_update` | `PUT /api/v2/triggers/{trigger_id}` | write | — | json_pointer |
| `rules` | `view_create` | `POST /api/v2/views` | write | — | json_pointer |
| `rules` | `view_delete` | `DELETE /api/v2/views/{view_id}` | write | — | json_pointer |
| `rules` | `view_execute` | `GET /api/v2/views/{view_id}/execute` | read | — | json_pointer |
| `rules` | `view_get` | `GET /api/v2/views/{view_id}` | read | — | json_pointer |
| `rules` | `view_list` | `GET /api/v2/views` | read | next_url | json_pointer |
| `rules` | `view_search` | `GET /api/v2/views/search` | read | next_url | json_pointer |
| `rules` | `view_ticket_count` | `GET /api/v2/views/{view_id}/count` | read | — | json_pointer |
| `rules` | `view_ticket_list` | `GET /api/v2/views/{view_id}/tickets` | read | next_url | json_pointer |
| `rules` | `view_update` | `PUT /api/v2/views/{view_id}` | write | — | json_pointer |
| `search` | `activity_list` | `GET /api/v2/activities` | read | next_url | json_pointer |
| `search` | `incremental_metric_event_list` | `GET /api/v2/incremental/ticket_metric_events` | read | — | json_pointer |
| `search` | `incremental_organization_list` | `GET /api/v2/incremental/organizations` | read | — | json_pointer |
| `search` | `incremental_ticket_event_list` | `GET /api/v2/incremental/ticket_events` | read | — | json_pointer |
| `search` | `incremental_ticket_list` | `GET /api/v2/incremental/tickets/cursor` | read | — | json_pointer |
| `search` | `incremental_user_list` | `GET /api/v2/incremental/users/cursor` | read | — | json_pointer |
| `search` | `job_status_get` | `GET /api/v2/job_statuses/{job_status_id}` | read | — | json_pointer |
| `search` | `job_status_list` | `GET /api/v2/job_statuses` | read | next_url | json_pointer |
| `search` | `satisfaction_rating_get` | `GET /api/v2/satisfaction_ratings/{satisfaction_rating_id}` | read | — | json_pointer |
| `search` | `satisfaction_rating_list` | `GET /api/v2/satisfaction_ratings` | read | next_url | json_pointer |
| `search` | `search` | `GET /api/v2/search` | read | next_url | json_pointer |
| `search` | `search_count` | `GET /api/v2/search/count` | read | — | json_pointer |
| `search` | `search_export` | `GET /api/v2/search/export` | read | cursor_param | json_pointer |
| `search` | `tag_list` | `GET /api/v2/tags` | read | next_url | json_pointer |
| `suspended` | `deleted_ticket_list` | `GET /api/v2/deleted_tickets` | read | next_url | json_pointer |
| `suspended` | `deleted_ticket_purge` | `DELETE /api/v2/deleted_tickets/{ticket_id}` | write | — | json_pointer |
| `suspended` | `deleted_ticket_restore` | `PUT /api/v2/deleted_tickets/{ticket_id}/restore` | write | — | json_pointer |
| `suspended` | `suspended_ticket_delete` | `DELETE /api/v2/suspended_tickets/{id}` | write | — | json_pointer |
| `suspended` | `suspended_ticket_get` | `GET /api/v2/suspended_tickets/{id}` | read | — | json_pointer |
| `suspended` | `suspended_ticket_list` | `GET /api/v2/suspended_tickets` | read | next_url | json_pointer |
| `suspended` | `suspended_ticket_recover` | `PUT /api/v2/suspended_tickets/{id}/recover` | write | — | json_pointer |
| `tickets` | `audit_list` | `GET /api/v2/ticket_audits` | read | — | json_pointer |
| `tickets` | `organization_ticket_list` | `GET /api/v2/organizations/{organization_id}/tickets` | read | next_url | json_pointer |
| `tickets` | `problem_list` | `GET /api/v2/problems` | read | next_url | json_pointer |
| `tickets` | `ticket_audit_get` | `GET /api/v2/tickets/{ticket_id}/audits/{ticket_audit_id}` | read | — | json_pointer |
| `tickets` | `ticket_audit_list` | `GET /api/v2/tickets/{ticket_id}/audits` | read | next_url | json_pointer |
| `tickets` | `ticket_cc_list` | `GET /api/v2/tickets/{ticket_id}/email_ccs` | read | — | json_pointer |
| `tickets` | `ticket_collaborator_list` | `GET /api/v2/tickets/{ticket_id}/collaborators` | read | — | json_pointer |
| `tickets` | `ticket_comment_count` | `GET /api/v2/tickets/{ticket_id}/comments/count` | read | — | json_pointer |
| `tickets` | `ticket_comment_list` | `GET /api/v2/tickets/{ticket_id}/comments` | read | next_url | json_pointer |
| `tickets` | `ticket_comment_make_private` | `PUT /api/v2/tickets/{ticket_id}/comments/{ticket_comment_id}/make_private` | write | — | json_pointer |
| `tickets` | `ticket_comment_redact` | `PUT /api/v2/tickets/{ticket_id}/comments/{ticket_comment_id}/redact` | write | — | json_pointer |
| `tickets` | `ticket_count` | `GET /api/v2/tickets/count` | read | — | json_pointer |
| `tickets` | `ticket_create` | `POST /api/v2/tickets` | write | — | json_pointer |
| `tickets` | `ticket_create_many` | `POST /api/v2/tickets/create_many` | write | — | json_pointer |
| `tickets` | `ticket_delete` | `DELETE /api/v2/tickets/{ticket_id}` | write | — | json_pointer |
| `tickets` | `ticket_delete_many` | `DELETE /api/v2/tickets/destroy_many` | write | — | json_pointer |
| `tickets` | `ticket_follower_list` | `GET /api/v2/tickets/{ticket_id}/followers` | read | — | json_pointer |
| `tickets` | `ticket_get` | `GET /api/v2/tickets/{ticket_id}` | read | — | json_pointer |
| `tickets` | `ticket_get_many` | `GET /api/v2/tickets/show_many` | read | — | json_pointer |
| `tickets` | `ticket_import` | `POST /api/v2/imports/tickets` | write | — | json_pointer |
| `tickets` | `ticket_import_many` | `POST /api/v2/imports/tickets/create_many` | write | — | json_pointer |
| `tickets` | `ticket_incident_list` | `GET /api/v2/tickets/{ticket_id}/incidents` | read | next_url | json_pointer |
| `tickets` | `ticket_list` | `GET /api/v2/tickets` | read | next_url | json_pointer |
| `tickets` | `ticket_mark_spam` | `PUT /api/v2/tickets/{ticket_id}/mark_as_spam` | write | — | json_pointer |
| `tickets` | `ticket_merge` | `POST /api/v2/tickets/{ticket_id}/merge` | write | — | json_pointer |
| `tickets` | `ticket_metric_get` | `GET /api/v2/tickets/{ticket_id}/metrics` | read | — | json_pointer |
| `tickets` | `ticket_metric_list` | `GET /api/v2/ticket_metrics` | read | next_url | json_pointer |
| `tickets` | `ticket_metric_show` | `GET /api/v2/ticket_metrics/{ticket_metric_id}` | read | — | json_pointer |
| `tickets` | `ticket_rating_create` | `POST /api/v2/tickets/{ticket_id}/satisfaction_rating` | write | — | json_pointer |
| `tickets` | `ticket_recent_list` | `GET /api/v2/tickets/recent` | read | next_url | json_pointer |
| `tickets` | `ticket_related_get` | `GET /api/v2/tickets/{ticket_id}/related` | read | — | json_pointer |
| `tickets` | `ticket_tag_add` | `PUT /api/v2/tickets/{ticket_id}/tags` | write | — | json_pointer |
| `tickets` | `ticket_tag_list` | `GET /api/v2/tickets/{ticket_id}/tags` | read | — | json_pointer |
| `tickets` | `ticket_tag_remove` | `DELETE /api/v2/tickets/{ticket_id}/tags` | write | — | json_pointer |
| `tickets` | `ticket_tag_set` | `POST /api/v2/tickets/{ticket_id}/tags` | write | — | json_pointer |
| `tickets` | `ticket_update` | `PUT /api/v2/tickets/{ticket_id}` | write | — | json_pointer |
| `tickets` | `user_assigned_ticket_list` | `GET /api/v2/users/{user_id}/tickets/assigned` | read | next_url | json_pointer |
| `tickets` | `user_cc_ticket_list` | `GET /api/v2/users/{user_id}/tickets/ccd` | read | next_url | json_pointer |
| `tickets` | `user_followed_ticket_list` | `GET /api/v2/users/{user_id}/tickets/followed` | read | next_url | json_pointer |
| `tickets` | `user_requested_ticket_list` | `GET /api/v2/users/{user_id}/tickets/requested` | read | next_url | json_pointer |
| `users` | `custom_role_get` | `GET /api/v2/custom_roles/{custom_role_id}` | read | — | json_pointer |
| `users` | `custom_role_list` | `GET /api/v2/custom_roles` | read | — | json_pointer |
| `users` | `deleted_user_get` | `GET /api/v2/deleted_users/{deleted_user_id}` | read | — | json_pointer |
| `users` | `deleted_user_list` | `GET /api/v2/deleted_users` | read | next_url | json_pointer |
| `users` | `deleted_user_purge` | `DELETE /api/v2/deleted_users/{deleted_user_id}` | write | — | json_pointer |
| `users` | `user_count` | `GET /api/v2/users/count` | read | — | json_pointer |
| `users` | `user_create` | `POST /api/v2/users` | write | — | json_pointer |
| `users` | `user_create_many` | `POST /api/v2/users/create_many` | write | — | json_pointer |
| `users` | `user_delete` | `DELETE /api/v2/users/{user_id}` | write | — | json_pointer |
| `users` | `user_delete_many` | `DELETE /api/v2/users/destroy_many` | write | — | json_pointer |
| `users` | `user_deletion_status_list` | `GET /api/v2/users/{user_id}/compliance_deletion_statuses` | read | next_url | json_pointer |
| `users` | `user_field_create` | `POST /api/v2/user_fields` | write | — | json_pointer |
| `users` | `user_field_delete` | `DELETE /api/v2/user_fields/{user_field_id}` | write | — | json_pointer |
| `users` | `user_field_get` | `GET /api/v2/user_fields/{user_field_id}` | read | — | json_pointer |
| `users` | `user_field_list` | `GET /api/v2/user_fields` | read | next_url | json_pointer |
| `users` | `user_field_update` | `PUT /api/v2/user_fields/{user_field_id}` | write | — | json_pointer |
| `users` | `user_get` | `GET /api/v2/users/{user_id}` | read | — | json_pointer |
| `users` | `user_get_many` | `GET /api/v2/users/show_many` | read | — | json_pointer |
| `users` | `user_identity_create` | `POST /api/v2/users/{user_id}/identities` | write | — | json_pointer |
| `users` | `user_identity_delete` | `DELETE /api/v2/users/{user_id}/identities/{user_identity_id}` | write | — | json_pointer |
| `users` | `user_identity_get` | `GET /api/v2/users/{user_id}/identities/{user_identity_id}` | read | — | json_pointer |
| `users` | `user_identity_list` | `GET /api/v2/users/{user_id}/identities` | read | next_url | json_pointer |
| `users` | `user_identity_make_primary` | `PUT /api/v2/users/{user_id}/identities/{user_identity_id}/make_primary` | write | — | json_pointer |
| `users` | `user_identity_update` | `PUT /api/v2/users/{user_id}/identities/{user_identity_id}` | write | — | json_pointer |
| `users` | `user_list` | `GET /api/v2/users` | read | next_url | json_pointer |
| `users` | `user_merge` | `PUT /api/v2/users/{user_id}/merge` | write | — | json_pointer |
| `users` | `user_related_get` | `GET /api/v2/users/{user_id}/related` | read | — | json_pointer |
| `users` | `user_search` | `GET /api/v2/users/search` | read | next_url | json_pointer |
| `users` | `user_tag_add` | `PUT /api/v2/users/{user_id}/tags` | write | — | json_pointer |
| `users` | `user_tag_list` | `GET /api/v2/users/{user_id}/tags` | read | — | json_pointer |
| `users` | `user_tag_set` | `POST /api/v2/users/{user_id}/tags` | write | — | json_pointer |
| `users` | `user_update` | `PUT /api/v2/users/{user_id}` | write | — | json_pointer |
| `users` | `user_upsert` | `POST /api/v2/users/create_or_update` | write | — | json_pointer |
| `users` | `user_upsert_many` | `POST /api/v2/users/create_or_update_many` | write | — | json_pointer |

Écrites à la main et gardées : `user_whoami`.

## Opérations exclues

Hors du périmètre retenu (`[scope]` des réglages), par raison :

| Raison | Opérations |
| :--- | ---: |
| hors du périmètre retenu au lot C9 a (tickets, demandes, personnes, organisations, groupes, champs, règles, recherche et exports incrémentaux de Support) | 433 |
| jetons, clients OAuth, sessions et réglages de sécurité : rend ou gère des secrets | 23 |
| adresses de rappel et partages entre comptes, qui portent des identifiants | 12 |
| fichiers : jeton de téléversement et adresses de téléchargement à jeton | 12 |
| mots de passe et sessions des personnes, dont le jeton d'authenticité d'une session | 12 |
| canaux des applications partenaires, appareils et comptes revendus : jetons et secrets | 6 |

## Écarts depuis la génération précédente

Première génération (version `0.1.0`, spécification `2.0.0`).

## Points à relire

- [x] `auth` : moyens basic, bearer, oauth2_code : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai user_whoami ; « qui suis-je » user_whoami
- [x] `i18n` : clés lyxal_i18n connect.zendesk.name, connect.zendesk.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : POST /api/v2/imports/tickets : propriétés du corps non reprises (réglages [inputs.body_omitted]) : ticket/comment/uploads ; POST /api/v2/imports/tickets/create_many : propriétés du corps non reprises (réglages [inputs.body_omitted]) : tickets/comment/uploads ; POST /api/v2/requests : propriétés du corps non reprises (réglages [inputs.body_omitted]) : request/comment/uploads ; POST /api/v2/tickets : propriétés du corps non reprises (réglages [inputs.body_omitted]) : ticket/comment/uploads, ticket/tpe_voice_comment, ticket/voice_comment ; POST /api/v2/tickets/create_many : propriétés du corps non reprises (réglages [inputs.body_omitted]) : tickets/comment/uploads, tickets/tpe_voice_comment, tickets/voice_comment ; POST /api/v2/users : propriétés du corps non reprises (réglages [inputs.body_omitted]) : user/password, user/remote_photo_url ; POST /api/v2/users/create_many : propriétés du corps non reprises (réglages [inputs.body_omitted]) : users/password, users/remote_photo_url ; POST /api/v2/users/create_or_update : propriétés du corps non reprises (réglages [inputs.body_omitted]) : user/password, user/remote_photo_url ; POST /api/v2/users/create_or_update_many : propriétés du corps non reprises (réglages [inputs.body_omitted]) : users/password, users/remote_photo_url ; PUT /api/v2/requests/{request_id} : propriétés du corps non reprises (réglages [inputs.body_omitted]) : request/comment/uploads ; PUT /api/v2/tickets/{ticket_id} : propriétés du corps non reprises (réglages [inputs.body_omitted]) : ticket/comment/uploads, ticket/tpe_voice_comment, ticket/voice_comment ; PUT /api/v2/users/{user_id} : propriétés du corps non reprises (réglages [inputs.body_omitted]) : user/photo, user/remote_photo_url ; automation_create.automation.actions[].value : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; automation_create.automation.conditions : anyOf : formes au choix, propriétés de toutes les formes admises ; automation_update.automation.actions[].value : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; automation_update.automation.conditions : anyOf : formes au choix, propriétés de toutes les formes admises ; listes de requête écrites à crochets (réglages [inputs] bracket_lists) : filter_events[], type[] ; macro_create.macro.actions[].value : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; macro_create.macro.restriction.id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; macro_update.macro.actions[].value : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; macro_update.macro.restriction.id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; organization_autocomplete : paramètre objet filter[dynamic_values] (deepObject) non repris ; organization_create.organization.domain_names : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; organization_create.organization.external_id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; organization_create.organization.tags : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; organization_create_many.organizations[].domain_names : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; organization_create_many.organizations[].external_id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; organization_create_many.organizations[].tags : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; organization_field_create.organization_field.relationship_filter.all[].value : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; organization_field_create.organization_field.relationship_filter.any[].value : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; organization_field_delete.organization_field_id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; organization_field_get.organization_field_id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; organization_field_update.organization_field.custom_field_options[].id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; organization_field_update.organization_field.relationship_filter.all[].value : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; organization_field_update.organization_field.relationship_filter.any[].value : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; organization_field_update.organization_field_id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; organization_tag_add.tags : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; organization_tag_set.tags : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; organization_update.organization.domain_names : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; organization_update.organization.external_id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; organization_update.organization.tags : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; organization_upsert.organization.domain_names : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; organization_upsert.organization.external_id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; organization_upsert.organization.id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; organization_upsert.organization.tags : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; paramètre include non repris (réglages [inputs] query_omitted) ; paramètre include_boundary_indicators non repris (réglages [inputs] query_omitted) ; paramètre include_item_cursors non repris (réglages [inputs] query_omitted) ; paramètre page non repris (réglages [inputs] query_omitted) ; paramètre role[] non repris (réglages [inputs] query_omitted) ; paramètre sort non repris (réglages [inputs] query_omitted) ; request_create.request.collaborators : anyOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; request_create.request.comment.body : longueur admise 65535 (réglages [inputs.text_lengths]) ; request_create.request.comment.html_body : longueur admise 65535 (réglages [inputs.text_lengths]) ; request_create.request.custom_fields : anyOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; request_create.request.email_ccs[].action : anyOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; request_create.request.email_ccs[].user_id : anyOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; request_create.request.fields : anyOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; request_create.request.tags : anyOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; request_create.request.via : anyOf : formes au choix, propriétés de toutes les formes admises ; request_create.request.via.channel : anyOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; request_create.request.via.source : anyOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; request_update.request.additional_collaborators : anyOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; request_update.request.comment.body : longueur admise 65535 (réglages [inputs.text_lengths]) ; request_update.request.comment.html_body : longueur admise 65535 (réglages [inputs.text_lengths]) ; request_update.request.email_ccs[].action : anyOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; request_update.request.email_ccs[].user_id : anyOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; request_update.request.via : anyOf : formes au choix, propriétés de toutes les formes admises ; request_update.request.via.channel : anyOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; request_update.request.via.source : anyOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; search.brand_id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; search_count.brand_id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; sla_policy_create.sla_policy.filter.all[].value : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; sla_policy_create.sla_policy.filter.any[].value : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; sla_policy_create.sla_policy.metric_settings : anyOf : formes au choix, propriétés de toutes les formes admises ; sla_policy_update.sla_policy.filter : anyOf : formes au choix, propriétés de toutes les formes admises ; sla_policy_update.sla_policy.filter.all[].value : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; sla_policy_update.sla_policy.filter.any[].value : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; sla_policy_update.sla_policy.metric_settings : anyOf : formes au choix, propriétés de toutes les formes admises ; ticket_create.ticket.brand_id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; ticket_create.ticket.comment.body : longueur admise 65535 (réglages [inputs.text_lengths]) ; ticket_create.ticket.comment.html_body : longueur admise 65535 (réglages [inputs.text_lengths]) ; ticket_create.ticket.comment.via : objet dont toutes les propriétés sont en lecture seule, taille sérialisée bornée ; ticket_create.ticket.custom_fields[].id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; ticket_create.ticket.custom_fields[].value : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; ticket_create.ticket.email_ccs[].user_id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; ticket_create.ticket.fields[].id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; ticket_create.ticket.fields[].value : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; ticket_create.ticket.followers[].user_id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; ticket_create.ticket.recipient : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; ticket_create.ticket.requester : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; ticket_create.ticket.sharing_agreements : oneOf : forme la plus large (taille sérialisée bornée) ; ticket_create.ticket.tags : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; ticket_create_many.tickets[].brand_id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; ticket_create_many.tickets[].comment.body : longueur admise 65535 (réglages [inputs.text_lengths]) ; ticket_create_many.tickets[].comment.html_body : longueur admise 65535 (réglages [inputs.text_lengths]) ; ticket_create_many.tickets[].comment.via : objet dont toutes les propriétés sont en lecture seule, taille sérialisée bornée ; ticket_create_many.tickets[].custom_fields[].id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; ticket_create_many.tickets[].custom_fields[].value : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; ticket_create_many.tickets[].email_ccs[].user_id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; ticket_create_many.tickets[].fields[].id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; ticket_create_many.tickets[].fields[].value : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; ticket_create_many.tickets[].followers[].user_id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; ticket_create_many.tickets[].recipient : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; ticket_create_many.tickets[].requester : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; ticket_create_many.tickets[].sharing_agreements : oneOf : forme la plus large (taille sérialisée bornée) ; ticket_create_many.tickets[].tags : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; ticket_field_update.ticket_field.custom_field_options[].id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; ticket_form_create.ticket_form.agent_conditions[].child_fields[] : objet de plus de 4 niveaux, taille sérialisée bornée ; ticket_form_create.ticket_form.agent_conditions[].value : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; ticket_form_create.ticket_form.end_user_conditions[].child_fields[] : objet de plus de 4 niveaux, taille sérialisée bornée ; ticket_form_create.ticket_form.end_user_conditions[].value : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; ticket_form_update.ticket_form.agent_conditions[].child_fields[] : objet de plus de 4 niveaux, taille sérialisée bornée ; ticket_form_update.ticket_form.agent_conditions[].value : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; ticket_form_update.ticket_form.end_user_conditions[].child_fields[] : objet de plus de 4 niveaux, taille sérialisée bornée ; ticket_form_update.ticket_form.end_user_conditions[].value : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; ticket_import.ticket.comment.body : longueur admise 65535 (réglages [inputs.text_lengths]) ; ticket_import.ticket.comment.html_body : longueur admise 65535 (réglages [inputs.text_lengths]) ; ticket_import.ticket.comment.via : objet dont toutes les propriétés sont en lecture seule, taille sérialisée bornée ; ticket_import.ticket.comments[].body : longueur admise 65535 (réglages [inputs.text_lengths]) ; ticket_import.ticket.comments[].html_body : longueur admise 65535 (réglages [inputs.text_lengths]) ; ticket_import.ticket.custom_fields[].id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; ticket_import.ticket.custom_fields[].value : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; ticket_import.ticket.email_ccs[].user_id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; ticket_import.ticket.followers[].user_id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; ticket_import_many.tickets[].comment.body : longueur admise 65535 (réglages [inputs.text_lengths]) ; ticket_import_many.tickets[].comment.html_body : longueur admise 65535 (réglages [inputs.text_lengths]) ; ticket_import_many.tickets[].comment.via : objet dont toutes les propriétés sont en lecture seule, taille sérialisée bornée ; ticket_import_many.tickets[].comments[].body : longueur admise 65535 (réglages [inputs.text_lengths]) ; ticket_import_many.tickets[].comments[].html_body : longueur admise 65535 (réglages [inputs.text_lengths]) ; ticket_import_many.tickets[].custom_fields[].id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; ticket_import_many.tickets[].custom_fields[].value : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; ticket_import_many.tickets[].email_ccs[].user_id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; ticket_import_many.tickets[].followers[].user_id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; ticket_tag_add.tags : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; ticket_tag_set.tags : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; ticket_update.ticket.brand_id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; ticket_update.ticket.comment.body : longueur admise 65535 (réglages [inputs.text_lengths]) ; ticket_update.ticket.comment.html_body : longueur admise 65535 (réglages [inputs.text_lengths]) ; ticket_update.ticket.comment.via : objet dont toutes les propriétés sont en lecture seule, taille sérialisée bornée ; ticket_update.ticket.custom_fields[].id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; ticket_update.ticket.custom_fields[].value : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; ticket_update.ticket.email_ccs[].user_id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; ticket_update.ticket.fields[].id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; ticket_update.ticket.fields[].value : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; ticket_update.ticket.followers[].user_id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; ticket_update.ticket.recipient : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; ticket_update.ticket.requester : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; ticket_update.ticket.sharing_agreements : oneOf : forme la plus large (taille sérialisée bornée) ; ticket_update.ticket.tags : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; trigger_create.trigger.actions[].value : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; trigger_create.trigger.all[].value : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; trigger_create.trigger.any[].value : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; trigger_create.trigger.conditions.all[].value : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; trigger_create.trigger.conditions.any[].value : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; trigger_update.trigger.actions[].value : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; trigger_update.trigger.all[].value : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; trigger_update.trigger.any[].value : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; trigger_update.trigger.conditions.all[].value : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; trigger_update.trigger.conditions.any[].value : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; user_count.brand_id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; user_create.user.phone : règle phone déduite du nom ; user_create.user.separation : oneOf : formes au choix, propriétés de toutes les formes admises ; user_create_many.users[].phone : règle phone déduite du nom ; user_create_many.users[].separation : oneOf : formes au choix, propriétés de toutes les formes admises ; user_delete_many.brand_id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; user_field_create.user_field.relationship_filter.all[].value : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; user_field_create.user_field.relationship_filter.any[].value : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; user_field_delete.user_field_id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; user_field_get.user_field_id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; user_field_update.user_field.custom_field_options[].id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; user_field_update.user_field.relationship_filter.all[].value : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; user_field_update.user_field.relationship_filter.any[].value : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; user_field_update.user_field_id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; user_identity_update.identity : anyOf : forme la plus large (taille sérialisée bornée) ; user_list.brand_id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; user_search.brand_id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; user_tag_add.tags : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; user_tag_set.tags : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; user_update.user.phone : règle phone déduite du nom ; user_update.user.separation : oneOf : formes au choix, propriétés de toutes les formes admises ; user_update.user.separation.brand_id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; user_upsert.user.phone : règle phone déduite du nom ; user_upsert.user.separation : oneOf : formes au choix, propriétés de toutes les formes admises ; user_upsert_many.users[].phone : règle phone déduite du nom ; user_upsert_many.users[].separation : oneOf : formes au choix, propriétés de toutes les formes admises ; view_create.view.all[].value : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; view_create.view.any[].value : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; view_create.view.conditions.all[].value : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; view_create.view.conditions.any[].value : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; view_create.view.restriction.id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; view_delete.view_id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; view_execute.view_id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; view_get.view_id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; view_ticket_count.view_id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; view_ticket_list.view_id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; view_update.view.all[].value : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; view_update.view.any[].value : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; view_update.view.conditions.all[].value : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; view_update.view.conditions.any[].value : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; view_update.view.restriction.id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; view_update.view_id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée)
- [x] `license` : licence de la spécification : aucune licence déclarée : description non recopiée
- [x] `output` : audit_list : réponse entière (after_cursor, after_url, before_cursor, before_url à côté de audits) ; incremental_metric_event_list : réponse entière (end_of_stream, end_time à côté de ticket_metric_events) ; incremental_organization_list : réponse entière (end_of_stream, end_time à côté de organizations) ; incremental_ticket_event_list : réponse entière (end_of_stream, end_time à côté de ticket_events) ; incremental_ticket_list : réponse entière (after_cursor, after_url, before_cursor, before_url, end_of_stream à côté de tickets) ; incremental_user_list : réponse entière (after_cursor, after_url, before_cursor, before_url, end_of_stream à côté de users)
- [x] `polling` : déclencheurs polling proposés (opération de liste à réponse propre { items, cursor }, CONNECTORS.md §15) : request_comment_list (since)
- [x] `rate_limit` : débit déclaré : {"level": "connection", "per_second": 3} (documentation du service) et limites des réponses (4 Mio)
- [x] `scopes` : DELETE /api/v2/group_memberships/{group_membership_id} : 2 exigences alternatives, portées communes seules exigées ; DELETE /api/v2/organization_memberships/{organization_membership_id} : 2 exigences alternatives, portées communes seules exigées ; GET /api/v2/group_memberships : 2 exigences alternatives, portées communes seules exigées ; GET /api/v2/group_memberships/{group_membership_id} : 2 exigences alternatives, portées communes seules exigées ; GET /api/v2/groups/{group_id}/memberships : 2 exigences alternatives, portées communes seules exigées ; GET /api/v2/users/search : 2 exigences alternatives, portées communes seules exigées ; GET /api/v2/users/{user_id}/group_memberships : 2 exigences alternatives, portées communes seules exigées ; POST /api/v2/group_memberships : 2 exigences alternatives, portées communes seules exigées ; POST /api/v2/organization_memberships : 2 exigences alternatives, portées communes seules exigées ; PUT /api/v2/users/{user_id} : 2 exigences alternatives, portées communes seules exigées ; PUT /api/v2/users/{user_id}/merge : 3 exigences alternatives, portées communes seules exigées ; moyen oauth2_code : 1 portées offertes à l'autorisation (offered_scopes), exigées par aucune opération
- [x] `secrets` : champs secrets retirés des réponses (output.redact) : content_html (2), content_url (48), encoded_id (17), html_body (23), mapped_content_url (48), recording_url (22), video_recording_url (22)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : automation_create, automation_delete, automation_update, deleted_ticket_purge, deleted_user_purge, group_delete, group_membership_create, group_membership_delete, macro_delete, organization_create_many, organization_delete, organization_delete_many, organization_field_delete, organization_membership_create, organization_membership_delete, organization_merge, request_create, request_update, sla_policy_delete, suspended_ticket_delete, suspended_ticket_recover, ticket_comment_make_private, ticket_comment_redact, ticket_create, ticket_create_many, ticket_delete, ticket_delete_many, ticket_field_delete, ticket_field_option_delete, ticket_form_delete, ticket_import, ticket_import_many, ticket_mark_spam, ticket_merge, ticket_tag_remove, ticket_update, trigger_create, trigger_delete, trigger_update, user_create, user_create_many, user_delete, user_delete_many, user_field_delete, user_identity_create, user_identity_delete, user_identity_make_primary, user_identity_update, user_merge, user_update, user_upsert, user_upsert_many, view_delete
