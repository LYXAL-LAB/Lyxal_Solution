# Couverture du connecteur `linear`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : Linear API, version `2026-12-24` (GraphQL (schéma SDL))
* Empreinte de la spécification : `sha256:c9392e267aef8f743afbbcf6113001612f877e436b7917149c9381c61cba481c`
* Source : https://github.com/linear/linear/blob/aacef3137086c3c57fd854227919e997e58f62dc/packages/sdk/src/schema.graphql (lu le 2026-12-24)
* Licence de la spécification : MIT (texte recopié : specs/linear/LICENSE)
* Version du connecteur : `0.1.0`
* Opérations : 198 générées, 395 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `comments` | `attachment_create` | `mutation attachmentCreate` | write | — | success_code |
| `comments` | `attachment_delete` | `mutation attachmentDelete` | write | — | success_code |
| `comments` | `attachment_get` | `query attachment` | read | — | graphql_errors |
| `comments` | `attachment_link_discord` | `mutation attachmentLinkDiscord` | write | — | success_code |
| `comments` | `attachment_link_front` | `mutation attachmentLinkFront` | write | — | success_code |
| `comments` | `attachment_link_github_issue` | `mutation attachmentLinkGitHubIssue` | write | — | success_code |
| `comments` | `attachment_link_github_pull` | `mutation attachmentLinkGitHubPR` | write | — | success_code |
| `comments` | `attachment_link_gitlab_merge` | `mutation attachmentLinkGitLabMR` | write | — | success_code |
| `comments` | `attachment_link_intercom` | `mutation attachmentLinkIntercom` | write | — | success_code |
| `comments` | `attachment_link_jira_issue` | `mutation attachmentLinkJiraIssue` | write | — | success_code |
| `comments` | `attachment_link_salesforce` | `mutation attachmentLinkSalesforce` | write | — | success_code |
| `comments` | `attachment_link_slack` | `mutation attachmentLinkSlack` | write | — | success_code |
| `comments` | `attachment_link_url` | `mutation attachmentLinkURL` | write | — | success_code |
| `comments` | `attachment_link_zendesk` | `mutation attachmentLinkZendesk` | write | — | success_code |
| `comments` | `attachment_list` | `query attachments` | read | graphql_cursor | graphql_errors |
| `comments` | `attachment_update` | `mutation attachmentUpdate` | write | — | success_code |
| `comments` | `attachment_url_list` | `query attachmentsForURL` | read | graphql_cursor | graphql_errors |
| `comments` | `comment_create` | `mutation commentCreate` | write | — | success_code |
| `comments` | `comment_delete` | `mutation commentDelete` | write | — | success_code |
| `comments` | `comment_get` | `query comment` | read | — | graphql_errors |
| `comments` | `comment_list` | `query comments` | read | graphql_cursor | graphql_errors |
| `comments` | `comment_resolve` | `mutation commentResolve` | write | — | success_code |
| `comments` | `comment_unresolve` | `mutation commentUnresolve` | write | — | success_code |
| `comments` | `comment_update` | `mutation commentUpdate` | write | — | success_code |
| `comments` | `emoji_get` | `query emoji` | read | — | graphql_errors |
| `comments` | `emoji_list` | `query emojis` | read | graphql_cursor | graphql_errors |
| `comments` | `reaction_create` | `mutation reactionCreate` | write | — | success_code |
| `comments` | `reaction_delete` | `mutation reactionDelete` | write | — | success_code |
| `customers` | `customer_create` | `mutation customerCreate` | write | — | success_code |
| `customers` | `customer_delete` | `mutation customerDelete` | write | — | success_code |
| `customers` | `customer_get` | `query customer` | read | — | graphql_errors |
| `customers` | `customer_list` | `query customers` | read | graphql_cursor | graphql_errors |
| `customers` | `customer_merge` | `mutation customerMerge` | write | — | success_code |
| `customers` | `customer_need_archive` | `mutation customerNeedArchive` | write | — | success_code |
| `customers` | `customer_need_create` | `mutation customerNeedCreate` | write | — | success_code |
| `customers` | `customer_need_delete` | `mutation customerNeedDelete` | write | — | success_code |
| `customers` | `customer_need_from_attachment` | `mutation customerNeedCreateFromAttachment` | write | — | success_code |
| `customers` | `customer_need_get` | `query customerNeed` | read | — | graphql_errors |
| `customers` | `customer_need_list` | `query customerNeeds` | read | graphql_cursor | graphql_errors |
| `customers` | `customer_need_unarchive` | `mutation customerNeedUnarchive` | write | — | success_code |
| `customers` | `customer_need_update` | `mutation customerNeedUpdate` | write | — | success_code |
| `customers` | `customer_status_create` | `mutation customerStatusCreate` | write | — | success_code |
| `customers` | `customer_status_delete` | `mutation customerStatusDelete` | write | — | success_code |
| `customers` | `customer_status_get` | `query customerStatus` | read | — | graphql_errors |
| `customers` | `customer_status_list` | `query customerStatuses` | read | graphql_cursor | graphql_errors |
| `customers` | `customer_status_update` | `mutation customerStatusUpdate` | write | — | success_code |
| `customers` | `customer_tier_create` | `mutation customerTierCreate` | write | — | success_code |
| `customers` | `customer_tier_delete` | `mutation customerTierDelete` | write | — | success_code |
| `customers` | `customer_tier_get` | `query customerTier` | read | — | graphql_errors |
| `customers` | `customer_tier_list` | `query customerTiers` | read | graphql_cursor | graphql_errors |
| `customers` | `customer_tier_update` | `mutation customerTierUpdate` | write | — | success_code |
| `customers` | `customer_update` | `mutation customerUpdate` | write | — | success_code |
| `customers` | `customer_upsert` | `mutation customerUpsert` | write | — | success_code |
| `documents` | `custom_view_create` | `mutation customViewCreate` | write | — | success_code |
| `documents` | `custom_view_delete` | `mutation customViewDelete` | write | — | success_code |
| `documents` | `custom_view_get` | `query customView` | read | — | graphql_errors |
| `documents` | `custom_view_list` | `query customViews` | read | graphql_cursor | graphql_errors |
| `documents` | `custom_view_update` | `mutation customViewUpdate` | write | — | success_code |
| `documents` | `document_create` | `mutation documentCreate` | write | — | success_code |
| `documents` | `document_delete` | `mutation documentDelete` | write | — | success_code |
| `documents` | `document_get` | `query document` | read | — | graphql_errors |
| `documents` | `document_list` | `query documents` | read | graphql_cursor | graphql_errors |
| `documents` | `document_search` | `query searchDocuments` | read | graphql_cursor | graphql_errors |
| `documents` | `document_unarchive` | `mutation documentUnarchive` | write | — | success_code |
| `documents` | `document_update` | `mutation documentUpdate` | write | — | success_code |
| `documents` | `template_create` | `mutation templateCreate` | write | — | success_code |
| `documents` | `template_delete` | `mutation templateDelete` | write | — | success_code |
| `documents` | `template_get` | `query template` | read | — | graphql_errors |
| `documents` | `template_list` | `query templates` | read | — | graphql_errors |
| `documents` | `template_search` | `query templateSearch` | read | — | graphql_errors |
| `documents` | `template_update` | `mutation templateUpdate` | write | — | success_code |
| `initiatives` | `initiative_archive` | `mutation initiativeArchive` | write | — | success_code |
| `initiatives` | `initiative_create` | `mutation initiativeCreate` | write | — | success_code |
| `initiatives` | `initiative_delete` | `mutation initiativeDelete` | write | — | success_code |
| `initiatives` | `initiative_get` | `query initiative` | read | — | graphql_errors |
| `initiatives` | `initiative_label_add` | `mutation initiativeAddLabel` | write | — | success_code |
| `initiatives` | `initiative_label_create` | `mutation initiativeLabelCreate` | write | — | success_code |
| `initiatives` | `initiative_label_delete` | `mutation initiativeLabelDelete` | write | — | success_code |
| `initiatives` | `initiative_label_get` | `query initiativeLabel` | read | — | graphql_errors |
| `initiatives` | `initiative_label_list` | `query initiativeLabels` | read | graphql_cursor | graphql_errors |
| `initiatives` | `initiative_label_remove` | `mutation initiativeRemoveLabel` | write | — | success_code |
| `initiatives` | `initiative_label_restore` | `mutation initiativeLabelRestore` | write | — | success_code |
| `initiatives` | `initiative_label_retire` | `mutation initiativeLabelRetire` | write | — | success_code |
| `initiatives` | `initiative_label_update` | `mutation initiativeLabelUpdate` | write | — | success_code |
| `initiatives` | `initiative_list` | `query initiatives` | read | graphql_cursor | graphql_errors |
| `initiatives` | `initiative_project_create` | `mutation initiativeToProjectCreate` | write | — | success_code |
| `initiatives` | `initiative_project_delete` | `mutation initiativeToProjectDelete` | write | — | success_code |
| `initiatives` | `initiative_project_get` | `query initiativeToProject` | read | — | graphql_errors |
| `initiatives` | `initiative_project_list` | `query initiativeToProjects` | read | graphql_cursor | graphql_errors |
| `initiatives` | `initiative_project_update` | `mutation initiativeToProjectUpdate` | write | — | success_code |
| `initiatives` | `initiative_relation_create` | `mutation initiativeRelationCreate` | write | — | success_code |
| `initiatives` | `initiative_relation_delete` | `mutation initiativeRelationDelete` | write | — | success_code |
| `initiatives` | `initiative_relation_get` | `query initiativeRelation` | read | — | graphql_errors |
| `initiatives` | `initiative_relation_list` | `query initiativeRelations` | read | graphql_cursor | graphql_errors |
| `initiatives` | `initiative_relation_update` | `mutation initiativeRelationUpdate` | write | — | success_code |
| `initiatives` | `initiative_report_archive` | `mutation initiativeUpdateArchive` | write | — | success_code |
| `initiatives` | `initiative_report_create` | `mutation initiativeUpdateCreate` | write | — | success_code |
| `initiatives` | `initiative_report_get` | `query initiativeUpdate` | read | — | graphql_errors |
| `initiatives` | `initiative_report_list` | `query initiativeUpdates` | read | graphql_cursor | graphql_errors |
| `initiatives` | `initiative_report_unarchive` | `mutation initiativeUpdateUnarchive` | write | — | success_code |
| `initiatives` | `initiative_report_update` | `mutation initiativeUpdateUpdate` | write | — | success_code |
| `initiatives` | `initiative_unarchive` | `mutation initiativeUnarchive` | write | — | success_code |
| `initiatives` | `initiative_update` | `mutation initiativeUpdate` | write | — | success_code |
| `issues` | `issue_archive` | `mutation issueArchive` | write | — | success_code |
| `issues` | `issue_branch_get` | `query issueVcsBranchSearch` | read | — | graphql_errors |
| `issues` | `issue_create` | `mutation issueCreate` | write | — | success_code |
| `issues` | `issue_delete` | `mutation issueDelete` | write | — | success_code |
| `issues` | `issue_get` | `query issue` | read | — | graphql_errors |
| `issues` | `issue_label_add` | `mutation issueAddLabel` | write | — | success_code |
| `issues` | `issue_label_create` | `mutation issueLabelCreate` | write | — | success_code |
| `issues` | `issue_label_delete` | `mutation issueLabelDelete` | write | — | success_code |
| `issues` | `issue_label_get` | `query issueLabel` | read | — | graphql_errors |
| `issues` | `issue_label_list` | `query issueLabels` | read | graphql_cursor | graphql_errors |
| `issues` | `issue_label_remove` | `mutation issueRemoveLabel` | write | — | success_code |
| `issues` | `issue_label_restore` | `mutation issueLabelRestore` | write | — | success_code |
| `issues` | `issue_label_retire` | `mutation issueLabelRetire` | write | — | success_code |
| `issues` | `issue_label_update` | `mutation issueLabelUpdate` | write | — | success_code |
| `issues` | `issue_list` | `query issues` | read | graphql_cursor | graphql_errors |
| `issues` | `issue_priority_list` | `query issuePriorityValues` | read | — | graphql_errors |
| `issues` | `issue_relation_create` | `mutation issueRelationCreate` | write | — | success_code |
| `issues` | `issue_relation_delete` | `mutation issueRelationDelete` | write | — | success_code |
| `issues` | `issue_relation_get` | `query issueRelation` | read | — | graphql_errors |
| `issues` | `issue_relation_list` | `query issueRelations` | read | graphql_cursor | graphql_errors |
| `issues` | `issue_relation_update` | `mutation issueRelationUpdate` | write | — | success_code |
| `issues` | `issue_reminder` | `mutation issueReminder` | write | — | success_code |
| `issues` | `issue_search` | `query searchIssues` | read | graphql_cursor | graphql_errors |
| `issues` | `issue_subscribe` | `mutation issueSubscribe` | write | — | success_code |
| `issues` | `issue_unarchive` | `mutation issueUnarchive` | write | — | success_code |
| `issues` | `issue_unsubscribe` | `mutation issueUnsubscribe` | write | — | success_code |
| `issues` | `issue_update` | `mutation issueUpdate` | write | — | success_code |
| `projects` | `external_link_create` | `mutation entityExternalLinkCreate` | write | — | success_code |
| `projects` | `external_link_delete` | `mutation entityExternalLinkDelete` | write | — | success_code |
| `projects` | `external_link_get` | `query entityExternalLink` | read | — | graphql_errors |
| `projects` | `external_link_update` | `mutation entityExternalLinkUpdate` | write | — | success_code |
| `projects` | `project_create` | `mutation projectCreate` | write | — | success_code |
| `projects` | `project_delete` | `mutation projectDelete` | write | — | success_code |
| `projects` | `project_get` | `query project` | read | — | graphql_errors |
| `projects` | `project_label_add` | `mutation projectAddLabel` | write | — | success_code |
| `projects` | `project_label_create` | `mutation projectLabelCreate` | write | — | success_code |
| `projects` | `project_label_delete` | `mutation projectLabelDelete` | write | — | success_code |
| `projects` | `project_label_get` | `query projectLabel` | read | — | graphql_errors |
| `projects` | `project_label_list` | `query projectLabels` | read | graphql_cursor | graphql_errors |
| `projects` | `project_label_remove` | `mutation projectRemoveLabel` | write | — | success_code |
| `projects` | `project_label_restore` | `mutation projectLabelRestore` | write | — | success_code |
| `projects` | `project_label_retire` | `mutation projectLabelRetire` | write | — | success_code |
| `projects` | `project_label_update` | `mutation projectLabelUpdate` | write | — | success_code |
| `projects` | `project_list` | `query projects` | read | graphql_cursor | graphql_errors |
| `projects` | `project_milestone_create` | `mutation projectMilestoneCreate` | write | — | success_code |
| `projects` | `project_milestone_delete` | `mutation projectMilestoneDelete` | write | — | success_code |
| `projects` | `project_milestone_get` | `query projectMilestone` | read | — | graphql_errors |
| `projects` | `project_milestone_list` | `query projectMilestones` | read | graphql_cursor | graphql_errors |
| `projects` | `project_milestone_update` | `mutation projectMilestoneUpdate` | write | — | success_code |
| `projects` | `project_relation_create` | `mutation projectRelationCreate` | write | — | success_code |
| `projects` | `project_relation_delete` | `mutation projectRelationDelete` | write | — | success_code |
| `projects` | `project_relation_get` | `query projectRelation` | read | — | graphql_errors |
| `projects` | `project_relation_list` | `query projectRelations` | read | graphql_cursor | graphql_errors |
| `projects` | `project_relation_update` | `mutation projectRelationUpdate` | write | — | success_code |
| `projects` | `project_report_archive` | `mutation projectUpdateArchive` | write | — | success_code |
| `projects` | `project_report_create` | `mutation projectUpdateCreate` | write | — | success_code |
| `projects` | `project_report_get` | `query projectUpdate` | read | — | graphql_errors |
| `projects` | `project_report_list` | `query projectUpdates` | read | graphql_cursor | graphql_errors |
| `projects` | `project_report_unarchive` | `mutation projectUpdateUnarchive` | write | — | success_code |
| `projects` | `project_report_update` | `mutation projectUpdateUpdate` | write | — | success_code |
| `projects` | `project_search` | `query searchProjects` | read | graphql_cursor | graphql_errors |
| `projects` | `project_status_archive` | `mutation projectStatusArchive` | write | — | success_code |
| `projects` | `project_status_create` | `mutation projectStatusCreate` | write | — | success_code |
| `projects` | `project_status_get` | `query projectStatus` | read | — | graphql_errors |
| `projects` | `project_status_list` | `query projectStatuses` | read | graphql_cursor | graphql_errors |
| `projects` | `project_status_unarchive` | `mutation projectStatusUnarchive` | write | — | success_code |
| `projects` | `project_status_update` | `mutation projectStatusUpdate` | write | — | success_code |
| `projects` | `project_unarchive` | `mutation projectUnarchive` | write | — | success_code |
| `projects` | `project_update` | `mutation projectUpdate` | write | — | success_code |
| `teams` | `cycle_archive` | `mutation cycleArchive` | write | — | success_code |
| `teams` | `cycle_get` | `query cycle` | read | — | graphql_errors |
| `teams` | `cycle_list` | `query cycles` | read | graphql_cursor | graphql_errors |
| `teams` | `cycle_next_start` | `mutation cycleStartUpcomingCycleToday` | write | — | success_code |
| `teams` | `cycle_shift` | `mutation cycleShiftAll` | write | — | success_code |
| `teams` | `cycle_update` | `mutation cycleUpdate` | write | — | success_code |
| `teams` | `external_user_get` | `query externalUser` | read | — | graphql_errors |
| `teams` | `external_user_list` | `query externalUsers` | read | graphql_cursor | graphql_errors |
| `teams` | `team_create` | `mutation teamCreate` | write | — | success_code |
| `teams` | `team_delete` | `mutation teamDelete` | write | — | success_code |
| `teams` | `team_get` | `query team` | read | — | graphql_errors |
| `teams` | `team_list` | `query teams` | read | graphql_cursor | graphql_errors |
| `teams` | `team_membership_create` | `mutation teamMembershipCreate` | write | — | success_code |
| `teams` | `team_membership_delete` | `mutation teamMembershipDelete` | write | — | success_code |
| `teams` | `team_membership_get` | `query teamMembership` | read | — | graphql_errors |
| `teams` | `team_membership_list` | `query teamMemberships` | read | graphql_cursor | graphql_errors |
| `teams` | `team_membership_update` | `mutation teamMembershipUpdate` | write | — | success_code |
| `teams` | `team_unarchive` | `mutation teamUnarchive` | write | — | success_code |
| `teams` | `team_update` | `mutation teamUpdate` | write | — | success_code |
| `teams` | `user_get` | `query user` | read | — | graphql_errors |
| `teams` | `user_list` | `query users` | read | graphql_cursor | graphql_errors |
| `teams` | `workflow_state_archive` | `mutation workflowStateArchive` | write | — | success_code |
| `teams` | `workflow_state_create` | `mutation workflowStateCreate` | write | — | success_code |
| `teams` | `workflow_state_get` | `query workflowState` | read | — | graphql_errors |
| `teams` | `workflow_state_list` | `query workflowStates` | read | graphql_cursor | graphql_errors |
| `teams` | `workflow_state_update` | `mutation workflowStateUpdate` | write | — | success_code |

Écrites à la main et gardées : `user_whoami`.

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `mutation agentActivityCreate` | agents d'intelligence artificielle, consommation et quotas, hors du périmètre | réglages |
| `mutation agentSessionCreateOnComment` | agents d'intelligence artificielle, consommation et quotas, hors du périmètre | réglages |
| `mutation agentSessionCreateOnIssue` | agents d'intelligence artificielle, consommation et quotas, hors du périmètre | réglages |
| `mutation agentSessionUpdate` | agents d'intelligence artificielle, consommation et quotas, hors du périmètre | réglages |
| `mutation agentSessionUpdateExternalUrl` | agents d'intelligence artificielle, consommation et quotas, hors du périmètre | réglages |
| `mutation agentSkillCreate` | agents d'intelligence artificielle, consommation et quotas, hors du périmètre | réglages |
| `mutation agentSkillDelete` | agents d'intelligence artificielle, consommation et quotas, hors du périmètre | réglages |
| `mutation agentSkillUpdate` | agents d'intelligence artificielle, consommation et quotas, hors du périmètre | réglages |
| `mutation airbyteIntegrationConnect` | intégrations de Linear à d'autres services : jetons en entrée ou réglages d'administration | réglages |
| `mutation attachmentSyncToSlack` | intégrations de Linear à d'autres services : jetons en entrée ou réglages d'administration | réglages |
| `mutation contactCreate` | outil interne de l'interface de Linear ou suggestion d'assistant, hors du périmètre | réglages |
| `mutation createCsvExportReport` | import et export de l'espace : jetons d'autres services en entrée ou fichier envoyé par courriel | réglages |
| `mutation createInitiativeUpdateReminder` | notifications, favoris et réglages d'affichage d'une personne, hors du périmètre | réglages |
| `mutation createProjectUpdateReminder` | notifications, favoris et réglages d'affichage d'une personne, hors du périmètre | réglages |
| `mutation customerUnsync` | intégrations de Linear à d'autres services : jetons en entrée ou réglages d'administration | réglages |
| `mutation cycleCreate` | dépréciée par Linear | réglages |
| `mutation documentShare` | partage et droits d'accès d'un ticket ou d'un document | réglages |
| `mutation documentUnshare` | partage et droits d'accès d'un ticket ou d'un document | réglages |
| `mutation documentUpdateGeneralAccess` | partage et droits d'accès d'un ticket ou d'un document | réglages |
| `mutation documentUpdateWorkspaceAccess` | partage et droits d'accès d'un ticket ou d'un document | réglages |
| `mutation emailIntakeAddressCreate` | adresses électroniques d'écriture : qui les connaît crée un ticket | réglages |
| `mutation emailIntakeAddressDelete` | adresses électroniques d'écriture : qui les connaît crée un ticket | réglages |
| `mutation emailIntakeAddressRefreshSesDomainStatus` | adresses électroniques d'écriture : qui les connaît crée un ticket | réglages |
| `mutation emailIntakeAddressRotate` | adresses électroniques d'écriture : qui les connaît crée un ticket | réglages |
| `mutation emailIntakeAddressUpdate` | adresses électroniques d'écriture : qui les connaît crée un ticket | réglages |
| `mutation emailTokenUserAccountAuth` | ouverture ou fermeture de session et identités de connexion (jetons) | réglages |
| `mutation emailUnsubscribe` | outil interne de l'interface de Linear ou suggestion d'assistant, hors du périmètre | réglages |
| `mutation emailUserAccountAuthChallenge` | ouverture ou fermeture de session et identités de connexion (jetons) | réglages |
| `mutation emojiCreate` | présentation de l'interface ou historique interne, hors du périmètre | réglages |
| `mutation emojiDelete` | présentation de l'interface ou historique interne, hors du périmètre | réglages |
| `mutation favoriteCreate` | notifications, favoris et réglages d'affichage d'une personne, hors du périmètre | réglages |
| `mutation favoriteDelete` | notifications, favoris et réglages d'affichage d'une personne, hors du périmètre | réglages |
| `mutation favoriteUpdate` | notifications, favoris et réglages d'affichage d'une personne, hors du périmètre | réglages |
| `mutation fileUpload` | téléversement par une adresse signée | réglages |
| `mutation fileUploadDangerouslyDelete` | téléversement par une adresse signée | réglages |
| `mutation gitAutomationStateCreate` | intégrations de Linear à d'autres services : jetons en entrée ou réglages d'administration | réglages |
| `mutation gitAutomationStateDelete` | intégrations de Linear à d'autres services : jetons en entrée ou réglages d'administration | réglages |
| `mutation gitAutomationStateUpdate` | intégrations de Linear à d'autres services : jetons en entrée ou réglages d'administration | réglages |
| `mutation gitAutomationTargetBranchCreate` | intégrations de Linear à d'autres services : jetons en entrée ou réglages d'administration | réglages |
| `mutation gitAutomationTargetBranchDelete` | intégrations de Linear à d'autres services : jetons en entrée ou réglages d'administration | réglages |
| `mutation gitAutomationTargetBranchUpdate` | intégrations de Linear à d'autres services : jetons en entrée ou réglages d'administration | réglages |
| `mutation googleUserAccountAuth` | ouverture ou fermeture de session et identités de connexion (jetons) | réglages |
| `mutation imageUploadFromUrl` | téléversement par une adresse signée | réglages |
| `mutation importFileUpload` | téléversement par une adresse signée | réglages |
| `mutation inboxNotificationUpdate` | notifications, favoris et réglages d'affichage d'une personne, hors du périmètre | réglages |
| `mutation integrationArchive` | intégrations de Linear à d'autres services : jetons en entrée ou réglages d'administration | réglages |
| `mutation integrationAsksConnectChannel` | intégrations de Linear à d'autres services : jetons en entrée ou réglages d'administration | réglages |
| `mutation integrationDelete` | intégrations de Linear à d'autres services : jetons en entrée ou réglages d'administration | réglages |
| `mutation integrationDiscord` | intégrations de Linear à d'autres services : jetons en entrée ou réglages d'administration | réglages |
| `mutation integrationFigma` | intégrations de Linear à d'autres services : jetons en entrée ou réglages d'administration | réglages |
| `mutation integrationFront` | intégrations de Linear à d'autres services : jetons en entrée ou réglages d'administration | réglages |
| `mutation integrationGitHubEnterpriseServerConnect` | intégrations de Linear à d'autres services : jetons en entrée ou réglages d'administration | réglages |
| `mutation integrationGitHubPersonal` | intégrations de Linear à d'autres services : jetons en entrée ou réglages d'administration | réglages |
| `mutation integrationGithubCommitCreate` | intégrations de Linear à d'autres services : jetons en entrée ou réglages d'administration | réglages |
| `mutation integrationGithubConnect` | intégrations de Linear à d'autres services : jetons en entrée ou réglages d'administration | réglages |
| `mutation integrationGithubImportConnect` | intégrations de Linear à d'autres services : jetons en entrée ou réglages d'administration | réglages |
| `mutation integrationGithubImportRefresh` | intégrations de Linear à d'autres services : jetons en entrée ou réglages d'administration | réglages |
| `mutation integrationGithubRemoveCodeAccess` | intégrations de Linear à d'autres services : jetons en entrée ou réglages d'administration | réglages |
| `mutation integrationGitlabConnect` | intégrations de Linear à d'autres services : jetons en entrée ou réglages d'administration | réglages |
| `mutation integrationGitlabRotate` | intégrations de Linear à d'autres services : jetons en entrée ou réglages d'administration | réglages |
| `mutation integrationGitlabTestConnection` | intégrations de Linear à d'autres services : jetons en entrée ou réglages d'administration | réglages |
| `mutation integrationGitlabUpdateRotationSettings` | intégrations de Linear à d'autres services : jetons en entrée ou réglages d'administration | réglages |
| `mutation integrationGitlabUpdateToken` | intégrations de Linear à d'autres services : jetons en entrée ou réglages d'administration | réglages |
| `mutation integrationGong` | intégrations de Linear à d'autres services : jetons en entrée ou réglages d'administration | réglages |
| `mutation integrationGoogleSheets` | intégrations de Linear à d'autres services : jetons en entrée ou réglages d'administration | réglages |
| `mutation integrationIntercom` | intégrations de Linear à d'autres services : jetons en entrée ou réglages d'administration | réglages |
| `mutation integrationIntercomDelete` | intégrations de Linear à d'autres services : jetons en entrée ou réglages d'administration | réglages |
| `mutation integrationIntercomSettingsUpdate` | dépréciée par Linear | réglages |
| `mutation integrationJiraPersonal` | intégrations de Linear à d'autres services : jetons en entrée ou réglages d'administration | réglages |
| `mutation integrationLoom` | dépréciée par Linear | réglages |
| `mutation integrationMicrosoftPersonalConnect` | intégrations de Linear à d'autres services : jetons en entrée ou réglages d'administration | réglages |
| `mutation integrationMicrosoftTeams` | intégrations de Linear à d'autres services : jetons en entrée ou réglages d'administration | réglages |
| `mutation integrationRequest` | intégrations de Linear à d'autres services : jetons en entrée ou réglages d'administration | réglages |
| `mutation integrationSalesforce` | intégrations de Linear à d'autres services : jetons en entrée ou réglages d'administration | réglages |
| `mutation integrationSentryConnect` | intégrations de Linear à d'autres services : jetons en entrée ou réglages d'administration | réglages |
| `mutation integrationSlack` | intégrations de Linear à d'autres services : jetons en entrée ou réglages d'administration | réglages |
| `mutation integrationSlackAsks` | intégrations de Linear à d'autres services : jetons en entrée ou réglages d'administration | réglages |
| `mutation integrationSlackCustomViewNotifications` | intégrations de Linear à d'autres services : jetons en entrée ou réglages d'administration | réglages |
| `mutation integrationSlackCustomerChannelLink` | intégrations de Linear à d'autres services : jetons en entrée ou réglages d'administration | réglages |
| `mutation integrationSlackImportEmojis` | intégrations de Linear à d'autres services : jetons en entrée ou réglages d'administration | réglages |
| `mutation integrationSlackOrAsksUpdateSlackTeamName` | intégrations de Linear à d'autres services : jetons en entrée ou réglages d'administration | réglages |
| `mutation integrationSlackOrgProjectUpdatesPost` | intégrations de Linear à d'autres services : jetons en entrée ou réglages d'administration | réglages |
| `mutation integrationSlackPersonal` | intégrations de Linear à d'autres services : jetons en entrée ou réglages d'administration | réglages |
| `mutation integrationSlackPost` | intégrations de Linear à d'autres services : jetons en entrée ou réglages d'administration | réglages |
| `mutation integrationSlackProjectPost` | intégrations de Linear à d'autres services : jetons en entrée ou réglages d'administration | réglages |
| `mutation integrationTemplateCreate` | intégrations de Linear à d'autres services : jetons en entrée ou réglages d'administration | réglages |
| `mutation integrationTemplateDelete` | intégrations de Linear à d'autres services : jetons en entrée ou réglages d'administration | réglages |
| `mutation integrationZendesk` | intégrations de Linear à d'autres services : jetons en entrée ou réglages d'administration | réglages |
| `mutation integrationsSettingsCreate` | intégrations de Linear à d'autres services : jetons en entrée ou réglages d'administration | réglages |
| `mutation integrationsSettingsUpdate` | intégrations de Linear à d'autres services : jetons en entrée ou réglages d'administration | réglages |
| `mutation issueBatchCreate` | écriture groupée de plusieurs tickets en une seule issue : les opérations d'un ticket la remplacent | réglages |
| `mutation issueBatchUpdate` | écriture groupée de plusieurs tickets en une seule issue : les opérations d'un ticket la remplacent | réglages |
| `mutation issueExternalSyncDisable` | intégrations de Linear à d'autres services : jetons en entrée ou réglages d'administration | réglages |
| `mutation issueImportCreateAsana` | import et export de l'espace : jetons d'autres services en entrée ou fichier envoyé par courriel | réglages |
| `mutation issueImportCreateCSVJira` | import et export de l'espace : jetons d'autres services en entrée ou fichier envoyé par courriel | réglages |
| `mutation issueImportCreateClubhouse` | import et export de l'espace : jetons d'autres services en entrée ou fichier envoyé par courriel | réglages |
| `mutation issueImportCreateGithub` | import et export de l'espace : jetons d'autres services en entrée ou fichier envoyé par courriel | réglages |
| `mutation issueImportCreateJira` | import et export de l'espace : jetons d'autres services en entrée ou fichier envoyé par courriel | réglages |
| `mutation issueImportDelete` | import et export de l'espace : jetons d'autres services en entrée ou fichier envoyé par courriel | réglages |
| `mutation issueImportProcess` | import et export de l'espace : jetons d'autres services en entrée ou fichier envoyé par courriel | réglages |
| `mutation issueImportUpdate` | import et export de l'espace : jetons d'autres services en entrée ou fichier envoyé par courriel | réglages |
| `mutation issueShare` | partage et droits d'accès d'un ticket ou d'un document | réglages |
| `mutation issueToReleaseCreate` | publications et chaînes de publication de logiciels, hors du périmètre | réglages |
| `mutation issueToReleaseDelete` | publications et chaînes de publication de logiciels, hors du périmètre | réglages |
| `mutation issueToReleaseDeleteByIssueAndRelease` | publications et chaînes de publication de logiciels, hors du périmètre | réglages |
| `mutation issueUnshare` | partage et droits d'accès d'un ticket ou d'un document | réglages |
| `mutation jiraProjectBatchMigrate` | intégrations de Linear à d'autres services : jetons en entrée ou réglages d'administration | réglages |
| `mutation logout` | ouverture ou fermeture de session et identités de connexion (jetons) | réglages |
| `mutation logoutAllSessions` | ouverture ou fermeture de session et identités de connexion (jetons) | réglages |
| `mutation logoutOtherSessions` | ouverture ou fermeture de session et identités de connexion (jetons) | réglages |
| `mutation logoutSession` | ouverture ou fermeture de session et identités de connexion (jetons) | réglages |
| `mutation notificationArchive` | notifications, favoris et réglages d'affichage d'une personne, hors du périmètre | réglages |
| `mutation notificationArchiveAll` | notifications, favoris et réglages d'affichage d'une personne, hors du périmètre | réglages |
| `mutation notificationCategoryChannelSubscriptionUpdate` | notifications, favoris et réglages d'affichage d'une personne, hors du périmètre | réglages |
| `mutation notificationMarkReadAll` | notifications, favoris et réglages d'affichage d'une personne, hors du périmètre | réglages |
| `mutation notificationMarkUnreadAll` | notifications, favoris et réglages d'affichage d'une personne, hors du périmètre | réglages |
| `mutation notificationSnoozeAll` | notifications, favoris et réglages d'affichage d'une personne, hors du périmètre | réglages |
| `mutation notificationSubscriptionCreate` | notifications, favoris et réglages d'affichage d'une personne, hors du périmètre | réglages |
| `mutation notificationSubscriptionDelete` | dépréciée par Linear | réglages |
| `mutation notificationSubscriptionUpdate` | notifications, favoris et réglages d'affichage d'une personne, hors du périmètre | réglages |
| `mutation notificationUnarchive` | notifications, favoris et réglages d'affichage d'une personne, hors du périmètre | réglages |
| `mutation notificationUnsnoozeAll` | notifications, favoris et réglages d'affichage d'une personne, hors du périmètre | réglages |
| `mutation notificationUpdate` | notifications, favoris et réglages d'affichage d'une personne, hors du périmètre | réglages |
| `mutation oauthApplicationArchive` | applications OAuth : secret client et secret de webhook rendus, administration de l'espace | réglages |
| `mutation oauthApplicationCreate` | applications OAuth : secret client et secret de webhook rendus, administration de l'espace | réglages |
| `mutation oauthApplicationRotateSecret` | applications OAuth : secret client et secret de webhook rendus, administration de l'espace | réglages |
| `mutation oauthApplicationRotateWebhookSecret` | applications OAuth : secret client et secret de webhook rendus, administration de l'espace | réglages |
| `mutation oauthApplicationUpdate` | applications OAuth : secret client et secret de webhook rendus, administration de l'espace | réglages |
| `mutation organizationCancelDelete` | administration de l'espace, des personnes ou de leur accès | réglages |
| `mutation organizationDelete` | administration de l'espace, des personnes ou de leur accès | réglages |
| `mutation organizationDeleteChallenge` | administration de l'espace, des personnes ou de leur accès | réglages |
| `mutation organizationDomainDelete` | administration de l'espace, des personnes ou de leur accès | réglages |
| `mutation organizationInviteCreate` | invitations : lien personnel d'entrée dans l'espace | réglages |
| `mutation organizationInviteDelete` | invitations : lien personnel d'entrée dans l'espace | réglages |
| `mutation organizationInviteUpdate` | invitations : lien personnel d'entrée dans l'espace | réglages |
| `mutation organizationStartTrial` | dépréciée par Linear | réglages |
| `mutation organizationStartTrialForPlan` | administration de l'espace, des personnes ou de leur accès | réglages |
| `mutation organizationUpdate` | administration de l'espace, des personnes ou de leur accès | réglages |
| `mutation projectArchive` | dépréciée par Linear | réglages |
| `mutation projectExternalSyncDisable` | intégrations de Linear à d'autres services : jetons en entrée ou réglages d'administration | réglages |
| `mutation projectMilestoneMove` | déplacement ou suppression d'ensemble propre à l'interface, avec données d'annulation | réglages |
| `mutation projectUpdateDelete` | dépréciée par Linear | réglages |
| `mutation pushSubscriptionCreate` | notifications, favoris et réglages d'affichage d'une personne, hors du périmètre | réglages |
| `mutation pushSubscriptionDelete` | notifications, favoris et réglages d'affichage d'une personne, hors du périmètre | réglages |
| `mutation refreshGoogleSheetsData` | intégrations de Linear à d'autres services : jetons en entrée ou réglages d'administration | réglages |
| `mutation releaseArchive` | publications et chaînes de publication de logiciels, hors du périmètre | réglages |
| `mutation releaseComplete` | publications et chaînes de publication de logiciels, hors du périmètre | réglages |
| `mutation releaseCompleteByAccessKey` | lecture ou écriture par une clé d'accès de chaîne de publication, qui remplacerait la connexion | réglages |
| `mutation releaseCreate` | publications et chaînes de publication de logiciels, hors du périmètre | réglages |
| `mutation releaseDelete` | publications et chaînes de publication de logiciels, hors du périmètre | réglages |
| `mutation releaseNoteCreate` | publications et chaînes de publication de logiciels, hors du périmètre | réglages |
| `mutation releaseNoteDelete` | publications et chaînes de publication de logiciels, hors du périmètre | réglages |
| `mutation releaseNoteUpdate` | publications et chaînes de publication de logiciels, hors du périmètre | réglages |
| `mutation releasePipelineArchive` | publications et chaînes de publication de logiciels, hors du périmètre | réglages |
| `mutation releasePipelineCreate` | publications et chaînes de publication de logiciels, hors du périmètre | réglages |
| `mutation releasePipelineDelete` | publications et chaînes de publication de logiciels, hors du périmètre | réglages |
| `mutation releasePipelineUnarchive` | publications et chaînes de publication de logiciels, hors du périmètre | réglages |
| `mutation releasePipelineUpdate` | publications et chaînes de publication de logiciels, hors du périmètre | réglages |
| `mutation releaseStageArchive` | publications et chaînes de publication de logiciels, hors du périmètre | réglages |
| `mutation releaseStageCreate` | publications et chaînes de publication de logiciels, hors du périmètre | réglages |
| `mutation releaseStageUnarchive` | publications et chaînes de publication de logiciels, hors du périmètre | réglages |
| `mutation releaseStageUpdate` | publications et chaînes de publication de logiciels, hors du périmètre | réglages |
| `mutation releaseSync` | publications et chaînes de publication de logiciels, hors du périmètre | réglages |
| `mutation releaseSyncByAccessKey` | lecture ou écriture par une clé d'accès de chaîne de publication, qui remplacerait la connexion | réglages |
| `mutation releaseUnarchive` | publications et chaînes de publication de logiciels, hors du périmètre | réglages |
| `mutation releaseUpdate` | publications et chaînes de publication de logiciels, hors du périmètre | réglages |
| `mutation releaseUpdateByPipeline` | publications et chaînes de publication de logiciels, hors du périmètre | réglages |
| `mutation releaseUpdateByPipelineByAccessKey` | lecture ou écriture par une clé d'accès de chaîne de publication, qui remplacerait la connexion | réglages |
| `mutation resendOrganizationInvite` | invitations : lien personnel d'entrée dans l'espace | réglages |
| `mutation resendOrganizationInviteByEmail` | invitations : lien personnel d'entrée dans l'espace | réglages |
| `mutation roadmapArchive` | dépréciée par Linear | réglages |
| `mutation roadmapCreate` | dépréciée par Linear | réglages |
| `mutation roadmapDelete` | dépréciée par Linear | réglages |
| `mutation roadmapToProjectCreate` | feuilles de route, remplacées par les initiatives | réglages |
| `mutation roadmapToProjectDelete` | feuilles de route, remplacées par les initiatives | réglages |
| `mutation roadmapToProjectUpdate` | feuilles de route, remplacées par les initiatives | réglages |
| `mutation roadmapUnarchive` | dépréciée par Linear | réglages |
| `mutation roadmapUpdate` | dépréciée par Linear | réglages |
| `mutation samlTokenUserAccountAuth` | ouverture ou fermeture de session et identités de connexion (jetons) | réglages |
| `mutation teamCyclesDelete` | déplacement ou suppression d'ensemble propre à l'interface, avec données d'annulation | réglages |
| `mutation teamKeyDelete` | déplacement ou suppression d'ensemble propre à l'interface, avec données d'annulation | réglages |
| `mutation teamPinnedResourceCreate` | présentation de l'interface ou historique interne, hors du périmètre | réglages |
| `mutation teamPinnedResourceDelete` | présentation de l'interface ou historique interne, hors du périmètre | réglages |
| `mutation teamPinnedResourceUpdate` | présentation de l'interface ou historique interne, hors du périmètre | réglages |
| `mutation teamResourceSectionCreate` | présentation de l'interface ou historique interne, hors du périmètre | réglages |
| `mutation teamResourceSectionDelete` | présentation de l'interface ou historique interne, hors du périmètre | réglages |
| `mutation teamResourceSectionUpdate` | présentation de l'interface ou historique interne, hors du périmètre | réglages |
| `mutation timeScheduleCreate` | astreintes et tours de tri, hors du périmètre | réglages |
| `mutation timeScheduleDelete` | astreintes et tours de tri, hors du périmètre | réglages |
| `mutation timeScheduleRefreshIntegrationSchedule` | astreintes et tours de tri, hors du périmètre | réglages |
| `mutation timeScheduleUpdate` | astreintes et tours de tri, hors du périmètre | réglages |
| `mutation timeScheduleUpsertExternal` | astreintes et tours de tri, hors du périmètre | réglages |
| `mutation trackAnonymousEvent` | outil interne de l'interface de Linear ou suggestion d'assistant, hors du périmètre | réglages |
| `mutation triageResponsibilityCreate` | astreintes et tours de tri, hors du périmètre | réglages |
| `mutation triageResponsibilityDelete` | astreintes et tours de tri, hors du périmètre | réglages |
| `mutation triageResponsibilityUpdate` | astreintes et tours de tri, hors du périmètre | réglages |
| `mutation userChangeRole` | administration de l'espace, des personnes ou de leur accès | réglages |
| `mutation userDiscordConnect` | intégrations de Linear à d'autres services : jetons en entrée ou réglages d'administration | réglages |
| `mutation userExternalUserDisconnect` | intégrations de Linear à d'autres services : jetons en entrée ou réglages d'administration | réglages |
| `mutation userFlagUpdate` | outil interne de l'interface de Linear ou suggestion d'assistant, hors du périmètre | réglages |
| `mutation userRevokeAllSessions` | ouverture ou fermeture de session et identités de connexion (jetons) | réglages |
| `mutation userRevokeSession` | ouverture ou fermeture de session et identités de connexion (jetons) | réglages |
| `mutation userSettingsFlagsReset` | outil interne de l'interface de Linear ou suggestion d'assistant, hors du périmètre | réglages |
| `mutation userSettingsUpdate` | notifications, favoris et réglages d'affichage d'une personne, hors du périmètre | réglages |
| `mutation userSuspend` | administration de l'espace, des personnes ou de leur accès | réglages |
| `mutation userUnlinkFromIdentityProvider` | ouverture ou fermeture de session et identités de connexion (jetons) | réglages |
| `mutation userUnsuspend` | administration de l'espace, des personnes ou de leur accès | réglages |
| `mutation userUpdate` | administration de l'espace, des personnes ou de leur accès | réglages |
| `mutation viewPreferencesCreate` | notifications, favoris et réglages d'affichage d'une personne, hors du périmètre | réglages |
| `mutation viewPreferencesDelete` | notifications, favoris et réglages d'affichage d'une personne, hors du périmètre | réglages |
| `mutation viewPreferencesUpdate` | notifications, favoris et réglages d'affichage d'une personne, hors du périmètre | réglages |
| `mutation webhookCreate` | webhooks : adresse de rappel qui porte la clé du point d'arrivée, et secret de signature rendu ; le webhook se crée dans Linear | réglages |
| `mutation webhookDelete` | webhooks : adresse de rappel qui porte la clé du point d'arrivée, et secret de signature rendu ; le webhook se crée dans Linear | réglages |
| `mutation webhookRotateSecret` | webhooks : adresse de rappel qui porte la clé du point d'arrivée, et secret de signature rendu ; le webhook se crée dans Linear | réglages |
| `mutation webhookUpdate` | webhooks : adresse de rappel qui porte la clé du point d'arrivée, et secret de signature rendu ; le webhook se crée dans Linear | réglages |
| `mutation workspacePinnedResourceCreate` | présentation de l'interface ou historique interne, hors du périmètre | réglages |
| `mutation workspacePinnedResourceDelete` | présentation de l'interface ou historique interne, hors du périmètre | réglages |
| `mutation workspacePinnedResourceUpdate` | présentation de l'interface ou historique interne, hors du périmètre | réglages |
| `mutation workspaceResourceSectionCreate` | présentation de l'interface ou historique interne, hors du périmètre | réglages |
| `mutation workspaceResourceSectionDelete` | présentation de l'interface ou historique interne, hors du périmètre | réglages |
| `mutation workspaceResourceSectionUpdate` | présentation de l'interface ou historique interne, hors du périmètre | réglages |
| `query _dummy` | outil interne de l'interface de Linear ou suggestion d'assistant, hors du périmètre | réglages |
| `query administrableTeams` | administration de l'espace, des personnes ou de leur accès | réglages |
| `query agentActivities` | agents d'intelligence artificielle, consommation et quotas, hors du périmètre | réglages |
| `query agentActivity` | agents d'intelligence artificielle, consommation et quotas, hors du périmètre | réglages |
| `query agentSession` | agents d'intelligence artificielle, consommation et quotas, hors du périmètre | réglages |
| `query agentSessions` | agents d'intelligence artificielle, consommation et quotas, hors du périmètre | réglages |
| `query agentSkill` | agents d'intelligence artificielle, consommation et quotas, hors du périmètre | réglages |
| `query agentSkills` | agents d'intelligence artificielle, consommation et quotas, hors du périmètre | réglages |
| `query applicationInfo` | applications OAuth : secret client et secret de webhook rendus, administration de l'espace | réglages |
| `query archivedIntegrations` | intégrations de Linear à d'autres services : jetons en entrée ou réglages d'administration | réglages |
| `query attachmentIssue` | dépréciée par Linear | réglages |
| `query attachmentSources` | intégrations de Linear à d'autres services : jetons en entrée ou réglages d'administration | réglages |
| `query auditEntries` | administration de l'espace, des personnes ou de leur accès | réglages |
| `query auditEntryTypes` | administration de l'espace, des personnes ou de leur accès | réglages |
| `query authenticationSessions` | ouverture ou fermeture de session et identités de connexion (jetons) | réglages |
| `query availableUsers` | ouverture ou fermeture de session et identités de connexion (jetons) | réglages |
| `query customViewHasSubscribers` | notifications, favoris et réglages d'affichage d'une personne, hors du périmètre | réglages |
| `query dependencyPackageMetadata` | outil interne de l'interface de Linear ou suggestion d'assistant, hors du périmètre | réglages |
| `query documentContentHistory` | présentation de l'interface ou historique interne, hors du périmètre | réglages |
| `query emailIntakeAddress` | adresses électroniques d'écriture : qui les connaît crée un ticket | réglages |
| `query emailIntakeAddresses` | adresses électroniques d'écriture : qui les connaît crée un ticket | réglages |
| `query favorite` | notifications, favoris et réglages d'affichage d'une personne, hors du périmètre | réglages |
| `query favorites` | notifications, favoris et réglages d'affichage d'une personne, hors du périmètre | réglages |
| `query inboxNotifications` | notifications, favoris et réglages d'affichage d'une personne, hors du périmètre | réglages |
| `query initiativeFilterSuggestion` | outil interne de l'interface de Linear ou suggestion d'assistant, hors du périmètre | réglages |
| `query integration` | intégrations de Linear à d'autres services : jetons en entrée ou réglages d'administration | réglages |
| `query integrationHasScopes` | intégrations de Linear à d'autres services : jetons en entrée ou réglages d'administration | réglages |
| `query integrationTemplate` | intégrations de Linear à d'autres services : jetons en entrée ou réglages d'administration | réglages |
| `query integrationTemplates` | intégrations de Linear à d'autres services : jetons en entrée ou réglages d'administration | réglages |
| `query integrations` | intégrations de Linear à d'autres services : jetons en entrée ou réglages d'administration | réglages |
| `query integrationsSettings` | intégrations de Linear à d'autres services : jetons en entrée ou réglages d'administration | réglages |
| `query issueFigmaFileKeySearch` | intégrations de Linear à d'autres services : jetons en entrée ou réglages d'administration | réglages |
| `query issueFilterSuggestion` | outil interne de l'interface de Linear ou suggestion d'assistant, hors du périmètre | réglages |
| `query issueImportCheckCSV` | import et export de l'espace : jetons d'autres services en entrée ou fichier envoyé par courriel | réglages |
| `query issueImportCheckSync` | import et export de l'espace : jetons d'autres services en entrée ou fichier envoyé par courriel | réglages |
| `query issueImportJqlCheck` | import et export de l'espace : jetons d'autres services en entrée ou fichier envoyé par courriel | réglages |
| `query issueRepositorySuggestions` | outil interne de l'interface de Linear ou suggestion d'assistant, hors du périmètre | réglages |
| `query issueSearch` | dépréciée par Linear : searchIssues la remplace | réglages |
| `query issueTitleSuggestionFromCustomerRequest` | outil interne de l'interface de Linear ou suggestion d'assistant, hors du périmètre | réglages |
| `query issueToRelease` | publications et chaînes de publication de logiciels, hors du périmètre | réglages |
| `query issueToReleases` | publications et chaînes de publication de logiciels, hors du périmètre | réglages |
| `query jiraProject` | intégrations de Linear à d'autres services : jetons en entrée ou réglages d'administration | réglages |
| `query jiraProjects` | intégrations de Linear à d'autres services : jetons en entrée ou réglages d'administration | réglages |
| `query latestReleaseByAccessKey` | lecture ou écriture par une clé d'accès de chaîne de publication, qui remplacerait la connexion | réglages |
| `query notification` | notifications, favoris et réglages d'affichage d'une personne, hors du périmètre | réglages |
| `query notificationSubscription` | notifications, favoris et réglages d'affichage d'une personne, hors du périmètre | réglages |
| `query notificationSubscriptions` | notifications, favoris et réglages d'affichage d'une personne, hors du périmètre | réglages |
| `query notifications` | notifications, favoris et réglages d'affichage d'une personne, hors du périmètre | réglages |
| `query oauthApplication` | applications OAuth : secret client et secret de webhook rendus, administration de l'espace | réglages |
| `query oauthApplicationCodingSessionTrustedSource` | applications OAuth : secret client et secret de webhook rendus, administration de l'espace | réglages |
| `query oauthApplications` | applications OAuth : secret client et secret de webhook rendus, administration de l'espace | réglages |
| `query organization` | administration de l'espace, des personnes ou de leur accès | réglages |
| `query organizationExists` | administration de l'espace, des personnes ou de leur accès | réglages |
| `query organizationInvite` | invitations : lien personnel d'entrée dans l'espace | réglages |
| `query organizationInviteDetails` | invitations : lien personnel d'entrée dans l'espace | réglages |
| `query organizationInvites` | invitations : lien personnel d'entrée dans l'espace | réglages |
| `query projectFilterSuggestion` | outil interne de l'interface de Linear ou suggestion d'assistant, hors du périmètre | réglages |
| `query pushSubscriptionTest` | notifications, favoris et réglages d'affichage d'une personne, hors du périmètre | réglages |
| `query quotas` | agents d'intelligence artificielle, consommation et quotas, hors du périmètre | réglages |
| `query rateLimitStatus` | outil interne de l'interface de Linear ou suggestion d'assistant, hors du périmètre | réglages |
| `query recentReleasesByAccessKey` | lecture ou écriture par une clé d'accès de chaîne de publication, qui remplacerait la connexion | réglages |
| `query release` | publications et chaînes de publication de logiciels, hors du périmètre | réglages |
| `query releaseNote` | publications et chaînes de publication de logiciels, hors du périmètre | réglages |
| `query releaseNotes` | publications et chaînes de publication de logiciels, hors du périmètre | réglages |
| `query releasePipeline` | publications et chaînes de publication de logiciels, hors du périmètre | réglages |
| `query releasePipelineByAccessKey` | lecture ou écriture par une clé d'accès de chaîne de publication, qui remplacerait la connexion | réglages |
| `query releasePipelines` | publications et chaînes de publication de logiciels, hors du périmètre | réglages |
| `query releaseSearch` | publications et chaînes de publication de logiciels, hors du périmètre | réglages |
| `query releaseStage` | publications et chaînes de publication de logiciels, hors du périmètre | réglages |
| `query releaseStages` | publications et chaînes de publication de logiciels, hors du périmètre | réglages |
| `query releases` | publications et chaînes de publication de logiciels, hors du périmètre | réglages |
| `query roadmap` | dépréciée par Linear | réglages |
| `query roadmapToProject` | dépréciée par Linear | réglages |
| `query roadmapToProjects` | dépréciée par Linear | réglages |
| `query roadmaps` | dépréciée par Linear | réglages |
| `query semanticSearch` | outil interne de l'interface de Linear ou suggestion d'assistant, hors du périmètre | réglages |
| `query slaConfigurations` | administration de l'espace, des personnes ou de leur accès | réglages |
| `query ssoUrlFromEmail` | ouverture ou fermeture de session et identités de connexion (jetons) | réglages |
| `query teamPinnedResources` | présentation de l'interface ou historique interne, hors du périmètre | réglages |
| `query teamResourceSections` | présentation de l'interface ou historique interne, hors du périmètre | réglages |
| `query templatesForIntegration` | intégrations de Linear à d'autres services : jetons en entrée ou réglages d'administration | réglages |
| `query timeSchedule` | astreintes et tours de tri, hors du périmètre | réglages |
| `query timeSchedules` | astreintes et tours de tri, hors du périmètre | réglages |
| `query triageResponsibilities` | astreintes et tours de tri, hors du périmètre | réglages |
| `query triageResponsibility` | astreintes et tours de tri, hors du périmètre | réglages |
| `query usageAlert` | agents d'intelligence artificielle, consommation et quotas, hors du périmètre | réglages |
| `query usageAlerts` | agents d'intelligence artificielle, consommation et quotas, hors du périmètre | réglages |
| `query usageCreditBalance` | agents d'intelligence artificielle, consommation et quotas, hors du périmètre | réglages |
| `query usageSessions` | agents d'intelligence artificielle, consommation et quotas, hors du périmètre | réglages |
| `query usageSpend` | agents d'intelligence artificielle, consommation et quotas, hors du périmètre | réglages |
| `query userSessions` | ouverture ou fermeture de session et identités de connexion (jetons) | réglages |
| `query userSettings` | notifications, favoris et réglages d'affichage d'une personne, hors du périmètre | réglages |
| `query userViewPreferences` | notifications, favoris et réglages d'affichage d'une personne, hors du périmètre | réglages |
| `query verifyGitHubEnterpriseServerInstallation` | intégrations de Linear à d'autres services : jetons en entrée ou réglages d'administration | réglages |
| `query viewer` | écrite à la main (user_whoami) : seuls l'identifiant de la personne et le nom de l'organisation sont rendus | réglages |
| `query webhook` | webhooks : adresse de rappel qui porte la clé du point d'arrivée, et secret de signature rendu ; le webhook se crée dans Linear | réglages |
| `query webhooks` | webhooks : adresse de rappel qui porte la clé du point d'arrivée, et secret de signature rendu ; le webhook se crée dans Linear | réglages |
| `query workspacePinnedResources` | présentation de l'interface ou historique interne, hors du périmètre | réglages |
| `query workspaceResourceSections` | présentation de l'interface ou historique interne, hors du périmètre | réglages |
| `subscription agentActivityArchived` | abonnement GraphQL (subscription) : jamais déclaré (décision L44) | automatique |
| `subscription agentActivityCreated` | abonnement GraphQL (subscription) : jamais déclaré (décision L44) | automatique |
| `subscription agentActivityUpdated` | abonnement GraphQL (subscription) : jamais déclaré (décision L44) | automatique |
| `subscription agentSessionCreated` | abonnement GraphQL (subscription) : jamais déclaré (décision L44) | automatique |
| `subscription agentSessionUpdated` | abonnement GraphQL (subscription) : jamais déclaré (décision L44) | automatique |
| `subscription commentArchived` | abonnement GraphQL (subscription) : jamais déclaré (décision L44) | automatique |
| `subscription commentCreated` | abonnement GraphQL (subscription) : jamais déclaré (décision L44) | automatique |
| `subscription commentDeleted` | abonnement GraphQL (subscription) : jamais déclaré (décision L44) | automatique |
| `subscription commentUnarchived` | abonnement GraphQL (subscription) : jamais déclaré (décision L44) | automatique |
| `subscription commentUpdated` | abonnement GraphQL (subscription) : jamais déclaré (décision L44) | automatique |
| `subscription cycleArchived` | abonnement GraphQL (subscription) : jamais déclaré (décision L44) | automatique |
| `subscription cycleCreated` | abonnement GraphQL (subscription) : jamais déclaré (décision L44) | automatique |
| `subscription cycleUpdated` | abonnement GraphQL (subscription) : jamais déclaré (décision L44) | automatique |
| `subscription documentArchived` | abonnement GraphQL (subscription) : jamais déclaré (décision L44) | automatique |
| `subscription documentContentCreated` | abonnement GraphQL (subscription) : jamais déclaré (décision L44) | automatique |
| `subscription documentContentRevisionCreated` | abonnement GraphQL (subscription) : jamais déclaré (décision L44) | automatique |
| `subscription documentContentRevisionDeleted` | abonnement GraphQL (subscription) : jamais déclaré (décision L44) | automatique |
| `subscription documentContentRevisionUpdated` | abonnement GraphQL (subscription) : jamais déclaré (décision L44) | automatique |
| `subscription documentContentUpdated` | abonnement GraphQL (subscription) : jamais déclaré (décision L44) | automatique |
| `subscription documentCreated` | abonnement GraphQL (subscription) : jamais déclaré (décision L44) | automatique |
| `subscription documentUnarchived` | abonnement GraphQL (subscription) : jamais déclaré (décision L44) | automatique |
| `subscription documentUpdated` | abonnement GraphQL (subscription) : jamais déclaré (décision L44) | automatique |
| `subscription draftCreated` | abonnement GraphQL (subscription) : jamais déclaré (décision L44) | automatique |
| `subscription draftDeleted` | abonnement GraphQL (subscription) : jamais déclaré (décision L44) | automatique |
| `subscription draftUpdated` | abonnement GraphQL (subscription) : jamais déclaré (décision L44) | automatique |
| `subscription favoriteCreated` | abonnement GraphQL (subscription) : jamais déclaré (décision L44) | automatique |
| `subscription favoriteDeleted` | abonnement GraphQL (subscription) : jamais déclaré (décision L44) | automatique |
| `subscription favoriteUpdated` | abonnement GraphQL (subscription) : jamais déclaré (décision L44) | automatique |
| `subscription initiativeCreated` | abonnement GraphQL (subscription) : jamais déclaré (décision L44) | automatique |
| `subscription initiativeDeleted` | abonnement GraphQL (subscription) : jamais déclaré (décision L44) | automatique |
| `subscription initiativeUpdated` | abonnement GraphQL (subscription) : jamais déclaré (décision L44) | automatique |
| `subscription issueArchived` | abonnement GraphQL (subscription) : jamais déclaré (décision L44) | automatique |
| `subscription issueCreated` | abonnement GraphQL (subscription) : jamais déclaré (décision L44) | automatique |
| `subscription issueHistoryCreated` | abonnement GraphQL (subscription) : jamais déclaré (décision L44) | automatique |
| `subscription issueHistoryUpdated` | abonnement GraphQL (subscription) : jamais déclaré (décision L44) | automatique |
| `subscription issueLabelCreated` | abonnement GraphQL (subscription) : jamais déclaré (décision L44) | automatique |
| `subscription issueLabelDeleted` | abonnement GraphQL (subscription) : jamais déclaré (décision L44) | automatique |
| `subscription issueLabelUpdated` | abonnement GraphQL (subscription) : jamais déclaré (décision L44) | automatique |
| `subscription issueRelationCreated` | abonnement GraphQL (subscription) : jamais déclaré (décision L44) | automatique |
| `subscription issueRelationDeleted` | abonnement GraphQL (subscription) : jamais déclaré (décision L44) | automatique |
| `subscription issueRelationUpdated` | abonnement GraphQL (subscription) : jamais déclaré (décision L44) | automatique |
| `subscription issueUnarchived` | abonnement GraphQL (subscription) : jamais déclaré (décision L44) | automatique |
| `subscription issueUpdated` | abonnement GraphQL (subscription) : jamais déclaré (décision L44) | automatique |
| `subscription notificationArchived` | abonnement GraphQL (subscription) : jamais déclaré (décision L44) | automatique |
| `subscription notificationCreated` | abonnement GraphQL (subscription) : jamais déclaré (décision L44) | automatique |
| `subscription notificationDeleted` | abonnement GraphQL (subscription) : jamais déclaré (décision L44) | automatique |
| `subscription notificationUnarchived` | abonnement GraphQL (subscription) : jamais déclaré (décision L44) | automatique |
| `subscription notificationUpdated` | abonnement GraphQL (subscription) : jamais déclaré (décision L44) | automatique |
| `subscription organizationUpdated` | abonnement GraphQL (subscription) : jamais déclaré (décision L44) | automatique |
| `subscription projectArchived` | abonnement GraphQL (subscription) : jamais déclaré (décision L44) | automatique |
| `subscription projectCreated` | abonnement GraphQL (subscription) : jamais déclaré (décision L44) | automatique |
| `subscription projectLabelCreated` | abonnement GraphQL (subscription) : jamais déclaré (décision L44) | automatique |
| `subscription projectLabelDeleted` | abonnement GraphQL (subscription) : jamais déclaré (décision L44) | automatique |
| `subscription projectLabelUpdated` | abonnement GraphQL (subscription) : jamais déclaré (décision L44) | automatique |
| `subscription projectUnarchived` | abonnement GraphQL (subscription) : jamais déclaré (décision L44) | automatique |
| `subscription projectUpdateArchived` | abonnement GraphQL (subscription) : jamais déclaré (décision L44) | automatique |
| `subscription projectUpdateCreated` | abonnement GraphQL (subscription) : jamais déclaré (décision L44) | automatique |
| `subscription projectUpdateDeleted` | abonnement GraphQL (subscription) : jamais déclaré (décision L44) | automatique |
| `subscription projectUpdateUpdated` | abonnement GraphQL (subscription) : jamais déclaré (décision L44) | automatique |
| `subscription projectUpdated` | abonnement GraphQL (subscription) : jamais déclaré (décision L44) | automatique |
| `subscription roadmapCreated` | abonnement GraphQL (subscription) : jamais déclaré (décision L44) | automatique |
| `subscription roadmapDeleted` | abonnement GraphQL (subscription) : jamais déclaré (décision L44) | automatique |
| `subscription roadmapUpdated` | abonnement GraphQL (subscription) : jamais déclaré (décision L44) | automatique |
| `subscription teamCreated` | abonnement GraphQL (subscription) : jamais déclaré (décision L44) | automatique |
| `subscription teamDeleted` | abonnement GraphQL (subscription) : jamais déclaré (décision L44) | automatique |
| `subscription teamMembershipCreated` | abonnement GraphQL (subscription) : jamais déclaré (décision L44) | automatique |
| `subscription teamMembershipDeleted` | abonnement GraphQL (subscription) : jamais déclaré (décision L44) | automatique |
| `subscription teamMembershipUpdated` | abonnement GraphQL (subscription) : jamais déclaré (décision L44) | automatique |
| `subscription teamUpdated` | abonnement GraphQL (subscription) : jamais déclaré (décision L44) | automatique |
| `subscription userCreated` | abonnement GraphQL (subscription) : jamais déclaré (décision L44) | automatique |
| `subscription userSettingsUpdated` | abonnement GraphQL (subscription) : jamais déclaré (décision L44) | automatique |
| `subscription userUpdated` | abonnement GraphQL (subscription) : jamais déclaré (décision L44) | automatique |
| `subscription workflowStateArchived` | abonnement GraphQL (subscription) : jamais déclaré (décision L44) | automatique |
| `subscription workflowStateCreated` | abonnement GraphQL (subscription) : jamais déclaré (décision L44) | automatique |
| `subscription workflowStateUpdated` | abonnement GraphQL (subscription) : jamais déclaré (décision L44) | automatique |

## Écarts depuis la génération précédente

Première génération (version `0.1.0`, spécification `2026-12-24`).

## Points à relire

- [x] `auth` : moyens bearer, oauth2_code : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai user_whoami ; « qui suis-je » user_whoami
- [x] `cases` : issue_create : entrées du cas fixées par les réglages (input) ; issue_list : entrées du cas fixées par les réglages (filter, first, order_by)
- [x] `excluded` : exclusions automatiques à confirmer (ou opérations à écrire à la main) : subscription agentActivityArchived, subscription agentActivityCreated, subscription agentActivityUpdated, subscription agentSessionCreated, subscription agentSessionUpdated, subscription commentArchived, subscription commentCreated, subscription commentDeleted, subscription commentUnarchived, subscription commentUpdated, subscription cycleArchived, subscription cycleCreated, subscription cycleUpdated, subscription documentArchived, subscription documentContentCreated, subscription documentContentRevisionCreated, subscription documentContentRevisionDeleted, subscription documentContentRevisionUpdated, subscription documentContentUpdated, subscription documentCreated, subscription documentUnarchived, subscription documentUpdated, subscription draftCreated, subscription draftDeleted, subscription draftUpdated, subscription favoriteCreated, subscription favoriteDeleted, subscription favoriteUpdated, subscription initiativeCreated, subscription initiativeDeleted, subscription initiativeUpdated, subscription issueArchived, subscription issueCreated, subscription issueHistoryCreated, subscription issueHistoryUpdated, subscription issueLabelCreated, subscription issueLabelDeleted, subscription issueLabelUpdated, subscription issueRelationCreated, subscription issueRelationDeleted, subscription issueRelationUpdated, subscription issueUnarchived, subscription issueUpdated, subscription notificationArchived, subscription notificationCreated, subscription notificationDeleted, subscription notificationUnarchived, subscription notificationUpdated, subscription organizationUpdated, subscription projectArchived, subscription projectCreated, subscription projectLabelCreated, subscription projectLabelDeleted, subscription projectLabelUpdated, subscription projectUnarchived, subscription projectUpdateArchived, subscription projectUpdateCreated, subscription projectUpdateDeleted, subscription projectUpdateUpdated, subscription projectUpdated, subscription roadmapCreated, subscription roadmapDeleted, subscription roadmapUpdated, subscription teamCreated, subscription teamDeleted, subscription teamMembershipCreated, subscription teamMembershipDeleted, subscription teamMembershipUpdated, subscription teamUpdated, subscription userCreated, subscription userSettingsUpdated, subscription userUpdated, subscription workflowStateArchived, subscription workflowStateCreated, subscription workflowStateUpdated
- [x] `graphql` : champs jamais sélectionnés ([graphql] omit_fields) : Attachment.bodyData, Attachment.metadata, Attachment.source, AttachmentConnection.edges, Comment.agentSession, Comment.externalThread, Comment.syncedWith, CommentConnection.edges, CustomView.organization, CustomView.organizationViewPreferences, CustomView.userViewPreferences, CustomView.viewPreferencesValues, CustomViewConnection.edges, Customer.integration, CustomerConnection.edges, CustomerNeedConnection.edges, CustomerStatusConnection.edges, CustomerTierConnection.edges, CycleConnection.edges, Document.sharedWith, Document.teamPinnedResources, DocumentConnection.edges, DocumentSearchPayload.edges, DocumentSearchResult.metadata, DocumentSearchResult.sharedWith, DocumentSearchResult.teamPinnedResources, Emoji.organization, EmojiConnection.edges, ExternalUser.organization, ExternalUserConnection.edges, Initiative.integrationsSettings, Initiative.organization, InitiativeConnection.edges, InitiativeLabel.organization, InitiativeLabelConnection.edges, InitiativeRelationConnection.edges, InitiativeToProjectConnection.edges, InitiativeUpdateConnection.edges, Issue.favorite, Issue.syncedWith, IssueConnection.edges, IssueLabel.organization, IssueLabelConnection.edges, IssueRelationConnection.edges, IssueSearchPayload.edges, IssueSearchResult.favorite, IssueSearchResult.metadata, IssueSearchResult.syncedWith, Project.favorite, Project.integrationsSettings, Project.syncedWith, ProjectAttachment.metadata, ProjectAttachment.source, ProjectConnection.edges, ProjectLabel.organization, ProjectLabelConnection.edges, ProjectMilestoneConnection.edges, ProjectRelationConnection.edges, ProjectSearchPayload.edges, ProjectSearchResult.favorite, ProjectSearchResult.integrationsSettings, ProjectSearchResult.metadata, ProjectSearchResult.syncedWith, ProjectStatus.organization, ProjectStatusConnection.edges, ProjectUpdateConnection.edges, Team.cycleCalenderUrl, Team.integrationsSettings, Team.inviteHash, Team.organization, Team.pinnedResources, Team.resourceSections, Team.scimGroupName, Team.securitySettings, TeamConnection.edges, TeamMembershipConnection.edges, Template.organization, User.calendarHash, User.disableReason, User.gitHubUserId, User.inviteHash, User.organization, UserConnection.edges, WorkflowStateConnection.edges ; connexions imbriquées non sélectionnées ([graphql] skip_connections) : 40 types, à lire par leur propre requête ; documents GraphQL générés (champs scalaires et identifiants des objets liés, profondeur 2) : sélection à relire, champs à arguments obligatoires omis ; mutations dont la réussite est lue dans success ([graphql] success_field, style success_code) : 130 ; taille de page par défaut des connexions : first = 50 ([graphql] page_size) ; unions GraphQL non développées (fragments à écrire à la main) : AgentActivity.content, query.organizationInviteDetails
- [x] `i18n` : clés lyxal_i18n connect.linear.name, connect.linear.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : attachment_list.filter : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; comment_create.input.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; comment_list.filter : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; comment_update.input.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; custom_view_create.input.description : longueur admise 200000 (réglages [inputs.text_lengths]) ; custom_view_create.input.feedItemFilterData : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; custom_view_create.input.filterData : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; custom_view_create.input.initiativeFilterData : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; custom_view_create.input.projectFilterData : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; custom_view_list.filter : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; custom_view_update.input.description : longueur admise 200000 (réglages [inputs.text_lengths]) ; custom_view_update.input.feedItemFilterData : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; custom_view_update.input.filterData : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; custom_view_update.input.initiativeFilterData : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; custom_view_update.input.projectFilterData : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; customer_list.filter : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; customer_need_create.input.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; customer_need_list.filter : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; customer_need_update.input.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; customer_status_create.input.description : longueur admise 200000 (réglages [inputs.text_lengths]) ; customer_status_update.input.description : longueur admise 200000 (réglages [inputs.text_lengths]) ; customer_tier_create.input.description : longueur admise 200000 (réglages [inputs.text_lengths]) ; customer_tier_update.input.description : longueur admise 200000 (réglages [inputs.text_lengths]) ; cycle_list.filter : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; cycle_update.input.description : longueur admise 200000 (réglages [inputs.text_lengths]) ; document_create.input.content : longueur admise 200000 (réglages [inputs.text_lengths]) ; document_list.filter : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; document_search.filter : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; document_update.input.content : longueur admise 200000 (réglages [inputs.text_lengths]) ; emoji_list.filter : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; initiative_create.input.content : longueur admise 200000 (réglages [inputs.text_lengths]) ; initiative_create.input.description : longueur admise 200000 (réglages [inputs.text_lengths]) ; initiative_label_create.input.description : longueur admise 200000 (réglages [inputs.text_lengths]) ; initiative_label_list.filter : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; initiative_label_update.input.description : longueur admise 200000 (réglages [inputs.text_lengths]) ; initiative_list.filter : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; initiative_report_create.input.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; initiative_report_list.filter : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; initiative_report_update.input.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; initiative_update.input.content : longueur admise 200000 (réglages [inputs.text_lengths]) ; initiative_update.input.description : longueur admise 200000 (réglages [inputs.text_lengths]) ; issue_create.input.description : longueur admise 200000 (réglages [inputs.text_lengths]) ; issue_label_create.input.description : longueur admise 200000 (réglages [inputs.text_lengths]) ; issue_label_list.filter : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; issue_label_update.input.description : longueur admise 200000 (réglages [inputs.text_lengths]) ; issue_list.filter : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; issue_list.sort[].rootIssue.sort.assignee : objet de plus de 4 niveaux, taille sérialisée bornée ; issue_list.sort[].rootIssue.sort.completedAt : objet de plus de 4 niveaux, taille sérialisée bornée ; issue_list.sort[].rootIssue.sort.createdAt : objet de plus de 4 niveaux, taille sérialisée bornée ; issue_list.sort[].rootIssue.sort.customer : objet de plus de 4 niveaux, taille sérialisée bornée ; issue_list.sort[].rootIssue.sort.customerCount : objet de plus de 4 niveaux, taille sérialisée bornée ; issue_list.sort[].rootIssue.sort.customerImportantCount : objet de plus de 4 niveaux, taille sérialisée bornée ; issue_list.sort[].rootIssue.sort.customerRevenue : objet de plus de 4 niveaux, taille sérialisée bornée ; issue_list.sort[].rootIssue.sort.cycle : objet de plus de 4 niveaux, taille sérialisée bornée ; issue_list.sort[].rootIssue.sort.delegate : objet de plus de 4 niveaux, taille sérialisée bornée ; issue_list.sort[].rootIssue.sort.dueDate : objet de plus de 4 niveaux, taille sérialisée bornée ; issue_list.sort[].rootIssue.sort.estimate : objet de plus de 4 niveaux, taille sérialisée bornée ; issue_list.sort[].rootIssue.sort.label : objet de plus de 4 niveaux, taille sérialisée bornée ; issue_list.sort[].rootIssue.sort.labelGroup : objet de plus de 4 niveaux, taille sérialisée bornée ; issue_list.sort[].rootIssue.sort.linkCount : objet de plus de 4 niveaux, taille sérialisée bornée ; issue_list.sort[].rootIssue.sort.manual : objet de plus de 4 niveaux, taille sérialisée bornée ; issue_list.sort[].rootIssue.sort.milestone : objet de plus de 4 niveaux, taille sérialisée bornée ; issue_list.sort[].rootIssue.sort.priority : objet de plus de 4 niveaux, taille sérialisée bornée ; issue_list.sort[].rootIssue.sort.project : objet de plus de 4 niveaux, taille sérialisée bornée ; issue_list.sort[].rootIssue.sort.release : objet de plus de 4 niveaux, taille sérialisée bornée ; issue_list.sort[].rootIssue.sort.rootIssue : objet de plus de 4 niveaux, taille sérialisée bornée ; issue_list.sort[].rootIssue.sort.slaStatus : objet de plus de 4 niveaux, taille sérialisée bornée ; issue_list.sort[].rootIssue.sort.team : objet de plus de 4 niveaux, taille sérialisée bornée ; issue_list.sort[].rootIssue.sort.title : objet de plus de 4 niveaux, taille sérialisée bornée ; issue_list.sort[].rootIssue.sort.updatedAt : objet de plus de 4 niveaux, taille sérialisée bornée ; issue_list.sort[].rootIssue.sort.workflowState : objet de plus de 4 niveaux, taille sérialisée bornée ; issue_search.filter : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; issue_update.input.description : longueur admise 200000 (réglages [inputs.text_lengths]) ; project_create.input.content : longueur admise 200000 (réglages [inputs.text_lengths]) ; project_create.input.description : longueur admise 200000 (réglages [inputs.text_lengths]) ; project_label_create.input.description : longueur admise 200000 (réglages [inputs.text_lengths]) ; project_label_list.filter : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; project_label_update.input.description : longueur admise 200000 (réglages [inputs.text_lengths]) ; project_list.filter : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; project_milestone_create.input.description : longueur admise 200000 (réglages [inputs.text_lengths]) ; project_milestone_list.filter : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; project_milestone_update.input.description : longueur admise 200000 (réglages [inputs.text_lengths]) ; project_report_create.input.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; project_report_list.filter : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; project_report_update.input.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; project_status_create.input.description : longueur admise 200000 (réglages [inputs.text_lengths]) ; project_status_update.input.description : longueur admise 200000 (réglages [inputs.text_lengths]) ; project_update.input.content : longueur admise 200000 (réglages [inputs.text_lengths]) ; project_update.input.description : longueur admise 200000 (réglages [inputs.text_lengths]) ; scalaires GraphQL sans règle connue (taille sérialisée bornée) : JSON, JSONObject ; scalaires propres au schéma typés par [graphql.scalars] : DateTimeOrDuration (string), Duration (string), TimelessDate (string), TimelessDateOrDuration (string) ; team_create.input.description : longueur admise 200000 (réglages [inputs.text_lengths]) ; team_list.filter : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; team_update.input.description : longueur admise 200000 (réglages [inputs.text_lengths]) ; template_create.input.description : longueur admise 200000 (réglages [inputs.text_lengths]) ; template_search.filter : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; template_update.input.description : longueur admise 200000 (réglages [inputs.text_lengths]) ; user_list.filter : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; workflow_state_create.input.description : longueur admise 200000 (réglages [inputs.text_lengths]) ; workflow_state_list.filter : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; workflow_state_update.input.description : longueur admise 200000 (réglages [inputs.text_lengths])
- [x] `license` : licence de la spécification : MIT (texte recopié : specs/linear/LICENSE)
- [x] `rate_limit` : débit déclaré : {"burst": 20, "level": "connection", "per_second": 1} (documentation du service) et limites des réponses (4 Mio)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : attachment_delete, comment_delete, custom_view_delete, customer_delete, customer_merge, customer_need_delete, customer_status_delete, customer_tier_delete, document_delete, external_link_delete, initiative_delete, initiative_label_delete, initiative_label_remove, initiative_project_delete, initiative_relation_delete, issue_delete, issue_label_delete, issue_label_remove, issue_relation_delete, project_delete, project_label_delete, project_label_remove, project_milestone_delete, project_relation_delete, reaction_delete, team_delete, team_membership_delete, template_delete
