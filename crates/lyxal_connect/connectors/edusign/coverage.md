# Couverture du connecteur `edusign`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : EduSign API Next, version `3.1.0` (OpenAPI 3.1.0)
* Empreinte de la spécification : `sha256:172bccdd0e209864b098e9920f5d157942fbac75550a3dc1dea6abdb46a00b76`
* Source : https://developers.edusign.com/llms.txt
* Licence de la spécification : aucune : non recopiée dans le dépôt (empreinte dans coverage.md, pages lues le 2026-12-30), lue pour les noms, chemins et schémas
* Version du connecteur : `0.1.0`
* Opérations : 239 générées, 13 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `absences` | `absence_list` | `GET /v3/absences` | read | page_number | http_status |
| `absences` | `absence_reason_archive` | `DELETE /v1/justified-absence/absence-reason` | write | — | success_code |
| `absences` | `absence_reason_create` | `POST /v1/justified-absence/absence-reason` | write | — | success_code |
| `absences` | `absence_reason_list` | `GET /v1/justified-absence/absence-reason` | read | — | success_code |
| `absences` | `absence_search` | `POST /v3/absences:search` | read | — | http_status |
| `absences` | `attendance_summary_search` | `POST /v3/attendance-summaries:search` | read | — | http_status |
| `absences` | `justified_absence_create` | `POST /v1/justified-absence` | write | — | success_code |
| `absences` | `justified_absence_delete` | `DELETE /v1/justified-absence/{absenceId}` | write | — | success_code |
| `absences` | `justified_absence_get` | `GET /v3/justified-absences/{id}` | read | — | http_status |
| `absences` | `justified_absence_list` | `GET /v3/justified-absences` | read | page_number | http_status |
| `absences` | `justified_absence_range_create` | `POST /v1/justified-absence/multiple` | write | — | success_code |
| `absences` | `justified_absence_search` | `POST /v3/justified-absences:search` | read | — | http_status |
| `absences` | `justified_absence_update` | `PATCH /v1/justified-absence/{absenceId}` | write | — | success_code |
| `absences` | `presence_absent_set` | `PATCH /v1/presential-states/set-absent/{courseId}/{studentId}` | write | — | success_code |
| `absences` | `presence_comment_set` | `PATCH /v1/presential-states/set-comment/{courseId}/{studentId}` | write | — | success_code |
| `absences` | `presence_delay_set` | `PATCH /v1/presential-states/set-delay/{courseId}/{studentId}` | write | — | success_code |
| `absences` | `presence_early_departure_set` | `PATCH /v1/presential-states/set-early-departure/{courseId}/{studentId}` | write | — | success_code |
| `absences` | `presence_exclusion_set` | `PATCH /v1/presential-states/set-exclusion/{courseId}/{studentId}` | write | — | success_code |
| `absences` | `presence_present_set` | `PATCH /v1/presential-states/set-present/{courseId}/{studentId}` | write | — | success_code |
| `assessments` | `assessment_create` | `POST /v3/assessments` | write | — | http_status |
| `assessments` | `assessment_delete` | `DELETE /v3/assessments/{id}` | write | — | http_status |
| `assessments` | `assessment_get` | `GET /v3/assessments/{id}` | read | — | http_status |
| `assessments` | `assessment_list` | `GET /v3/assessments` | read | page_number | http_status |
| `assessments` | `assessment_submission_by_assessment_list` | `GET /v3/assessment-submissions/assessment/{assessmentId}` | read | — | http_status |
| `assessments` | `assessment_submission_by_student_list` | `GET /v3/assessment-submissions/student/{studentId}` | read | — | http_status |
| `assessments` | `assessment_submission_create` | `POST /v3/assessment-submissions` | write | — | http_status |
| `assessments` | `assessment_submission_delete` | `DELETE /v3/assessment-submissions/{id}` | write | — | http_status |
| `assessments` | `assessment_submission_get` | `GET /v3/assessment-submissions/{id}` | read | — | http_status |
| `assessments` | `assessment_submission_list` | `GET /v3/assessment-submissions` | read | page_number | http_status |
| `assessments` | `assessment_submission_update` | `PATCH /v3/assessment-submissions/{id}` | write | — | http_status |
| `assessments` | `assessment_submission_upsert` | `POST /v3/assessment-submissions/batch-upsert` | write | — | http_status |
| `assessments` | `assessment_update` | `PATCH /v3/assessments/{id}` | write | — | http_status |
| `content` | `knowledge_base_category_content_delete` | `DELETE /v3/knowledge-base/categories/{id}/content/{language}` | write | — | http_status |
| `content` | `knowledge_base_category_create` | `POST /v3/knowledge-base/categories` | write | — | http_status |
| `content` | `knowledge_base_category_delete` | `DELETE /v3/knowledge-base/categories/{id}` | write | — | http_status |
| `content` | `knowledge_base_category_get` | `GET /v3/knowledge-base/categories/{id}` | read | — | http_status |
| `content` | `knowledge_base_category_search` | `POST /v3/knowledge-base/categories:search` | read | — | http_status |
| `content` | `knowledge_base_category_update` | `PATCH /v3/knowledge-base/categories/{id}` | write | — | http_status |
| `content` | `knowledge_base_publication_content_delete` | `DELETE /v3/knowledge-base/publications/{id}/content/{language}` | write | — | http_status |
| `content` | `knowledge_base_publication_create` | `POST /v3/knowledge-base/publications` | write | — | http_status |
| `content` | `knowledge_base_publication_delete` | `DELETE /v3/knowledge-base/publications/{id}` | write | — | http_status |
| `content` | `knowledge_base_publication_get` | `GET /v3/knowledge-base/publications/{id}` | read | — | http_status |
| `content` | `knowledge_base_publication_search` | `POST /v3/knowledge-base/publications:search` | read | — | http_status |
| `content` | `knowledge_base_publication_update` | `PATCH /v3/knowledge-base/publications/{id}` | write | — | http_status |
| `content` | `news_feed_channel_create` | `POST /v3/news-feed/channels` | write | — | http_status |
| `content` | `news_feed_channel_delete` | `DELETE /v3/news-feed/channels/{id}` | write | — | http_status |
| `content` | `news_feed_channel_get` | `GET /v3/news-feed/channels/{id}` | read | — | http_status |
| `content` | `news_feed_channel_search` | `POST /v3/news-feed/channels:search` | read | — | http_status |
| `content` | `news_feed_channel_update` | `PATCH /v3/news-feed/channels/{id}` | write | — | http_status |
| `content` | `news_feed_publication_content_delete` | `DELETE /v3/news-feed/publications/{id}/content/{language}` | write | — | http_status |
| `content` | `news_feed_publication_create` | `POST /v3/news-feed/publications` | write | — | http_status |
| `content` | `news_feed_publication_delete` | `DELETE /v3/news-feed/publications/{id}` | write | — | http_status |
| `content` | `news_feed_publication_get` | `GET /v3/news-feed/publications/{id}` | read | — | http_status |
| `content` | `news_feed_publication_search` | `POST /v3/news-feed/publications:search` | read | — | http_status |
| `content` | `news_feed_publication_update` | `PATCH /v3/news-feed/publications/{id}` | write | — | http_status |
| `content` | `webview_create` | `POST /v3/webviews` | write | — | http_status |
| `content` | `webview_delete` | `DELETE /v3/webviews/{id}` | write | — | http_status |
| `content` | `webview_get` | `GET /v3/webviews/{id}` | read | — | http_status |
| `content` | `webview_list` | `GET /v3/webviews` | read | page_number | http_status |
| `content` | `webview_update` | `PATCH /v3/webviews/{id}` | write | — | http_status |
| `courses` | `attachment_by_resource_list` | `GET /v1/attachments/{ressourceType}/{ressourceId}` | read | — | success_code |
| `courses` | `attachment_create` | `POST /v1/attachments/{ressourceType}/{ressourceId}` | write | — | success_code |
| `courses` | `attachment_delete` | `DELETE /v1/attachments/{attachmentId}` | write | — | success_code |
| `courses` | `attachment_get` | `GET /v1/attachments/{attachmentId}` | read | — | success_code |
| `courses` | `attachment_update` | `PUT /v1/attachments/{attachmentId}` | write | — | success_code |
| `courses` | `course_absences_sent_set` | `PATCH /v1/course/set-absences-sent/{courseId}` | write | — | success_code |
| `courses` | `course_attendance_add` | `PUT /v1/course/attendance/{courseId}` | write | — | success_code |
| `courses` | `course_attendance_remove` | `DELETE /v1/course/attendance/{id}` | write | — | success_code |
| `courses` | `course_by_reference_id_delete` | `DELETE /v3/courses/by-reference-id/{externalReferenceId}` | write | — | http_status |
| `courses` | `course_by_reference_id_registration_form_get` | `GET /v3/courses/by-reference-id/{externalReferenceId}/registration-form` | read | — | http_status |
| `courses` | `course_by_reference_id_registration_form_update` | `PATCH /v3/courses/by-reference-id/{externalReferenceId}/registration-form` | write | — | http_status |
| `courses` | `course_by_reference_id_restore` | `POST /v3/courses/by-reference-id/{externalReferenceId}/restore` | write | — | http_status |
| `courses` | `course_by_reference_id_student_replace` | `PUT /v3/courses/by-reference-id/{externalReferenceId}/students` | write | — | http_status |
| `courses` | `course_by_reference_id_update` | `PATCH /v3/courses/by-reference-id/{externalReferenceId}` | write | — | http_status |
| `courses` | `course_create` | `POST /v3/courses` | write | — | http_status |
| `courses` | `course_delete` | `DELETE /v3/courses/{id}` | write | — | http_status |
| `courses` | `course_get` | `GET /v3/courses/{id}` | read | — | http_status |
| `courses` | `course_list` | `GET /v3/courses` | read | page_number | http_status |
| `courses` | `course_lock` | `GET /v1/course/lock/{courseId}` | write | — | success_code |
| `courses` | `course_registration_form_get` | `GET /v3/courses/{id}/registration-form` | read | — | http_status |
| `courses` | `course_registration_form_update` | `PATCH /v3/courses/{id}/registration-form` | write | — | http_status |
| `courses` | `course_restore` | `POST /v3/courses/{id}/restore` | write | — | http_status |
| `courses` | `course_search` | `POST /v3/courses:search` | read | — | http_status |
| `courses` | `course_signature_email_send` | `POST /v1/course/send-sign-emails` | write | — | success_code |
| `courses` | `course_signature_reset` | `GET /v1/course/reload/{courseId}` | write | — | success_code |
| `courses` | `course_student_replace` | `PUT /v3/courses/{id}/students` | write | — | http_status |
| `courses` | `course_teacher_remove` | `DELETE /v3/courses/{id}/teachers` | write | — | http_status |
| `courses` | `course_timestamp_list` | `GET /v1/course/timestamps/{courseId}` | read | — | success_code |
| `courses` | `course_unlock` | `PATCH /v1/course/unlock/{courseId}` | write | — | success_code |
| `courses` | `course_update` | `PATCH /v3/courses/{id}` | write | — | http_status |
| `courses` | `course_upsert` | `POST /v3/courses/batch-upsert` | write | — | http_status |
| `documents` | `document_create` | `POST /v2/documents` | write | — | success_code |
| `documents` | `document_delete` | `DELETE /v2/documents/{documentId}` | write | — | success_code |
| `documents` | `document_directory_get` | `GET /v2/documents/directories/{directoryId}` | read | — | success_code |
| `documents` | `document_directory_list` | `GET /v2/documents/directories` | read | — | success_code |
| `documents` | `document_from_template_create` | `POST /v2/documents/{templateId}` | write | — | success_code |
| `documents` | `document_get` | `GET /v2/documents/{documentId}` | read | — | success_code |
| `documents` | `document_list` | `GET /v2/documents` | read | page_number | success_code |
| `documents` | `document_source_template_get` | `GET /v2/documents/{documentId}/template` | read | — | success_code |
| `documents` | `document_template_delete` | `DELETE /v2/documents/templates/{templateId}` | write | — | success_code |
| `documents` | `document_template_get` | `GET /v2/documents/templates/{templateId}` | read | — | success_code |
| `documents` | `document_template_import` | `POST /v3/document-templates/import` | write | — | http_status |
| `documents` | `document_template_list` | `GET /v2/documents/templates` | read | — | success_code |
| `documents` | `document_template_search` | `POST /v3/document-templates:search` | read | — | http_status |
| `documents` | `document_to_sign_cancel` | `POST /v3/documents-to-sign/{id}/cancel` | write | — | http_status |
| `documents` | `document_to_sign_get` | `GET /v2/documents/to-sign/{id}` | read | — | success_code |
| `documents` | `document_to_sign_input_update` | `PUT /v2/documents/to-sign/{id}/inputs` | write | — | success_code |
| `documents` | `document_to_sign_regenerate` | `POST /v2/documents/to-sign/{id}/regenerate` | write | — | success_code |
| `documents` | `document_to_sign_remind` | `POST /v3/documents-to-sign/{id}/reminders` | write | — | http_status |
| `documents` | `public_document_template_list` | `GET /v3/public-document-templates` | read | page_number | http_status |
| `events` | `event_bulk_create` | `POST /v1/events/mass` | write | — | success_code |
| `events` | `event_bulk_delete` | `DELETE /v1/events/mass` | write | — | success_code |
| `events` | `event_create` | `POST /v1/events` | write | — | success_code |
| `events` | `event_delete` | `DELETE /v1/events/{id}` | write | — | success_code |
| `events` | `event_get` | `GET /v1/events/{id}` | read | — | success_code |
| `events` | `event_list` | `GET /v1/events` | read | page_number | success_code |
| `events` | `event_update` | `PATCH /v1/events/{id}` | write | — | success_code |
| `groups` | `group_by_reference_id_delete` | `DELETE /v3/groups/by-reference-id/{externalReferenceId}` | write | — | http_status |
| `groups` | `group_by_reference_id_get` | `GET /v3/groups/by-reference-id/{externalReferenceId}` | read | — | http_status |
| `groups` | `group_by_reference_id_restore` | `POST /v3/groups/by-reference-id/{groupExternalReferenceId}/restore` | write | — | http_status |
| `groups` | `group_by_reference_id_student_add` | `POST /v3/groups/by-reference-id/{externalReferenceId}/students` | write | — | http_status |
| `groups` | `group_by_reference_id_student_remove` | `DELETE /v3/groups/by-reference-id/{externalReferenceId}/students` | write | — | http_status |
| `groups` | `group_by_reference_id_student_replace` | `PUT /v3/groups/by-reference-id/{externalReferenceId}/students` | write | — | http_status |
| `groups` | `group_by_reference_id_update` | `PATCH /v3/groups/by-reference-id/{externalReferenceId}` | write | — | http_status |
| `groups` | `group_create` | `POST /v3/groups` | write | — | http_status |
| `groups` | `group_delete` | `DELETE /v3/groups/{id}` | write | — | http_status |
| `groups` | `group_get` | `GET /v3/groups/{id}` | read | — | http_status |
| `groups` | `group_list` | `GET /v3/groups` | read | page_number | http_status |
| `groups` | `group_restore` | `POST /v3/groups/{groupId}/restore` | write | — | http_status |
| `groups` | `group_student_add` | `POST /v3/groups/{id}/students` | write | — | http_status |
| `groups` | `group_student_bulk_sync` | `POST /v3/groups/students/batch-upsert` | write | — | http_status |
| `groups` | `group_student_remove` | `DELETE /v3/groups/{id}/students` | write | — | http_status |
| `groups` | `group_student_replace` | `PUT /v3/groups/{id}/students` | write | — | http_status |
| `groups` | `group_update` | `PATCH /v3/groups/{id}` | write | — | http_status |
| `groups` | `group_upsert` | `POST /v3/groups/batch-upsert` | write | — | http_status |
| `messages` | `email_search` | `POST /v3/emails:search` | read | — | http_status |
| `messages` | `message_announcement_send` | `POST /v3/messages/announcements` | write | — | http_status |
| `people` | `company_by_reference_id_update` | `PATCH /v3/companies/by-reference-id/{externalReferenceId}` | write | — | http_status |
| `people` | `company_create` | `POST /v3/companies` | write | — | http_status |
| `people` | `company_get` | `GET /v3/companies/{id}` | read | — | http_status |
| `people` | `company_list` | `GET /v3/companies` | read | page_number | http_status |
| `people` | `company_search` | `POST /v3/companies:search` | read | — | http_status |
| `people` | `company_update` | `PATCH /v3/companies/{id}` | write | — | http_status |
| `people` | `company_upsert` | `POST /v3/companies/batch-upsert` | write | — | http_status |
| `people` | `external_by_reference_id_delete` | `DELETE /v3/externals/by-reference-id/{externalReferenceId}` | write | — | http_status |
| `people` | `external_by_reference_id_restore` | `POST /v3/externals/by-reference-id/{externalReferenceId}/restore` | write | — | http_status |
| `people` | `external_create` | `POST /v3/externals` | write | — | http_status |
| `people` | `external_delete` | `DELETE /v3/externals/{id}` | write | — | http_status |
| `people` | `external_get` | `GET /v3/externals/{id}` | read | — | http_status |
| `people` | `external_list` | `GET /v3/externals` | read | page_number | http_status |
| `people` | `external_restore` | `POST /v3/externals/{id}/restore` | write | — | http_status |
| `people` | `external_search` | `POST /v3/externals:search` | read | — | http_status |
| `people` | `external_update` | `PATCH /v3/externals/{id}` | write | — | http_status |
| `people` | `external_upsert` | `POST /v3/externals/batch-upsert` | write | — | http_status |
| `people` | `professor_by_reference_id_delete` | `DELETE /v3/professors/by-reference-id/{externalReferenceId}` | write | — | http_status |
| `people` | `professor_by_reference_id_restore` | `POST /v3/professors/by-reference-id/{professorExternalReferenceId}/restore` | write | — | http_status |
| `people` | `professor_by_reference_id_update` | `PATCH /v3/professors/by-reference-id/{externalReferenceId}` | write | — | http_status |
| `people` | `professor_create` | `POST /v3/professors` | write | — | http_status |
| `people` | `professor_delete` | `DELETE /v3/professors/{id}` | write | — | http_status |
| `people` | `professor_get` | `GET /v3/professors/{id}` | read | — | http_status |
| `people` | `professor_list` | `GET /v3/professors` | read | page_number | http_status |
| `people` | `professor_restore` | `POST /v3/professors/{professorId}/restore` | write | — | http_status |
| `people` | `professor_update` | `PATCH /v3/professors/{id}` | write | — | http_status |
| `people` | `professor_upsert` | `POST /v3/professors/batch-upsert` | write | — | http_status |
| `school` | `classroom_by_reference_id_delete` | `DELETE /v3/classrooms/by-reference-id/{externalReferenceId}` | write | — | http_status |
| `school` | `classroom_by_reference_id_update` | `PATCH /v3/classrooms/by-reference-id/{externalReferenceId}` | write | — | http_status |
| `school` | `classroom_create` | `POST /v3/classrooms` | write | — | http_status |
| `school` | `classroom_delete` | `DELETE /v3/classrooms/{id}` | write | — | http_status |
| `school` | `classroom_list` | `GET /v3/classrooms` | read | page_number | http_status |
| `school` | `classroom_update` | `PATCH /v3/classrooms/{id}` | write | — | http_status |
| `school` | `connector_log_list` | `GET /v3/connectors/logs` | read | page_number | http_status |
| `school` | `nfc_reader_bulk_update` | `POST /v3/nfc/batch-update` | write | — | http_status |
| `school` | `nfc_reader_list` | `GET /v3/nfc` | read | page_number | http_status |
| `school` | `nfc_reader_update` | `PATCH /v3/nfc/{id}` | write | — | http_status |
| `school` | `school_daily_course_list` | `GET /v1/school/daily-courses/{schoolId}` | read | — | success_code |
| `school` | `school_get` | `GET /v3/school` | read | — | http_status |
| `school` | `school_setting_get` | `GET /v3/school/settings` | read | — | http_status |
| `school` | `school_setting_update` | `PATCH /v3/school/settings` | write | — | http_status |
| `school` | `subject_create` | `POST /v3/subjects` | write | — | http_status |
| `school` | `subject_delete` | `DELETE /v3/subjects/{id}` | write | — | http_status |
| `school` | `subject_get` | `GET /v3/subjects/{id}` | read | — | http_status |
| `school` | `subject_list` | `GET /v3/subjects` | read | page_number | http_status |
| `school` | `subject_update` | `PATCH /v3/subjects/{id}` | write | — | http_status |
| `school` | `user_create` | `POST /v1/users` | write | — | success_code |
| `school` | `user_delete` | `DELETE /v1/users/{userId}` | write | — | success_code |
| `school` | `user_get` | `GET /v1/users/{userId}` | read | — | success_code |
| `school` | `user_list` | `GET /v1/users` | read | — | success_code |
| `school` | `user_permission_update` | `PATCH /v1/users/{userId}/permissions` | write | — | success_code |
| `school` | `user_update` | `PATCH /v3/users/{id}` | write | — | http_status |
| `school` | `webhook_create` | `POST /v3/webhooks` | write | — | http_status |
| `school` | `webhook_delete` | `DELETE /v3/webhooks/{id}` | write | — | http_status |
| `school` | `webhook_list` | `GET /v3/webhooks` | read | page_number | http_status |
| `school` | `webhook_update` | `PATCH /v3/webhooks/{id}` | write | — | http_status |
| `students` | `student_attendance_report_send` | `POST /v1/student/attendance-report/send` | write | — | success_code |
| `students` | `student_by_reference_id_delete` | `DELETE /v3/students/by-reference-id/{externalReferenceId}` | write | — | http_status |
| `students` | `student_by_reference_id_get` | `GET /v3/students/by-reference-id/{externalReferenceId}` | read | — | http_status |
| `students` | `student_by_reference_id_restore` | `POST /v3/students/by-reference-id/{externalReferenceId}/restore` | write | — | http_status |
| `students` | `student_by_reference_id_update` | `PATCH /v3/students/by-reference-id/{externalReferenceId}` | write | — | http_status |
| `students` | `student_card_upsert` | `POST /v3/students/cards:bulkUpsert` | write | — | http_status |
| `students` | `student_create` | `POST /v3/students` | write | — | http_status |
| `students` | `student_delete` | `DELETE /v3/students/{id}` | write | — | http_status |
| `students` | `student_external_by_reference_id_link` | `PUT /v3/students/link-externals/by-reference-id` | write | — | http_status |
| `students` | `student_external_link` | `PUT /v3/students/link-externals` | write | — | http_status |
| `students` | `student_get` | `GET /v3/students/{id}` | read | — | http_status |
| `students` | `student_list` | `GET /v3/students` | read | page_number | http_status |
| `students` | `student_presence_hours_get` | `POST /v1/student/hours-of-presence/{studentId}` | read | — | success_code |
| `students` | `student_restore` | `POST /v3/students/{id}/restore` | write | — | http_status |
| `students` | `student_update` | `PATCH /v3/students/{id}` | write | — | http_status |
| `students` | `student_upsert` | `POST /v3/students/batch-upsert` | write | — | http_status |
| `surveys` | `survey_create` | `POST /v3/surveys` | write | — | http_status |
| `surveys` | `survey_get` | `GET /v3/surveys/{id}` | read | — | http_status |
| `surveys` | `survey_list` | `GET /v3/surveys` | read | page_number | http_status |
| `surveys` | `survey_pdf_generate` | `POST /v1/surveys/generate` | write | — | success_code |
| `surveys` | `survey_reminder_send` | `POST /v1/surveys/reminder/{surveyId}` | write | — | success_code |
| `surveys` | `survey_search` | `POST /v3/surveys:search` | read | — | http_status |
| `surveys` | `survey_template_by_reference_id_delete` | `DELETE /v3/survey-templates/by-reference-id/{externalReferenceId}` | write | — | http_status |
| `surveys` | `survey_template_by_reference_id_restore` | `POST /v3/survey-templates/by-reference-id/{externalReferenceId}/restore` | write | — | http_status |
| `surveys` | `survey_template_by_reference_id_update` | `PUT /v3/survey-templates/by-reference-id/{externalReferenceId}` | write | — | http_status |
| `surveys` | `survey_template_create` | `POST /v3/survey-templates` | write | — | http_status |
| `surveys` | `survey_template_delete` | `DELETE /v3/survey-templates/{id}` | write | — | http_status |
| `surveys` | `survey_template_restore` | `POST /v3/survey-templates/{id}/restore` | write | — | http_status |
| `surveys` | `survey_template_search` | `POST /v3/survey-templates:search` | read | — | http_status |
| `surveys` | `survey_template_update` | `PUT /v3/survey-templates/{id}` | write | — | http_status |
| `trainings` | `training_attendance_sheet_course_list` | `GET /v3/trainings/{trainingId}/attendance-sheet/courses` | read | page_number | http_status |
| `trainings` | `training_attendance_sheet_get` | `GET /v3/trainings/{trainingId}/attendance-sheet` | read | — | http_status |
| `trainings` | `training_attendance_sheet_preview` | `POST /v3/trainings/{trainingId}/attendance-sheet/preview` | read | — | http_status |
| `trainings` | `training_by_reference_id_delete` | `DELETE /v3/trainings/by-reference-id/{externalReferenceId}` | write | — | http_status |
| `trainings` | `training_by_reference_id_registration_form_get` | `GET /v3/trainings/by-reference-id/{externalReferenceId}/registration-form` | read | — | http_status |
| `trainings` | `training_by_reference_id_registration_form_update` | `PUT /v3/trainings/by-reference-id/{externalReferenceId}/registration-form` | write | — | http_status |
| `trainings` | `training_by_reference_id_restore` | `POST /v3/trainings/by-reference-id/{externalReferenceId}/restore` | write | — | http_status |
| `trainings` | `training_course_add` | `POST /v3/trainings/{trainingId}/courses/{courseId}` | write | — | http_status |
| `trainings` | `training_delete` | `DELETE /v3/trainings/{id}` | write | — | http_status |
| `trainings` | `training_get` | `GET /v3/trainings/{id}` | read | — | http_status |
| `trainings` | `training_list` | `GET /v3/trainings` | read | page_number | http_status |
| `trainings` | `training_registration_form_get` | `GET /v3/trainings/{id}/registration-form` | read | — | http_status |
| `trainings` | `training_registration_form_update` | `PUT /v3/trainings/{id}/registration-form` | write | — | http_status |
| `trainings` | `training_restore` | `POST /v3/trainings/{id}/restore` | write | — | http_status |
| `trainings` | `training_search` | `POST /v3/trainings:search` | read | — | http_status |
| `trainings` | `training_upsert` | `POST /v3/trainings/batch-upsert` | write | — | http_status |

Écrites à la main et gardées : `school_whoami`.

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `GET /v1/course/get-professors-signature-links/{courseId}` | rend le lien qui signe à la place d'un formateur, sans connexion | réglages |
| `GET /v1/course/get-qr-code/{courseId}/{professorId}` | rend le code de signature d'un cours | réglages |
| `GET /v1/course/get-signature-links-by-range/{start}/{end}` | rend les liens qui signent à la place des apprenants, sans connexion | réglages |
| `GET /v1/course/get-signature-links/{courseId}` | rend les liens qui signent à la place des apprenants, sans connexion | réglages |
| `GET /v1/course/pin/{courseId}` | rend le code de signature d'un cours | réglages |
| `GET /v1/justified-absence` | remplacée par GET /v3/justified-absences | réglages |
| `GET /v1/justified-absence/{absenceId}` | remplacée par GET /v3/justified-absences/{id} | réglages |
| `POST /v2/documents/pdf-to-images` | étape de l'éditeur de documents d'Edusign | réglages |
| `POST /v3/groups:search` | dépréciée par la spécification | automatique |
| `POST /v3/notifications/announcements` | dépréciée par la spécification | automatique |
| `POST /v3/partner/schools/{schoolId}/api-keys` | rend une clé d'API, avec une clé de partenaire que la connexion n'a pas | réglages |
| `POST /v3/students:search` | dépréciée par la spécification | automatique |
| `POST /v3/trainings/{trainingId}/attendance-sheet/generate` | rend une adresse de téléchargement signée (aperçu : …/attendance-sheet/preview) | réglages |

## Écarts depuis la génération précédente

Version `0.1.1` (spécification `3.1.0`) : ajouts ou modifications compatibles.
* Modifiées : `course_attendance_remove`, `document_create`, `document_from_template_create`, `event_bulk_create`, `user_create`
* En-tête modifié (`connector.json`).

## Points à relire

- [x] `auth` : moyens bearer : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai school_whoami ; « qui suis-je » school_whoami
- [x] `cases` : assessment_delete : entrées du cas fixées par les réglages (id) ; assessment_get : entrées du cas fixées par les réglages (id) ; assessment_submission_by_assessment_list : entrées du cas fixées par les réglages (assessment_id) ; assessment_submission_create : entrées du cas fixées par les réglages (assessment_id) ; assessment_submission_delete : entrées du cas fixées par les réglages (id) ; assessment_submission_get : entrées du cas fixées par les réglages (id) ; assessment_submission_update : entrées du cas fixées par les réglages (id) ; assessment_update : entrées du cas fixées par les réglages (id) ; company_get : entrées du cas fixées par les réglages (id) ; company_update : entrées du cas fixées par les réglages (id) ; course_by_reference_id_student_replace : entrées du cas fixées par les réglages (student_ids) ; course_student_replace : entrées du cas fixées par les réglages (student_ids) ; document_create : entrées du cas fixées par les réglages (admin_id, document, inputs, recipients) ; document_from_template_create : entrées du cas fixées par les réglages (recipients) ; justified_absence_create : entrées du cas fixées par les réglages (api_id, api_type) ; justified_absence_update : entrées du cas fixées par les réglages (api_id, api_type) ; presence_comment_set : entrées du cas fixées par les réglages (comment) ; presence_delay_set : entrées du cas fixées par les réglages (delay) ; subject_delete : entrées du cas fixées par les réglages (id) ; subject_get : entrées du cas fixées par les réglages (id) ; subject_update : entrées du cas fixées par les réglages (id) ; survey_pdf_generate : entrées du cas fixées par les réglages (student)
- [x] `effects` : GET /v1/course/lock/{courseId} : effet write imposé par les réglages ; GET /v1/course/reload/{courseId} : effet write imposé par les réglages ; POST /v1/student/hours-of-presence/{studentId} : effet read imposé par les réglages ; POST /v3/absences:search : effet read imposé par les réglages ; POST /v3/attendance-summaries:search : effet read imposé par les réglages ; POST /v3/companies:search : effet read imposé par les réglages ; POST /v3/courses:search : effet read imposé par les réglages ; POST /v3/document-templates:search : effet read imposé par les réglages ; POST /v3/emails:search : effet read imposé par les réglages ; POST /v3/externals:search : effet read imposé par les réglages ; POST /v3/groups:search : effet read imposé par les réglages ; POST /v3/justified-absences:search : effet read imposé par les réglages ; POST /v3/knowledge-base/categories:search : effet read imposé par les réglages ; POST /v3/knowledge-base/publications:search : effet read imposé par les réglages ; POST /v3/news-feed/channels:search : effet read imposé par les réglages ; POST /v3/news-feed/publications:search : effet read imposé par les réglages ; POST /v3/students:search : effet read imposé par les réglages ; POST /v3/survey-templates:search : effet read imposé par les réglages ; POST /v3/surveys:search : effet read imposé par les réglages ; POST /v3/trainings/{trainingId}/attendance-sheet/preview : effet read imposé par les réglages ; POST /v3/trainings:search : effet read imposé par les réglages
- [x] `excluded` : exclusions automatiques à confirmer (ou opérations à écrire à la main) : POST /v3/groups:search, POST /v3/notifications/announcements, POST /v3/students:search
- [x] `i18n` : clés lyxal_i18n connect.edusign.name, connect.edusign.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : POST /v2/documents : propriétés du corps non reprises (réglages [inputs.body_omitted]) : sendDocumentByEmailWhenCompleted, sendDocumentToSignByEmail ; POST /v2/documents : sendDocumentByEmailWhenCompleted, sendDocumentToSignByEmail (réglages [inputs.added]) ; POST /v2/documents/{templateId} : propriétés du corps non reprises (réglages [inputs.body_omitted]) : sendDocumentByEmailWhenCompleted, sendDocumentToSignByEmail ; POST /v2/documents/{templateId} : sendDocumentByEmailWhenCompleted, sendDocumentToSignByEmail (réglages [inputs.added]) ; attachment_create.attachment.fileData : longueur admise 1000000 (réglages [inputs.text_lengths]) ; company_by_reference_id_update.address.country : règle country_code_iso2 déduite du nom ; company_create.address.country : règle country_code_iso2 déduite du nom ; company_update.address.country : règle country_code_iso2 déduite du nom ; company_upsert.companies[].address.country : règle country_code_iso2 déduite du nom ; course_create.custom_fields[].value : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; document_create.document.base64 : contenu de fichier en Base64, 4000000 caractères au plus (réglages [inputs] base64_content) ; document_create.inputs[] : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; document_create.send_custom_document_email.body : longueur admise 100000 (réglages [inputs.text_lengths]) ; document_create.send_custom_email_when_document_completed.body : longueur admise 100000 (réglages [inputs.text_lengths]) ; document_create.send_custom_signature_reminder_email.body : longueur admise 100000 (réglages [inputs.text_lengths]) ; document_from_template_create.admin.inputs : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; document_from_template_create.send_custom_document_email.body : longueur admise 100000 (réglages [inputs.text_lengths]) ; document_from_template_create.send_custom_email_when_document_completed.body : longueur admise 100000 (réglages [inputs.text_lengths]) ; document_from_template_create.send_custom_signature_reminder_email.body : longueur admise 100000 (réglages [inputs.text_lengths]) ; justified_absence_create.file.DATA : longueur admise 1000000 (réglages [inputs.text_lengths]) ; justified_absence_list.ids : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; justified_absence_range_create.file.DATA : longueur admise 1000000 (réglages [inputs.text_lengths]) ; justified_absence_update.file.DATA : longueur admise 1000000 (réglages [inputs.text_lengths]) ; knowledge_base_category_create.content[].body : longueur admise 100000 (réglages [inputs.text_lengths]) ; knowledge_base_category_update.content[].body : longueur admise 100000 (réglages [inputs.text_lengths]) ; knowledge_base_publication_create.content[].body : longueur admise 100000 (réglages [inputs.text_lengths]) ; knowledge_base_publication_update.content[].body : longueur admise 100000 (réglages [inputs.text_lengths]) ; news_feed_publication_create.content[].body : longueur admise 100000 (réglages [inputs.text_lengths]) ; news_feed_publication_update.content[].body : longueur admise 100000 (réglages [inputs.text_lengths]) ; nfc_reader_bulk_update.updates[].signingWindows.courseEnd[] : objet de plus de 4 niveaux, taille sérialisée bornée ; nfc_reader_bulk_update.updates[].signingWindows.courseStart[] : objet de plus de 4 niveaux, taille sérialisée bornée ; professor_list.ids : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; professor_list.tags : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; school_setting_update.siret : règle luhn déduite du nom ; training_list.creator_id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; training_list.professor_external_reference_ids : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; training_list.professor_ids : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; training_list.student_external_reference_ids : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; training_list.student_ids : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; training_list.tags : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; training_list.training_external_reference_ids : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; training_list.training_ids : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; training_search.variables[].value : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; training_upsert.trainings[].variables[].value : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; user_update.email : motif remplacé par les réglages ([inputs.body_patterns])
- [x] `license` : licence de la spécification : aucune : non recopiée dans le dépôt (empreinte dans coverage.md, pages lues le 2026-12-30), lue pour les noms, chemins et schémas
- [x] `output` : 3 succès dont la description ne dit pas le contenu, rendus tels quels sauf une page HTML (output.format any) : assessment_delete, assessment_submission_delete, subject_delete ; absence_reason_list : réponse entière (status à côté de result) ; user_list : réponse entière (status à côté de result)
- [x] `polling` : déclencheurs polling proposés (opération de liste à réponse propre { items, cursor }, CONNECTORS.md §15) : group_list (updatedAfter); student_list (updatedAfter)
- [x] `rate_limit` : débit déclaré : {"level": "connection", "per_second": 8} (documentation du service) et limites des réponses (4 Mio)
- [x] `secrets` : champs secrets retirés des réponses (output.redact) : DOCUMENT_SIGNATURE_CODES (3), SIGNATORY_TOKEN (3), SIGNATORY_URL (3), VALIDATION_CODE (3), pin (2), signatureLink (2), simpleSignaturePin (1), studentInscriptionHash (1), token (3) ; entrées au nom secret acceptées avec leur raison ([secrets.inputs]) : last_credentials_sent_at_from, last_credentials_sent_at_to
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : absence_reason_archive, assessment_delete, assessment_submission_delete, attachment_delete, classroom_by_reference_id_delete, classroom_delete, course_absences_sent_set, course_attendance_remove, course_by_reference_id_delete, course_delete, course_lock, course_signature_email_send, course_signature_reset, course_teacher_remove, course_unlock, document_create, document_delete, document_from_template_create, document_template_delete, document_to_sign_cancel, document_to_sign_regenerate, document_to_sign_remind, event_bulk_delete, event_delete, external_by_reference_id_delete, external_delete, group_by_reference_id_delete, group_by_reference_id_student_remove, group_delete, group_student_remove, justified_absence_create, justified_absence_delete, justified_absence_range_create, justified_absence_update, knowledge_base_category_content_delete, knowledge_base_category_delete, knowledge_base_publication_content_delete, knowledge_base_publication_delete, message_announcement_send, news_feed_channel_delete, news_feed_publication_content_delete, news_feed_publication_create, news_feed_publication_delete, presence_absent_set, presence_delay_set, presence_early_departure_set, presence_exclusion_set, presence_present_set, professor_by_reference_id_delete, professor_delete, school_setting_update, student_attendance_report_send, student_by_reference_id_delete, student_delete, subject_delete, survey_create, survey_reminder_send, survey_template_by_reference_id_delete, survey_template_delete, training_by_reference_id_delete, training_delete, user_create, user_delete, user_permission_update, user_update, webhook_create, webhook_delete, webhook_update, webview_delete
