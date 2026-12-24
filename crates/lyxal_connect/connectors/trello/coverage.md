# Couverture du connecteur `trello`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : Trello REST API, version `0.0.1` (OpenAPI 3.0.0)
* Empreinte de la spécification : `sha256:b07c97d06e93f7caff661a307e86f2b58c1f97591614ac8179f8e31bda27334b`
* Source : https://developer.atlassian.com/cloud/trello/swagger.v3.json (description OpenAPI 3.0 de l'API REST, lue le 2026-12-24)
* Licence de la spécification : aucune licence de la description : non recopiée, adresse et empreinte notées
* Version du connecteur : `0.1.0`
* Opérations : 202 générées, 59 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `actions` | `action_board_get` | `GET /actions/{id}/board` | read | — | http_status |
| `actions` | `action_card_get` | `GET /actions/{id}/card` | read | — | http_status |
| `actions` | `action_delete` | `DELETE /actions/{id}` | write | — | http_status |
| `actions` | `action_get` | `GET /actions/{id}` | read | — | http_status |
| `actions` | `action_list_get` | `GET /actions/{id}/list` | read | — | http_status |
| `actions` | `action_member_creator_get` | `GET /actions/{id}/memberCreator` | read | — | http_status |
| `actions` | `action_member_get` | `GET /actions/{id}/member` | read | — | http_status |
| `actions` | `action_organization_get` | `GET /actions/{id}/organization` | read | — | http_status |
| `actions` | `action_reaction_create` | `POST /actions/{idAction}/reactions` | write | — | http_status |
| `actions` | `action_reaction_delete` | `DELETE /actions/{idAction}/reactions/{id}` | write | — | http_status |
| `actions` | `action_reaction_get` | `GET /actions/{idAction}/reactions/{id}` | read | — | http_status |
| `actions` | `action_reaction_list` | `GET /actions/{idAction}/reactions` | read | — | http_status |
| `actions` | `action_reaction_summary_list` | `GET /actions/{idAction}/reactionsSummary` | read | — | http_status |
| `actions` | `action_update` | `PUT /actions/{id}` | write | — | http_status |
| `boards` | `board_action_list` | `GET /boards/{boardId}/actions` | read | — | http_status |
| `boards` | `board_card_filter_list` | `GET /boards/{id}/cards/{filter}` | read | — | http_status |
| `boards` | `board_card_list` | `GET /boards/{id}/cards` | read | — | http_status |
| `boards` | `board_checklist_list` | `GET /boards/{id}/checklists` | read | — | http_status |
| `boards` | `board_create` | `POST /boards/` | write | — | http_status |
| `boards` | `board_custom_field_list` | `GET /boards/{id}/customFields` | read | — | http_status |
| `boards` | `board_delete` | `DELETE /boards/{id}` | write | — | http_status |
| `boards` | `board_get` | `GET /boards/{id}` | read | — | http_status |
| `boards` | `board_label_create` | `POST /boards/{id}/labels` | write | — | http_status |
| `boards` | `board_label_list` | `GET /boards/{id}/labels` | read | — | http_status |
| `boards` | `board_list_create` | `POST /boards/{id}/lists` | write | — | http_status |
| `boards` | `board_list_filter_list` | `GET /boards/{id}/lists/{filter}` | read | — | http_status |
| `boards` | `board_list_list` | `GET /boards/{id}/lists` | read | — | http_status |
| `boards` | `board_mark_as_viewed` | `POST /boards/{id}/markAsViewed` | write | — | http_status |
| `boards` | `board_member_invite` | `PUT /boards/{id}/members` | write | — | http_status |
| `boards` | `board_member_list` | `GET /boards/{id}/members` | read | — | http_status |
| `boards` | `board_member_remove` | `DELETE /boards/{id}/members/{idMember}` | write | — | http_status |
| `boards` | `board_member_set` | `PUT /boards/{id}/members/{idMember}` | write | — | http_status |
| `boards` | `board_membership_list` | `GET /boards/{id}/memberships` | read | — | http_status |
| `boards` | `board_membership_update` | `PUT /boards/{id}/memberships/{idMembership}` | write | — | http_status |
| `boards` | `board_my_pref_email_list_update` | `PUT /boards/{id}/myPrefs/idEmailList` | write | — | http_status |
| `boards` | `board_my_pref_email_position_update` | `PUT /boards/{id}/myPrefs/emailPosition` | write | — | http_status |
| `boards` | `board_my_pref_show_sidebar_activity_update` | `PUT /boards/{id}/myPrefs/showSidebarActivity` | write | — | http_status |
| `boards` | `board_my_pref_show_sidebar_board_action_update` | `PUT /boards/{id}/myPrefs/showSidebarBoardActions` | write | — | http_status |
| `boards` | `board_my_pref_show_sidebar_member_update` | `PUT /boards/{id}/myPrefs/showSidebarMembers` | write | — | http_status |
| `boards` | `board_my_pref_show_sidebar_update` | `PUT /boards/{id}/myPrefs/showSidebar` | write | — | http_status |
| `boards` | `board_plugin_list` | `GET /boards/{id}/plugins` | read | — | http_status |
| `boards` | `board_star_list` | `GET /boards/{boardId}/boardStars` | read | — | http_status |
| `boards` | `board_tag_add` | `POST /boards/{id}/idTags` | write | — | http_status |
| `boards` | `board_update` | `PUT /boards/{id}` | write | — | http_status |
| `cards` | `card_action_list` | `GET /cards/{id}/actions` | read | — | http_status |
| `cards` | `card_attachment_create` | `POST /cards/{id}/attachments` | write | — | http_status |
| `cards` | `card_attachment_delete` | `DELETE /cards/{id}/attachments/{idAttachment}` | write | — | http_status |
| `cards` | `card_attachment_get` | `GET /cards/{id}/attachments/{idAttachment}` | read | — | http_status |
| `cards` | `card_attachment_list` | `GET /cards/{id}/attachments` | read | — | http_status |
| `cards` | `card_board_get` | `GET /cards/{id}/board` | read | — | http_status |
| `cards` | `card_check_item_delete` | `DELETE /cards/{id}/checkItem/{idCheckItem}` | write | — | http_status |
| `cards` | `card_check_item_get` | `GET /cards/{id}/checkItem/{idCheckItem}` | read | — | http_status |
| `cards` | `card_check_item_state_list` | `GET /cards/{id}/checkItemStates` | read | — | http_status |
| `cards` | `card_check_item_update` | `PUT /cards/{id}/checkItem/{idCheckItem}` | write | — | http_status |
| `cards` | `card_checklist_check_item_update` | `PUT /cards/{idCard}/checklist/{idChecklist}/checkItem/{idCheckItem}` | write | — | http_status |
| `cards` | `card_checklist_create` | `POST /cards/{id}/checklists` | write | — | http_status |
| `cards` | `card_checklist_delete` | `DELETE /cards/{id}/checklists/{idChecklist}` | write | — | http_status |
| `cards` | `card_checklist_list` | `GET /cards/{id}/checklists` | read | — | http_status |
| `cards` | `card_comment_create` | `POST /cards/{id}/actions/comments` | write | — | http_status |
| `cards` | `card_comment_delete` | `DELETE /cards/{id}/actions/{idAction}/comments` | write | — | http_status |
| `cards` | `card_comment_update` | `PUT /cards/{id}/actions/{idAction}/comments` | write | — | http_status |
| `cards` | `card_create` | `POST /cards` | write | — | http_status |
| `cards` | `card_custom_field_item_list` | `GET /cards/{id}/customFieldItems` | read | — | http_status |
| `cards` | `card_custom_field_value_update` | `PUT /cards/{idCard}/customField/{idCustomField}/item` | write | — | http_status |
| `cards` | `card_delete` | `DELETE /cards/{id}` | write | — | http_status |
| `cards` | `card_get` | `GET /cards/{id}` | read | — | http_status |
| `cards` | `card_label_add` | `POST /cards/{id}/idLabels` | write | — | http_status |
| `cards` | `card_label_create` | `POST /cards/{id}/labels` | write | — | http_status |
| `cards` | `card_label_remove` | `DELETE /cards/{id}/idLabels/{idLabel}` | write | — | http_status |
| `cards` | `card_list_get` | `GET /cards/{id}/list` | read | — | http_status |
| `cards` | `card_member_add` | `POST /cards/{id}/idMembers` | write | — | http_status |
| `cards` | `card_member_list` | `GET /cards/{id}/members` | read | — | http_status |
| `cards` | `card_member_remove` | `DELETE /cards/{id}/idMembers/{idMember}` | write | — | http_status |
| `cards` | `card_notifications_mark_read` | `POST /cards/{id}/markAssociatedNotificationsRead` | write | — | http_status |
| `cards` | `card_sticker_create` | `POST /cards/{id}/stickers` | write | — | http_status |
| `cards` | `card_sticker_delete` | `DELETE /cards/{id}/stickers/{idSticker}` | write | — | http_status |
| `cards` | `card_sticker_get` | `GET /cards/{id}/stickers/{idSticker}` | read | — | http_status |
| `cards` | `card_sticker_list` | `GET /cards/{id}/stickers` | read | — | http_status |
| `cards` | `card_sticker_update` | `PUT /cards/{id}/stickers/{idSticker}` | write | — | http_status |
| `cards` | `card_update` | `PUT /cards/{id}` | write | — | http_status |
| `cards` | `card_vote_create` | `POST /cards/{id}/membersVoted` | write | — | http_status |
| `cards` | `card_vote_delete` | `DELETE /cards/{id}/membersVoted/{idMember}` | write | — | http_status |
| `cards` | `card_vote_list` | `GET /cards/{id}/membersVoted` | read | — | http_status |
| `checklists` | `checklist_board_get` | `GET /checklists/{id}/board` | read | — | http_status |
| `checklists` | `checklist_card_list` | `GET /checklists/{id}/cards` | read | — | http_status |
| `checklists` | `checklist_check_item_create` | `POST /checklists/{id}/checkItems` | write | — | http_status |
| `checklists` | `checklist_check_item_delete` | `DELETE /checklists/{id}/checkItems/{idCheckItem}` | write | — | http_status |
| `checklists` | `checklist_check_item_get` | `GET /checklists/{id}/checkItems/{idCheckItem}` | read | — | http_status |
| `checklists` | `checklist_check_item_list` | `GET /checklists/{id}/checkItems` | read | — | http_status |
| `checklists` | `checklist_create` | `POST /checklists` | write | — | http_status |
| `checklists` | `checklist_delete` | `DELETE /checklists/{id}` | write | — | http_status |
| `checklists` | `checklist_get` | `GET /checklists/{id}` | read | — | http_status |
| `checklists` | `checklist_update` | `PUT /checklists/{id}` | write | — | http_status |
| `custom_fields` | `custom_field_create` | `POST /customFields` | write | — | http_status |
| `custom_fields` | `custom_field_delete` | `DELETE /customFields/{id}` | write | — | http_status |
| `custom_fields` | `custom_field_get` | `GET /customFields/{id}` | read | — | http_status |
| `custom_fields` | `custom_field_option_delete` | `DELETE /customFields/{id}/options/{idCustomFieldOption}` | write | — | http_status |
| `custom_fields` | `custom_field_option_get` | `GET /customFields/{id}/options/{idCustomFieldOption}` | read | — | http_status |
| `custom_fields` | `custom_field_option_list` | `GET /customFields/{id}/options` | read | — | http_status |
| `custom_fields` | `custom_field_update` | `PUT /customFields/{id}` | write | — | http_status |
| `enterprises` | `enterprise_admin_add` | `PUT /enterprises/{id}/admins/{idMember}` | write | — | http_status |
| `enterprises` | `enterprise_admin_list` | `GET /enterprises/{id}/admins` | read | — | http_status |
| `enterprises` | `enterprise_admin_remove` | `DELETE /enterprises/{id}/admins/{idMember}` | write | — | http_status |
| `enterprises` | `enterprise_audit_log_list` | `GET /enterprises/{id}/auditlog` | read | — | http_status |
| `enterprises` | `enterprise_claimable_organization_list` | `GET /enterprises/{id}/claimableOrganizations` | read | — | http_status |
| `enterprises` | `enterprise_get` | `GET /enterprises/{id}` | read | — | http_status |
| `enterprises` | `enterprise_member_deactivated_update` | `PUT /enterprises/{id}/members/{idMember}/deactivated` | write | — | http_status |
| `enterprises` | `enterprise_member_get` | `GET /enterprises/{id}/members/{idMember}` | read | — | http_status |
| `enterprises` | `enterprise_member_license_update` | `PUT /enterprises/{id}/members/{idMember}/licensed` | write | — | http_status |
| `enterprises` | `enterprise_member_list` | `GET /enterprises/{id}/members` | read | — | http_status |
| `enterprises` | `enterprise_member_search` | `GET /enterprises/{id}/members/query` | read | — | http_status |
| `enterprises` | `enterprise_organization_add` | `PUT /enterprises/{id}/organizations` | write | — | http_status |
| `enterprises` | `enterprise_organization_list` | `GET /enterprises/{id}/organizations` | read | — | http_status |
| `enterprises` | `enterprise_organization_remove` | `DELETE /enterprises/{id}/organizations/{idOrg}` | write | — | http_status |
| `enterprises` | `enterprise_pending_organization_list` | `GET /enterprises/{id}/pendingOrganizations` | read | — | http_status |
| `enterprises` | `enterprise_transferrable_organization_get` | `GET /enterprises/{id}/transferrable/organization/{idOrganization}` | read | — | http_status |
| `labels` | `label_create` | `POST /labels` | write | — | http_status |
| `labels` | `label_delete` | `DELETE /labels/{id}` | write | — | http_status |
| `labels` | `label_get` | `GET /labels/{id}` | read | — | http_status |
| `labels` | `label_update` | `PUT /labels/{id}` | write | — | http_status |
| `lists` | `list_action_list` | `GET /lists/{id}/actions` | read | — | http_status |
| `lists` | `list_archive_all_cards` | `POST /lists/{id}/archiveAllCards` | write | — | http_status |
| `lists` | `list_board_get` | `GET /lists/{id}/board` | read | — | http_status |
| `lists` | `list_card_list` | `GET /lists/{id}/cards` | read | — | http_status |
| `lists` | `list_create` | `POST /lists` | write | — | http_status |
| `lists` | `list_get` | `GET /lists/{id}` | read | — | http_status |
| `lists` | `list_move_all_cards` | `POST /lists/{id}/moveAllCards` | write | — | http_status |
| `lists` | `list_update` | `PUT /lists/{id}` | write | — | http_status |
| `members` | `member_action_list` | `GET /members/{id}/actions` | read | — | http_status |
| `members` | `member_board_background_delete` | `DELETE /members/{id}/boardBackgrounds/{idBackground}` | write | — | http_status |
| `members` | `member_board_background_get` | `GET /members/{id}/boardBackgrounds/{idBackground}` | read | — | http_status |
| `members` | `member_board_background_list` | `GET /members/{id}/boardBackgrounds` | read | — | http_status |
| `members` | `member_board_background_update` | `PUT /members/{id}/boardBackgrounds/{idBackground}` | write | — | http_status |
| `members` | `member_board_list` | `GET /members/{id}/boards` | read | — | http_status |
| `members` | `member_board_star_create` | `POST /members/{id}/boardStars` | write | — | http_status |
| `members` | `member_board_star_delete` | `DELETE /members/{id}/boardStars/{idStar}` | write | — | http_status |
| `members` | `member_board_star_get` | `GET /members/{id}/boardStars/{idStar}` | read | — | http_status |
| `members` | `member_board_star_list` | `GET /members/{id}/boardStars` | read | — | http_status |
| `members` | `member_board_star_update` | `PUT /members/{id}/boardStars/{idStar}` | write | — | http_status |
| `members` | `member_card_list` | `GET /members/{id}/cards` | read | — | http_status |
| `members` | `member_custom_board_background_delete` | `DELETE /members/{id}/customBoardBackgrounds/{idBackground}` | write | — | http_status |
| `members` | `member_custom_board_background_get` | `GET /members/{id}/customBoardBackgrounds/{idBackground}` | read | — | http_status |
| `members` | `member_custom_board_background_list` | `GET /members/{id}/customBoardBackgrounds` | read | — | http_status |
| `members` | `member_custom_board_background_update` | `PUT /members/{id}/customBoardBackgrounds/{idBackground}` | write | — | http_status |
| `members` | `member_custom_emoji_get` | `GET /members/{id}/customEmoji/{idEmoji}` | read | — | http_status |
| `members` | `member_custom_emoji_list` | `GET /members/{id}/customEmoji` | read | — | http_status |
| `members` | `member_custom_sticker_delete` | `DELETE /members/{id}/customStickers/{idSticker}` | write | — | http_status |
| `members` | `member_custom_sticker_get` | `GET /members/{id}/customStickers/{idSticker}` | read | — | http_status |
| `members` | `member_custom_sticker_list` | `GET /members/{id}/customStickers` | read | — | http_status |
| `members` | `member_get` | `GET /members/{id}` | read | — | http_status |
| `members` | `member_invited_board_list` | `GET /members/{id}/boardsInvited` | read | — | http_status |
| `members` | `member_invited_organization_list` | `GET /members/{id}/organizationsInvited` | read | — | http_status |
| `members` | `member_message_dismiss` | `POST /members/{id}/oneTimeMessagesDismissed` | write | — | http_status |
| `members` | `member_notification_channel_setting_get` | `GET /members/{id}/notificationChannelSettings/{channel}` | read | — | http_status |
| `members` | `member_notification_channel_setting_list` | `GET /members/{id}/notificationChannelSettings` | read | — | http_status |
| `members` | `member_notification_channel_setting_update` | `PUT /members/{id}/notificationChannelSettings` | write | — | http_status |
| `members` | `member_notification_list` | `GET /members/{id}/notifications` | read | page_number | http_status |
| `members` | `member_organization_list` | `GET /members/{id}/organizations` | read | — | http_status |
| `members` | `member_saved_search_create` | `POST /members/{id}/savedSearches` | write | — | http_status |
| `members` | `member_saved_search_delete` | `DELETE /members/{id}/savedSearches/{idSearch}` | write | — | http_status |
| `members` | `member_saved_search_get` | `GET /members/{id}/savedSearches/{idSearch}` | read | — | http_status |
| `members` | `member_saved_search_list` | `GET /members/{id}/savedSearches` | read | — | http_status |
| `members` | `member_saved_search_update` | `PUT /members/{id}/savedSearches/{idSearch}` | write | — | http_status |
| `members` | `member_update` | `PUT /members/{id}` | write | — | http_status |
| `notifications` | `notification_board_get` | `GET /notifications/{id}/board` | read | — | http_status |
| `notifications` | `notification_card_get` | `GET /notifications/{id}/card` | read | — | http_status |
| `notifications` | `notification_get` | `GET /notifications/{id}` | read | — | http_status |
| `notifications` | `notification_list_get` | `GET /notifications/{id}/list` | read | — | http_status |
| `notifications` | `notification_mark_all_read` | `POST /notifications/all/read` | write | — | http_status |
| `notifications` | `notification_member_creator_get` | `GET /notifications/{id}/memberCreator` | read | — | http_status |
| `notifications` | `notification_member_get` | `GET /notifications/{id}/member` | read | — | http_status |
| `notifications` | `notification_organization_get` | `GET /notifications/{id}/organization` | read | — | http_status |
| `notifications` | `notification_update` | `PUT /notifications/{id}` | write | — | http_status |
| `organizations` | `organization_action_list` | `GET /organizations/{id}/actions` | read | — | http_status |
| `organizations` | `organization_associated_domain_delete` | `DELETE /organizations/{id}/prefs/associatedDomain` | write | — | http_status |
| `organizations` | `organization_board_list` | `GET /organizations/{id}/boards` | read | — | http_status |
| `organizations` | `organization_create` | `POST /organizations` | write | — | http_status |
| `organizations` | `organization_delete` | `DELETE /organizations/{id}` | write | — | http_status |
| `organizations` | `organization_get` | `GET /organizations/{id}` | read | — | http_status |
| `organizations` | `organization_invite_restriction_delete` | `DELETE /organizations/{id}/prefs/orgInviteRestrict` | write | — | http_status |
| `organizations` | `organization_logo_delete` | `DELETE /organizations/{id}/logo` | write | — | http_status |
| `organizations` | `organization_member_deactivated_update` | `PUT /organizations/{id}/members/{idMember}/deactivated` | write | — | http_status |
| `organizations` | `organization_member_invite` | `PUT /organizations/{id}/members` | write | — | http_status |
| `organizations` | `organization_member_list` | `GET /organizations/{id}/members` | read | — | http_status |
| `organizations` | `organization_member_remove` | `DELETE /organizations/{id}/members/{idMember}` | write | — | http_status |
| `organizations` | `organization_member_remove_everywhere` | `DELETE /organizations/{id}/members/{idMember}/all` | write | — | http_status |
| `organizations` | `organization_member_set` | `PUT /organizations/{id}/members/{idMember}` | write | — | http_status |
| `organizations` | `organization_membership_get` | `GET /organizations/{id}/memberships/{idMembership}` | read | — | http_status |
| `organizations` | `organization_membership_list` | `GET /organizations/{id}/memberships` | read | — | http_status |
| `organizations` | `organization_new_billable_guest_get` | `GET /organizations/{id}/newBillableGuests/{idBoard}` | read | — | http_status |
| `organizations` | `organization_tag_delete` | `DELETE /organizations/{id}/tags/{idTag}` | write | — | http_status |
| `organizations` | `organization_tag_list` | `GET /organizations/{id}/tags` | read | — | http_status |
| `organizations` | `organization_update` | `PUT /organizations/{id}` | write | — | http_status |
| `plugins` | `plugin_get` | `GET /plugins/{id}/` | read | — | http_status |
| `plugins` | `plugin_listing_create` | `POST /plugins/{idPlugin}/listings` | write | — | http_status |
| `plugins` | `plugin_listing_update` | `PUT /plugins/{idPlugin}/listings/{idListing}` | write | — | http_status |
| `plugins` | `plugin_member_privacy_list` | `GET /plugins/{id}/compliance/memberPrivacy` | read | — | http_status |
| `search` | `emoji_list` | `GET /emoji` | read | — | http_status |
| `search` | `member_search` | `GET /search/members/` | read | — | http_status |
| `search` | `search` | `GET /search` | read | — | http_status |
| `webhooks` | `webhook_delete` | `DELETE /webhooks/{id}` | write | — | http_status |
| `webhooks` | `webhook_get` | `GET /webhooks/{id}` | read | — | http_status |

Écrites à la main et gardées : `member_whoami`.

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `DELETE /boards/{id}/boardPlugins/{idPlugin}` | dépréciée ou remplacée (Power-Ups activés : board_plugin_list) | réglages |
| `DELETE /boards/{id}/exports/{idExport}` | export entier : ses réponses portent l'adresse de téléchargement de l'archive | réglages |
| `DELETE /tokens/{token}/` | porte un jeton d'accès dans l'adresse | réglages |
| `DELETE /tokens/{token}/webhooks/{idWebhook}` | porte un jeton d'accès dans l'adresse | réglages |
| `GET /actions/{id}/{field}` | lecture d'un seul champ : la lecture de l'objet le rend (fields) | réglages |
| `GET /applications/{key}/compliance` | porte la clé de l'application dans l'adresse et demande le secret de l'application | réglages |
| `GET /batch` | résultat rendu requête par requête dans un 200 : un refus passerait pour un succès | réglages |
| `GET /boards/{id}/boardPlugins` | dépréciée ou remplacée (Power-Ups activés : board_plugin_list) | réglages |
| `GET /boards/{id}/exports/mostRecent` | export entier : ses réponses portent l'adresse de téléchargement de l'archive | réglages |
| `GET /boards/{id}/exports/{idExport}` | export entier : ses réponses portent l'adresse de téléchargement de l'archive | réglages |
| `GET /boards/{id}/exports/{idExport}/download` | export entier : ses réponses portent l'adresse de téléchargement de l'archive | réglages |
| `GET /boards/{id}/{field}` | lecture d'un seul champ : la lecture de l'objet le rend (fields) | réglages |
| `GET /cards/{id}/pluginData` | données privées des Power-Ups : elles peuvent porter leurs jetons (celles de la description en portent un) | réglages |
| `GET /cards/{id}/{field}` | lecture d'un seul champ : la lecture de l'objet le rend (fields) | réglages |
| `GET /checklists/{id}/{field}` | lecture d'un seul champ : la lecture de l'objet le rend (fields) | réglages |
| `GET /enterprises/{id}/organizations/bulk/{idOrganizations}` | rattache des espaces de travail à l'entreprise : une écriture décrite comme une lecture | réglages |
| `GET /enterprises/{id}/signupUrl` | rend une adresse d'inscription qui authentifie la personne | réglages |
| `GET /enterprises/{id}/transferrable/bulk/{idOrganizations}` | liste d'espaces de travail dans le chemin : ils se contrôlent un par un (enterprise_transferrable_organization_get) | réglages |
| `GET /members/{id}/tokens` | lit les jetons d'accès de la personne | réglages |
| `GET /members/{id}/{field}` | lecture d'un seul champ : la lecture de l'objet le rend (fields) | réglages |
| `GET /notifications/{id}/{field}` | lecture d'un seul champ : la lecture de l'objet le rend (fields) | réglages |
| `GET /organizations/{id}/exports` | export entier : ses réponses portent l'adresse de téléchargement de l'archive | réglages |
| `GET /organizations/{id}/pluginData` | données privées des Power-Ups : elles peuvent porter leurs jetons (celles de la description en portent un) | réglages |
| `GET /organizations/{id}/{field}` | lecture d'un seul champ : la lecture de l'objet le rend (fields) | réglages |
| `GET /tokens/{token}` | porte un jeton d'accès dans l'adresse | réglages |
| `GET /tokens/{token}/member` | porte un jeton d'accès dans l'adresse | réglages |
| `GET /tokens/{token}/webhooks` | porte un jeton d'accès dans l'adresse | réglages |
| `GET /tokens/{token}/webhooks/{idWebhook}` | porte un jeton d'accès dans l'adresse | réglages |
| `GET /webhooks/{id}/{field}` | lecture d'un seul champ : la lecture de l'objet le rend (fields) | réglages |
| `POST /boards/{id}/boardPlugins` | dépréciée ou remplacée (Power-Ups activés : board_plugin_list) | réglages |
| `POST /boards/{id}/calendarKey/generate` | rend une nouvelle clé du calendrier : tout son objet est un secret | réglages |
| `POST /boards/{id}/emailKey/generate` | rend une nouvelle clé de courriel : tout son objet est un secret | réglages |
| `POST /boards/{id}/exports` | export entier : ses réponses portent l'adresse de téléchargement de l'archive | réglages |
| `POST /customFields/{id}/options` | aucune entrée décrite | réglages |
| `POST /enterprises/{id}/tokens` | crée un jeton d'accès | réglages |
| `POST /members/{id}/avatar` | envoi de fichier (multipart) | réglages |
| `POST /members/{id}/boardBackgrounds` | envoi de fichier (multipart) | réglages |
| `POST /members/{id}/customBoardBackgrounds` | envoi de fichier (multipart) | réglages |
| `POST /members/{id}/customEmoji` | envoi de fichier (multipart) | réglages |
| `POST /members/{id}/customStickers` | envoi de fichier (multipart) | réglages |
| `POST /organizations/{id}/exports` | export entier : ses réponses portent l'adresse de téléchargement de l'archive | réglages |
| `POST /organizations/{id}/logo` | envoi de fichier (multipart) | réglages |
| `POST /organizations/{id}/tags` | aucune entrée décrite | réglages |
| `POST /tokens/{token}/webhooks` | porte un jeton d'accès dans l'adresse | réglages |
| `POST /webhooks/` | reçoit l'adresse de rappel : le webhook se crée par l'API de Trello, hors de Lyxal | réglages |
| `PUT /actions/{id}/text` | un seul champ : la modification de l'objet l'écrit (action_update) | réglages |
| `PUT /cards/{idCard}/customFields` | paramètre de chemin non déclaré par la description ; valeurs écrites une à une (card_custom_field_value_update) | réglages |
| `PUT /checklists/{id}/{field}` | un seul champ : la modification de l'objet l'écrit (checklist_update) | réglages |
| `PUT /enterprises/${id}/enterpriseJoinRequest/bulk` | chemin mal formé dans la description (${id}) | réglages |
| `PUT /labels/{id}/{field}` | un seul champ : la modification de l'objet l'écrit (label_update) | réglages |
| `PUT /lists/{id}/closed` | un seul champ : la modification de l'objet l'écrit (list_update) | réglages |
| `PUT /lists/{id}/idBoard` | un seul champ : la modification de l'objet l'écrit (list_update) | réglages |
| `PUT /lists/{id}/{field}` | un seul champ : la modification de l'objet l'écrit (list_update) | réglages |
| `PUT /members/{id}/notificationChannelSettings/{channel}` | un seul champ : la modification de l'objet l'écrit (member_notification_channel_setting_update) | réglages |
| `PUT /members/{id}/notificationChannelSettings/{channel}/{blockedKeys}` | liste de clés dans le chemin : le même réglage s'écrit par son corps (member_notification_channel_setting_update) | réglages |
| `PUT /notifications/{id}/unread` | un seul champ : la modification de l'objet l'écrit (notification_update) | réglages |
| `PUT /plugins/{id}/` | aucune entrée décrite | réglages |
| `PUT /tokens/{token}/webhooks/{idWebhook}` | porte un jeton d'accès dans l'adresse | réglages |
| `PUT /webhooks/{id}` | reçoit l'adresse de rappel | réglages |

## Écarts depuis la génération précédente

Première génération (version `0.1.0`, spécification `0.0.1`).

## Points à relire

- [x] `auth` : moyens composite_key : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai member_whoami ; « qui suis-je » member_whoami
- [x] `cases` : action_reaction_create : entrées du cas fixées par les réglages (native, short_name) ; board_member_invite : entrées du cas fixées par les réglages (full_name) ; card_custom_field_value_update : entrées du cas fixées par les réglages (body) ; custom_field_update : entrées du cas fixées par les réglages (name, pos) ; plugin_listing_create : entrées du cas fixées par les réglages (locale, name) ; plugin_listing_update : entrées du cas fixées par les réglages (locale, name) ; textes d'exemple remplacés par des textes fictifs ([cases.replace]) : 17
- [x] `i18n` : clés lyxal_i18n connect.trello.name, connect.trello.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : action_board_get.fields : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; action_board_get.id : motif remplacé par les réglages ([inputs.patterns]) ; action_card_get.fields : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; action_card_get.id : motif remplacé par les réglages ([inputs.patterns]) ; action_delete.id : motif remplacé par les réglages ([inputs.patterns]) ; action_get.id : motif remplacé par les réglages ([inputs.patterns]) ; action_list_get.fields : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; action_list_get.id : motif remplacé par les réglages ([inputs.patterns]) ; action_member_creator_get.fields : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; action_member_creator_get.id : motif remplacé par les réglages ([inputs.patterns]) ; action_member_get.fields : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; action_member_get.id : motif remplacé par les réglages ([inputs.patterns]) ; action_organization_get.fields : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; action_organization_get.id : motif remplacé par les réglages ([inputs.patterns]) ; action_reaction_delete.id : motif remplacé par les réglages ([inputs.patterns]) ; action_reaction_get.id : motif remplacé par les réglages ([inputs.patterns]) ; action_update.id : motif remplacé par les réglages ([inputs.patterns]) ; board_action_list : paramètre objet fields (deepObject) non repris ; board_card_filter_list.filter : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; board_card_filter_list.id : motif remplacé par les réglages ([inputs.patterns]) ; board_card_list.id : motif remplacé par les réglages ([inputs.patterns]) ; board_checklist_list.id : motif remplacé par les réglages ([inputs.patterns]) ; board_create.keep_from_source : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; board_create.prefs_background : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; board_custom_field_list.id : motif remplacé par les réglages ([inputs.patterns]) ; board_delete.id : motif remplacé par les réglages ([inputs.patterns]) ; board_get.id : motif remplacé par les réglages ([inputs.patterns]) ; board_label_create.id : motif remplacé par les réglages ([inputs.patterns]) ; board_label_list : paramètre objet fields (deepObject) non repris ; board_label_list.id : motif remplacé par les réglages ([inputs.patterns]) ; board_list_create.id : motif remplacé par les réglages ([inputs.patterns]) ; board_list_filter_list.filter : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; board_list_filter_list.id : motif remplacé par les réglages ([inputs.patterns]) ; board_list_list.filter : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; board_list_list.id : motif remplacé par les réglages ([inputs.patterns]) ; board_mark_as_viewed.id : motif remplacé par les réglages ([inputs.patterns]) ; board_member_invite.id : motif remplacé par les réglages ([inputs.patterns]) ; board_member_list.id : motif remplacé par les réglages ([inputs.patterns]) ; board_member_remove.id : motif remplacé par les réglages ([inputs.patterns]) ; board_member_remove.idMember : motif remplacé par les réglages ([inputs.patterns]) ; board_member_set.id : motif remplacé par les réglages ([inputs.patterns]) ; board_member_set.idMember : motif remplacé par les réglages ([inputs.patterns]) ; board_membership_list.filter : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; board_membership_list.id : motif remplacé par les réglages ([inputs.patterns]) ; board_membership_list.member_fields : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; board_membership_update.id : motif remplacé par les réglages ([inputs.patterns]) ; board_membership_update.member_fields : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; board_my_pref_email_list_update.id : motif remplacé par les réglages ([inputs.patterns]) ; board_my_pref_email_position_update.id : motif remplacé par les réglages ([inputs.patterns]) ; board_my_pref_show_sidebar_activity_update.id : motif remplacé par les réglages ([inputs.patterns]) ; board_my_pref_show_sidebar_board_action_update.id : motif remplacé par les réglages ([inputs.patterns]) ; board_my_pref_show_sidebar_member_update.id : motif remplacé par les réglages ([inputs.patterns]) ; board_my_pref_show_sidebar_update.id : motif remplacé par les réglages ([inputs.patterns]) ; board_plugin_list.filter : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; board_plugin_list.id : motif remplacé par les réglages ([inputs.patterns]) ; board_tag_add.id : motif remplacé par les réglages ([inputs.patterns]) ; board_update.id : motif remplacé par les réglages ([inputs.patterns]) ; card_action_list.id : motif remplacé par les réglages ([inputs.patterns]) ; card_attachment_create.id : motif remplacé par les réglages ([inputs.patterns]) ; card_attachment_delete.id : motif remplacé par les réglages ([inputs.patterns]) ; card_attachment_get.fields[] : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; card_attachment_get.id : motif remplacé par les réglages ([inputs.patterns]) ; card_attachment_list.id : motif remplacé par les réglages ([inputs.patterns]) ; card_board_get.id : motif remplacé par les réglages ([inputs.patterns]) ; card_check_item_delete.id : motif remplacé par les réglages ([inputs.patterns]) ; card_check_item_get.id : motif remplacé par les réglages ([inputs.patterns]) ; card_check_item_state_list.id : motif remplacé par les réglages ([inputs.patterns]) ; card_check_item_update.due : format date écarté (réglages [inputs] plain) ; card_check_item_update.id : motif remplacé par les réglages ([inputs.patterns]) ; card_check_item_update.idMember : motif remplacé par les réglages ([inputs.patterns]) ; card_check_item_update.pos : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; card_checklist_check_item_update.pos : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; card_checklist_create.id : motif remplacé par les réglages ([inputs.patterns]) ; card_checklist_delete.id : motif remplacé par les réglages ([inputs.patterns]) ; card_checklist_list.check_item_fields : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; card_checklist_list.fields : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; card_checklist_list.filter : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; card_checklist_list.id : motif remplacé par les réglages ([inputs.patterns]) ; card_comment_create.id : motif remplacé par les réglages ([inputs.patterns]) ; card_comment_delete.id : motif remplacé par les réglages ([inputs.patterns]) ; card_comment_update.id : motif remplacé par les réglages ([inputs.patterns]) ; card_create.due : format date écarté (réglages [inputs] plain) ; card_create.keep_from_source : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; card_create.pos : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; card_create.start : format date écarté (réglages [inputs] plain) ; card_custom_field_item_list.id : motif remplacé par les réglages ([inputs.patterns]) ; card_delete.id : motif remplacé par les réglages ([inputs.patterns]) ; card_get.attachments : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; card_get.id : motif remplacé par les réglages ([inputs.patterns]) ; card_label_add.id : motif remplacé par les réglages ([inputs.patterns]) ; card_label_create.id : motif remplacé par les réglages ([inputs.patterns]) ; card_label_remove.id : motif remplacé par les réglages ([inputs.patterns]) ; card_list_get.id : motif remplacé par les réglages ([inputs.patterns]) ; card_member_add.id : motif remplacé par les réglages ([inputs.patterns]) ; card_member_list.id : motif remplacé par les réglages ([inputs.patterns]) ; card_member_remove.id : motif remplacé par les réglages ([inputs.patterns]) ; card_member_remove.idMember : motif remplacé par les réglages ([inputs.patterns]) ; card_notifications_mark_read.id : motif remplacé par les réglages ([inputs.patterns]) ; card_sticker_create.id : motif remplacé par les réglages ([inputs.patterns]) ; card_sticker_delete.id : motif remplacé par les réglages ([inputs.patterns]) ; card_sticker_get.id : motif remplacé par les réglages ([inputs.patterns]) ; card_sticker_list.id : motif remplacé par les réglages ([inputs.patterns]) ; card_sticker_update.id : motif remplacé par les réglages ([inputs.patterns]) ; card_update : paramètre objet cover (deepObject) non repris ; card_update.due : format date écarté (réglages [inputs] plain) ; card_update.id : motif remplacé par les réglages ([inputs.patterns]) ; card_update.pos : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; card_update.start : format date écarté (réglages [inputs] plain) ; card_vote_create.id : motif remplacé par les réglages ([inputs.patterns]) ; card_vote_delete.id : motif remplacé par les réglages ([inputs.patterns]) ; card_vote_delete.idMember : motif remplacé par les réglages ([inputs.patterns]) ; card_vote_list.id : motif remplacé par les réglages ([inputs.patterns]) ; checklist_board_get.fields : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; checklist_board_get.id : motif remplacé par les réglages ([inputs.patterns]) ; checklist_card_list.id : motif remplacé par les réglages ([inputs.patterns]) ; checklist_check_item_create.due : format date écarté (réglages [inputs] plain) ; checklist_check_item_create.id : motif remplacé par les réglages ([inputs.patterns]) ; checklist_check_item_create.idMember : motif remplacé par les réglages ([inputs.patterns]) ; checklist_check_item_create.pos : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; checklist_check_item_delete.id : motif remplacé par les réglages ([inputs.patterns]) ; checklist_check_item_get.fields : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; checklist_check_item_get.id : motif remplacé par les réglages ([inputs.patterns]) ; checklist_check_item_list.fields : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; checklist_check_item_list.filter : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; checklist_check_item_list.id : motif remplacé par les réglages ([inputs.patterns]) ; checklist_create.pos : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; checklist_delete.id : motif remplacé par les réglages ([inputs.patterns]) ; checklist_get.check_item_fields : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; checklist_get.id : motif remplacé par les réglages ([inputs.patterns]) ; checklist_update.id : motif remplacé par les réglages ([inputs.patterns]) ; checklist_update.pos : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; custom_field_create.pos : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; custom_field_delete.id : motif remplacé par les réglages ([inputs.patterns]) ; custom_field_get.id : motif remplacé par les réglages ([inputs.patterns]) ; custom_field_option_delete.id : motif remplacé par les réglages ([inputs.patterns]) ; custom_field_option_get.id : motif remplacé par les réglages ([inputs.patterns]) ; custom_field_option_list.id : motif remplacé par les réglages ([inputs.patterns]) ; custom_field_update.id : motif remplacé par les réglages ([inputs.patterns]) ; custom_field_update.pos : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; enterprise_admin_add.id : motif remplacé par les réglages ([inputs.patterns]) ; enterprise_admin_add.idMember : motif remplacé par les réglages ([inputs.patterns]) ; enterprise_admin_list.id : motif remplacé par les réglages ([inputs.patterns]) ; enterprise_admin_remove.id : motif remplacé par les réglages ([inputs.patterns]) ; enterprise_admin_remove.idMember : motif remplacé par les réglages ([inputs.patterns]) ; enterprise_audit_log_list.id : motif remplacé par les réglages ([inputs.patterns]) ; enterprise_claimable_organization_list.id : motif remplacé par les réglages ([inputs.patterns]) ; enterprise_get.id : motif remplacé par les réglages ([inputs.patterns]) ; enterprise_member_deactivated_update.board_fields : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; enterprise_member_deactivated_update.fields : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; enterprise_member_deactivated_update.id : motif remplacé par les réglages ([inputs.patterns]) ; enterprise_member_deactivated_update.idMember : motif remplacé par les réglages ([inputs.patterns]) ; enterprise_member_deactivated_update.organization_fields : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; enterprise_member_get.id : motif remplacé par les réglages ([inputs.patterns]) ; enterprise_member_get.idMember : motif remplacé par les réglages ([inputs.patterns]) ; enterprise_member_license_update.id : motif remplacé par les réglages ([inputs.patterns]) ; enterprise_member_license_update.idMember : motif remplacé par les réglages ([inputs.patterns]) ; enterprise_member_list.id : motif remplacé par les réglages ([inputs.patterns]) ; enterprise_member_search.id : motif remplacé par les réglages ([inputs.patterns]) ; enterprise_organization_add.id : motif remplacé par les réglages ([inputs.patterns]) ; enterprise_organization_list.fields : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; enterprise_organization_list.id : motif remplacé par les réglages ([inputs.patterns]) ; enterprise_organization_remove.id : motif remplacé par les réglages ([inputs.patterns]) ; enterprise_pending_organization_list.id : motif remplacé par les réglages ([inputs.patterns]) ; enterprise_transferrable_organization_get.id : motif remplacé par les réglages ([inputs.patterns]) ; label_delete.id : motif remplacé par les réglages ([inputs.patterns]) ; label_get.id : motif remplacé par les réglages ([inputs.patterns]) ; label_update.id : motif remplacé par les réglages ([inputs.patterns]) ; list_action_list.id : motif remplacé par les réglages ([inputs.patterns]) ; list_archive_all_cards.id : motif remplacé par les réglages ([inputs.patterns]) ; list_board_get.id : motif remplacé par les réglages ([inputs.patterns]) ; list_card_list.id : motif remplacé par les réglages ([inputs.patterns]) ; list_create.pos : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; list_get.id : motif remplacé par les réglages ([inputs.patterns]) ; list_move_all_cards.id : motif remplacé par les réglages ([inputs.patterns]) ; list_update.id : motif remplacé par les réglages ([inputs.patterns]) ; list_update.pos : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; member_action_list.id : motif remplacé par les réglages ([inputs.patterns]) ; member_board_background_delete.id : motif remplacé par les réglages ([inputs.patterns]) ; member_board_background_get.fields : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; member_board_background_get.id : motif remplacé par les réglages ([inputs.patterns]) ; member_board_background_list.filter : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; member_board_background_list.id : motif remplacé par les réglages ([inputs.patterns]) ; member_board_background_update.id : motif remplacé par les réglages ([inputs.patterns]) ; member_board_list.fields : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; member_board_list.filter : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; member_board_list.id : motif remplacé par les réglages ([inputs.patterns]) ; member_board_list.organization_fields : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; member_board_star_create.id : motif remplacé par les réglages ([inputs.patterns]) ; member_board_star_create.pos : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; member_board_star_delete.id : motif remplacé par les réglages ([inputs.patterns]) ; member_board_star_get.id : motif remplacé par les réglages ([inputs.patterns]) ; member_board_star_list.id : motif remplacé par les réglages ([inputs.patterns]) ; member_board_star_update.id : motif remplacé par les réglages ([inputs.patterns]) ; member_board_star_update.pos : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; member_card_list.filter : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; member_card_list.id : motif remplacé par les réglages ([inputs.patterns]) ; member_custom_board_background_delete.id : motif remplacé par les réglages ([inputs.patterns]) ; member_custom_board_background_get.id : motif remplacé par les réglages ([inputs.patterns]) ; member_custom_board_background_list.id : motif remplacé par les réglages ([inputs.patterns]) ; member_custom_board_background_update.id : motif remplacé par les réglages ([inputs.patterns]) ; member_custom_emoji_get.fields : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; member_custom_emoji_get.id : motif remplacé par les réglages ([inputs.patterns]) ; member_custom_emoji_list.id : motif remplacé par les réglages ([inputs.patterns]) ; member_custom_sticker_delete.id : motif remplacé par les réglages ([inputs.patterns]) ; member_custom_sticker_get.fields : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; member_custom_sticker_get.id : motif remplacé par les réglages ([inputs.patterns]) ; member_custom_sticker_list.id : motif remplacé par les réglages ([inputs.patterns]) ; member_get.boards_invited : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; member_get.boards_invited_fields : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; member_get.fields : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; member_get.id : motif remplacé par les réglages ([inputs.patterns]) ; member_get.organization_fields : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; member_get.organizations_invited_fields : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; member_invited_board_list.fields : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; member_invited_board_list.id : motif remplacé par les réglages ([inputs.patterns]) ; member_invited_organization_list.fields : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; member_invited_organization_list.id : motif remplacé par les réglages ([inputs.patterns]) ; member_message_dismiss.id : motif remplacé par les réglages ([inputs.patterns]) ; member_notification_channel_setting_get.id : motif remplacé par les réglages ([inputs.patterns]) ; member_notification_channel_setting_list.id : motif remplacé par les réglages ([inputs.patterns]) ; member_notification_channel_setting_update.blocked_keys : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; member_notification_channel_setting_update.id : motif remplacé par les réglages ([inputs.patterns]) ; member_notification_list.id : motif remplacé par les réglages ([inputs.patterns]) ; member_organization_list.fields : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; member_organization_list.filter : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; member_organization_list.id : motif remplacé par les réglages ([inputs.patterns]) ; member_saved_search_create.id : motif remplacé par les réglages ([inputs.patterns]) ; member_saved_search_create.pos : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; member_saved_search_delete.id : motif remplacé par les réglages ([inputs.patterns]) ; member_saved_search_get.id : motif remplacé par les réglages ([inputs.patterns]) ; member_saved_search_list.id : motif remplacé par les réglages ([inputs.patterns]) ; member_saved_search_update.id : motif remplacé par les réglages ([inputs.patterns]) ; member_update.id : motif remplacé par les réglages ([inputs.patterns]) ; notification_board_get.fields : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; notification_board_get.id : motif remplacé par les réglages ([inputs.patterns]) ; notification_card_get.fields : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; notification_card_get.id : motif remplacé par les réglages ([inputs.patterns]) ; notification_get.board_fields : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; notification_get.card_fields : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; notification_get.fields : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; notification_get.id : motif remplacé par les réglages ([inputs.patterns]) ; notification_get.member_creator_fields : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; notification_get.member_fields : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; notification_get.organization_fields : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; notification_list_get.fields : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; notification_list_get.id : motif remplacé par les réglages ([inputs.patterns]) ; notification_member_creator_get.fields : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; notification_member_creator_get.id : motif remplacé par les réglages ([inputs.patterns]) ; notification_member_get.fields : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; notification_member_get.id : motif remplacé par les réglages ([inputs.patterns]) ; notification_organization_get.fields : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; notification_organization_get.id : motif remplacé par les réglages ([inputs.patterns]) ; notification_update.id : motif remplacé par les réglages ([inputs.patterns]) ; organization_action_list.id : motif remplacé par les réglages ([inputs.patterns]) ; organization_associated_domain_delete.id : motif remplacé par les réglages ([inputs.patterns]) ; organization_board_list.fields : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; organization_board_list.filter : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; organization_board_list.id : motif remplacé par les réglages ([inputs.patterns]) ; organization_delete.id : motif remplacé par les réglages ([inputs.patterns]) ; organization_get.id : motif remplacé par les réglages ([inputs.patterns]) ; organization_invite_restriction_delete.id : motif remplacé par les réglages ([inputs.patterns]) ; organization_logo_delete.id : motif remplacé par les réglages ([inputs.patterns]) ; organization_member_deactivated_update.id : motif remplacé par les réglages ([inputs.patterns]) ; organization_member_deactivated_update.idMember : motif remplacé par les réglages ([inputs.patterns]) ; organization_member_invite.id : motif remplacé par les réglages ([inputs.patterns]) ; organization_member_list.id : motif remplacé par les réglages ([inputs.patterns]) ; organization_member_remove.id : motif remplacé par les réglages ([inputs.patterns]) ; organization_member_remove.idMember : motif remplacé par les réglages ([inputs.patterns]) ; organization_member_remove_everywhere.id : motif remplacé par les réglages ([inputs.patterns]) ; organization_member_remove_everywhere.idMember : motif remplacé par les réglages ([inputs.patterns]) ; organization_member_set.id : motif remplacé par les réglages ([inputs.patterns]) ; organization_member_set.idMember : motif remplacé par les réglages ([inputs.patterns]) ; organization_membership_get.id : motif remplacé par les réglages ([inputs.patterns]) ; organization_membership_list.filter : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; organization_membership_list.id : motif remplacé par les réglages ([inputs.patterns]) ; organization_new_billable_guest_get.id : motif remplacé par les réglages ([inputs.patterns]) ; organization_tag_delete.id : motif remplacé par les réglages ([inputs.patterns]) ; organization_tag_list.id : motif remplacé par les réglages ([inputs.patterns]) ; organization_update.id : motif remplacé par les réglages ([inputs.patterns]) ; paramètre card_pluginData non repris (réglages [inputs] query_omitted) ; paramètre file non repris (réglages [inputs] query_omitted) ; paramètre fileSource non repris (réglages [inputs] query_omitted) ; paramètre organization_pluginData non repris (réglages [inputs] query_omitted) ; paramètre pluginData non repris (réglages [inputs] query_omitted) ; paramètre tokens non repris (réglages [inputs] query_omitted) ; plugin_get.id : motif remplacé par les réglages ([inputs.patterns]) ; plugin_member_privacy_list.id : motif remplacé par les réglages ([inputs.patterns]) ; search.id_boards : liste de valeurs déclarée non reprise (réglages [inputs] open_values), type seul contrôlé ; search.id_boards : oneOf : première forme retenue ; webhook_delete.id : motif remplacé par les réglages ([inputs.patterns]) ; webhook_get.id : motif remplacé par les réglages ([inputs.patterns])
- [x] `license` : licence de la spécification : aucune licence de la description : non recopiée, adresse et empreinte notées
- [x] `output` : enterprise_claimable_organization_list : réponse entière (claimableCount à côté de organizations)
- [x] `pagination` : emoji_list : liste sans pagination reconnue (none)
- [x] `rate_limit` : débit déclaré : {"level": "connection", "per_second": 10} (documentation du service) et limites des réponses (4 Mio)
- [x] `secrets` : champs secrets retirés des réponses (output.redact) : /**/calendarKey (9), /**/emailKey (9), /**/fullEmail (9), /*/cards/*/email (1), /*/email (6), /card/email (1), /cards/*/email (4), /email (5), callbackURL (1)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : action_delete, action_reaction_delete, board_delete, board_member_invite, board_member_remove, board_member_set, board_membership_update, card_attachment_delete, card_check_item_delete, card_checklist_delete, card_comment_delete, card_delete, card_label_remove, card_member_remove, card_sticker_delete, card_vote_delete, checklist_check_item_delete, checklist_delete, custom_field_delete, custom_field_option_delete, enterprise_admin_add, enterprise_admin_remove, enterprise_member_deactivated_update, enterprise_member_license_update, enterprise_organization_add, enterprise_organization_remove, label_delete, list_archive_all_cards, list_move_all_cards, member_board_background_delete, member_board_star_delete, member_custom_board_background_delete, member_custom_sticker_delete, member_saved_search_delete, organization_associated_domain_delete, organization_delete, organization_invite_restriction_delete, organization_logo_delete, organization_member_deactivated_update, organization_member_invite, organization_member_remove, organization_member_remove_everywhere, organization_member_set, organization_tag_delete, webhook_delete
