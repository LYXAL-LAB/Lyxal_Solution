# Couverture du connecteur `pandadoc`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : PandaDoc Public API, version `9.5.0` (OpenAPI 3.0.3)
* Empreinte de la spécification : `sha256:3e89471832a03a85bb0091c11d898fedb696ee78f61670928496c7d0c4428b00`
* Source : https://raw.githubusercontent.com/PandaDoc/pandadoc-openapi-specification/main/openapi.json (version 9.5.0, téléchargée le 2026-12-25 ; recopiée compressée, exemples de clés, de jetons et de personnes remplacés)
* Licence de la spécification : MIT, recopiée avec le texte de la licence dans crates/lyxal_connect/specs/pandadoc/LICENSE
* Version du connecteur : `0.1.0`
* Opérations : 99 générées, 37 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `catalog` | `catalog_item_create` | `POST /public/v2/product-catalog/items` | write | — | json_pointer |
| `catalog` | `catalog_item_delete` | `DELETE /public/v2/product-catalog/items/{item_uuid}` | write | — | json_pointer |
| `catalog` | `catalog_item_get` | `GET /public/v2/product-catalog/items/{item_uuid}` | read | — | json_pointer |
| `catalog` | `catalog_item_search` | `GET /public/v2/product-catalog/items/search` | read | page_number | json_pointer |
| `catalog` | `catalog_item_update` | `PATCH /public/v2/product-catalog/items/{item_uuid}` | write | — | json_pointer |
| `contacts` | `contact_create` | `POST /public/v1/contacts` | write | — | json_pointer |
| `contacts` | `contact_delete` | `DELETE /public/v1/contacts/{contact_id}` | write | — | json_pointer |
| `contacts` | `contact_get` | `GET /public/v1/contacts/{contact_id}` | read | — | json_pointer |
| `contacts` | `contact_list` | `GET /public/v1/contacts` | read | — | json_pointer |
| `contacts` | `contact_update` | `PATCH /public/v1/contacts/{contact_id}` | write | — | json_pointer |
| `contacts` | `sms_opt_out_list` | `GET /public/v1/sms-opt-outs` | read | — | json_pointer |
| `content_library` | `content_item_create` | `POST /public/v1/content-library-items` | write | — | json_pointer |
| `content_library` | `content_item_detail_get` | `GET /public/v1/content-library-items/{content_library_item_id}/details` | read | — | json_pointer |
| `content_library` | `content_item_get` | `GET /public/v1/content-library-items/{content_library_item_id}` | read | — | json_pointer |
| `content_library` | `content_item_list` | `GET /public/v1/content-library-items` | read | page_number | json_pointer |
| `document_parts` | `document_attachment_delete` | `DELETE /public/v1/documents/{document_id}/attachments/{attachment_id}` | write | — | json_pointer |
| `document_parts` | `document_attachment_get` | `GET /public/v1/documents/{document_id}/attachments/{attachment_id}` | read | — | json_pointer |
| `document_parts` | `document_attachment_list` | `GET /public/v1/documents/{document_id}/attachments` | read | — | json_pointer |
| `document_parts` | `document_field_assign` | `PATCH /public/v1/documents/{document_id}/fields` | write | — | json_pointer |
| `document_parts` | `document_field_create` | `POST /public/v1/documents/{document_id}/fields` | write | — | json_pointer |
| `document_parts` | `document_field_list` | `GET /public/v1/documents/{document_id}/fields` | read | — | json_pointer |
| `document_parts` | `document_linked_object_create` | `POST /public/v1/documents/{document_id}/linked-objects` | write | — | json_pointer |
| `document_parts` | `document_linked_object_delete` | `DELETE /public/v1/documents/{document_id}/linked-objects/{linked_object_id}` | write | — | json_pointer |
| `document_parts` | `document_linked_object_list` | `GET /public/v1/documents/{document_id}/linked-objects` | read | — | json_pointer |
| `document_parts` | `document_linked_object_refresh` | `POST /public/v1/documents/{document_id}/linked-objects/{linked_object_id}/refresh` | write | — | json_pointer |
| `document_parts` | `document_recipient_create` | `POST /public/v1/documents/{document_id}/recipients` | write | — | json_pointer |
| `document_parts` | `document_recipient_delete` | `DELETE /public/v1/documents/{document_id}/recipients/{recipient_id}` | write | — | json_pointer |
| `document_parts` | `document_recipient_reassign` | `POST /public/v1/documents/{document_id}/recipients/{recipient_id}/reassign` | write | — | json_pointer |
| `document_parts` | `document_recipient_update` | `PATCH /public/v1/documents/{document_id}/recipients/recipient/{recipient_id}` | write | — | json_pointer |
| `document_parts` | `document_section_create` | `POST /public/v1/documents/{document_id}/sections/uploads` | write | — | json_pointer |
| `document_parts` | `document_section_delete` | `DELETE /public/v1/documents/{document_id}/sections/{section_id}` | write | — | json_pointer |
| `document_parts` | `document_section_get` | `GET /public/v1/documents/{document_id}/sections/{section_id}` | read | — | json_pointer |
| `document_parts` | `document_section_list` | `GET /public/v1/documents/{document_id}/sections` | read | — | json_pointer |
| `document_parts` | `document_section_upload_get` | `GET /public/v1/documents/{document_id}/sections/uploads/{upload_id}` | read | — | json_pointer |
| `document_parts` | `linked_object_document_list` | `GET /public/v1/documents/linked-objects` | read | — | json_pointer |
| `document_parts` | `quote_update` | `PUT /public/v1/documents/{document_id}/quotes/{quote_id}` | write | — | json_pointer |
| `documents` | `document_audit_trail_list` | `GET /public/v2/documents/{document_id}/audit-trail` | read | offset_limit | json_pointer |
| `documents` | `document_auto_reminder_get` | `GET /public/v1/documents/{document_id}/auto-reminders` | read | — | json_pointer |
| `documents` | `document_auto_reminder_status_list` | `GET /public/v1/documents/{document_id}/auto-reminders/status` | read | — | json_pointer |
| `documents` | `document_auto_reminder_update` | `PATCH /public/v1/documents/{document_id}/auto-reminders` | write | — | json_pointer |
| `documents` | `document_content_item_append` | `POST /public/v1/documents/{document_id}/append-content-library-item` | write | — | json_pointer |
| `documents` | `document_create` | `POST /public/v1/documents` | write | — | json_pointer |
| `documents` | `document_delete` | `DELETE /public/v1/documents/{document_id}` | write | — | json_pointer |
| `documents` | `document_detail_get` | `GET /public/v1/documents/{document_id}/details` | read | — | json_pointer |
| `documents` | `document_draft` | `POST /public/v1/documents/{document_id}/draft` | write | — | json_pointer |
| `documents` | `document_esign_disclosure_get` | `GET /public/v1/documents/{document_id}/esign-disclosure` | read | — | json_pointer |
| `documents` | `document_get` | `GET /public/v1/documents/{document_id}` | read | — | json_pointer |
| `documents` | `document_list` | `GET /public/v1/documents` | read | page_number | json_pointer |
| `documents` | `document_named_item_create` | `POST /public/v2/dsv/{document_id}/add-named-items` | write | — | json_pointer |
| `documents` | `document_ownership_transfer` | `PATCH /public/v1/documents/{document_id}/ownership` | write | — | json_pointer |
| `documents` | `document_ownership_transfer_all` | `PATCH /public/v1/documents/ownership` | write | — | json_pointer |
| `documents` | `document_search` | `GET /public/beta/documents/search` | read | — | json_pointer |
| `documents` | `document_send` | `POST /public/v1/documents/{document_id}/send` | write | — | json_pointer |
| `documents` | `document_settings_get` | `GET /public/v2/documents/{document_id}/settings` | read | — | json_pointer |
| `documents` | `document_settings_update` | `PATCH /public/v2/documents/{document_id}/settings` | write | — | json_pointer |
| `documents` | `document_status_update` | `PATCH /public/v1/documents/{document_id}/status` | write | — | json_pointer |
| `documents` | `document_update` | `PATCH /public/v1/documents/{document_id}` | write | — | json_pointer |
| `folders` | `document_folder_create` | `POST /public/v1/documents/folders` | write | — | json_pointer |
| `folders` | `document_folder_list` | `GET /public/v1/documents/folders` | read | page_number | json_pointer |
| `folders` | `document_folder_update` | `PUT /public/v1/documents/folders/{folder_id}` | write | — | json_pointer |
| `folders` | `document_move` | `POST /public/v1/documents/{document_id}/move-to-folder/{folder_id}` | write | — | json_pointer |
| `folders` | `template_folder_create` | `POST /public/v1/templates/folders` | write | — | json_pointer |
| `folders` | `template_folder_list` | `GET /public/v1/templates/folders` | read | page_number | json_pointer |
| `folders` | `template_folder_update` | `PUT /public/v1/templates/folders/{folder_id}` | write | — | json_pointer |
| `forms` | `form_list` | `GET /public/v1/forms` | read | page_number | json_pointer |
| `notary` | `notarization_request_create` | `POST /public/v2/notary/notarization-requests` | write | — | json_pointer |
| `notary` | `notarization_request_delete` | `DELETE /public/v2/notary/notarization-requests/{session_request_id}` | write | — | json_pointer |
| `notary` | `notarization_request_get` | `GET /public/v2/notary/notarization-requests/{session_request_id}` | read | — | json_pointer |
| `notary` | `notarization_request_list` | `GET /public/v2/notary/notarization-requests` | read | offset_limit | json_pointer |
| `notary` | `notary_list` | `GET /public/v2/notary/notaries` | read | offset_limit | json_pointer |
| `organization` | `member_get` | `GET /public/v1/members/{member_id}` | read | — | json_pointer |
| `organization` | `member_list` | `GET /public/v1/members` | read | — | json_pointer |
| `organization` | `organization_user_create` | `POST /public/v1/users` | write | — | json_pointer |
| `organization` | `organization_user_get` | `GET /public/v1/users/{user_id}` | read | — | json_pointer |
| `organization` | `organization_user_list` | `GET /public/v1/users` | read | page_number | json_pointer |
| `organization` | `workspace_create` | `POST /public/v1/workspaces` | write | — | json_pointer |
| `organization` | `workspace_deactivate` | `POST /public/v1/workspaces/{workspace_id}/deactivate` | write | — | json_pointer |
| `organization` | `workspace_list` | `GET /public/v1/workspaces` | read | page_number | json_pointer |
| `organization` | `workspace_member_create` | `POST /public/v1/workspaces/{workspace_id}/members` | write | — | json_pointer |
| `organization` | `workspace_member_delete` | `DELETE /public/v1/workspaces/{workspace_id}/members/{member_id}` | write | — | json_pointer |
| `organization` | `workspace_member_role_update` | `PATCH /public/v1/workspaces/{workspace_id}/members/{member_id}/role` | write | — | json_pointer |
| `organization` | `workspace_privacy_get` | `GET /public/beta/privacy-settings/workspaces/{workspace_id}` | read | — | json_pointer |
| `templates` | `template_approval_get` | `GET /public/beta/templates/{template_id}/approval-workflow` | read | — | json_pointer |
| `templates` | `template_approval_update` | `PUT /public/beta/templates/{template_id}/approval-workflow` | write | — | json_pointer |
| `templates` | `template_create` | `POST /public/v1/templates` | write | — | json_pointer |
| `templates` | `template_delete` | `DELETE /public/v1/templates/{template_id}` | write | — | json_pointer |
| `templates` | `template_detail_get` | `GET /public/v1/templates/{template_id}/details` | read | — | json_pointer |
| `templates` | `template_duplicate` | `POST /public/v1/templates/{template_id}/duplicate` | write | — | json_pointer |
| `templates` | `template_get` | `GET /public/v1/templates/{template_id}` | read | — | json_pointer |
| `templates` | `template_list` | `GET /public/v1/templates` | read | page_number | json_pointer |
| `templates` | `template_settings_get` | `GET /public/v2/templates/{template_id}/settings` | read | — | json_pointer |
| `templates` | `template_settings_update` | `PATCH /public/v2/templates/{template_id}/settings` | write | — | json_pointer |
| `templates` | `template_share_list` | `GET /public/v1/templates/{template_id}/shares` | read | — | json_pointer |
| `templates` | `template_share_update` | `PUT /public/v1/templates/{template_id}/shares` | write | — | json_pointer |
| `templates` | `template_update` | `PATCH /public/v1/templates/{template_id}` | write | — | json_pointer |
| `webhooks` | `webhook_delete` | `DELETE /public/v1/webhook-subscriptions/{webhook_subscription_id}` | write | — | json_pointer |
| `webhooks` | `webhook_event_list` | `GET /public/v1/webhook-events` | read | page_number | json_pointer |
| `webhooks` | `webhook_get` | `GET /public/v1/webhook-subscriptions/{webhook_subscription_id}` | read | — | json_pointer |
| `webhooks` | `webhook_list` | `GET /public/v1/webhook-subscriptions` | read | — | json_pointer |

Écrites à la main et gardées : `user_whoami`.

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `DELETE /public/v1/documents` | suppression par lot, dont le résultat est rendu document par document dans un 200 : document_delete, un document à la fois | réglages |
| `GET /public/beta/documents/{document_id}/ai-metadata` | en bêta ; analyse en échec rendue en 204, qui passerait pour un résultat vide | réglages |
| `GET /public/beta/documents/{document_id}/content` | en bêta ; analyse pas encore prête rendue en 202 sans corps, qui passerait pour un résultat vide | réglages |
| `GET /public/beta/documents/{document_id}/docx-export-tasks/{task_id}` | rend des adresses de téléchargement signées | réglages |
| `GET /public/beta/documents/{document_id}/summary` | en bêta ; analyse pas encore prête rendue en 202 sans corps, qui passerait pour un résultat vide | réglages |
| `GET /public/v1/documents/{document_id}/attachments/{attachment_id}/download` | téléchargement d'une pièce jointe (fichier) | réglages |
| `GET /public/v1/documents/{document_id}/download` | téléchargement du document (fichier) | réglages |
| `GET /public/v1/documents/{document_id}/download-protected` | téléchargement du document signé (fichier) | réglages |
| `GET /public/v1/logs` | dépréciée par la spécification | automatique |
| `GET /public/v1/logs/{log_id}` | dépréciée par la spécification | automatique |
| `GET /public/v1/members/current` | écrite à la main (user_whoami) : seuls l'identifiant et le nom de la personne sont rendus | réglages |
| `GET /public/v1/webhook-events/{webhook_event_id}` | rend la signature, l'adresse et les corps d'une livraison | réglages |
| `GET /public/v2/logs` | journal des appels de l'API : adresses appelées | réglages |
| `GET /public/v2/logs/{log_id}` | journal des appels de l'API : corps des requêtes et des réponses, clé employée | réglages |
| `PATCH /public/beta/privacy-settings/workspaces/{workspace_id}` | en bêta : traitement et apprentissage de l'IA sur les documents, à décider dans PandaDoc | réglages |
| `PATCH /public/beta/workspaces/{workspace_id}` | en bêta : image de marque et réglages de l'espace, à décider dans PandaDoc | réglages |
| `PATCH /public/v1/documents/{document_id}/quotes` | en bêta ; refus rendus devis par devis dans un 200 : quote_update, un devis à la fois | réglages |
| `PATCH /public/v1/documents/{document_id}/status?upload` | envoi de fichier en multipart, non repris | réglages |
| `PATCH /public/v1/webhook-subscriptions/{webhook_subscription_id}` | change l'adresse de rappel d'un webhook, qui peut porter un secret | réglages |
| `PATCH /public/v1/webhook-subscriptions/{webhook_subscription_id}/shared-key` | rend la nouvelle clé partagée du webhook | réglages |
| `POST /oauth2/access_token` | échange de jeton, fait par le parcours OAuth du module | réglages |
| `POST /public/beta/documents/ai-metadata` | en bêta, marquée interne ; refus rendus document par document dans un 200 | réglages |
| `POST /public/beta/documents/{document_id}/docx-export-tasks` | son seul résultat est une adresse de téléchargement signée | réglages |
| `POST /public/v1/content-library-items?upload` | envoi de fichier en multipart, non repris | réglages |
| `POST /public/v1/documents/{document_id}/attachments` | le fichier est lu à une adresse après la réponse, et un échec de cette lecture n'est jamais signalé | réglages |
| `POST /public/v1/documents/{document_id}/attachments?upload` | envoi de fichier en multipart, non repris | réglages |
| `POST /public/v1/documents/{document_id}/editing-sessions` | rend le jeton (E-Token) d'une session d'édition intégrée | réglages |
| `POST /public/v1/documents/{document_id}/sections/uploads?upload` | envoi de fichier en multipart, non repris | réglages |
| `POST /public/v1/documents/{document_id}/send-reminder` | refus rendus destinataire par destinataire dans un 200 | réglages |
| `POST /public/v1/documents/{document_id}/session` | rend le jeton de la session de signature d'un destinataire | réglages |
| `POST /public/v1/documents?upload` | envoi de fichier en multipart, non repris | réglages |
| `POST /public/v1/documents?upload-markdown` | envoi de fichier en multipart, non repris | réglages |
| `POST /public/v1/members/{member_id}/token` | rend un jeton d'accès au nom d'un membre | réglages |
| `POST /public/v1/templates/{template_id}/editing-sessions` | rend le jeton (E-Token) d'une session d'édition intégrée | réglages |
| `POST /public/v1/templates?upload` | envoi de fichier en multipart, non repris | réglages |
| `POST /public/v1/webhook-subscriptions` | rend la clé partagée du webhook : à créer dans PandaDoc | réglages |
| `POST /public/v1/workspaces/{workspace_id}/api-keys` | rend une clé d'API | réglages |

## Écarts depuis la génération précédente

Version `0.1.0` (spécification `9.5.0`) : ajouts ou modifications compatibles.
* Modifiées : `catalog_item_search`, `document_list`, `notarization_request_list`, `template_create`, `template_list`

## Points à relire

- [x] `auth` : moyens bearer, oauth2_code : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai user_whoami ; « qui suis-je » user_whoami
- [x] `cases` : contact_list : entrées du cas fixées par les réglages (email) ; document_create : entrées du cas fixées par les réglages (recipients) ; organization_user_create : entrées du cas fixées par les réglages (user)
- [x] `core` : règle manquante du Core (signalée au CTO, non ajoutée) : uuid en texte (la règle uuid du Core n'accepte qu'un UUID natif) : remplacé par regex
- [x] `excluded` : exclusions automatiques à confirmer (ou opérations à écrire à la main) : GET /public/v1/logs, GET /public/v1/logs/{log_id}
- [x] `i18n` : clés lyxal_i18n connect.pandadoc.name, connect.pandadoc.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : PATCH /public/v1/documents/{document_id}/recipients/recipient/{recipient_id} : propriétés du corps non reprises (réglages [inputs.body_omitted]) : verification_settings ; POST /public/v1/documents : propriétés du corps non reprises (réglages [inputs.body_omitted]) : recipients/verification_settings ; POST /public/v1/documents/{document_id}/sections/uploads : propriétés du corps non reprises (réglages [inputs.body_omitted]) : recipients/verification_settings ; catalog_item_create.bundle_items[].item_or_uuid : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; catalog_item_create.price_configuration.currency : règle currency_code déduite du nom ; catalog_item_update.bundle_items[].item_or_uuid : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; content_item_list.count : 100 au plus (réglages [inputs.maximums]) ; content_item_list.count : valeur par défaut 50 (réglages [inputs.defaults]) ; content_item_list.page : valeur par défaut 1 (réglages [inputs.defaults]) ; document_audit_trail_list.limit : valeur par défaut 20 (réglages [inputs.defaults]) ; document_create.content_placeholders[].content_library_items[].pricing_tables[] : objet de plus de 4 niveaux, taille sérialisée bornée ; document_create.content_placeholders[].content_library_items[].recipients[] : objet de plus de 4 niveaux, taille sérialisée bornée ; document_create.pricing_tables[].sections[].rows[] : objet de plus de 4 niveaux, taille sérialisée bornée ; document_create.tables[].data.sections[] : objet de plus de 4 niveaux, taille sérialisée bornée ; document_field_create.fields[].settings.options[] : objet de plus de 4 niveaux, taille sérialisée bornée ; document_folder_list.count : valeur par défaut 50 (réglages [inputs.defaults]) ; document_folder_list.page : valeur par défaut 1 (réglages [inputs.defaults]) ; document_list.count : 100 au plus (réglages [inputs.maximums]) ; document_list.count : valeur par défaut 50 (réglages [inputs.defaults]) ; document_list.page : valeur par défaut 1 (réglages [inputs.defaults]) ; document_section_create.content_placeholders[].content_library_items[].pricing_tables[] : objet de plus de 4 niveaux, taille sérialisée bornée ; document_section_create.content_placeholders[].content_library_items[].recipients[] : objet de plus de 4 niveaux, taille sérialisée bornée ; document_section_create.pricing_tables[].sections[].rows[] : objet de plus de 4 niveaux, taille sérialisée bornée ; document_send.selected_approvers.steps[].group.assignees[] : objet de plus de 4 niveaux, taille sérialisée bornée ; document_update.pricing_tables[].sections[].rows[] : objet de plus de 4 niveaux, taille sérialisée bornée ; document_update.tables[].data.sections[] : objet de plus de 4 niveaux, taille sérialisée bornée ; form_list.count : 100 au plus (réglages [inputs.maximums]) ; notarization_request_list.created_by_user_id : liste sans explode lue comme un texte à virgules ; notarization_request_list.document_id : liste sans explode lue comme un texte à virgules ; notarization_request_list.limit : valeur par défaut 50 (réglages [inputs.defaults]) ; notarization_request_list.status : liste sans explode lue comme un texte à virgules ; notary_list.limit : valeur par défaut 50 (réglages [inputs.defaults]) ; organization_user_create.user.phone_number : règle phone déduite du nom ; organization_user_list.count : valeur par défaut 50 (réglages [inputs.defaults]) ; organization_user_list.page : valeur par défaut 1 (réglages [inputs.defaults]) ; paramètre metadata non repris (réglages [inputs] query_omitted) ; quote_update.sections[].columns[].options[] : objet de plus de 4 niveaux, taille sérialisée bornée ; quote_update.sections[].items[].options : objet de plus de 4 niveaux, taille sérialisée bornée ; quote_update.sections[].items[].price_settings : objet de plus de 4 niveaux, taille sérialisée bornée ; template_approval_update.steps[].assignee : oneOf : formes au choix, propriétés de toutes les formes admises ; template_approval_update.steps[].group.assignees[] : objet de plus de 4 niveaux, taille sérialisée bornée ; template_create.fields : liste sans explode lue comme un texte à virgules ; template_folder_list.count : valeur par défaut 50 (réglages [inputs.defaults]) ; template_folder_list.page : valeur par défaut 1 (réglages [inputs.defaults]) ; template_list.count : valeur par défaut 50 (réglages [inputs.defaults]) ; template_list.fields : liste sans explode lue comme un texte à virgules ; template_list.page : valeur par défaut 1 (réglages [inputs.defaults]) ; texte vide accepté dans les champs facultatifs des corps d'écriture (réglages [inputs] empty_strings) ; workspace_list.count : valeur par défaut 50 (réglages [inputs.defaults]) ; workspace_list.page : valeur par défaut 1 (réglages [inputs.defaults])
- [x] `license` : licence de la spécification : MIT, recopiée avec le texte de la licence dans crates/lyxal_connect/specs/pandadoc/LICENSE
- [x] `output` : document_search : réponse entière (intent, message, suggestions à côté de results) ; template_approval_get : réponse entière (has_conditional_approvals, is_editing_allowed, is_enabled, is_ordering_enabled à côté de steps)
- [x] `pagination` : 1 listes sans maximum connu de taille de page, terminées sur une page vide : catalog_item_search ; contact_list : liste sans pagination reconnue (none) ; document_auto_reminder_status_list : liste sans pagination reconnue (none) ; document_field_list : liste sans pagination reconnue (none) ; document_linked_object_list : liste sans pagination reconnue (none) ; document_section_list : liste sans pagination reconnue (none) ; member_list : liste sans pagination reconnue (none) ; sms_opt_out_list : liste sans pagination reconnue (none) ; template_share_list : liste sans pagination reconnue (none) ; webhook_list : liste sans pagination reconnue (none)
- [x] `polling` : déclencheurs polling proposés (opération de liste à réponse propre { items, cursor }, CONNECTORS.md §15) : document_list (created_from, modified_from); webhook_event_list (since)
- [x] `rate_limit` : débit déclaré : {"level": "connection", "per_second": 5} (documentation du service) et limites des réponses (4 Mio)
- [x] `secrets` : champs secrets retirés des réponses (output.redact) : /fields/*/value/*/url (4), /fields/*/value/url (4), /items/*/url (1), /recording/url (1), /signed_documents/*/url (1), /url (1), notarization_link (1), passcode (1), shared_key (2), shared_link (2) ; entrées au nom secret acceptées avec leur raison ([secrets.inputs]) : tokens
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : catalog_item_delete, contact_delete, document_attachment_delete, document_delete, document_linked_object_delete, document_ownership_transfer, document_ownership_transfer_all, document_recipient_delete, document_recipient_reassign, document_section_delete, document_send, document_status_update, notarization_request_create, notarization_request_delete, organization_user_create, template_delete, template_share_update, webhook_delete, workspace_create, workspace_deactivate, workspace_member_create, workspace_member_delete, workspace_member_role_update
