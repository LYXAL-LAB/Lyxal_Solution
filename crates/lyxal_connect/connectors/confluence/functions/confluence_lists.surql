-- Fonctions propres du connecteur confluence (CONNECTORS.md §6.2) : réponse de chaque liste à curseur.
--
-- Confluence annonce la page suivante par une adresse relative au site (/wiki/api/v2/pages?cursor=…)
-- alors que les appels passent par https://api.atlassian.com/ex/confluence/<site> : cette adresse n'est
-- pas appelable telle quelle, seul son curseur est repris (fn::connect_op_confluence_v0_page,
-- functions/confluence.surql).
--
-- Fonctions pures seulement (liste blanche de ConnectorChecker, CONNECTORS.md §7).

DEFINE FUNCTION OVERWRITE fn::connect_op_confluence_v0_attachment_list_response($p: object) -> object {
    RETURN fn::connect_op_confluence_v0_page($p, "attachments");
} COMMENT "Confluence GET /wiki/api/v2/attachments : lit une page (attachments) et le curseur de la suivante" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_confluence_v0_blog_post_attachment_list_response($p: object) -> object {
    RETURN fn::connect_op_confluence_v0_page($p, "attachments");
} COMMENT "Confluence GET /wiki/api/v2/blogposts/{id}/attachments : lit une page (attachments) et le curseur de la suivante" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_confluence_v0_label_attachment_list_response($p: object) -> object {
    RETURN fn::connect_op_confluence_v0_page($p, "attachments");
} COMMENT "Confluence GET /wiki/api/v2/labels/{id}/attachments : lit une page (attachments) et le curseur de la suivante" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_confluence_v0_page_attachment_list_response($p: object) -> object {
    RETURN fn::connect_op_confluence_v0_page($p, "attachments");
} COMMENT "Confluence GET /wiki/api/v2/pages/{id}/attachments : lit une page (attachments) et le curseur de la suivante" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_confluence_v0_blog_post_list_response($p: object) -> object {
    RETURN fn::connect_op_confluence_v0_page($p, "blog_posts");
} COMMENT "Confluence GET /wiki/api/v2/blogposts : lit une page (blog_posts) et le curseur de la suivante" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_confluence_v0_label_blog_post_list_response($p: object) -> object {
    RETURN fn::connect_op_confluence_v0_page($p, "blog_posts");
} COMMENT "Confluence GET /wiki/api/v2/labels/{id}/blogposts : lit une page (blog_posts) et le curseur de la suivante" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_confluence_v0_space_blog_post_list_response($p: object) -> object {
    RETURN fn::connect_op_confluence_v0_page($p, "blog_posts");
} COMMENT "Confluence GET /wiki/api/v2/spaces/{id}/blogposts : lit une page (blog_posts) et le curseur de la suivante" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_confluence_v0_attachment_footer_comment_list_response($p: object) -> object {
    RETURN fn::connect_op_confluence_v0_page($p, "footer_comments");
} COMMENT "Confluence GET /wiki/api/v2/attachments/{id}/footer-comments : lit une page (footer_comments) et le curseur de la suivante" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_confluence_v0_blog_post_footer_comment_list_response($p: object) -> object {
    RETURN fn::connect_op_confluence_v0_page($p, "footer_comments");
} COMMENT "Confluence GET /wiki/api/v2/blogposts/{id}/footer-comments : lit une page (footer_comments) et le curseur de la suivante" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_confluence_v0_blog_post_inline_comment_list_response($p: object) -> object {
    RETURN fn::connect_op_confluence_v0_page($p, "inline_comments");
} COMMENT "Confluence GET /wiki/api/v2/blogposts/{id}/inline-comments : lit une page (inline_comments) et le curseur de la suivante" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_confluence_v0_footer_comment_list_response($p: object) -> object {
    RETURN fn::connect_op_confluence_v0_page($p, "footer_comments");
} COMMENT "Confluence GET /wiki/api/v2/footer-comments : lit une page (footer_comments) et le curseur de la suivante" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_confluence_v0_footer_comment_reply_list_response($p: object) -> object {
    RETURN fn::connect_op_confluence_v0_page($p, "replies");
} COMMENT "Confluence GET /wiki/api/v2/footer-comments/{id}/children : lit une page (replies) et le curseur de la suivante" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_confluence_v0_inline_comment_list_response($p: object) -> object {
    RETURN fn::connect_op_confluence_v0_page($p, "inline_comments");
} COMMENT "Confluence GET /wiki/api/v2/inline-comments : lit une page (inline_comments) et le curseur de la suivante" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_confluence_v0_inline_comment_reply_list_response($p: object) -> object {
    RETURN fn::connect_op_confluence_v0_page($p, "replies");
} COMMENT "Confluence GET /wiki/api/v2/inline-comments/{id}/children : lit une page (replies) et le curseur de la suivante" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_confluence_v0_page_footer_comment_list_response($p: object) -> object {
    RETURN fn::connect_op_confluence_v0_page($p, "footer_comments");
} COMMENT "Confluence GET /wiki/api/v2/pages/{id}/footer-comments : lit une page (footer_comments) et le curseur de la suivante" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_confluence_v0_page_inline_comment_list_response($p: object) -> object {
    RETURN fn::connect_op_confluence_v0_page($p, "inline_comments");
} COMMENT "Confluence GET /wiki/api/v2/pages/{id}/inline-comments : lit une page (inline_comments) et le curseur de la suivante" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_confluence_v0_database_descendant_list_response($p: object) -> object {
    RETURN fn::connect_op_confluence_v0_page($p, "descendants");
} COMMENT "Confluence GET /wiki/api/v2/databases/{id}/descendants : lit une page (descendants) et le curseur de la suivante" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_confluence_v0_database_child_list_response($p: object) -> object {
    RETURN fn::connect_op_confluence_v0_page($p, "children");
} COMMENT "Confluence GET /wiki/api/v2/databases/{id}/direct-children : lit une page (children) et le curseur de la suivante" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_confluence_v0_embed_descendant_list_response($p: object) -> object {
    RETURN fn::connect_op_confluence_v0_page($p, "descendants");
} COMMENT "Confluence GET /wiki/api/v2/embeds/{id}/descendants : lit une page (descendants) et le curseur de la suivante" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_confluence_v0_embed_child_list_response($p: object) -> object {
    RETURN fn::connect_op_confluence_v0_page($p, "children");
} COMMENT "Confluence GET /wiki/api/v2/embeds/{id}/direct-children : lit une page (children) et le curseur de la suivante" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_confluence_v0_folder_descendant_list_response($p: object) -> object {
    RETURN fn::connect_op_confluence_v0_page($p, "descendants");
} COMMENT "Confluence GET /wiki/api/v2/folders/{id}/descendants : lit une page (descendants) et le curseur de la suivante" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_confluence_v0_folder_child_list_response($p: object) -> object {
    RETURN fn::connect_op_confluence_v0_page($p, "children");
} COMMENT "Confluence GET /wiki/api/v2/folders/{id}/direct-children : lit une page (children) et le curseur de la suivante" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_confluence_v0_whiteboard_descendant_list_response($p: object) -> object {
    RETURN fn::connect_op_confluence_v0_page($p, "descendants");
} COMMENT "Confluence GET /wiki/api/v2/whiteboards/{id}/descendants : lit une page (descendants) et le curseur de la suivante" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_confluence_v0_whiteboard_child_list_response($p: object) -> object {
    RETURN fn::connect_op_confluence_v0_page($p, "children");
} COMMENT "Confluence GET /wiki/api/v2/whiteboards/{id}/direct-children : lit une page (children) et le curseur de la suivante" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_confluence_v0_attachment_label_list_response($p: object) -> object {
    RETURN fn::connect_op_confluence_v0_page($p, "labels");
} COMMENT "Confluence GET /wiki/api/v2/attachments/{id}/labels : lit une page (labels) et le curseur de la suivante" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_confluence_v0_blog_post_label_list_response($p: object) -> object {
    RETURN fn::connect_op_confluence_v0_page($p, "labels");
} COMMENT "Confluence GET /wiki/api/v2/blogposts/{id}/labels : lit une page (labels) et le curseur de la suivante" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_confluence_v0_label_list_response($p: object) -> object {
    RETURN fn::connect_op_confluence_v0_page($p, "labels");
} COMMENT "Confluence GET /wiki/api/v2/labels : lit une page (labels) et le curseur de la suivante" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_confluence_v0_page_label_list_response($p: object) -> object {
    RETURN fn::connect_op_confluence_v0_page($p, "labels");
} COMMENT "Confluence GET /wiki/api/v2/pages/{id}/labels : lit une page (labels) et le curseur de la suivante" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_confluence_v0_space_content_label_list_response($p: object) -> object {
    RETURN fn::connect_op_confluence_v0_page($p, "labels");
} COMMENT "Confluence GET /wiki/api/v2/spaces/{id}/content/labels : lit une page (labels) et le curseur de la suivante" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_confluence_v0_space_label_list_response($p: object) -> object {
    RETURN fn::connect_op_confluence_v0_page($p, "labels");
} COMMENT "Confluence GET /wiki/api/v2/spaces/{id}/labels : lit une page (labels) et le curseur de la suivante" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_confluence_v0_label_page_list_response($p: object) -> object {
    RETURN fn::connect_op_confluence_v0_page($p, "pages");
} COMMENT "Confluence GET /wiki/api/v2/labels/{id}/pages : lit une page (pages) et le curseur de la suivante" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_confluence_v0_page_list_response($p: object) -> object {
    RETURN fn::connect_op_confluence_v0_page($p, "pages");
} COMMENT "Confluence GET /wiki/api/v2/pages : lit une page (pages) et le curseur de la suivante" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_confluence_v0_page_descendant_list_response($p: object) -> object {
    RETURN fn::connect_op_confluence_v0_page($p, "descendants");
} COMMENT "Confluence GET /wiki/api/v2/pages/{id}/descendants : lit une page (descendants) et le curseur de la suivante" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_confluence_v0_page_child_list_response($p: object) -> object {
    RETURN fn::connect_op_confluence_v0_page($p, "children");
} COMMENT "Confluence GET /wiki/api/v2/pages/{id}/direct-children : lit une page (children) et le curseur de la suivante" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_confluence_v0_space_page_list_response($p: object) -> object {
    RETURN fn::connect_op_confluence_v0_page($p, "pages");
} COMMENT "Confluence GET /wiki/api/v2/spaces/{id}/pages : lit une page (pages) et le curseur de la suivante" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_confluence_v0_content_search_response($p: object) -> object {
    RETURN fn::connect_op_confluence_v0_page($p, "results");
} COMMENT "Confluence GET /wiki/rest/api/content/search : lit une page (results) et le curseur de la suivante" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_confluence_v0_blog_post_permission_list_response($p: object) -> object {
    RETURN fn::connect_op_confluence_v0_page($p, "permissions");
} COMMENT "Confluence GET /wiki/api/v2/blogposts/{id}/permissions : lit une page (permissions) et le curseur de la suivante" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_confluence_v0_page_permission_list_response($p: object) -> object {
    RETURN fn::connect_op_confluence_v0_page($p, "permissions");
} COMMENT "Confluence GET /wiki/api/v2/pages/{id}/permissions : lit une page (permissions) et le curseur de la suivante" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_confluence_v0_attachment_property_list_response($p: object) -> object {
    RETURN fn::connect_op_confluence_v0_page($p, "properties");
} COMMENT "Confluence GET /wiki/api/v2/attachments/{attachment-id}/properties : lit une page (properties) et le curseur de la suivante" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_confluence_v0_blog_post_property_list_response($p: object) -> object {
    RETURN fn::connect_op_confluence_v0_page($p, "properties");
} COMMENT "Confluence GET /wiki/api/v2/blogposts/{blogpost-id}/properties : lit une page (properties) et le curseur de la suivante" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_confluence_v0_comment_property_list_response($p: object) -> object {
    RETURN fn::connect_op_confluence_v0_page($p, "properties");
} COMMENT "Confluence GET /wiki/api/v2/comments/{comment-id}/properties : lit une page (properties) et le curseur de la suivante" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_confluence_v0_page_property_list_response($p: object) -> object {
    RETURN fn::connect_op_confluence_v0_page($p, "properties");
} COMMENT "Confluence GET /wiki/api/v2/pages/{page-id}/properties : lit une page (properties) et le curseur de la suivante" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_confluence_v0_space_property_list_response($p: object) -> object {
    RETURN fn::connect_op_confluence_v0_page($p, "properties");
} COMMENT "Confluence GET /wiki/api/v2/spaces/{space-id}/properties : lit une page (properties) et le curseur de la suivante" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_confluence_v0_search_response($p: object) -> object {
    RETURN fn::connect_op_confluence_v0_page($p, "results");
} COMMENT "Confluence GET /wiki/rest/api/search : lit une page (results) et le curseur de la suivante" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_confluence_v0_space_permission_kind_list_response($p: object) -> object {
    RETURN fn::connect_op_confluence_v0_page($p, "permissions");
} COMMENT "Confluence GET /wiki/api/v2/space-permissions : lit une page (permissions) et le curseur de la suivante" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_confluence_v0_space_role_list_response($p: object) -> object {
    RETURN fn::connect_op_confluence_v0_page($p, "roles");
} COMMENT "Confluence GET /wiki/api/v2/space-roles : lit une page (roles) et le curseur de la suivante" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_confluence_v0_space_list_response($p: object) -> object {
    RETURN fn::connect_op_confluence_v0_page($p, "spaces");
} COMMENT "Confluence GET /wiki/api/v2/spaces : lit une page (spaces) et le curseur de la suivante" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_confluence_v0_space_permission_list_response($p: object) -> object {
    RETURN fn::connect_op_confluence_v0_page($p, "permissions");
} COMMENT "Confluence GET /wiki/api/v2/spaces/{id}/permissions : lit une page (permissions) et le curseur de la suivante" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_confluence_v0_space_role_assignment_list_response($p: object) -> object {
    RETURN fn::connect_op_confluence_v0_page($p, "role_assignments");
} COMMENT "Confluence GET /wiki/api/v2/spaces/{id}/role-assignments : lit une page (role_assignments) et le curseur de la suivante" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_confluence_v0_task_list_response($p: object) -> object {
    RETURN fn::connect_op_confluence_v0_page($p, "tasks");
} COMMENT "Confluence GET /wiki/api/v2/tasks : lit une page (tasks) et le curseur de la suivante" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_confluence_v0_attachment_version_list_response($p: object) -> object {
    RETURN fn::connect_op_confluence_v0_page($p, "versions");
} COMMENT "Confluence GET /wiki/api/v2/attachments/{id}/versions : lit une page (versions) et le curseur de la suivante" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_confluence_v0_blog_post_like_user_list_response($p: object) -> object {
    RETURN fn::connect_op_confluence_v0_page($p, "users");
} COMMENT "Confluence GET /wiki/api/v2/blogposts/{id}/likes/users : lit une page (users) et le curseur de la suivante" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_confluence_v0_blog_post_version_list_response($p: object) -> object {
    RETURN fn::connect_op_confluence_v0_page($p, "versions");
} COMMENT "Confluence GET /wiki/api/v2/blogposts/{id}/versions : lit une page (versions) et le curseur de la suivante" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_confluence_v0_footer_comment_like_user_list_response($p: object) -> object {
    RETURN fn::connect_op_confluence_v0_page($p, "users");
} COMMENT "Confluence GET /wiki/api/v2/footer-comments/{id}/likes/users : lit une page (users) et le curseur de la suivante" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_confluence_v0_footer_comment_version_list_response($p: object) -> object {
    RETURN fn::connect_op_confluence_v0_page($p, "versions");
} COMMENT "Confluence GET /wiki/api/v2/footer-comments/{id}/versions : lit une page (versions) et le curseur de la suivante" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_confluence_v0_inline_comment_like_user_list_response($p: object) -> object {
    RETURN fn::connect_op_confluence_v0_page($p, "users");
} COMMENT "Confluence GET /wiki/api/v2/inline-comments/{id}/likes/users : lit une page (users) et le curseur de la suivante" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_confluence_v0_inline_comment_version_list_response($p: object) -> object {
    RETURN fn::connect_op_confluence_v0_page($p, "versions");
} COMMENT "Confluence GET /wiki/api/v2/inline-comments/{id}/versions : lit une page (versions) et le curseur de la suivante" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_confluence_v0_page_like_user_list_response($p: object) -> object {
    RETURN fn::connect_op_confluence_v0_page($p, "users");
} COMMENT "Confluence GET /wiki/api/v2/pages/{id}/likes/users : lit une page (users) et le curseur de la suivante" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_confluence_v0_page_version_list_response($p: object) -> object {
    RETURN fn::connect_op_confluence_v0_page($p, "versions");
} COMMENT "Confluence GET /wiki/api/v2/pages/{id}/versions : lit une page (versions) et le curseur de la suivante" PERMISSIONS FULL;
