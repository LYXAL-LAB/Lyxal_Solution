# Couverture du connecteur `learning360`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : Core API, version `1.0.0` (OpenAPI 3.1.0)
* Empreinte de la spécification : `sha256:c13cc4a07272d0dc840d0d03b0d0722016efeee39a5e3d9e70ce0865f3ad59dd`
* Source : https://360learning.readme.io/llms.txt
* Licence de la spécification : aucune : non recopiée dans le dépôt (empreinte dans coverage.md, pages lues le 2026-12-30), lue pour les noms, chemins et schémas
* Version du connecteur : `0.1.0`
* Opérations : 145 générées, 12 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `classrooms` | `classroom_create` | `POST /classrooms` | write | — | json_pointer |
| `classrooms` | `classroom_get` | `GET /classrooms/{classroomId}` | read | — | json_pointer |
| `classrooms` | `classroom_list` | `GET /classrooms` | read | link_header | json_pointer |
| `classrooms` | `classroom_registration_by_classroom_list` | `GET /classrooms/{classroomId}/registrations` | read | link_header | json_pointer |
| `classrooms` | `classroom_registration_list` | `GET /classrooms/registrations` | read | link_header | json_pointer |
| `classrooms` | `classroom_slot_attendance_sheet_attendance_list` | `GET /classroom-slots/{classroomSlotId}/attendance-sheets/{attendanceSheetId}/attendances` | read | link_header | json_pointer |
| `classrooms` | `classroom_slot_attendance_sheet_create` | `POST /classroom-slots/{classroomSlotId}/attendance-sheets` | write | — | json_pointer |
| `classrooms` | `classroom_slot_attendance_sheet_delete` | `DELETE /classroom-slots/{classroomSlotId}/attendance-sheets/{attendanceSheetId}` | write | — | json_pointer |
| `classrooms` | `classroom_slot_attendance_sheet_list` | `GET /classroom-slots/{classroomSlotId}/attendance-sheets` | read | link_header | json_pointer |
| `classrooms` | `classroom_slot_attendance_sheet_update` | `PUT /classroom-slots/{classroomSlotId}/attendance-sheets/{attendanceSheetId}` | write | — | json_pointer |
| `classrooms` | `classroom_slot_create` | `POST /classrooms/{classroomId}/slots` | write | — | json_pointer |
| `classrooms` | `classroom_slot_delete` | `DELETE /classrooms/{classroomId}/slots/{classroomSlotId}` | write | — | json_pointer |
| `classrooms` | `classroom_slot_list` | `GET /classrooms/{classroomId}/slots` | read | link_header | json_pointer |
| `classrooms` | `classroom_slot_register` | `POST /classroom-slots/{classroomSlotId}/registrations/{userId}` | write | — | json_pointer |
| `classrooms` | `classroom_slot_registration_delete` | `DELETE /classroom-slots/{classroomSlotId}/registrations/{slotRegistrationId}` | write | — | json_pointer |
| `classrooms` | `classroom_slot_registration_list` | `GET /classroom-slots/{classroomSlotId}/registrations` | read | link_header | json_pointer |
| `classrooms` | `classroom_slot_registration_update` | `PATCH /classroom-slots/{classroomSlotId}/registrations/{slotRegistrationId}` | write | — | json_pointer |
| `classrooms` | `classroom_slot_update` | `PATCH /classrooms/{classroomId}/slots/{classroomSlotId}` | write | — | json_pointer |
| `classrooms` | `classroom_slot_waitlist_add` | `POST /classroom-slots/{classroomSlotId}/waitlist/{userId}` | write | — | json_pointer |
| `classrooms` | `classroom_slot_waitlist_get` | `GET /classroom-slots/{classroomSlotId}/waitlist` | read | — | json_pointer |
| `classrooms` | `classroom_slot_waitlist_remove` | `DELETE /classroom-slots/{classroomSlotId}/waitlist/{userId}` | write | — | json_pointer |
| `classrooms` | `classroom_update` | `PATCH /classrooms/{classroomId}` | write | — | json_pointer |
| `courses` | `course_archive` | `PUT /courses/{courseId}/archive` | write | — | json_pointer |
| `courses` | `course_custom_field_value_list` | `GET /courses/{courseId}/custom-fields/values` | read | — | json_pointer |
| `courses` | `course_custom_field_value_update` | `PUT /courses/{courseId}/custom-fields/values` | write | — | json_pointer |
| `courses` | `course_generate_from_prompt` | `POST /courses/generate-from-prompt` | write | — | json_pointer |
| `courses` | `course_get` | `GET /courses/{courseId}` | read | — | json_pointer |
| `courses` | `course_list` | `GET /courses` | read | link_header | json_pointer |
| `courses` | `course_stat_list` | `GET /courses/stats` | read | link_header | json_pointer |
| `courses` | `course_tag_list` | `GET /courses/{courseId}/tags` | read | link_header | json_pointer |
| `courses` | `course_tag_replace` | `PUT /courses/{courseId}/tags` | write | — | json_pointer |
| `courses` | `project_list` | `GET /projects` | read | link_header | json_pointer |
| `courses` | `tag_create` | `POST /tags` | write | — | json_pointer |
| `courses` | `tag_delete` | `DELETE /tags/{tagId}` | write | — | json_pointer |
| `courses` | `tag_get` | `GET /tags/{tagId}` | read | — | json_pointer |
| `courses` | `tag_list` | `GET /tags` | read | link_header | json_pointer |
| `courses` | `tag_update` | `PUT /tags/{tagId}` | write | — | json_pointer |
| `customization` | `custom_field_authorized_value_list` | `GET /custom-fields/{customFieldId}/authorized-values` | read | — | json_pointer |
| `customization` | `custom_field_authorized_value_update` | `PUT /custom-fields/{customFieldId}/authorized-values` | write | — | json_pointer |
| `customization` | `custom_field_create` | `POST /custom-fields` | write | — | json_pointer |
| `customization` | `custom_field_delete` | `DELETE /custom-fields/{customFieldId}` | write | — | json_pointer |
| `customization` | `custom_field_list` | `GET /custom-fields` | read | link_header | json_pointer |
| `customization` | `custom_field_update` | `PATCH /custom-fields/{customFieldId}` | write | — | json_pointer |
| `customization` | `custom_link_create` | `POST /custom-links` | write | — | json_pointer |
| `customization` | `custom_link_delete` | `DELETE /custom-links/{customLinkId}` | write | — | json_pointer |
| `customization` | `custom_link_list` | `GET /custom-links` | read | link_header | json_pointer |
| `customization` | `custom_link_update` | `PUT /custom-links/{customLinkId}` | write | — | json_pointer |
| `groups` | `bulk_group_catalog_create` | `POST /bulk/groups/catalog` | write | — | json_pointer |
| `groups` | `bulk_group_catalog_delete` | `DELETE /bulk/groups/catalog` | write | — | json_pointer |
| `groups` | `bulk_group_delete` | `DELETE /bulk/groups` | write | — | json_pointer |
| `groups` | `bulk_group_library_create` | `POST /bulk/groups/library` | write | — | json_pointer |
| `groups` | `bulk_group_library_delete` | `DELETE /bulk/groups/library` | write | — | json_pointer |
| `groups` | `bulk_group_membership_create` | `POST /bulk/groups/memberships` | write | — | json_pointer |
| `groups` | `bulk_group_membership_delete` | `DELETE /bulk/groups/memberships` | write | — | json_pointer |
| `groups` | `group_branding_update` | `PATCH /groups/{groupId}/branding` | write | — | json_pointer |
| `groups` | `group_catalog_id_list` | `GET /groups/{groupId}/catalog/{contentType}-ids` | read | link_header | json_pointer |
| `groups` | `group_create` | `POST /groups` | write | — | json_pointer |
| `groups` | `group_delete` | `DELETE /groups/{groupId}` | write | — | json_pointer |
| `groups` | `group_get` | `GET /groups/{groupId}` | read | — | json_pointer |
| `groups` | `group_library_id_list` | `GET /groups/{groupId}/library/{contentType}-ids` | read | link_header | json_pointer |
| `groups` | `group_list` | `GET /groups` | read | link_header | json_pointer |
| `groups` | `group_role_assign` | `POST /groups/{groupId}/{role}/{userId}` | write | — | json_pointer |
| `groups` | `group_role_list` | `GET /groups/{groupId}/roles` | read | link_header | json_pointer |
| `groups` | `group_role_remove` | `DELETE /groups/{groupId}/{role}/{userId}` | write | — | json_pointer |
| `groups` | `group_update` | `PATCH /groups/{groupId}` | write | — | json_pointer |
| `integrations` | `bulk_integration_course_delete` | `DELETE /bulk/integrations/{integrationId}/courses` | write | — | json_pointer |
| `integrations` | `bulk_integration_course_update` | `PUT /bulk/integrations/{integrationId}/courses` | write | — | json_pointer |
| `integrations` | `bulk_integration_stat_create` | `POST /bulk/integrations/{integrationId}/stats` | write | — | json_pointer |
| `integrations` | `external_id_create` | `POST /external-ids` | write | — | json_pointer |
| `integrations` | `external_id_delete` | `DELETE /external-ids/{mappingId}` | write | — | json_pointer |
| `integrations` | `external_id_list` | `GET /external-ids` | read | link_header | json_pointer |
| `integrations` | `external_id_update` | `PUT /external-ids/{mappingId}` | write | — | json_pointer |
| `integrations` | `integration_course_get` | `GET /integrations/{integrationId}/courses/{externalId}` | read | — | json_pointer |
| `integrations` | `integration_create` | `POST /integrations` | write | — | json_pointer |
| `integrations` | `integration_delete` | `DELETE /integrations/{integrationId}` | write | — | json_pointer |
| `integrations` | `integration_list` | `GET /integrations` | read | link_header | json_pointer |
| `integrations` | `integration_update` | `PATCH /integrations/{integrationId}` | write | — | json_pointer |
| `operations` | `bulk_notification_subscription_create` | `POST /bulk/notifications/subscriptions` | write | — | json_pointer |
| `operations` | `bulk_operation_get` | `GET /bulk/operations/{bulkOperationId}` | read | — | json_pointer |
| `operations` | `bulk_operation_list` | `GET /bulk/operations` | read | link_header | json_pointer |
| `operations` | `bulk_operation_result_list` | `GET /bulk/operations/{bulkOperationId}/results` | read | — | json_pointer |
| `paths` | `path_archive` | `PUT /paths/{pathId}/archive` | write | — | json_pointer |
| `paths` | `path_child_session_update` | `PATCH /paths/{pathId}/child-sessions/{childSessionId}` | write | — | json_pointer |
| `paths` | `path_delete` | `DELETE /paths/{pathId}` | write | — | json_pointer |
| `paths` | `path_enrollment_list` | `GET /paths/{pathId}/enrollments` | read | link_header | json_pointer |
| `paths` | `path_enrollment_unlock_stats` | `PUT /paths/{pathId}/enrollments/unlock-stats` | write | — | json_pointer |
| `paths` | `path_get` | `GET /paths/{pathId}` | read | — | json_pointer |
| `paths` | `path_list` | `GET /paths` | read | link_header | json_pointer |
| `paths` | `path_session_audience_list` | `GET /paths/{pathId}/sessions/{sessionId}/audiences` | read | — | json_pointer |
| `paths` | `path_session_audience_replace` | `PUT /paths/{pathId}/sessions/{sessionId}/audiences` | write | — | json_pointer |
| `paths` | `path_session_by_path_list` | `GET /paths/{pathId}/sessions` | read | link_header | json_pointer |
| `paths` | `path_session_create` | `POST /paths/{pathId}/sessions` | write | — | json_pointer |
| `paths` | `path_session_custom_field_value_list` | `GET /paths/{pathId}/sessions/{sessionId}/custom-fields/values` | read | — | json_pointer |
| `paths` | `path_session_custom_field_value_update` | `PUT /paths/{pathId}/sessions/{sessionId}/custom-fields/values` | write | — | json_pointer |
| `paths` | `path_session_delete` | `DELETE /paths/{pathId}/sessions/{sessionId}` | write | — | json_pointer |
| `paths` | `path_session_get` | `GET /paths/{pathId}/sessions/{sessionId}` | read | — | json_pointer |
| `paths` | `path_session_list` | `GET /paths/sessions` | read | link_header | json_pointer |
| `paths` | `path_session_self_enrollment_delete` | `DELETE /paths/{pathId}/sessions/{sessionId}/self-enrollments/{userId}` | write | — | json_pointer |
| `paths` | `path_session_update` | `PATCH /paths/{pathId}/sessions/{sessionId}` | write | — | json_pointer |
| `paths` | `path_session_user_stat_list` | `GET /paths/{pathId}/sessions/{sessionId}/user-stats` | read | link_header | json_pointer |
| `paths` | `path_session_user_status_list` | `GET /paths/{pathId}/sessions/{sessionId}/user-statuses` | read | — | json_pointer |
| `paths` | `path_stat_list` | `GET /paths/stats` | read | link_header | json_pointer |
| `paths` | `path_step_replace` | `PUT /paths/{pathId}/steps` | write | — | json_pointer |
| `paths` | `path_tag_list` | `GET /paths/{pathId}/tags` | read | link_header | json_pointer |
| `paths` | `path_tag_replace` | `PUT /paths/{pathId}/tags` | write | — | json_pointer |
| `paths` | `path_token_add` | `POST /paths/add-tokens` | write | — | json_pointer |
| `paths` | `path_translation_replace` | `PUT /paths/{pathId}/translations` | write | — | json_pointer |
| `skills` | `bulk_job_skill_update` | `PUT /bulk/skills/jobs-skills` | write | — | json_pointer |
| `skills` | `bulk_skill_delete` | `DELETE /bulk/skills` | write | — | json_pointer |
| `skills` | `bulk_skill_job_delete` | `DELETE /bulk/skills/jobs` | write | — | json_pointer |
| `skills` | `bulk_skill_job_update` | `PUT /bulk/skills/jobs` | write | — | json_pointer |
| `skills` | `bulk_skill_library_delete` | `DELETE /bulk/skills/libraries` | write | — | json_pointer |
| `skills` | `bulk_skill_library_update` | `PUT /bulk/skills/libraries` | write | — | json_pointer |
| `skills` | `bulk_skill_review_create` | `POST /bulk/skills/reviews` | write | — | json_pointer |
| `skills` | `bulk_skill_update` | `PUT /bulk/skills` | write | — | json_pointer |
| `skills` | `bulk_skill_user_job_update` | `PUT /bulk/skills/users/jobs` | write | — | json_pointer |
| `skills` | `learning_need_list` | `GET /learning-needs` | read | link_header | json_pointer |
| `skills` | `skill_list` | `GET /skills` | read | link_header | json_pointer |
| `skills` | `skill_power_list` | `GET /skills/powers` | read | link_header | json_pointer |
| `skills` | `skill_user_job_update` | `PUT /skills/users/{userId}/jobs` | write | — | json_pointer |
| `users` | `certificate_outline_create` | `POST /certificate-outlines` | write | — | json_pointer |
| `users` | `certificate_outline_delete` | `DELETE /certificate-outlines/{certificateOutlineId}` | write | — | json_pointer |
| `users` | `certificate_outline_list` | `GET /certificate-outlines` | read | — | json_pointer |
| `users` | `certificate_outline_update` | `PATCH /certificate-outlines/{certificateOutlineId}` | write | — | json_pointer |
| `users` | `user_activate` | `PUT /users/{userId}/activate` | write | — | json_pointer |
| `users` | `user_certificate_list` | `GET /users/{userId}/certificates` | read | link_header | json_pointer |
| `users` | `user_certificate_pdf_get` | `GET /users/{userId}/certificates/{certificateId}/pdf` | read | — | json_pointer |
| `users` | `user_certificate_privacy_level_update` | `PATCH /users/{userId}/certificates/privacy-level` | write | — | json_pointer |
| `users` | `user_create` | `POST /users` | write | — | json_pointer |
| `users` | `user_custom_field_value_list` | `GET /users/{userId}/custom-fields/values` | read | — | json_pointer |
| `users` | `user_custom_field_value_update` | `PUT /users/{userId}/custom-fields/values` | write | — | json_pointer |
| `users` | `user_custom_link_create` | `POST /users/{userId}/custom-links` | write | — | json_pointer |
| `users` | `user_custom_link_delete` | `DELETE /users/{userId}/custom-links/{customUserLinkId}` | write | — | json_pointer |
| `users` | `user_custom_link_list` | `GET /users/{userId}/custom-links` | read | link_header | json_pointer |
| `users` | `user_custom_link_update` | `PUT /users/{userId}/custom-links/{customUserLinkId}` | write | — | json_pointer |
| `users` | `user_delete` | `DELETE /users/{userId}` | write | — | json_pointer |
| `users` | `user_get` | `GET /users/{userId}` | read | — | json_pointer |
| `users` | `user_list` | `GET /users` | read | link_header | json_pointer |
| `users` | `user_manager_add` | `POST /users/{userId}/managers/{managerId}` | write | — | json_pointer |
| `users` | `user_manager_list` | `GET /users/{userId}/managers` | read | link_header | json_pointer |
| `users` | `user_manager_remove` | `DELETE /users/{userId}/managers/{managerId}` | write | — | json_pointer |
| `users` | `user_pseudonymize` | `PUT /users/{userId}/pseudonymize` | write | — | json_pointer |
| `users` | `user_role_list` | `GET /users/{userId}/roles` | read | link_header | json_pointer |
| `users` | `user_subordinate_list` | `GET /users/{userId}/subordinates` | read | link_header | json_pointer |
| `users` | `user_update` | `PATCH /users/{userId}` | write | — | json_pointer |

Écrites à la main et gardées : `path_create`, `path_update`, `user_certificate_create`.

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `GET /uaa/users/me` | jeton d'un utilisateur précis (user_id de la demande de jeton), jamais celui de l'entreprise | réglages |
| `PATCH /courses/elearning-standard/{courseId}` | paquet de cours (SCORM…) en multipart/form-data, au-delà des 4 Mio d'une requête | réglages |
| `PATCH /courses/native/{courseId}` | corps multipart/form-data avec image de couverture : modification dans 360Learning | réglages |
| `PATCH /paths/{pathId}` | corps multipart/form-data : écrite à la main (path_update) | réglages |
| `PATCH /uaa/users/{userId}` | jeton d'un utilisateur précis (user_id de la demande de jeton), jamais celui de l'entreprise | réglages |
| `POST /courses/elearning-standard` | paquet de cours (SCORM…) en multipart/form-data, au-delà des 4 Mio d'une requête | réglages |
| `POST /groups/{groupId}/media` | images d'un groupe en multipart/form-data : réglage dans 360Learning | réglages |
| `POST /oauth2/token` | appel de connexion du moyen session : une opération ne rend jamais de jeton | réglages |
| `POST /paths` | corps multipart/form-data : écrite à la main (path_create) | réglages |
| `POST /users/{userId}/certificates` | corps multipart/form-data : écrite à la main (user_certificate_create) | réglages |
| `POST /users/{userId}/media` | photo d'une personne en multipart/form-data : réglage dans 360Learning | réglages |
| `PUT /users/{userId}/password` | change le mot de passe d'une personne : un secret ne passe jamais par une opération | réglages |

## Écarts depuis la génération précédente

Version `0.1.1` (spécification `1.0.0`) : ajouts ou modifications compatibles.
* Modifiées : `course_custom_field_value_update`, `custom_field_authorized_value_update`, `path_session_custom_field_value_update`, `user_create`, `user_custom_field_value_update`, `user_update`

## Points à relire

- [x] `auth` : moyens session : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai group_list ; « qui suis-je » absent
- [x] `i18n` : clés lyxal_i18n connect.learning360.name, connect.learning360.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : PUT /custom-fields/{customFieldId}/authorized-values : authorizedValues (réglages [inputs.added]) ; PUT /custom-fields/{customFieldId}/authorized-values : propriétés du corps non reprises (réglages [inputs.body_omitted]) : authorizedValues ; bulk_integration_course_update.input[].translations[].translatedFields : objet de plus de 4 niveaux, taille sérialisée bornée ; bulk_skill_job_update.input[].translations[].translatedFields : objet de plus de 4 niveaux, taille sérialisée bornée ; bulk_skill_library_update.input[].translations[].translatedFields : objet de plus de 4 niveaux, taille sérialisée bornée ; bulk_skill_update.input[].translations[].translatedFields : objet de plus de 4 niveaux, taille sérialisée bornée ; certificate_outline_list : membre groupId[in] non simple non repris ; certificate_outline_list : membre groupId[nin] non simple non repris ; classroom_list : membre groupId[in] non simple non repris ; classroom_list : membre groupId[nin] non simple non repris ; classroom_registration_by_classroom_list : membre userId[in] non simple non repris ; classroom_registration_by_classroom_list : membre userId[nin] non simple non repris ; classroom_registration_list : membre classroomId[in] non simple non repris ; classroom_registration_list : membre classroomId[nin] non simple non repris ; classroom_registration_list : membre classroomSlotId[in] non simple non repris ; classroom_registration_list : membre classroomSlotId[nin] non simple non repris ; classroom_registration_list : membre userId[in] non simple non repris ; classroom_registration_list : membre userId[nin] non simple non repris ; classroom_slot_create.self_registration : oneOf : forme la plus large (taille sérialisée bornée) ; classroom_slot_registration_list : membre userId[in] non simple non repris ; classroom_slot_registration_list : membre userId[nin] non simple non repris ; course_custom_field_value_update.custom_values[].value : oneOf : première forme retenue ; course_list : membre coAuthorIds[in] non simple non repris ; course_list : membre sourceLang[in] non simple non repris ; course_list : membre tagIds[in] non simple non repris ; course_stat_list : membre courseId[in] non simple non repris ; course_stat_list : membre courseId[nin] non simple non repris ; course_stat_list : membre userId[in] non simple non repris ; course_stat_list : membre userId[nin] non simple non repris ; custom_field_list : membre name[in] non simple non repris ; custom_field_list : membre name[nin] non simple non repris ; custom_field_list : membre targetType[in] non simple non repris ; custom_field_list : membre targetType[nin] non simple non repris ; custom_field_list : membre type[in] non simple non repris ; custom_field_list : membre type[nin] non simple non repris ; external_id_list : membre platform[in] non simple non repris ; external_id_list : membre platform[nin] non simple non repris ; external_id_list : membre targetId[in] non simple non repris ; external_id_list : membre targetId[nin] non simple non repris ; external_id_list : membre type[in] non simple non repris ; external_id_list : membre type[nin] non simple non repris ; external_id_list : membre value[in] non simple non repris ; external_id_list : membre value[nin] non simple non repris ; integration_list : membre externalPlatform[in] non simple non repris ; integration_list : membre externalPlatform[nin] non simple non repris ; path_enrollment_list : membre sessionId[in] non simple non repris ; path_enrollment_list : membre sessionId[nin] non simple non repris ; path_session_create.automatic_reenrollment : oneOf : forme la plus large (taille sérialisée bornée) ; path_session_custom_field_value_update.custom_values[].value : oneOf : première forme retenue ; path_session_list : membre pathId[in] non simple non repris ; path_session_list : membre pathId[nin] non simple non repris ; path_session_list : membre sessionId[in] non simple non repris ; path_session_list : membre sessionId[nin] non simple non repris ; path_session_user_stat_list : membre userId[in] non simple non repris ; path_session_user_stat_list : membre userId[nin] non simple non repris ; path_stat_list : membre pathId[in] non simple non repris ; path_stat_list : membre pathId[nin] non simple non repris ; path_stat_list : membre userId[in] non simple non repris ; path_stat_list : membre userId[nin] non simple non repris ; skill_list : membre status[in] non simple non repris ; skill_list : membre status[nin] non simple non repris ; skill_power_list : membre skillId[in] non simple non repris ; skill_power_list : membre userId[in] non simple non repris ; user_custom_field_value_update.custom_values[].value : oneOf : première forme retenue ; user_list : membre mail[in] non simple non repris ; user_list : membre mail[nin] non simple non repris ; user_list : membre username[in] non simple non repris ; user_list : membre username[nin] non simple non repris
- [x] `license` : licence de la spécification : aucune : non recopiée dans le dépôt (empreinte dans coverage.md, pages lues le 2026-12-30), lue pour les noms, chemins et schémas
- [x] `output` : 25 succès dont la description ne dit pas le contenu, rendus tels quels sauf une page HTML (output.format any) : bulk_group_catalog_create, bulk_group_catalog_delete, bulk_group_delete, bulk_group_library_create, bulk_group_library_delete, bulk_group_membership_create, bulk_group_membership_delete, bulk_integration_course_delete, bulk_integration_course_update, bulk_integration_stat_create, bulk_job_skill_update, bulk_notification_subscription_create, bulk_skill_delete, bulk_skill_job_delete, bulk_skill_job_update, bulk_skill_library_delete, bulk_skill_library_update, bulk_skill_review_create, bulk_skill_update, bulk_skill_user_job_update, course_generate_from_prompt, custom_link_delete, path_archive, user_custom_link_create, user_custom_link_update ; path_session_audience_list : réponse entière (mode à côté de filters) ; user_certificate_pdf_get : réponse binaire, rendue { size, content_type, content_base64 }
- [x] `rate_limit` : débit déclaré : {"level": "connection", "per_second": 10} (documentation du service) et limites des réponses (4 Mio)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : bulk_group_catalog_delete, bulk_group_delete, bulk_group_library_delete, bulk_group_membership_delete, bulk_integration_course_delete, bulk_skill_delete, bulk_skill_job_delete, bulk_skill_library_delete, certificate_outline_delete, classroom_slot_attendance_sheet_delete, classroom_slot_delete, classroom_slot_registration_delete, classroom_slot_waitlist_remove, course_generate_from_prompt, custom_field_delete, custom_link_delete, external_id_delete, group_delete, group_role_remove, integration_delete, path_delete, path_session_delete, path_session_self_enrollment_delete, path_token_add, tag_delete, user_custom_link_delete, user_delete, user_manager_remove, user_pseudonymize
