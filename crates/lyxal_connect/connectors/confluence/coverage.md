# Couverture du connecteur `confluence`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : 2 descriptions OpenAPI, version `1.0.0, 2.0.0` (OpenAPI en 2 fichiers)
* Empreinte de la spécification : `sha256:1188cc075375ef97cec43d391c4a97b1a717cff235b736703facf028acbbe919`
* Source : https://dac-static.atlassian.com/cloud/confluence/openapi-v2.v3.json et https://dac-static.atlassian.com/cloud/confluence/swagger.v3.json (téléchargées le 2026-12-30, non recopiées)
* Licence de la spécification : aucune licence déclarée : non recopiée dans le dépôt, lue pour les noms, chemins et schémas
* Version du connecteur : `0.1.0`
* Opérations : 142 générées, 248 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `attachments` | `attachment_delete` | `DELETE /wiki/api/v2/attachments/{id}` | write | — | http_status |
| `attachments` | `attachment_download` | `GET /wiki/rest/api/content/{id}/child/attachment/{attachmentId}/download` | read | — | http_status |
| `attachments` | `attachment_get` | `GET /wiki/api/v2/attachments/{id}` | read | — | http_status |
| `attachments` | `attachment_thumbnail_download` | `GET /wiki/api/v2/attachments/{id}/thumbnail/download` | read | — | http_status |
| `attachments` | `attachment_update` | `PUT /wiki/rest/api/content/{id}/child/attachment/{attachmentId}` | write | — | http_status |
| `blog_posts` | `blog_post_create` | `POST /wiki/api/v2/blogposts` | write | — | http_status |
| `blog_posts` | `blog_post_delete` | `DELETE /wiki/api/v2/blogposts/{id}` | write | — | http_status |
| `blog_posts` | `blog_post_get` | `GET /wiki/api/v2/blogposts/{id}` | read | — | http_status |
| `blog_posts` | `blog_post_update` | `PUT /wiki/api/v2/blogposts/{id}` | write | — | http_status |
| `comments` | `footer_comment_create` | `POST /wiki/api/v2/footer-comments` | write | — | http_status |
| `comments` | `footer_comment_delete` | `DELETE /wiki/api/v2/footer-comments/{comment-id}` | write | — | http_status |
| `comments` | `footer_comment_get` | `GET /wiki/api/v2/footer-comments/{comment-id}` | read | — | http_status |
| `comments` | `footer_comment_update` | `PUT /wiki/api/v2/footer-comments/{comment-id}` | write | — | http_status |
| `comments` | `inline_comment_create` | `POST /wiki/api/v2/inline-comments` | write | — | http_status |
| `comments` | `inline_comment_delete` | `DELETE /wiki/api/v2/inline-comments/{comment-id}` | write | — | http_status |
| `comments` | `inline_comment_get` | `GET /wiki/api/v2/inline-comments/{comment-id}` | read | — | http_status |
| `comments` | `inline_comment_update` | `PUT /wiki/api/v2/inline-comments/{comment-id}` | write | — | http_status |
| `contents` | `database_ancestor_list` | `GET /wiki/api/v2/databases/{id}/ancestors` | read | — | http_status |
| `contents` | `database_create` | `POST /wiki/api/v2/databases` | write | — | http_status |
| `contents` | `database_delete` | `DELETE /wiki/api/v2/databases/{id}` | write | — | http_status |
| `contents` | `database_get` | `GET /wiki/api/v2/databases/{id}` | read | — | http_status |
| `contents` | `embed_ancestor_list` | `GET /wiki/api/v2/embeds/{id}/ancestors` | read | — | http_status |
| `contents` | `embed_create` | `POST /wiki/api/v2/embeds` | write | — | http_status |
| `contents` | `embed_delete` | `DELETE /wiki/api/v2/embeds/{id}` | write | — | http_status |
| `contents` | `embed_get` | `GET /wiki/api/v2/embeds/{id}` | read | — | http_status |
| `contents` | `folder_ancestor_list` | `GET /wiki/api/v2/folders/{id}/ancestors` | read | — | http_status |
| `contents` | `folder_create` | `POST /wiki/api/v2/folders` | write | — | http_status |
| `contents` | `folder_delete` | `DELETE /wiki/api/v2/folders/{id}` | write | — | http_status |
| `contents` | `folder_get` | `GET /wiki/api/v2/folders/{id}` | read | — | http_status |
| `contents` | `whiteboard_ancestor_list` | `GET /wiki/api/v2/whiteboards/{id}/ancestors` | read | — | http_status |
| `contents` | `whiteboard_create` | `POST /wiki/api/v2/whiteboards` | write | — | http_status |
| `contents` | `whiteboard_delete` | `DELETE /wiki/api/v2/whiteboards/{id}` | write | — | http_status |
| `contents` | `whiteboard_get` | `GET /wiki/api/v2/whiteboards/{id}` | read | — | http_status |
| `labels` | `content_label_add` | `POST /wiki/rest/api/content/{id}/label` | write | — | http_status |
| `labels` | `content_label_remove` | `DELETE /wiki/rest/api/content/{id}/label/{label}` | write | — | http_status |
| `labels` | `content_label_remove_by_name` | `DELETE /wiki/rest/api/content/{id}/label` | write | — | http_status |
| `labels` | `label_content_list` | `GET /wiki/rest/api/label` | read | offset_limit | http_status |
| `labels` | `space_label_add` | `POST /wiki/rest/api/space/{spaceKey}/label` | write | — | http_status |
| `labels` | `space_label_remove` | `DELETE /wiki/rest/api/space/{spaceKey}/label` | write | — | http_status |
| `pages` | `content_type_match` | `POST /wiki/api/v2/content/convert-ids-to-types` | read | — | http_status |
| `pages` | `content_version_delete` | `DELETE /wiki/rest/api/content/{id}/version/{versionNumber}` | write | — | http_status |
| `pages` | `content_version_restore` | `POST /wiki/rest/api/content/{id}/version` | write | — | http_status |
| `pages` | `page_ancestor_list` | `GET /wiki/api/v2/pages/{id}/ancestors` | read | — | http_status |
| `pages` | `page_archive` | `POST /wiki/rest/api/content/archive` | write | — | http_status |
| `pages` | `page_copy` | `POST /wiki/rest/api/content/{id}/copy` | write | — | http_status |
| `pages` | `page_create` | `POST /wiki/api/v2/pages` | write | — | http_status |
| `pages` | `page_delete` | `DELETE /wiki/api/v2/pages/{id}` | write | — | http_status |
| `pages` | `page_get` | `GET /wiki/api/v2/pages/{id}` | read | — | http_status |
| `pages` | `page_move` | `PUT /wiki/rest/api/content/{pageId}/move/{position}/{targetId}` | write | — | http_status |
| `pages` | `page_title_update` | `PUT /wiki/api/v2/pages/{id}/title` | write | — | http_status |
| `pages` | `page_tree_copy` | `POST /wiki/rest/api/content/{id}/pagehierarchy/copy` | write | — | http_status |
| `pages` | `page_tree_delete` | `DELETE /wiki/rest/api/content/{id}/pageTree` | write | — | http_status |
| `pages` | `page_update` | `PUT /wiki/api/v2/pages/{id}` | write | — | http_status |
| `permissions` | `blog_post_permission_add` | `POST /wiki/api/v2/blogposts/{id}/permissions` | write | — | http_status |
| `permissions` | `blog_post_permission_delete` | `DELETE /wiki/api/v2/blogposts/{id}/permissions` | write | — | http_status |
| `permissions` | `blog_post_permission_replace` | `PUT /wiki/api/v2/blogposts/{id}/permissions` | write | — | http_status |
| `permissions` | `blog_post_restriction_state_get` | `GET /wiki/api/v2/blogposts/{id}/restriction-state` | read | — | http_status |
| `permissions` | `blog_post_restriction_state_set` | `PUT /wiki/api/v2/blogposts/{id}/restriction-state` | write | — | http_status |
| `permissions` | `content_permission_check` | `POST /wiki/rest/api/content/{id}/permission/check` | read | — | http_status |
| `permissions` | `page_permission_add` | `POST /wiki/api/v2/pages/{id}/permissions` | write | — | http_status |
| `permissions` | `page_permission_delete` | `DELETE /wiki/api/v2/pages/{id}/permissions` | write | — | http_status |
| `permissions` | `page_permission_replace` | `PUT /wiki/api/v2/pages/{id}/permissions` | write | — | http_status |
| `permissions` | `page_restriction_state_get` | `GET /wiki/api/v2/pages/{id}/restriction-state` | read | — | http_status |
| `permissions` | `page_restriction_state_set` | `PUT /wiki/api/v2/pages/{id}/restriction-state` | write | — | http_status |
| `properties` | `attachment_property_create` | `POST /wiki/api/v2/attachments/{attachment-id}/properties` | write | — | http_status |
| `properties` | `attachment_property_delete` | `DELETE /wiki/api/v2/attachments/{attachment-id}/properties/{property-id}` | write | — | http_status |
| `properties` | `attachment_property_get` | `GET /wiki/api/v2/attachments/{attachment-id}/properties/{property-id}` | read | — | http_status |
| `properties` | `attachment_property_update` | `PUT /wiki/api/v2/attachments/{attachment-id}/properties/{property-id}` | write | — | http_status |
| `properties` | `blog_post_property_create` | `POST /wiki/api/v2/blogposts/{blogpost-id}/properties` | write | — | http_status |
| `properties` | `blog_post_property_delete` | `DELETE /wiki/api/v2/blogposts/{blogpost-id}/properties/{property-id}` | write | — | http_status |
| `properties` | `blog_post_property_get` | `GET /wiki/api/v2/blogposts/{blogpost-id}/properties/{property-id}` | read | — | http_status |
| `properties` | `blog_post_property_update` | `PUT /wiki/api/v2/blogposts/{blogpost-id}/properties/{property-id}` | write | — | http_status |
| `properties` | `comment_property_create` | `POST /wiki/api/v2/comments/{comment-id}/properties` | write | — | http_status |
| `properties` | `comment_property_delete` | `DELETE /wiki/api/v2/comments/{comment-id}/properties/{property-id}` | write | — | http_status |
| `properties` | `comment_property_get` | `GET /wiki/api/v2/comments/{comment-id}/properties/{property-id}` | read | — | http_status |
| `properties` | `comment_property_update` | `PUT /wiki/api/v2/comments/{comment-id}/properties/{property-id}` | write | — | http_status |
| `properties` | `page_property_create` | `POST /wiki/api/v2/pages/{page-id}/properties` | write | — | http_status |
| `properties` | `page_property_delete` | `DELETE /wiki/api/v2/pages/{page-id}/properties/{property-id}` | write | — | http_status |
| `properties` | `page_property_get` | `GET /wiki/api/v2/pages/{page-id}/properties/{property-id}` | read | — | http_status |
| `properties` | `page_property_update` | `PUT /wiki/api/v2/pages/{page-id}/properties/{property-id}` | write | — | http_status |
| `properties` | `space_property_create` | `POST /wiki/api/v2/spaces/{space-id}/properties` | write | — | http_status |
| `properties` | `space_property_delete` | `DELETE /wiki/api/v2/spaces/{space-id}/properties/{property-id}` | write | — | http_status |
| `properties` | `space_property_get` | `GET /wiki/api/v2/spaces/{space-id}/properties/{property-id}` | read | — | http_status |
| `properties` | `space_property_update` | `PUT /wiki/api/v2/spaces/{space-id}/properties/{property-id}` | write | — | http_status |
| `search` | `user_search` | `GET /wiki/rest/api/search/user` | read | offset_limit | http_status |
| `spaces` | `space_create` | `POST /wiki/rest/api/space` | write | — | http_status |
| `spaces` | `space_delete` | `DELETE /wiki/rest/api/space/{spaceKey}` | write | — | http_status |
| `spaces` | `space_get` | `GET /wiki/api/v2/spaces/{id}` | read | — | http_status |
| `spaces` | `space_private_create` | `POST /wiki/rest/api/space/_private` | write | — | http_status |
| `spaces` | `space_role_assignment_set` | `POST /wiki/api/v2/spaces/{id}/role-assignments` | write | — | http_status |
| `spaces` | `space_role_based_create` | `POST /wiki/api/v2/spaces` | write | — | http_status |
| `spaces` | `space_role_create` | `POST /wiki/api/v2/space-roles` | write | — | http_status |
| `spaces` | `space_role_delete` | `DELETE /wiki/api/v2/space-roles/{id}` | write | — | http_status |
| `spaces` | `space_role_get` | `GET /wiki/api/v2/space-roles/{id}` | read | — | http_status |
| `spaces` | `space_role_mode_get` | `GET /wiki/api/v2/space-role-mode` | read | — | http_status |
| `spaces` | `space_role_update` | `PUT /wiki/api/v2/space-roles/{id}` | write | — | http_status |
| `spaces` | `space_update` | `PUT /wiki/rest/api/space/{spaceKey}` | write | — | http_status |
| `tasks` | `long_task_get` | `GET /wiki/rest/api/longtask/{id}` | read | — | http_status |
| `tasks` | `long_task_list` | `GET /wiki/rest/api/longtask` | read | offset_limit | http_status |
| `tasks` | `task_get` | `GET /wiki/api/v2/tasks/{id}` | read | — | http_status |
| `tasks` | `task_update` | `PUT /wiki/api/v2/tasks/{id}` | write | — | http_status |
| `templates` | `template_blueprint_list` | `GET /wiki/rest/api/template/blueprint` | read | offset_limit | http_status |
| `templates` | `template_create` | `POST /wiki/rest/api/template` | write | — | http_status |
| `templates` | `template_delete` | `DELETE /wiki/rest/api/template/{contentTemplateId}` | write | — | http_status |
| `templates` | `template_get` | `GET /wiki/rest/api/template/{contentTemplateId}` | read | — | http_status |
| `templates` | `template_list` | `GET /wiki/rest/api/template/page` | read | offset_limit | http_status |
| `templates` | `template_update` | `PUT /wiki/rest/api/template` | write | — | http_status |
| `users` | `content_space_watcher_list` | `GET /wiki/rest/api/content/{id}/notification/created` | read | offset_limit | http_status |
| `users` | `content_watch_add` | `POST /wiki/rest/api/user/watch/content/{contentId}` | write | — | http_status |
| `users` | `content_watch_get` | `GET /wiki/rest/api/user/watch/content/{contentId}` | read | — | http_status |
| `users` | `content_watch_remove` | `DELETE /wiki/rest/api/user/watch/content/{contentId}` | write | — | http_status |
| `users` | `group_create` | `POST /wiki/rest/api/group` | write | — | http_status |
| `users` | `group_delete` | `DELETE /wiki/rest/api/group/by-id` | write | — | http_status |
| `users` | `group_get` | `GET /wiki/rest/api/group/by-id` | read | — | http_status |
| `users` | `group_list` | `GET /wiki/rest/api/group` | read | offset_limit | http_status |
| `users` | `group_member_add` | `POST /wiki/rest/api/group/userByGroupId` | write | — | http_status |
| `users` | `group_member_list` | `GET /wiki/rest/api/group/{groupId}/membersByGroupId` | read | offset_limit | http_status |
| `users` | `group_member_remove` | `DELETE /wiki/rest/api/group/userByGroupId` | write | — | http_status |
| `users` | `group_search` | `GET /wiki/rest/api/group/picker` | read | offset_limit | http_status |
| `users` | `label_watch_add` | `POST /wiki/rest/api/user/watch/label/{labelName}` | write | — | http_status |
| `users` | `label_watch_get` | `GET /wiki/rest/api/user/watch/label/{labelName}` | read | — | http_status |
| `users` | `label_watch_remove` | `DELETE /wiki/rest/api/user/watch/label/{labelName}` | write | — | http_status |
| `users` | `page_watcher_list` | `GET /wiki/rest/api/content/{id}/notification/child-created` | read | offset_limit | http_status |
| `users` | `space_watch_add` | `POST /wiki/rest/api/user/watch/space/{spaceKey}` | write | — | http_status |
| `users` | `space_watch_get` | `GET /wiki/rest/api/user/watch/space/{spaceKey}` | read | — | http_status |
| `users` | `space_watch_remove` | `DELETE /wiki/rest/api/user/watch/space/{spaceKey}` | write | — | http_status |
| `users` | `space_watcher_list` | `GET /wiki/rest/api/space/{spaceKey}/watch` | read | offset_limit | http_status |
| `users` | `user_anonymous_get` | `GET /wiki/rest/api/user/anonymous` | read | — | http_status |
| `users` | `user_batch_get` | `POST /wiki/api/v2/users-bulk` | read | — | http_status |
| `users` | `user_get` | `GET /wiki/rest/api/user` | read | — | http_status |
| `users` | `user_group_list` | `GET /wiki/rest/api/user/memberof` | read | offset_limit | http_status |
| `versions` | `attachment_version_get` | `GET /wiki/api/v2/attachments/{attachment-id}/versions/{version-number}` | read | — | http_status |
| `versions` | `blog_post_like_count_get` | `GET /wiki/api/v2/blogposts/{id}/likes/count` | read | — | http_status |
| `versions` | `blog_post_version_get` | `GET /wiki/api/v2/blogposts/{blogpost-id}/versions/{version-number}` | read | — | http_status |
| `versions` | `footer_comment_like_count_get` | `GET /wiki/api/v2/footer-comments/{id}/likes/count` | read | — | http_status |
| `versions` | `footer_comment_version_get` | `GET /wiki/api/v2/footer-comments/{id}/versions/{version-number}` | read | — | http_status |
| `versions` | `inline_comment_like_count_get` | `GET /wiki/api/v2/inline-comments/{id}/likes/count` | read | — | http_status |
| `versions` | `inline_comment_version_get` | `GET /wiki/api/v2/inline-comments/{id}/versions/{version-number}` | read | — | http_status |
| `versions` | `page_like_count_get` | `GET /wiki/api/v2/pages/{id}/likes/count` | read | — | http_status |
| `versions` | `page_version_get` | `GET /wiki/api/v2/pages/{page-id}/versions/{version-number}` | read | — | http_status |
| `versions` | `view_count_get` | `GET /wiki/rest/api/analytics/content/{contentId}/views` | read | — | http_status |
| `versions` | `viewer_count_get` | `GET /wiki/rest/api/analytics/content/{contentId}/viewers` | read | — | http_status |

Écrites à la main et gardées : `attachment_footer_comment_list`, `attachment_label_list`, `attachment_list`, `attachment_property_list`, `attachment_upload`, `attachment_version_list`, `blog_post_attachment_list`, `blog_post_footer_comment_list`, `blog_post_inline_comment_list`, `blog_post_label_list`, `blog_post_like_user_list`, `blog_post_list`, `blog_post_permission_list`, `blog_post_property_list`, `blog_post_version_list`, `comment_property_list`, `content_search`, `database_child_list`, `database_descendant_list`, `embed_child_list`, `embed_descendant_list`, `folder_child_list`, `folder_descendant_list`, `footer_comment_like_user_list`, `footer_comment_list`, `footer_comment_reply_list`, `footer_comment_version_list`, `inline_comment_like_user_list`, `inline_comment_list`, `inline_comment_reply_list`, `inline_comment_version_list`, `label_attachment_list`, `label_blog_post_list`, `label_list`, `label_page_list`, `page_attachment_list`, `page_changes`, `page_child_list`, `page_descendant_list`, `page_footer_comment_list`, `page_inline_comment_list`, `page_label_list`, `page_like_user_list`, `page_list`, `page_permission_list`, `page_property_list`, `page_version_list`, `search`, `space_blog_post_list`, `space_content_label_list`, `space_label_list`, `space_list`, `space_page_list`, `space_permission_kind_list`, `space_permission_list`, `space_property_list`, `space_role_assignment_list`, `space_role_list`, `task_list`, `user_whoami`, `whiteboard_child_list`, `whiteboard_descendant_list`.

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `GET /wiki/api/v2/attachments` | liste à réponse propre : attachment_list | réglages |
| `GET /wiki/api/v2/attachments/{attachment-id}/properties` | liste à réponse propre : attachment_property_list | réglages |
| `GET /wiki/api/v2/attachments/{id}/footer-comments` | liste à réponse propre : attachment_footer_comment_list | réglages |
| `GET /wiki/api/v2/attachments/{id}/labels` | liste à réponse propre : attachment_label_list | réglages |
| `GET /wiki/api/v2/attachments/{id}/versions` | liste à réponse propre : attachment_version_list | réglages |
| `GET /wiki/api/v2/blogposts` | liste à réponse propre : blog_post_list | réglages |
| `GET /wiki/api/v2/blogposts/{blogpost-id}/properties` | liste à réponse propre : blog_post_property_list | réglages |
| `GET /wiki/api/v2/blogposts/{id}/attachments` | liste à réponse propre : blog_post_attachment_list | réglages |
| `GET /wiki/api/v2/blogposts/{id}/footer-comments` | liste à réponse propre : blog_post_footer_comment_list | réglages |
| `GET /wiki/api/v2/blogposts/{id}/inline-comments` | liste à réponse propre : blog_post_inline_comment_list | réglages |
| `GET /wiki/api/v2/blogposts/{id}/labels` | liste à réponse propre : blog_post_label_list | réglages |
| `GET /wiki/api/v2/blogposts/{id}/likes/users` | liste à réponse propre : blog_post_like_user_list | réglages |
| `GET /wiki/api/v2/blogposts/{id}/permissions` | liste à réponse propre : blog_post_permission_list | réglages |
| `GET /wiki/api/v2/blogposts/{id}/versions` | liste à réponse propre : blog_post_version_list | réglages |
| `GET /wiki/api/v2/comments/{comment-id}/properties` | liste à réponse propre : comment_property_list | réglages |
| `GET /wiki/api/v2/databases/{id}/descendants` | liste à réponse propre : database_descendant_list | réglages |
| `GET /wiki/api/v2/databases/{id}/direct-children` | liste à réponse propre : database_child_list | réglages |
| `GET /wiki/api/v2/databases/{id}/entries` | expérimentale : l’éditeur la modifie sans préavis | réglages |
| `GET /wiki/api/v2/databases/{id}/entries/{entryId}` | expérimentale : l’éditeur la modifie sans préavis | réglages |
| `GET /wiki/api/v2/databases/{id}/fields` | expérimentale : l’éditeur la modifie sans préavis | réglages |
| `GET /wiki/api/v2/databases/{id}/views` | expérimentale : l’éditeur la modifie sans préavis | réglages |
| `GET /wiki/api/v2/embeds/{id}/descendants` | liste à réponse propre : embed_descendant_list | réglages |
| `GET /wiki/api/v2/embeds/{id}/direct-children` | liste à réponse propre : embed_child_list | réglages |
| `GET /wiki/api/v2/folders/{id}/descendants` | liste à réponse propre : folder_descendant_list | réglages |
| `GET /wiki/api/v2/folders/{id}/direct-children` | liste à réponse propre : folder_child_list | réglages |
| `GET /wiki/api/v2/footer-comments` | liste à réponse propre : footer_comment_list | réglages |
| `GET /wiki/api/v2/footer-comments/{id}/children` | liste à réponse propre : footer_comment_reply_list | réglages |
| `GET /wiki/api/v2/footer-comments/{id}/likes/users` | liste à réponse propre : footer_comment_like_user_list | réglages |
| `GET /wiki/api/v2/footer-comments/{id}/versions` | liste à réponse propre : footer_comment_version_list | réglages |
| `GET /wiki/api/v2/inline-comments` | liste à réponse propre : inline_comment_list | réglages |
| `GET /wiki/api/v2/inline-comments/{id}/children` | liste à réponse propre : inline_comment_reply_list | réglages |
| `GET /wiki/api/v2/inline-comments/{id}/likes/users` | liste à réponse propre : inline_comment_like_user_list | réglages |
| `GET /wiki/api/v2/inline-comments/{id}/versions` | liste à réponse propre : inline_comment_version_list | réglages |
| `GET /wiki/api/v2/labels` | liste à réponse propre : label_list | réglages |
| `GET /wiki/api/v2/labels/{id}/attachments` | liste à réponse propre : label_attachment_list | réglages |
| `GET /wiki/api/v2/labels/{id}/blogposts` | liste à réponse propre : label_blog_post_list | réglages |
| `GET /wiki/api/v2/labels/{id}/pages` | liste à réponse propre : label_page_list | réglages |
| `GET /wiki/api/v2/pages` | liste à réponse propre : page_list | réglages |
| `GET /wiki/api/v2/pages/{id}/attachments` | liste à réponse propre : page_attachment_list | réglages |
| `GET /wiki/api/v2/pages/{id}/children` | dépréciée par la spécification | automatique |
| `GET /wiki/api/v2/pages/{id}/descendants` | liste à réponse propre : page_descendant_list | réglages |
| `GET /wiki/api/v2/pages/{id}/direct-children` | liste à réponse propre : page_child_list | réglages |
| `GET /wiki/api/v2/pages/{id}/footer-comments` | liste à réponse propre : page_footer_comment_list | réglages |
| `GET /wiki/api/v2/pages/{id}/inline-comments` | liste à réponse propre : page_inline_comment_list | réglages |
| `GET /wiki/api/v2/pages/{id}/labels` | liste à réponse propre : page_label_list | réglages |
| `GET /wiki/api/v2/pages/{id}/likes/users` | liste à réponse propre : page_like_user_list | réglages |
| `GET /wiki/api/v2/pages/{id}/permissions` | liste à réponse propre : page_permission_list | réglages |
| `GET /wiki/api/v2/pages/{id}/versions` | liste à réponse propre : page_version_list | réglages |
| `GET /wiki/api/v2/pages/{page-id}/properties` | liste à réponse propre : page_property_list | réglages |
| `GET /wiki/api/v2/space-permissions` | liste à réponse propre : space_permission_kind_list | réglages |
| `GET /wiki/api/v2/space-roles` | liste à réponse propre : space_role_list | réglages |
| `GET /wiki/api/v2/spaces` | liste à réponse propre : space_list | réglages |
| `GET /wiki/api/v2/spaces/{id}/blogposts` | liste à réponse propre : space_blog_post_list | réglages |
| `GET /wiki/api/v2/spaces/{id}/content/labels` | liste à réponse propre : space_content_label_list | réglages |
| `GET /wiki/api/v2/spaces/{id}/labels` | liste à réponse propre : space_label_list | réglages |
| `GET /wiki/api/v2/spaces/{id}/pages` | liste à réponse propre : space_page_list | réglages |
| `GET /wiki/api/v2/spaces/{id}/permissions` | liste à réponse propre : space_permission_list | réglages |
| `GET /wiki/api/v2/spaces/{id}/role-assignments` | liste à réponse propre : space_role_assignment_list | réglages |
| `GET /wiki/api/v2/spaces/{space-id}/properties` | liste à réponse propre : space_property_list | réglages |
| `GET /wiki/api/v2/tasks` | liste à réponse propre : task_list | réglages |
| `GET /wiki/api/v2/whiteboards/{id}/descendants` | liste à réponse propre : whiteboard_descendant_list | réglages |
| `GET /wiki/api/v2/whiteboards/{id}/direct-children` | liste à réponse propre : whiteboard_child_list | réglages |
| `GET /wiki/rest/api/content/search` | liste à réponse propre : content_search | réglages |
| `GET /wiki/rest/api/content/{id}/descendant` | dépréciée par la spécification | automatique |
| `GET /wiki/rest/api/content/{id}/descendant/{type}` | dépréciée par la spécification | automatique |
| `GET /wiki/rest/api/search` | liste à réponse propre : search | réglages |
| `GET /wiki/rest/api/space/{spaceKey}/label` | expérimentale : space_label_list (API v2) lit les étiquettes d’un espace | réglages |
| `GET /wiki/rest/api/user/bulk` | remplacée par user_batch_get (API v2) | réglages |
| `GET /wiki/rest/api/user/current` | écrite à la main : user_whoami | réglages |
| `GET /wiki/rest/api/user/email` | adresse électronique d’une personne : réservée aux applications approuvées par Atlassian | réglages |
| `GET /wiki/rest/api/user/email/bulk` | adresse électronique d’une personne : réservée aux applications approuvées par Atlassian | réglages |
| `PATCH /wiki/api/v2/databases/{id}/entries` | expérimentale : l’éditeur la modifie sans préavis | réglages |
| `POST /wiki/api/v2/databases/{id}/entries` | expérimentale : l’éditeur la modifie sans préavis | réglages |
| `POST /wiki/api/v2/user/access/check-access-by-email` | expérimentale : l’éditeur la modifie sans préavis | réglages |
| `POST /wiki/api/v2/user/access/invite-by-email` | expérimentale : l’éditeur la modifie sans préavis | réglages |
| `POST /wiki/rest/api/content/blueprint/instance/{draftId}` | publication d’un brouillon issu d’un modèle partagé : page_update publie un brouillon | réglages |
| `POST /wiki/rest/api/content/{id}/child/attachment` | corps multipart/form-data : fonction propre ou encodeur à écrire à la main | automatique |
| `POST /wiki/rest/api/content/{id}/child/attachment/{attachmentId}/data` | corps multipart/form-data : fonction propre ou encodeur à écrire à la main | automatique |
| `PUT /wiki/rest/api/content/blueprint/instance/{draftId}` | publication d’un brouillon issu d’un modèle partagé : page_update publie un brouillon | réglages |
| `PUT /wiki/rest/api/content/{id}/child/attachment` | écrite à la main : attachment_upload | réglages |

Hors du périmètre retenu (`[scope]` des réglages), par raison :

| Raison | Opérations |
| :--- | ---: |
| administration du site (audit, thèmes, apparence, mode administrateur), données propres aux applications Connect et Forge, ou protection des données de l'offre Atlassian Guard | 147 |
| contenu propre aux applications Connect et Forge | 21 |

## Écarts depuis la génération précédente

Version `0.1.1` (spécification `1.0.0, 2.0.0`) : ajouts ou modifications compatibles.
* Ajoutées : `attachment_delete`, `attachment_download`, `attachment_get`, `attachment_property_create`, `attachment_property_delete`, `attachment_property_get`, `attachment_property_update`, `attachment_thumbnail_download`, `attachment_update`, `attachment_version_get`, `blog_post_create`, `blog_post_delete`, `blog_post_get`, `blog_post_like_count_get`, `blog_post_permission_add`, `blog_post_permission_delete`, `blog_post_permission_replace`, `blog_post_property_create`, `blog_post_property_delete`, `blog_post_property_get`, `blog_post_property_update`, `blog_post_restriction_state_get`, `blog_post_restriction_state_set`, `blog_post_update`, `blog_post_version_get`, `comment_property_create`, `comment_property_delete`, `comment_property_get`, `comment_property_update`, `content_label_add`, `content_label_remove`, `content_label_remove_by_name`, `content_permission_check`, `content_space_watcher_list`, `content_type_match`, `content_version_delete`, `content_version_restore`, `content_watch_add`, `content_watch_get`, `content_watch_remove`, `database_ancestor_list`, `database_create`, `database_delete`, `database_get`, `embed_ancestor_list`, `embed_create`, `embed_delete`, `embed_get`, `folder_ancestor_list`, `folder_create`, `folder_delete`, `folder_get`, `footer_comment_create`, `footer_comment_delete`, `footer_comment_get`, `footer_comment_like_count_get`, `footer_comment_update`, `footer_comment_version_get`, `group_create`, `group_delete`, `group_get`, `group_list`, `group_member_add`, `group_member_list`, `group_member_remove`, `group_search`, `inline_comment_create`, `inline_comment_delete`, `inline_comment_get`, `inline_comment_like_count_get`, `inline_comment_update`, `inline_comment_version_get`, `label_content_list`, `label_watch_add`, `label_watch_get`, `label_watch_remove`, `long_task_get`, `long_task_list`, `page_ancestor_list`, `page_archive`, `page_copy`, `page_create`, `page_delete`, `page_get`, `page_like_count_get`, `page_move`, `page_permission_add`, `page_permission_delete`, `page_permission_replace`, `page_property_create`, `page_property_delete`, `page_property_get`, `page_property_update`, `page_restriction_state_get`, `page_restriction_state_set`, `page_title_update`, `page_tree_copy`, `page_tree_delete`, `page_update`, `page_version_get`, `page_watcher_list`, `space_create`, `space_delete`, `space_get`, `space_label_add`, `space_label_remove`, `space_private_create`, `space_property_create`, `space_property_delete`, `space_property_get`, `space_property_update`, `space_role_assignment_set`, `space_role_based_create`, `space_role_create`, `space_role_delete`, `space_role_get`, `space_role_mode_get`, `space_role_update`, `space_update`, `space_watch_add`, `space_watch_get`, `space_watch_remove`, `space_watcher_list`, `task_get`, `task_update`, `template_blueprint_list`, `template_create`, `template_delete`, `template_get`, `template_list`, `template_update`, `user_anonymous_get`, `user_batch_get`, `user_get`, `user_group_list`, `user_search`, `view_count_get`, `viewer_count_get`, `whiteboard_ancestor_list`, `whiteboard_create`, `whiteboard_delete`, `whiteboard_get`

## Points à relire

- [x] `auth` : moyens basic, oauth2_code : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai user_whoami ; « qui suis-je » user_whoami
- [x] `cases` : attachment_property_get : entrées du cas fixées par les réglages (attachment_id) ; attachment_version_get : entrées du cas fixées par les réglages (attachment_id)
- [x] `effects` : POST /wiki/api/v2/content/convert-ids-to-types : effet read imposé par les réglages ; POST /wiki/api/v2/users-bulk : effet read imposé par les réglages ; POST /wiki/rest/api/content/{id}/permission/check : effet read imposé par les réglages
- [x] `excluded` : exclusions automatiques à confirmer (ou opérations à écrire à la main) : GET /wiki/api/v2/pages/{id}/children, GET /wiki/rest/api/content/{id}/descendant, GET /wiki/rest/api/content/{id}/descendant/{type}, POST /wiki/rest/api/content/{id}/child/attachment, POST /wiki/rest/api/content/{id}/child/attachment/{attachmentId}/data
- [x] `i18n` : clés lyxal_i18n connect.confluence.name, connect.confluence.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : attachment_property_create.attachment-id : motif remplacé par les réglages ([inputs.patterns]) ; attachment_property_delete.attachment-id : motif remplacé par les réglages ([inputs.patterns]) ; attachment_property_get.attachment-id : motif remplacé par les réglages ([inputs.patterns]) ; attachment_property_update.attachment-id : motif remplacé par les réglages ([inputs.patterns]) ; attachment_update.version._expandable : objet de plus de 1 niveaux, taille sérialisée bornée ; attachment_update.version.by : objet de plus de 1 niveaux, taille sérialisée bornée ; attachment_update.version.collaborators : objet de plus de 1 niveaux, taille sérialisée bornée ; attachment_update.version.content : objet de plus de 1 niveaux, taille sérialisée bornée ; attachment_version_get.attachment-id : motif remplacé par les réglages ([inputs.patterns]) ; blog_post_create.body : oneOf : forme la plus large (taille sérialisée bornée) ; blog_post_permission_add.permissions[] : objet de plus de 1 niveaux, taille sérialisée bornée ; blog_post_permission_replace.permissions[] : objet de plus de 1 niveaux, taille sérialisée bornée ; blog_post_update.body : oneOf : forme la plus large (taille sérialisée bornée) ; content_version_restore.expand : liste sans explode lue comme un texte à virgules ; footer_comment_create.body : oneOf : forme la plus large (taille sérialisée bornée) ; footer_comment_update.body : oneOf : forme la plus large (taille sérialisée bornée) ; group_member_list.expand : liste sans explode lue comme un texte à virgules ; inline_comment_create.body : oneOf : forme la plus large (taille sérialisée bornée) ; inline_comment_update.body : oneOf : forme la plus large (taille sérialisée bornée) ; page_archive.pages[] : objet de plus de 1 niveaux, taille sérialisée bornée ; page_copy.body.editor2 : objet de plus de 1 niveaux, taille sérialisée bornée ; page_copy.body.storage : objet de plus de 1 niveaux, taille sérialisée bornée ; page_copy.expand : liste sans explode lue comme un texte à virgules ; page_create.body : oneOf : forme la plus large (taille sérialisée bornée) ; page_permission_add.permissions[] : objet de plus de 1 niveaux, taille sérialisée bornée ; page_permission_replace.permissions[] : objet de plus de 1 niveaux, taille sérialisée bornée ; page_update.body : oneOf : forme la plus large (taille sérialisée bornée) ; space_create.description.plain : objet de plus de 1 niveaux, taille sérialisée bornée ; space_create.permissions[] : objet de plus de 1 niveaux, taille sérialisée bornée ; space_label_add.body[] : objet de plus de 1 niveaux, taille sérialisée bornée ; space_private_create.description.plain : objet de plus de 1 niveaux, taille sérialisée bornée ; space_private_create.permissions[] : objet de plus de 1 niveaux, taille sérialisée bornée ; space_role_assignment_set.body[] : objet de plus de 1 niveaux, taille sérialisée bornée ; space_role_based_create.role_assignments[] : objet de plus de 1 niveaux, taille sérialisée bornée ; space_update.description.plain : objet de plus de 1 niveaux, taille sérialisée bornée ; template_blueprint_list.expand : liste sans explode lue comme un texte à virgules ; template_create.body.anonymous_export_view : objet de plus de 1 niveaux, taille sérialisée bornée ; template_create.body.atlas_doc_format : objet de plus de 1 niveaux, taille sérialisée bornée ; template_create.body.editor : objet de plus de 1 niveaux, taille sérialisée bornée ; template_create.body.editor2 : objet de plus de 1 niveaux, taille sérialisée bornée ; template_create.body.export_view : objet de plus de 1 niveaux, taille sérialisée bornée ; template_create.body.storage : objet de plus de 1 niveaux, taille sérialisée bornée ; template_create.body.styled_view : objet de plus de 1 niveaux, taille sérialisée bornée ; template_create.body.view : objet de plus de 1 niveaux, taille sérialisée bornée ; template_create.body.wiki : objet de plus de 1 niveaux, taille sérialisée bornée ; template_create.labels[] : objet de plus de 1 niveaux, taille sérialisée bornée ; template_get.expand : liste sans explode lue comme un texte à virgules ; template_list.expand : liste sans explode lue comme un texte à virgules ; template_update.body.anonymous_export_view : objet de plus de 1 niveaux, taille sérialisée bornée ; template_update.body.atlas_doc_format : objet de plus de 1 niveaux, taille sérialisée bornée ; template_update.body.editor : objet de plus de 1 niveaux, taille sérialisée bornée ; template_update.body.editor2 : objet de plus de 1 niveaux, taille sérialisée bornée ; template_update.body.export_view : objet de plus de 1 niveaux, taille sérialisée bornée ; template_update.body.storage : objet de plus de 1 niveaux, taille sérialisée bornée ; template_update.body.styled_view : objet de plus de 1 niveaux, taille sérialisée bornée ; template_update.body.view : objet de plus de 1 niveaux, taille sérialisée bornée ; template_update.body.wiki : objet de plus de 1 niveaux, taille sérialisée bornée ; template_update.labels[] : objet de plus de 1 niveaux, taille sérialisée bornée ; user_anonymous_get.expand : liste sans explode lue comme un texte à virgules ; user_get.expand : liste sans explode lue comme un texte à virgules ; user_search.expand : liste sans explode lue comme un texte à virgules
- [x] `license` : licence de la spécification : aucune licence déclarée : non recopiée dans le dépôt, lue pour les noms, chemins et schémas
- [x] `output` : 1 succès dont la description ne dit pas le contenu, rendus tels quels sauf une page HTML (output.format any) : group_member_add ; attachment_download : réponse binaire, rendue { size, content_type, content_base64 } ; attachment_thumbnail_download : réponse binaire, rendue { size, content_type, content_base64 } ; content_permission_check : réponse entière (hasPermission à côté de errors) ; user_anonymous_get : réponse entière (_expandable, displayName, profilePicture, type à côté de operations) ; user_get : réponse entière (_expandable, accountId, accountType, details, displayName, email… à côté de operations)
- [x] `pagination` : database_ancestor_list : liste sans pagination reconnue (none) ; embed_ancestor_list : liste sans pagination reconnue (none) ; folder_ancestor_list : liste sans pagination reconnue (none) ; page_ancestor_list : liste sans pagination reconnue (none) ; whiteboard_ancestor_list : liste sans pagination reconnue (none)
- [x] `rate_limit` : débit déclaré : {"level": "connection", "per_second": 10} (documentation du service) et limites des réponses (4 Mio)
- [x] `secrets` : champs secrets retirés des réponses (output.redact) : apiDownloadLink (2), downloadLink (1), mediaToken (14), token (14)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : attachment_delete, attachment_property_delete, blog_post_delete, blog_post_permission_add, blog_post_permission_delete, blog_post_permission_replace, blog_post_property_delete, blog_post_restriction_state_set, comment_property_delete, content_label_remove, content_label_remove_by_name, content_version_delete, content_watch_remove, database_delete, embed_delete, folder_delete, footer_comment_delete, group_create, group_delete, group_member_add, group_member_remove, inline_comment_delete, label_watch_remove, page_archive, page_delete, page_permission_add, page_permission_delete, page_permission_replace, page_property_delete, page_restriction_state_set, page_tree_copy, page_tree_delete, space_delete, space_label_remove, space_property_delete, space_role_assignment_set, space_role_based_create, space_role_create, space_role_delete, space_role_update, space_watch_remove, template_delete, whiteboard_delete
