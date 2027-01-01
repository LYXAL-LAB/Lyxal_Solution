# Couverture du connecteur `github`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : GitHub v3 REST API, version `1.1.4` (OpenAPI 3.0.3)
* Empreinte de la spécification : `sha256:b3bed8edc0032a53f48c0ee90aa4f99a5895bf1b2123193f17e7554aadf0d6ec`
* Source : https://github.com/github/rest-api-description (descriptions/api.github.com/api.github.com.json, version 1.1.4, lue le 2026-12-05)
* Licence de la spécification : MIT (Copyright (c) 2020 GitHub), recopiée avec sa licence dans crates/lyxal_connect/specs/github/LICENSE.md
* Version du connecteur : `0.1.0`
* Opérations : 1191 générées, 97 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `actions` | `enterprise_action_cache_retention_limit_get` | `GET /enterprises/{enterprise}/actions/cache/retention-limit` | read | — | github |
| `actions` | `enterprise_action_cache_retention_limit_update` | `PUT /enterprises/{enterprise}/actions/cache/retention-limit` | write | — | github |
| `actions` | `enterprise_action_cache_storage_limit_get` | `GET /enterprises/{enterprise}/actions/cache/storage-limit` | read | — | github |
| `actions` | `enterprise_action_cache_storage_limit_update` | `PUT /enterprises/{enterprise}/actions/cache/storage-limit` | write | — | github |
| `actions` | `org_action_cache_usage_by_repository_list` | `GET /orgs/{org}/actions/cache/usage-by-repository` | read | link_header | github |
| `actions` | `org_action_cache_usage_get` | `GET /orgs/{org}/actions/cache/usage` | read | link_header | github |
| `actions` | `org_action_hosted_runner_create` | `POST /orgs/{org}/actions/hosted-runners` | write | — | github |
| `actions` | `org_action_hosted_runner_delete` | `DELETE /orgs/{org}/actions/hosted-runners/{hosted_runner_id}` | write | — | github |
| `actions` | `org_action_hosted_runner_get` | `GET /orgs/{org}/actions/hosted-runners/{hosted_runner_id}` | read | link_header | github |
| `actions` | `org_action_hosted_runner_image_custom_delete` | `DELETE /orgs/{org}/actions/hosted-runners/images/custom/{image_definition_id}` | write | — | github |
| `actions` | `org_action_hosted_runner_image_custom_get` | `GET /orgs/{org}/actions/hosted-runners/images/custom/{image_definition_id}` | read | — | github |
| `actions` | `org_action_hosted_runner_image_custom_list` | `GET /orgs/{org}/actions/hosted-runners/images/custom` | read | — | github |
| `actions` | `org_action_hosted_runner_image_custom_version_delete` | `DELETE /orgs/{org}/actions/hosted-runners/images/custom/{image_definition_id}/versions/{version}` | write | — | github |
| `actions` | `org_action_hosted_runner_image_custom_version_get` | `GET /orgs/{org}/actions/hosted-runners/images/custom/{image_definition_id}/versions/{version}` | read | — | github |
| `actions` | `org_action_hosted_runner_image_custom_version_list` | `GET /orgs/{org}/actions/hosted-runners/images/custom/{image_definition_id}/versions` | read | — | github |
| `actions` | `org_action_hosted_runner_image_github_owned_list` | `GET /orgs/{org}/actions/hosted-runners/images/github-owned` | read | — | github |
| `actions` | `org_action_hosted_runner_image_partner_list` | `GET /orgs/{org}/actions/hosted-runners/images/partner` | read | — | github |
| `actions` | `org_action_hosted_runner_limit_get` | `GET /orgs/{org}/actions/hosted-runners/limits` | read | — | github |
| `actions` | `org_action_hosted_runner_list` | `GET /orgs/{org}/actions/hosted-runners` | read | link_header | github |
| `actions` | `org_action_hosted_runner_machine_size_list` | `GET /orgs/{org}/actions/hosted-runners/machine-sizes` | read | — | github |
| `actions` | `org_action_hosted_runner_platform_list` | `GET /orgs/{org}/actions/hosted-runners/platforms` | read | — | github |
| `actions` | `org_action_hosted_runner_update` | `PATCH /orgs/{org}/actions/hosted-runners/{hosted_runner_id}` | write | — | github |
| `actions` | `org_action_permission_artifact_and_log_retention_get` | `GET /orgs/{org}/actions/permissions/artifact-and-log-retention` | read | — | github |
| `actions` | `org_action_permission_artifact_and_log_retention_update` | `PUT /orgs/{org}/actions/permissions/artifact-and-log-retention` | write | — | github |
| `actions` | `org_action_permission_fork_pr_contributor_approval_get` | `GET /orgs/{org}/actions/permissions/fork-pr-contributor-approval` | read | — | github |
| `actions` | `org_action_permission_fork_pr_contributor_approval_update` | `PUT /orgs/{org}/actions/permissions/fork-pr-contributor-approval` | write | — | github |
| `actions` | `org_action_permission_fork_pr_workflows_private_repo_get` | `GET /orgs/{org}/actions/permissions/fork-pr-workflows-private-repos` | read | — | github |
| `actions` | `org_action_permission_fork_pr_workflows_private_repo_update` | `PUT /orgs/{org}/actions/permissions/fork-pr-workflows-private-repos` | write | — | github |
| `actions` | `org_action_permission_get` | `GET /orgs/{org}/actions/permissions` | read | — | github |
| `actions` | `org_action_permission_repository_add` | `PUT /orgs/{org}/actions/permissions/repositories/{repository_id}` | write | — | github |
| `actions` | `org_action_permission_repository_list` | `GET /orgs/{org}/actions/permissions/repositories` | read | page_number | github |
| `actions` | `org_action_permission_repository_remove` | `DELETE /orgs/{org}/actions/permissions/repositories/{repository_id}` | write | — | github |
| `actions` | `org_action_permission_repository_set` | `PUT /orgs/{org}/actions/permissions/repositories` | write | — | github |
| `actions` | `org_action_permission_selected_action_get` | `GET /orgs/{org}/actions/permissions/selected-actions` | read | — | github |
| `actions` | `org_action_permission_selected_action_update` | `PUT /orgs/{org}/actions/permissions/selected-actions` | write | — | github |
| `actions` | `org_action_permission_self_hosted_runner_get` | `GET /orgs/{org}/actions/permissions/self-hosted-runners` | read | — | github |
| `actions` | `org_action_permission_self_hosted_runner_repository_add` | `PUT /orgs/{org}/actions/permissions/self-hosted-runners/repositories/{repository_id}` | write | — | github |
| `actions` | `org_action_permission_self_hosted_runner_repository_list` | `GET /orgs/{org}/actions/permissions/self-hosted-runners/repositories` | read | page_number | github |
| `actions` | `org_action_permission_self_hosted_runner_repository_remove` | `DELETE /orgs/{org}/actions/permissions/self-hosted-runners/repositories/{repository_id}` | write | — | github |
| `actions` | `org_action_permission_self_hosted_runner_repository_set` | `PUT /orgs/{org}/actions/permissions/self-hosted-runners/repositories` | write | — | github |
| `actions` | `org_action_permission_self_hosted_runner_update` | `PUT /orgs/{org}/actions/permissions/self-hosted-runners` | write | — | github |
| `actions` | `org_action_permission_update` | `PUT /orgs/{org}/actions/permissions` | write | — | github |
| `actions` | `org_action_permission_workflow_get` | `GET /orgs/{org}/actions/permissions/workflow` | read | — | github |
| `actions` | `org_action_permission_workflow_update` | `PUT /orgs/{org}/actions/permissions/workflow` | write | — | github |
| `actions` | `org_action_policy_create` | `POST /orgs/{org}/actions/policies` | write | — | github |
| `actions` | `org_action_policy_delete` | `DELETE /orgs/{org}/actions/policies/{policy_id}` | write | — | github |
| `actions` | `org_action_policy_get` | `GET /orgs/{org}/actions/policies/{policy_id}` | read | — | github |
| `actions` | `org_action_policy_list` | `GET /orgs/{org}/actions/policies` | read | page_number | github |
| `actions` | `org_action_policy_update` | `PUT /orgs/{org}/actions/policies/{policy_id}` | write | — | github |
| `actions` | `org_action_runner_delete` | `DELETE /orgs/{org}/actions/runners/{runner_id}` | write | — | github |
| `actions` | `org_action_runner_deprecation_get` | `GET /orgs/{org}/actions/runners/deprecations/{version}` | read | — | github |
| `actions` | `org_action_runner_download_list` | `GET /orgs/{org}/actions/runners/downloads` | read | — | github |
| `actions` | `org_action_runner_get` | `GET /orgs/{org}/actions/runners/{runner_id}` | read | — | github |
| `actions` | `org_action_runner_group_create` | `POST /orgs/{org}/actions/runner-groups` | write | — | github |
| `actions` | `org_action_runner_group_delete` | `DELETE /orgs/{org}/actions/runner-groups/{runner_group_id}` | write | — | github |
| `actions` | `org_action_runner_group_get` | `GET /orgs/{org}/actions/runner-groups/{runner_group_id}` | read | — | github |
| `actions` | `org_action_runner_group_hosted_runner_list` | `GET /orgs/{org}/actions/runner-groups/{runner_group_id}/hosted-runners` | read | link_header | github |
| `actions` | `org_action_runner_group_list` | `GET /orgs/{org}/actions/runner-groups` | read | page_number | github |
| `actions` | `org_action_runner_group_repository_add` | `PUT /orgs/{org}/actions/runner-groups/{runner_group_id}/repositories/{repository_id}` | write | — | github |
| `actions` | `org_action_runner_group_repository_list` | `GET /orgs/{org}/actions/runner-groups/{runner_group_id}/repositories` | read | page_number | github |
| `actions` | `org_action_runner_group_repository_remove` | `DELETE /orgs/{org}/actions/runner-groups/{runner_group_id}/repositories/{repository_id}` | write | — | github |
| `actions` | `org_action_runner_group_repository_set` | `PUT /orgs/{org}/actions/runner-groups/{runner_group_id}/repositories` | write | — | github |
| `actions` | `org_action_runner_group_runner_add` | `PUT /orgs/{org}/actions/runner-groups/{runner_group_id}/runners/{runner_id}` | write | — | github |
| `actions` | `org_action_runner_group_runner_list` | `GET /orgs/{org}/actions/runner-groups/{runner_group_id}/runners` | read | link_header | github |
| `actions` | `org_action_runner_group_runner_remove` | `DELETE /orgs/{org}/actions/runner-groups/{runner_group_id}/runners/{runner_id}` | write | — | github |
| `actions` | `org_action_runner_group_runner_set` | `PUT /orgs/{org}/actions/runner-groups/{runner_group_id}/runners` | write | — | github |
| `actions` | `org_action_runner_group_update` | `PATCH /orgs/{org}/actions/runner-groups/{runner_group_id}` | write | — | github |
| `actions` | `org_action_runner_label_add` | `POST /orgs/{org}/actions/runners/{runner_id}/labels` | write | — | github |
| `actions` | `org_action_runner_label_clear` | `DELETE /orgs/{org}/actions/runners/{runner_id}/labels` | write | — | github |
| `actions` | `org_action_runner_label_list` | `GET /orgs/{org}/actions/runners/{runner_id}/labels` | read | — | github |
| `actions` | `org_action_runner_label_remove` | `DELETE /orgs/{org}/actions/runners/{runner_id}/labels/{name}` | write | — | github |
| `actions` | `org_action_runner_label_set` | `PUT /orgs/{org}/actions/runners/{runner_id}/labels` | write | — | github |
| `actions` | `org_action_runner_list` | `GET /orgs/{org}/actions/runners` | read | link_header | github |
| `actions` | `org_action_secret_delete` | `DELETE /orgs/{org}/actions/secrets/{secret_name}` | write | — | github |
| `actions` | `org_action_secret_get` | `GET /orgs/{org}/actions/secrets/{secret_name}` | read | — | github |
| `actions` | `org_action_secret_list` | `GET /orgs/{org}/actions/secrets` | read | link_header | github |
| `actions` | `org_action_secret_public_key_get` | `GET /orgs/{org}/actions/secrets/public-key` | read | — | github |
| `actions` | `org_action_secret_repository_add` | `PUT /orgs/{org}/actions/secrets/{secret_name}/repositories/{repository_id}` | write | — | github |
| `actions` | `org_action_secret_repository_list` | `GET /orgs/{org}/actions/secrets/{secret_name}/repositories` | read | page_number | github |
| `actions` | `org_action_secret_repository_remove` | `DELETE /orgs/{org}/actions/secrets/{secret_name}/repositories/{repository_id}` | write | — | github |
| `actions` | `org_action_secret_repository_set` | `PUT /orgs/{org}/actions/secrets/{secret_name}/repositories` | write | — | github |
| `actions` | `org_action_secret_update` | `PUT /orgs/{org}/actions/secrets/{secret_name}` | write | — | github |
| `actions` | `org_action_variable_create` | `POST /orgs/{org}/actions/variables` | write | — | github |
| `actions` | `org_action_variable_delete` | `DELETE /orgs/{org}/actions/variables/{name}` | write | — | github |
| `actions` | `org_action_variable_get` | `GET /orgs/{org}/actions/variables/{name}` | read | — | github |
| `actions` | `org_action_variable_list` | `GET /orgs/{org}/actions/variables` | read | link_header | github |
| `actions` | `org_action_variable_repository_add` | `PUT /orgs/{org}/actions/variables/{name}/repositories/{repository_id}` | write | — | github |
| `actions` | `org_action_variable_repository_list` | `GET /orgs/{org}/actions/variables/{name}/repositories` | read | page_number | github |
| `actions` | `org_action_variable_repository_remove` | `DELETE /orgs/{org}/actions/variables/{name}/repositories/{repository_id}` | write | — | github |
| `actions` | `org_action_variable_repository_set` | `PUT /orgs/{org}/actions/variables/{name}/repositories` | write | — | github |
| `actions` | `org_action_variable_update` | `PATCH /orgs/{org}/actions/variables/{name}` | write | — | github |
| `actions` | `organization_action_cache_retention_limit_get` | `GET /organizations/{org}/actions/cache/retention-limit` | read | — | github |
| `actions` | `organization_action_cache_retention_limit_update` | `PUT /organizations/{org}/actions/cache/retention-limit` | write | — | github |
| `actions` | `organization_action_cache_storage_limit_get` | `GET /organizations/{org}/actions/cache/storage-limit` | read | — | github |
| `actions` | `organization_action_cache_storage_limit_update` | `PUT /organizations/{org}/actions/cache/storage-limit` | write | — | github |
| `actions` | `repo_action_artifact_delete` | `DELETE /repos/{owner}/{repo}/actions/artifacts/{artifact_id}` | write | — | github |
| `actions` | `repo_action_artifact_get` | `GET /repos/{owner}/{repo}/actions/artifacts/{artifact_id}` | read | — | github |
| `actions` | `repo_action_artifact_list` | `GET /repos/{owner}/{repo}/actions/artifacts` | read | link_header | github |
| `actions` | `repo_action_cache_delete` | `DELETE /repos/{owner}/{repo}/actions/caches/{cache_id}` | write | — | github |
| `actions` | `repo_action_cache_delete_by_key` | `DELETE /repos/{owner}/{repo}/actions/caches` | write | — | github |
| `actions` | `repo_action_cache_list` | `GET /repos/{owner}/{repo}/actions/caches` | read | link_header | github |
| `actions` | `repo_action_cache_retention_limit_get` | `GET /repos/{owner}/{repo}/actions/cache/retention-limit` | read | — | github |
| `actions` | `repo_action_cache_retention_limit_update` | `PUT /repos/{owner}/{repo}/actions/cache/retention-limit` | write | — | github |
| `actions` | `repo_action_cache_storage_limit_get` | `GET /repos/{owner}/{repo}/actions/cache/storage-limit` | read | — | github |
| `actions` | `repo_action_cache_storage_limit_update` | `PUT /repos/{owner}/{repo}/actions/cache/storage-limit` | write | — | github |
| `actions` | `repo_action_cache_usage_get` | `GET /repos/{owner}/{repo}/actions/cache/usage` | read | — | github |
| `actions` | `repo_action_concurrency_group_get` | `GET /repos/{owner}/{repo}/actions/concurrency_groups/{concurrency_group_name}` | read | — | github |
| `actions` | `repo_action_concurrency_group_list` | `GET /repos/{owner}/{repo}/actions/concurrency_groups` | read | link_header | github |
| `actions` | `repo_action_job_get` | `GET /repos/{owner}/{repo}/actions/jobs/{job_id}` | read | — | github |
| `actions` | `repo_action_job_rerun` | `POST /repos/{owner}/{repo}/actions/jobs/{job_id}/rerun` | write | — | github |
| `actions` | `repo_action_oidc_customization_sub_get` | `GET /repos/{owner}/{repo}/actions/oidc/customization/sub` | read | — | github |
| `actions` | `repo_action_oidc_customization_sub_update` | `PUT /repos/{owner}/{repo}/actions/oidc/customization/sub` | write | — | github |
| `actions` | `repo_action_organization_secret_list` | `GET /repos/{owner}/{repo}/actions/organization-secrets` | read | link_header | github |
| `actions` | `repo_action_organization_variable_list` | `GET /repos/{owner}/{repo}/actions/organization-variables` | read | link_header | github |
| `actions` | `repo_action_permission_access_get` | `GET /repos/{owner}/{repo}/actions/permissions/access` | read | — | github |
| `actions` | `repo_action_permission_access_update` | `PUT /repos/{owner}/{repo}/actions/permissions/access` | write | — | github |
| `actions` | `repo_action_permission_artifact_and_log_retention_get` | `GET /repos/{owner}/{repo}/actions/permissions/artifact-and-log-retention` | read | — | github |
| `actions` | `repo_action_permission_artifact_and_log_retention_update` | `PUT /repos/{owner}/{repo}/actions/permissions/artifact-and-log-retention` | write | — | github |
| `actions` | `repo_action_permission_fork_pr_contributor_approval_get` | `GET /repos/{owner}/{repo}/actions/permissions/fork-pr-contributor-approval` | read | — | github |
| `actions` | `repo_action_permission_fork_pr_contributor_approval_update` | `PUT /repos/{owner}/{repo}/actions/permissions/fork-pr-contributor-approval` | write | — | github |
| `actions` | `repo_action_permission_fork_pr_workflows_private_repo_get` | `GET /repos/{owner}/{repo}/actions/permissions/fork-pr-workflows-private-repos` | read | — | github |
| `actions` | `repo_action_permission_fork_pr_workflows_private_repo_update` | `PUT /repos/{owner}/{repo}/actions/permissions/fork-pr-workflows-private-repos` | write | — | github |
| `actions` | `repo_action_permission_get` | `GET /repos/{owner}/{repo}/actions/permissions` | read | — | github |
| `actions` | `repo_action_permission_selected_action_get` | `GET /repos/{owner}/{repo}/actions/permissions/selected-actions` | read | — | github |
| `actions` | `repo_action_permission_selected_action_update` | `PUT /repos/{owner}/{repo}/actions/permissions/selected-actions` | write | — | github |
| `actions` | `repo_action_permission_update` | `PUT /repos/{owner}/{repo}/actions/permissions` | write | — | github |
| `actions` | `repo_action_permission_workflow_get` | `GET /repos/{owner}/{repo}/actions/permissions/workflow` | read | — | github |
| `actions` | `repo_action_permission_workflow_update` | `PUT /repos/{owner}/{repo}/actions/permissions/workflow` | write | — | github |
| `actions` | `repo_action_policy_create` | `POST /repos/{owner}/{repo}/actions/policies` | write | — | github |
| `actions` | `repo_action_policy_delete` | `DELETE /repos/{owner}/{repo}/actions/policies/{policy_id}` | write | — | github |
| `actions` | `repo_action_policy_get` | `GET /repos/{owner}/{repo}/actions/policies/{policy_id}` | read | — | github |
| `actions` | `repo_action_policy_list` | `GET /repos/{owner}/{repo}/actions/policies` | read | page_number | github |
| `actions` | `repo_action_policy_update` | `PUT /repos/{owner}/{repo}/actions/policies/{policy_id}` | write | — | github |
| `actions` | `repo_action_run_approval_list` | `GET /repos/{owner}/{repo}/actions/runs/{run_id}/approvals` | read | — | github |
| `actions` | `repo_action_run_approve` | `POST /repos/{owner}/{repo}/actions/runs/{run_id}/approve` | write | — | github |
| `actions` | `repo_action_run_artifact_list` | `GET /repos/{owner}/{repo}/actions/runs/{run_id}/artifacts` | read | link_header | github |
| `actions` | `repo_action_run_attempt_get` | `GET /repos/{owner}/{repo}/actions/runs/{run_id}/attempts/{attempt_number}` | read | — | github |
| `actions` | `repo_action_run_attempt_job_list` | `GET /repos/{owner}/{repo}/actions/runs/{run_id}/attempts/{attempt_number}/jobs` | read | link_header | github |
| `actions` | `repo_action_run_cancel` | `POST /repos/{owner}/{repo}/actions/runs/{run_id}/cancel` | write | — | github |
| `actions` | `repo_action_run_concurrency_group_list` | `GET /repos/{owner}/{repo}/actions/runs/{run_id}/concurrency_groups` | read | link_header | github |
| `actions` | `repo_action_run_delete` | `DELETE /repos/{owner}/{repo}/actions/runs/{run_id}` | write | — | github |
| `actions` | `repo_action_run_deployment_protection_rule_review` | `POST /repos/{owner}/{repo}/actions/runs/{run_id}/deployment_protection_rule` | write | — | github |
| `actions` | `repo_action_run_force_cancel` | `POST /repos/{owner}/{repo}/actions/runs/{run_id}/force-cancel` | write | — | github |
| `actions` | `repo_action_run_get` | `GET /repos/{owner}/{repo}/actions/runs/{run_id}` | read | — | github |
| `actions` | `repo_action_run_job_list` | `GET /repos/{owner}/{repo}/actions/runs/{run_id}/jobs` | read | link_header | github |
| `actions` | `repo_action_run_list` | `GET /repos/{owner}/{repo}/actions/runs` | read | link_header | github |
| `actions` | `repo_action_run_log_delete` | `DELETE /repos/{owner}/{repo}/actions/runs/{run_id}/logs` | write | — | github |
| `actions` | `repo_action_run_pending_deployment_list` | `GET /repos/{owner}/{repo}/actions/runs/{run_id}/pending_deployments` | read | — | github |
| `actions` | `repo_action_run_pending_deployment_review` | `POST /repos/{owner}/{repo}/actions/runs/{run_id}/pending_deployments` | write | — | github |
| `actions` | `repo_action_run_rerun` | `POST /repos/{owner}/{repo}/actions/runs/{run_id}/rerun` | write | — | github |
| `actions` | `repo_action_run_rerun_failed_jobs` | `POST /repos/{owner}/{repo}/actions/runs/{run_id}/rerun-failed-jobs` | write | — | github |
| `actions` | `repo_action_run_timing_get` | `GET /repos/{owner}/{repo}/actions/runs/{run_id}/timing` | read | — | github |
| `actions` | `repo_action_runner_delete` | `DELETE /repos/{owner}/{repo}/actions/runners/{runner_id}` | write | — | github |
| `actions` | `repo_action_runner_deprecation_get` | `GET /repos/{owner}/{repo}/actions/runners/deprecations/{version}` | read | — | github |
| `actions` | `repo_action_runner_download_list` | `GET /repos/{owner}/{repo}/actions/runners/downloads` | read | — | github |
| `actions` | `repo_action_runner_get` | `GET /repos/{owner}/{repo}/actions/runners/{runner_id}` | read | — | github |
| `actions` | `repo_action_runner_label_add` | `POST /repos/{owner}/{repo}/actions/runners/{runner_id}/labels` | write | — | github |
| `actions` | `repo_action_runner_label_clear` | `DELETE /repos/{owner}/{repo}/actions/runners/{runner_id}/labels` | write | — | github |
| `actions` | `repo_action_runner_label_list` | `GET /repos/{owner}/{repo}/actions/runners/{runner_id}/labels` | read | — | github |
| `actions` | `repo_action_runner_label_remove` | `DELETE /repos/{owner}/{repo}/actions/runners/{runner_id}/labels/{name}` | write | — | github |
| `actions` | `repo_action_runner_label_set` | `PUT /repos/{owner}/{repo}/actions/runners/{runner_id}/labels` | write | — | github |
| `actions` | `repo_action_runner_list` | `GET /repos/{owner}/{repo}/actions/runners` | read | link_header | github |
| `actions` | `repo_action_secret_delete` | `DELETE /repos/{owner}/{repo}/actions/secrets/{secret_name}` | write | — | github |
| `actions` | `repo_action_secret_get` | `GET /repos/{owner}/{repo}/actions/secrets/{secret_name}` | read | — | github |
| `actions` | `repo_action_secret_list` | `GET /repos/{owner}/{repo}/actions/secrets` | read | link_header | github |
| `actions` | `repo_action_secret_public_key_get` | `GET /repos/{owner}/{repo}/actions/secrets/public-key` | read | — | github |
| `actions` | `repo_action_secret_update` | `PUT /repos/{owner}/{repo}/actions/secrets/{secret_name}` | write | — | github |
| `actions` | `repo_action_variable_create` | `POST /repos/{owner}/{repo}/actions/variables` | write | — | github |
| `actions` | `repo_action_variable_delete` | `DELETE /repos/{owner}/{repo}/actions/variables/{name}` | write | — | github |
| `actions` | `repo_action_variable_get` | `GET /repos/{owner}/{repo}/actions/variables/{name}` | read | — | github |
| `actions` | `repo_action_variable_list` | `GET /repos/{owner}/{repo}/actions/variables` | read | link_header | github |
| `actions` | `repo_action_variable_update` | `PATCH /repos/{owner}/{repo}/actions/variables/{name}` | write | — | github |
| `actions` | `repo_action_workflow_disable` | `PUT /repos/{owner}/{repo}/actions/workflows/{workflow_id}/disable` | write | — | github |
| `actions` | `repo_action_workflow_dispatch` | `POST /repos/{owner}/{repo}/actions/workflows/{workflow_id}/dispatches` | write | — | github |
| `actions` | `repo_action_workflow_enable` | `PUT /repos/{owner}/{repo}/actions/workflows/{workflow_id}/enable` | write | — | github |
| `actions` | `repo_action_workflow_get` | `GET /repos/{owner}/{repo}/actions/workflows/{workflow_id}` | read | — | github |
| `actions` | `repo_action_workflow_list` | `GET /repos/{owner}/{repo}/actions/workflows` | read | link_header | github |
| `actions` | `repo_action_workflow_run_list` | `GET /repos/{owner}/{repo}/actions/workflows/{workflow_id}/runs` | read | link_header | github |
| `actions` | `repo_action_workflow_timing_get` | `GET /repos/{owner}/{repo}/actions/workflows/{workflow_id}/timing` | read | — | github |
| `actions` | `repo_environment_secret_delete` | `DELETE /repos/{owner}/{repo}/environments/{environment_name}/secrets/{secret_name}` | write | — | github |
| `actions` | `repo_environment_secret_get` | `GET /repos/{owner}/{repo}/environments/{environment_name}/secrets/{secret_name}` | read | — | github |
| `actions` | `repo_environment_secret_list` | `GET /repos/{owner}/{repo}/environments/{environment_name}/secrets` | read | link_header | github |
| `actions` | `repo_environment_secret_public_key_get` | `GET /repos/{owner}/{repo}/environments/{environment_name}/secrets/public-key` | read | — | github |
| `actions` | `repo_environment_secret_update` | `PUT /repos/{owner}/{repo}/environments/{environment_name}/secrets/{secret_name}` | write | — | github |
| `actions` | `repo_environment_variable_create` | `POST /repos/{owner}/{repo}/environments/{environment_name}/variables` | write | — | github |
| `actions` | `repo_environment_variable_delete` | `DELETE /repos/{owner}/{repo}/environments/{environment_name}/variables/{name}` | write | — | github |
| `actions` | `repo_environment_variable_get` | `GET /repos/{owner}/{repo}/environments/{environment_name}/variables/{name}` | read | — | github |
| `actions` | `repo_environment_variable_list` | `GET /repos/{owner}/{repo}/environments/{environment_name}/variables` | read | link_header | github |
| `actions` | `repo_environment_variable_update` | `PATCH /repos/{owner}/{repo}/environments/{environment_name}/variables/{name}` | write | — | github |
| `activity` | `event_list` | `GET /events` | read | page_number | github |
| `activity` | `network_event_list` | `GET /networks/{owner}/{repo}/events` | read | page_number | github |
| `activity` | `notification_list` | `GET /notifications` | read | link_header | github |
| `activity` | `notification_mark_read` | `PUT /notifications` | write | — | github |
| `activity` | `notification_thread_get` | `GET /notifications/threads/{thread_id}` | read | — | github |
| `activity` | `notification_thread_mark_done` | `DELETE /notifications/threads/{thread_id}` | write | — | github |
| `activity` | `notification_thread_mark_read` | `PATCH /notifications/threads/{thread_id}` | write | — | github |
| `activity` | `notification_thread_subscription_delete` | `DELETE /notifications/threads/{thread_id}/subscription` | write | — | github |
| `activity` | `notification_thread_subscription_get` | `GET /notifications/threads/{thread_id}/subscription` | read | — | github |
| `activity` | `notification_thread_subscription_set` | `PUT /notifications/threads/{thread_id}/subscription` | write | — | github |
| `activity` | `org_event_list` | `GET /orgs/{org}/events` | read | page_number | github |
| `activity` | `repo_event_list` | `GET /repos/{owner}/{repo}/events` | read | page_number | github |
| `activity` | `repo_notification_list` | `GET /repos/{owner}/{repo}/notifications` | read | link_header | github |
| `activity` | `repo_notification_mark_read` | `PUT /repos/{owner}/{repo}/notifications` | write | — | github |
| `activity` | `repo_stargazer_count_get` | `GET /repos/{owner}/{repo}/stargazers/count` | read | — | github |
| `activity` | `repo_stargazer_history_get` | `GET /repos/{owner}/{repo}/stargazers/history` | read | link_header | github |
| `activity` | `repo_stargazer_list` | `GET /repos/{owner}/{repo}/stargazers` | read | link_header | github |
| `activity` | `repo_subscriber_list` | `GET /repos/{owner}/{repo}/subscribers` | read | link_header | github |
| `activity` | `repo_subscription_delete` | `DELETE /repos/{owner}/{repo}/subscription` | write | — | github |
| `activity` | `repo_subscription_get` | `GET /repos/{owner}/{repo}/subscription` | read | — | github |
| `activity` | `repo_subscription_set` | `PUT /repos/{owner}/{repo}/subscription` | write | — | github |
| `activity` | `user_starred_add` | `PUT /user/starred/{owner}/{repo}` | write | — | github |
| `activity` | `user_starred_check` | `GET /user/starred/{owner}/{repo}` | read | — | github |
| `activity` | `user_starred_list` | `GET /user/starred` | read | link_header | github |
| `activity` | `user_starred_remove` | `DELETE /user/starred/{owner}/{repo}` | write | — | github |
| `activity` | `user_subscription_list` | `GET /user/subscriptions` | read | link_header | github |
| `activity` | `users_event_list` | `GET /users/{username}/events` | read | page_number | github |
| `activity` | `users_event_org_list` | `GET /users/{username}/events/orgs/{org}` | read | page_number | github |
| `activity` | `users_event_public_list` | `GET /users/{username}/events/public` | read | page_number | github |
| `activity` | `users_received_event_list` | `GET /users/{username}/received_events` | read | page_number | github |
| `activity` | `users_received_event_public_list` | `GET /users/{username}/received_events/public` | read | page_number | github |
| `activity` | `users_starred_list` | `GET /users/{username}/starred` | read | link_header | github |
| `activity` | `users_subscription_list` | `GET /users/{username}/subscriptions` | read | link_header | github |
| `agent_automations` | `agent_automation_list` | `GET /agents/automations` | read | link_header | github |
| `agent_automations` | `agent_repo_automation_available_tool_list` | `GET /agents/repos/{owner}/{repo}/automations/available-tools` | read | — | github |
| `agent_automations` | `agent_repo_automation_available_trigger_list` | `GET /agents/repos/{owner}/{repo}/automations/available-triggers` | read | — | github |
| `agent_automations` | `agent_repo_automation_create` | `POST /agents/repos/{owner}/{repo}/automations` | write | — | github |
| `agent_automations` | `agent_repo_automation_delete` | `DELETE /agents/repos/{owner}/{repo}/automations/{automation_id}` | write | — | github |
| `agent_automations` | `agent_repo_automation_get` | `GET /agents/repos/{owner}/{repo}/automations/{automation_id}` | read | — | github |
| `agent_automations` | `agent_repo_automation_list` | `GET /agents/repos/{owner}/{repo}/automations` | read | link_header | github |
| `agent_automations` | `agent_repo_automation_revision_get` | `GET /agents/repos/{owner}/{repo}/automations/{automation_id}/revisions/{revision_id}` | read | — | github |
| `agent_automations` | `agent_repo_automation_revision_list` | `GET /agents/repos/{owner}/{repo}/automations/{automation_id}/revisions` | read | link_header | github |
| `agent_automations` | `agent_repo_automation_run` | `POST /agents/repos/{owner}/{repo}/automations/{automation_id}/tasks` | write | — | github |
| `agent_automations` | `agent_repo_automation_tag_attach` | `PUT /agents/repos/{owner}/{repo}/automations/{automation_id}/tags/{tag_id}` | write | — | github |
| `agent_automations` | `agent_repo_automation_tag_create` | `POST /agents/repos/{owner}/{repo}/automation-tags` | write | — | github |
| `agent_automations` | `agent_repo_automation_tag_delete` | `DELETE /agents/repos/{owner}/{repo}/automation-tags/{tag_id}` | write | — | github |
| `agent_automations` | `agent_repo_automation_tag_detach` | `DELETE /agents/repos/{owner}/{repo}/automations/{automation_id}/tags/{tag_id}` | write | — | github |
| `agent_automations` | `agent_repo_automation_tag_get` | `GET /agents/repos/{owner}/{repo}/automation-tags/{tag_id}` | read | — | github |
| `agent_automations` | `agent_repo_automation_tag_list` | `GET /agents/repos/{owner}/{repo}/automation-tags` | read | link_header | github |
| `agent_automations` | `agent_repo_automation_tag_update` | `PATCH /agents/repos/{owner}/{repo}/automation-tags/{tag_id}` | write | — | github |
| `agent_automations` | `agent_repo_automation_task_list` | `GET /agents/repos/{owner}/{repo}/automations/{automation_id}/tasks` | read | link_header | github |
| `agent_automations` | `agent_repo_automation_update` | `PATCH /agents/repos/{owner}/{repo}/automations/{automation_id}` | write | — | github |
| `agent_merge` | `agent_repo_pull_agent_merge_delete` | `DELETE /agents/repos/{owner}/{repo}/pulls/{pull_number}/agent-merge` | write | — | github |
| `agent_merge` | `agent_repo_pull_agent_merge_get` | `GET /agents/repos/{owner}/{repo}/pulls/{pull_number}/agent-merge` | read | — | github |
| `agent_merge` | `agent_repo_pull_agent_merge_update` | `PUT /agents/repos/{owner}/{repo}/pulls/{pull_number}/agent-merge` | write | — | github |
| `agent_tasks` | `agent_repo_task_create` | `POST /agents/repos/{owner}/{repo}/tasks` | write | — | github |
| `agent_tasks` | `agent_repo_task_get` | `GET /agents/repos/{owner}/{repo}/tasks/{task_id}` | read | — | github |
| `agent_tasks` | `agent_repo_task_list` | `GET /agents/repos/{owner}/{repo}/tasks` | read | link_header | github |
| `agent_tasks` | `agent_task_get` | `GET /agents/tasks/{task_id}` | read | — | github |
| `agent_tasks` | `agent_task_list` | `GET /agents/tasks` | read | link_header | github |
| `agents` | `org_agent_secret_delete` | `DELETE /orgs/{org}/agents/secrets/{secret_name}` | write | — | github |
| `agents` | `org_agent_secret_get` | `GET /orgs/{org}/agents/secrets/{secret_name}` | read | — | github |
| `agents` | `org_agent_secret_list` | `GET /orgs/{org}/agents/secrets` | read | link_header | github |
| `agents` | `org_agent_secret_public_key_get` | `GET /orgs/{org}/agents/secrets/public-key` | read | — | github |
| `agents` | `org_agent_secret_repository_add` | `PUT /orgs/{org}/agents/secrets/{secret_name}/repositories/{repository_id}` | write | — | github |
| `agents` | `org_agent_secret_repository_list` | `GET /orgs/{org}/agents/secrets/{secret_name}/repositories` | read | page_number | github |
| `agents` | `org_agent_secret_repository_remove` | `DELETE /orgs/{org}/agents/secrets/{secret_name}/repositories/{repository_id}` | write | — | github |
| `agents` | `org_agent_secret_repository_set` | `PUT /orgs/{org}/agents/secrets/{secret_name}/repositories` | write | — | github |
| `agents` | `org_agent_secret_update` | `PUT /orgs/{org}/agents/secrets/{secret_name}` | write | — | github |
| `agents` | `org_agent_variable_create` | `POST /orgs/{org}/agents/variables` | write | — | github |
| `agents` | `org_agent_variable_delete` | `DELETE /orgs/{org}/agents/variables/{name}` | write | — | github |
| `agents` | `org_agent_variable_get` | `GET /orgs/{org}/agents/variables/{name}` | read | — | github |
| `agents` | `org_agent_variable_list` | `GET /orgs/{org}/agents/variables` | read | link_header | github |
| `agents` | `org_agent_variable_repository_add` | `PUT /orgs/{org}/agents/variables/{name}/repositories/{repository_id}` | write | — | github |
| `agents` | `org_agent_variable_repository_list` | `GET /orgs/{org}/agents/variables/{name}/repositories` | read | page_number | github |
| `agents` | `org_agent_variable_repository_remove` | `DELETE /orgs/{org}/agents/variables/{name}/repositories/{repository_id}` | write | — | github |
| `agents` | `org_agent_variable_repository_set` | `PUT /orgs/{org}/agents/variables/{name}/repositories` | write | — | github |
| `agents` | `org_agent_variable_update` | `PATCH /orgs/{org}/agents/variables/{name}` | write | — | github |
| `agents` | `repo_agent_organization_secret_list` | `GET /repos/{owner}/{repo}/agents/organization-secrets` | read | link_header | github |
| `agents` | `repo_agent_organization_variable_list` | `GET /repos/{owner}/{repo}/agents/organization-variables` | read | link_header | github |
| `agents` | `repo_agent_secret_delete` | `DELETE /repos/{owner}/{repo}/agents/secrets/{secret_name}` | write | — | github |
| `agents` | `repo_agent_secret_get` | `GET /repos/{owner}/{repo}/agents/secrets/{secret_name}` | read | — | github |
| `agents` | `repo_agent_secret_list` | `GET /repos/{owner}/{repo}/agents/secrets` | read | link_header | github |
| `agents` | `repo_agent_secret_public_key_get` | `GET /repos/{owner}/{repo}/agents/secrets/public-key` | read | — | github |
| `agents` | `repo_agent_secret_update` | `PUT /repos/{owner}/{repo}/agents/secrets/{secret_name}` | write | — | github |
| `agents` | `repo_agent_variable_create` | `POST /repos/{owner}/{repo}/agents/variables` | write | — | github |
| `agents` | `repo_agent_variable_delete` | `DELETE /repos/{owner}/{repo}/agents/variables/{name}` | write | — | github |
| `agents` | `repo_agent_variable_get` | `GET /repos/{owner}/{repo}/agents/variables/{name}` | read | — | github |
| `agents` | `repo_agent_variable_list` | `GET /repos/{owner}/{repo}/agents/variables` | read | link_header | github |
| `agents` | `repo_agent_variable_update` | `PATCH /repos/{owner}/{repo}/agents/variables/{name}` | write | — | github |
| `apps` | `app_get` | `GET /apps/{app_slug}` | read | — | github |
| `apps` | `installation_repository_list` | `GET /installation/repositories` | read | link_header | github |
| `apps` | `org_installation_get` | `GET /orgs/{org}/installation` | read | — | github |
| `apps` | `repo_installation_get` | `GET /repos/{owner}/{repo}/installation` | read | — | github |
| `apps` | `user_installation_list` | `GET /user/installations` | read | link_header | github |
| `apps` | `user_installation_repository_add` | `PUT /user/installations/{installation_id}/repositories/{repository_id}` | write | — | github |
| `apps` | `user_installation_repository_list` | `GET /user/installations/{installation_id}/repositories` | read | link_header | github |
| `apps` | `user_installation_repository_remove` | `DELETE /user/installations/{installation_id}/repositories/{repository_id}` | write | — | github |
| `apps` | `user_marketplace_purchase_list` | `GET /user/marketplace_purchases` | read | link_header | github |
| `apps` | `user_marketplace_purchase_stubbed_list` | `GET /user/marketplace_purchases/stubbed` | read | link_header | github |
| `apps` | `users_installation_get` | `GET /users/{username}/installation` | read | — | github |
| `billing` | `organization_setting_billing_ai_credit_usage_get` | `GET /organizations/{org}/settings/billing/ai_credit/usage` | read | — | github |
| `billing` | `organization_setting_billing_budget_create` | `POST /organizations/{org}/settings/billing/budgets` | write | — | github |
| `billing` | `organization_setting_billing_budget_delete` | `DELETE /organizations/{org}/settings/billing/budgets/{budget_id}` | write | — | github |
| `billing` | `organization_setting_billing_budget_get` | `GET /organizations/{org}/settings/billing/budgets/{budget_id}` | read | — | github |
| `billing` | `organization_setting_billing_budget_list` | `GET /organizations/{org}/settings/billing/budgets` | read | page_number | github |
| `billing` | `organization_setting_billing_budget_update` | `PATCH /organizations/{org}/settings/billing/budgets/{budget_id}` | write | — | github |
| `billing` | `organization_setting_billing_premium_request_usage_get` | `GET /organizations/{org}/settings/billing/premium_request/usage` | read | — | github |
| `billing` | `organization_setting_billing_usage_get` | `GET /organizations/{org}/settings/billing/usage` | read | — | github |
| `billing` | `organization_setting_billing_usage_summary_get` | `GET /organizations/{org}/settings/billing/usage/summary` | read | — | github |
| `billing` | `users_setting_billing_ai_credit_usage_get` | `GET /users/{username}/settings/billing/ai_credit/usage` | read | — | github |
| `billing` | `users_setting_billing_premium_request_usage_get` | `GET /users/{username}/settings/billing/premium_request/usage` | read | — | github |
| `billing` | `users_setting_billing_usage_get` | `GET /users/{username}/settings/billing/usage` | read | — | github |
| `billing` | `users_setting_billing_usage_summary_get` | `GET /users/{username}/settings/billing/usage/summary` | read | — | github |
| `campaigns` | `org_campaign_create` | `POST /orgs/{org}/campaigns` | write | — | github |
| `campaigns` | `org_campaign_delete` | `DELETE /orgs/{org}/campaigns/{campaign_number}` | write | — | github |
| `campaigns` | `org_campaign_get` | `GET /orgs/{org}/campaigns/{campaign_number}` | read | — | github |
| `campaigns` | `org_campaign_list` | `GET /orgs/{org}/campaigns` | read | link_header | github |
| `campaigns` | `org_campaign_update` | `PATCH /orgs/{org}/campaigns/{campaign_number}` | write | — | github |
| `checks` | `repo_check_run_annotation_list` | `GET /repos/{owner}/{repo}/check-runs/{check_run_id}/annotations` | read | link_header | github |
| `checks` | `repo_check_run_create` | `POST /repos/{owner}/{repo}/check-runs` | write | — | github |
| `checks` | `repo_check_run_get` | `GET /repos/{owner}/{repo}/check-runs/{check_run_id}` | read | — | github |
| `checks` | `repo_check_run_rerequest` | `POST /repos/{owner}/{repo}/check-runs/{check_run_id}/rerequest` | write | — | github |
| `checks` | `repo_check_run_update` | `PATCH /repos/{owner}/{repo}/check-runs/{check_run_id}` | write | — | github |
| `checks` | `repo_check_suite_check_run_list` | `GET /repos/{owner}/{repo}/check-suites/{check_suite_id}/check-runs` | read | link_header | github |
| `checks` | `repo_check_suite_create` | `POST /repos/{owner}/{repo}/check-suites` | write | — | github |
| `checks` | `repo_check_suite_get` | `GET /repos/{owner}/{repo}/check-suites/{check_suite_id}` | read | — | github |
| `checks` | `repo_check_suite_preference_update` | `PATCH /repos/{owner}/{repo}/check-suites/preferences` | write | — | github |
| `checks` | `repo_check_suite_rerequest` | `POST /repos/{owner}/{repo}/check-suites/{check_suite_id}/rerequest` | write | — | github |
| `checks` | `repo_commit_check_run_list` | `GET /repos/{owner}/{repo}/commits/{ref}/check-runs` | read | link_header | github |
| `checks` | `repo_commit_check_suite_list` | `GET /repos/{owner}/{repo}/commits/{ref}/check-suites` | read | link_header | github |
| `code_quality` | `repo_code_quality_finding_get` | `GET /repos/{owner}/{repo}/code-quality/findings/{finding_number}` | read | — | github |
| `code_quality` | `repo_code_quality_finding_list` | `GET /repos/{owner}/{repo}/code-quality/findings` | read | link_header | github |
| `code_quality` | `repo_code_quality_setup_get` | `GET /repos/{owner}/{repo}/code-quality/setup` | read | — | github |
| `code_quality` | `repo_code_quality_setup_update` | `PATCH /repos/{owner}/{repo}/code-quality/setup` | write | — | github |
| `code_scanning` | `org_code_scanning_ai_scan_get` | `GET /orgs/{org}/code-scanning/ai-scan` | read | — | github |
| `code_scanning` | `org_code_scanning_ai_scan_update` | `PATCH /orgs/{org}/code-scanning/ai-scan` | write | — | github |
| `code_scanning` | `org_code_scanning_alert_list` | `GET /orgs/{org}/code-scanning/alerts` | read | link_header | github |
| `code_scanning` | `repo_code_scanning_ai_scan_get` | `GET /repos/{owner}/{repo}/code-scanning/ai-scan` | read | — | github |
| `code_scanning` | `repo_code_scanning_ai_scan_update` | `PATCH /repos/{owner}/{repo}/code-scanning/ai-scan` | write | — | github |
| `code_scanning` | `repo_code_scanning_alert_autofix_commit_create` | `POST /repos/{owner}/{repo}/code-scanning/alerts/{alert_number}/autofix/commits` | write | — | github |
| `code_scanning` | `repo_code_scanning_alert_autofix_create` | `POST /repos/{owner}/{repo}/code-scanning/alerts/{alert_number}/autofix` | write | — | github |
| `code_scanning` | `repo_code_scanning_alert_autofix_get` | `GET /repos/{owner}/{repo}/code-scanning/alerts/{alert_number}/autofix` | read | — | github |
| `code_scanning` | `repo_code_scanning_alert_get` | `GET /repos/{owner}/{repo}/code-scanning/alerts/{alert_number}` | read | — | github |
| `code_scanning` | `repo_code_scanning_alert_instance_list` | `GET /repos/{owner}/{repo}/code-scanning/alerts/{alert_number}/instances` | read | page_number | github |
| `code_scanning` | `repo_code_scanning_alert_list` | `GET /repos/{owner}/{repo}/code-scanning/alerts` | read | link_header | github |
| `code_scanning` | `repo_code_scanning_alert_update` | `PATCH /repos/{owner}/{repo}/code-scanning/alerts/{alert_number}` | write | — | github |
| `code_scanning` | `repo_code_scanning_analysis_delete` | `DELETE /repos/{owner}/{repo}/code-scanning/analyses/{analysis_id}` | write | — | github |
| `code_scanning` | `repo_code_scanning_analysis_get` | `GET /repos/{owner}/{repo}/code-scanning/analyses/{analysis_id}` | read | — | github |
| `code_scanning` | `repo_code_scanning_analysis_list` | `GET /repos/{owner}/{repo}/code-scanning/analyses` | read | page_number | github |
| `code_scanning` | `repo_code_scanning_codeql_database_delete` | `DELETE /repos/{owner}/{repo}/code-scanning/codeql/databases/{language}` | write | — | github |
| `code_scanning` | `repo_code_scanning_codeql_database_get` | `GET /repos/{owner}/{repo}/code-scanning/codeql/databases/{language}` | read | — | github |
| `code_scanning` | `repo_code_scanning_codeql_database_list` | `GET /repos/{owner}/{repo}/code-scanning/codeql/databases` | read | — | github |
| `code_scanning` | `repo_code_scanning_codeql_variant_analysis_create` | `POST /repos/{owner}/{repo}/code-scanning/codeql/variant-analyses` | write | — | github |
| `code_scanning` | `repo_code_scanning_codeql_variant_analysis_get` | `GET /repos/{owner}/{repo}/code-scanning/codeql/variant-analyses/{codeql_variant_analysis_id}` | read | — | github |
| `code_scanning` | `repo_code_scanning_codeql_variant_analysis_repo_get` | `GET /repos/{owner}/{repo}/code-scanning/codeql/variant-analyses/{codeql_variant_analysis_id}/repos/{repo_owner}/{repo_name}` | read | — | github |
| `code_scanning` | `repo_code_scanning_default_setup_get` | `GET /repos/{owner}/{repo}/code-scanning/default-setup` | read | — | github |
| `code_scanning` | `repo_code_scanning_default_setup_update` | `PATCH /repos/{owner}/{repo}/code-scanning/default-setup` | write | — | github |
| `code_scanning` | `repo_code_scanning_sarif_create` | `POST /repos/{owner}/{repo}/code-scanning/sarifs` | write | — | github |
| `code_scanning` | `repo_code_scanning_sarif_get` | `GET /repos/{owner}/{repo}/code-scanning/sarifs/{sarif_id}` | read | — | github |
| `code_security` | `enterprise_code_security_configuration_attach` | `POST /enterprises/{enterprise}/code-security/configurations/{configuration_id}/attach` | write | — | github |
| `code_security` | `enterprise_code_security_configuration_create` | `POST /enterprises/{enterprise}/code-security/configurations` | write | — | github |
| `code_security` | `enterprise_code_security_configuration_default_list` | `GET /enterprises/{enterprise}/code-security/configurations/defaults` | read | — | github |
| `code_security` | `enterprise_code_security_configuration_default_set` | `PUT /enterprises/{enterprise}/code-security/configurations/{configuration_id}/defaults` | write | — | github |
| `code_security` | `enterprise_code_security_configuration_delete` | `DELETE /enterprises/{enterprise}/code-security/configurations/{configuration_id}` | write | — | github |
| `code_security` | `enterprise_code_security_configuration_get` | `GET /enterprises/{enterprise}/code-security/configurations/{configuration_id}` | read | — | github |
| `code_security` | `enterprise_code_security_configuration_list` | `GET /enterprises/{enterprise}/code-security/configurations` | read | link_header | github |
| `code_security` | `enterprise_code_security_configuration_repository_list` | `GET /enterprises/{enterprise}/code-security/configurations/{configuration_id}/repositories` | read | link_header | github |
| `code_security` | `enterprise_code_security_configuration_update` | `PATCH /enterprises/{enterprise}/code-security/configurations/{configuration_id}` | write | — | github |
| `code_security` | `org_code_security_configuration_attach` | `POST /orgs/{org}/code-security/configurations/{configuration_id}/attach` | write | — | github |
| `code_security` | `org_code_security_configuration_create` | `POST /orgs/{org}/code-security/configurations` | write | — | github |
| `code_security` | `org_code_security_configuration_default_list` | `GET /orgs/{org}/code-security/configurations/defaults` | read | — | github |
| `code_security` | `org_code_security_configuration_default_set` | `PUT /orgs/{org}/code-security/configurations/{configuration_id}/defaults` | write | — | github |
| `code_security` | `org_code_security_configuration_delete` | `DELETE /orgs/{org}/code-security/configurations/{configuration_id}` | write | — | github |
| `code_security` | `org_code_security_configuration_detach` | `DELETE /orgs/{org}/code-security/configurations/detach` | write | — | github |
| `code_security` | `org_code_security_configuration_get` | `GET /orgs/{org}/code-security/configurations/{configuration_id}` | read | — | github |
| `code_security` | `org_code_security_configuration_list` | `GET /orgs/{org}/code-security/configurations` | read | link_header | github |
| `code_security` | `org_code_security_configuration_repository_list` | `GET /orgs/{org}/code-security/configurations/{configuration_id}/repositories` | read | link_header | github |
| `code_security` | `org_code_security_configuration_update` | `PATCH /orgs/{org}/code-security/configurations/{configuration_id}` | write | — | github |
| `code_security` | `repo_code_security_configuration_get` | `GET /repos/{owner}/{repo}/code-security-configuration` | read | — | github |
| `codes_of_conduct` | `code_of_conduct_get` | `GET /codes_of_conduct/{key}` | read | — | github |
| `codes_of_conduct` | `code_of_conduct_list` | `GET /codes_of_conduct` | read | — | github |
| `codespaces` | `org_codespace_list` | `GET /orgs/{org}/codespaces` | read | page_number | github |
| `codespaces` | `org_codespace_secret_delete` | `DELETE /orgs/{org}/codespaces/secrets/{secret_name}` | write | — | github |
| `codespaces` | `org_codespace_secret_get` | `GET /orgs/{org}/codespaces/secrets/{secret_name}` | read | link_header | github |
| `codespaces` | `org_codespace_secret_list` | `GET /orgs/{org}/codespaces/secrets` | read | link_header | github |
| `codespaces` | `org_codespace_secret_public_key_get` | `GET /orgs/{org}/codespaces/secrets/public-key` | read | — | github |
| `codespaces` | `org_codespace_secret_repository_add` | `PUT /orgs/{org}/codespaces/secrets/{secret_name}/repositories/{repository_id}` | write | — | github |
| `codespaces` | `org_codespace_secret_repository_list` | `GET /orgs/{org}/codespaces/secrets/{secret_name}/repositories` | read | page_number | github |
| `codespaces` | `org_codespace_secret_repository_remove` | `DELETE /orgs/{org}/codespaces/secrets/{secret_name}/repositories/{repository_id}` | write | — | github |
| `codespaces` | `org_codespace_secret_repository_set` | `PUT /orgs/{org}/codespaces/secrets/{secret_name}/repositories` | write | — | github |
| `codespaces` | `org_codespace_secret_update` | `PUT /orgs/{org}/codespaces/secrets/{secret_name}` | write | — | github |
| `codespaces` | `org_member_codespace_delete` | `DELETE /orgs/{org}/members/{username}/codespaces/{codespace_name}` | write | — | github |
| `codespaces` | `org_member_codespace_list` | `GET /orgs/{org}/members/{username}/codespaces` | read | page_number | github |
| `codespaces` | `org_member_codespace_stop` | `POST /orgs/{org}/members/{username}/codespaces/{codespace_name}/stop` | write | — | github |
| `codespaces` | `repo_codespace_create` | `POST /repos/{owner}/{repo}/codespaces` | write | — | github |
| `codespaces` | `repo_codespace_default_get` | `GET /repos/{owner}/{repo}/codespaces/new` | read | — | github |
| `codespaces` | `repo_codespace_devcontainer_list` | `GET /repos/{owner}/{repo}/codespaces/devcontainers` | read | page_number | github |
| `codespaces` | `repo_codespace_list` | `GET /repos/{owner}/{repo}/codespaces` | read | page_number | github |
| `codespaces` | `repo_codespace_machine_list` | `GET /repos/{owner}/{repo}/codespaces/machines` | read | — | github |
| `codespaces` | `repo_codespace_permission_check` | `GET /repos/{owner}/{repo}/codespaces/permissions_check` | read | — | github |
| `codespaces` | `repo_codespace_secret_delete` | `DELETE /repos/{owner}/{repo}/codespaces/secrets/{secret_name}` | write | — | github |
| `codespaces` | `repo_codespace_secret_get` | `GET /repos/{owner}/{repo}/codespaces/secrets/{secret_name}` | read | — | github |
| `codespaces` | `repo_codespace_secret_list` | `GET /repos/{owner}/{repo}/codespaces/secrets` | read | link_header | github |
| `codespaces` | `repo_codespace_secret_public_key_get` | `GET /repos/{owner}/{repo}/codespaces/secrets/public-key` | read | — | github |
| `codespaces` | `repo_codespace_secret_update` | `PUT /repos/{owner}/{repo}/codespaces/secrets/{secret_name}` | write | — | github |
| `codespaces` | `repo_pull_codespace_create` | `POST /repos/{owner}/{repo}/pulls/{pull_number}/codespaces` | write | — | github |
| `codespaces` | `user_codespace_create` | `POST /user/codespaces` | write | — | github |
| `codespaces` | `user_codespace_delete` | `DELETE /user/codespaces/{codespace_name}` | write | — | github |
| `codespaces` | `user_codespace_export` | `POST /user/codespaces/{codespace_name}/exports` | write | — | github |
| `codespaces` | `user_codespace_export_get` | `GET /user/codespaces/{codespace_name}/exports/{export_id}` | read | — | github |
| `codespaces` | `user_codespace_get` | `GET /user/codespaces/{codespace_name}` | read | — | github |
| `codespaces` | `user_codespace_list` | `GET /user/codespaces` | read | page_number | github |
| `codespaces` | `user_codespace_machine_list` | `GET /user/codespaces/{codespace_name}/machines` | read | — | github |
| `codespaces` | `user_codespace_publish` | `POST /user/codespaces/{codespace_name}/publish` | write | — | github |
| `codespaces` | `user_codespace_secret_delete` | `DELETE /user/codespaces/secrets/{secret_name}` | write | — | github |
| `codespaces` | `user_codespace_secret_get` | `GET /user/codespaces/secrets/{secret_name}` | read | — | github |
| `codespaces` | `user_codespace_secret_list` | `GET /user/codespaces/secrets` | read | link_header | github |
| `codespaces` | `user_codespace_secret_public_key_get` | `GET /user/codespaces/secrets/public-key` | read | — | github |
| `codespaces` | `user_codespace_secret_repository_add` | `PUT /user/codespaces/secrets/{secret_name}/repositories/{repository_id}` | write | — | github |
| `codespaces` | `user_codespace_secret_repository_list` | `GET /user/codespaces/secrets/{secret_name}/repositories` | read | — | github |
| `codespaces` | `user_codespace_secret_repository_remove` | `DELETE /user/codespaces/secrets/{secret_name}/repositories/{repository_id}` | write | — | github |
| `codespaces` | `user_codespace_secret_repository_set` | `PUT /user/codespaces/secrets/{secret_name}/repositories` | write | — | github |
| `codespaces` | `user_codespace_secret_update` | `PUT /user/codespaces/secrets/{secret_name}` | write | — | github |
| `codespaces` | `user_codespace_start` | `POST /user/codespaces/{codespace_name}/start` | write | — | github |
| `codespaces` | `user_codespace_stop` | `POST /user/codespaces/{codespace_name}/stop` | write | — | github |
| `codespaces` | `user_codespace_update` | `PATCH /user/codespaces/{codespace_name}` | write | — | github |
| `copilot` | `enterprise_copilot_policy_code_review_get` | `GET /enterprises/{enterprise}/copilot/policies/code-review` | read | — | github |
| `copilot` | `enterprise_copilot_policy_code_review_update` | `PUT /enterprises/{enterprise}/copilot/policies/code-review` | write | — | github |
| `copilot` | `enterprise_copilot_policy_coding_agent_organization_add` | `POST /enterprises/{enterprise}/copilot/policies/coding_agent/organizations` | write | — | github |
| `copilot` | `enterprise_copilot_policy_coding_agent_organization_remove` | `DELETE /enterprises/{enterprise}/copilot/policies/coding_agent/organizations` | write | — | github |
| `copilot` | `enterprise_copilot_policy_coding_agent_update` | `PUT /enterprises/{enterprise}/copilot/policies/coding_agent` | write | — | github |
| `copilot` | `org_copilot_billing_get` | `GET /orgs/{org}/copilot/billing` | read | — | github |
| `copilot` | `org_copilot_billing_seat_list` | `GET /orgs/{org}/copilot/billing/seats` | read | link_header | github |
| `copilot` | `org_copilot_billing_selected_team_add` | `POST /orgs/{org}/copilot/billing/selected_teams` | write | — | github |
| `copilot` | `org_copilot_billing_selected_team_remove` | `DELETE /orgs/{org}/copilot/billing/selected_teams` | write | — | github |
| `copilot` | `org_copilot_billing_selected_user_add` | `POST /orgs/{org}/copilot/billing/selected_users` | write | — | github |
| `copilot` | `org_copilot_billing_selected_user_remove` | `DELETE /orgs/{org}/copilot/billing/selected_users` | write | — | github |
| `copilot` | `org_copilot_code_review_runner_get` | `GET /orgs/{org}/copilot/code-review/runner` | read | — | github |
| `copilot` | `org_copilot_code_review_runner_update` | `PUT /orgs/{org}/copilot/code-review/runner` | write | — | github |
| `copilot` | `org_copilot_code_review_setting_get` | `GET /orgs/{org}/copilot/code-review/settings` | read | — | github |
| `copilot` | `org_copilot_code_review_setting_update` | `PATCH /orgs/{org}/copilot/code-review/settings` | write | — | github |
| `copilot` | `org_copilot_coding_agent_permission_get` | `GET /orgs/{org}/copilot/coding-agent/permissions` | read | — | github |
| `copilot` | `org_copilot_coding_agent_permission_repository_add` | `PUT /orgs/{org}/copilot/coding-agent/permissions/repositories/{repository_id}` | write | — | github |
| `copilot` | `org_copilot_coding_agent_permission_repository_list` | `GET /orgs/{org}/copilot/coding-agent/permissions/repositories` | read | page_number | github |
| `copilot` | `org_copilot_coding_agent_permission_repository_remove` | `DELETE /orgs/{org}/copilot/coding-agent/permissions/repositories/{repository_id}` | write | — | github |
| `copilot` | `org_copilot_coding_agent_permission_repository_set` | `PUT /orgs/{org}/copilot/coding-agent/permissions/repositories` | write | — | github |
| `copilot` | `org_copilot_coding_agent_permission_update` | `PUT /orgs/{org}/copilot/coding-agent/permissions` | write | — | github |
| `copilot` | `org_copilot_content_exclusion_get` | `GET /orgs/{org}/copilot/content_exclusion` | read | — | github |
| `copilot` | `org_copilot_content_exclusion_update` | `PUT /orgs/{org}/copilot/content_exclusion` | write | — | github |
| `copilot` | `org_copilot_policy_code_review_get` | `GET /orgs/{org}/copilot/policies/code-review` | read | — | github |
| `copilot` | `org_copilot_policy_code_review_update` | `PUT /orgs/{org}/copilot/policies/code-review` | write | — | github |
| `copilot` | `org_member_copilot_get` | `GET /orgs/{org}/members/{username}/copilot` | read | — | github |
| `copilot` | `org_team_copilot_customization_delete` | `DELETE /orgs/{org}/teams/{team_slug}/copilot/customizations` | write | — | github |
| `copilot` | `org_team_copilot_customization_get` | `GET /orgs/{org}/teams/{team_slug}/copilot/customizations` | read | — | github |
| `copilot` | `org_team_copilot_customization_update` | `PUT /orgs/{org}/teams/{team_slug}/copilot/customizations` | write | — | github |
| `copilot` | `repo_copilot_cloud_agent_configuration_get` | `GET /repos/{owner}/{repo}/copilot/cloud-agent/configuration` | read | — | github |
| `copilot` | `repo_copilot_code_review_setting_get` | `GET /repos/{owner}/{repo}/copilot/code-review/settings` | read | — | github |
| `copilot` | `repo_copilot_code_review_setting_update` | `PATCH /repos/{owner}/{repo}/copilot/code-review/settings` | write | — | github |
| `copilot_spaces` | `org_copilot_space_collaborator_add` | `POST /orgs/{org}/copilot-spaces/{space_number}/collaborators` | write | — | github |
| `copilot_spaces` | `org_copilot_space_collaborator_list` | `GET /orgs/{org}/copilot-spaces/{space_number}/collaborators` | read | — | github |
| `copilot_spaces` | `org_copilot_space_collaborator_remove` | `DELETE /orgs/{org}/copilot-spaces/{space_number}/collaborators/{actor_type}/{actor_identifier}` | write | — | github |
| `copilot_spaces` | `org_copilot_space_collaborator_update` | `PUT /orgs/{org}/copilot-spaces/{space_number}/collaborators/{actor_type}/{actor_identifier}` | write | — | github |
| `copilot_spaces` | `org_copilot_space_create` | `POST /orgs/{org}/copilot-spaces` | write | — | github |
| `copilot_spaces` | `org_copilot_space_delete` | `DELETE /orgs/{org}/copilot-spaces/{space_number}` | write | — | github |
| `copilot_spaces` | `org_copilot_space_get` | `GET /orgs/{org}/copilot-spaces/{space_number}` | read | — | github |
| `copilot_spaces` | `org_copilot_space_list` | `GET /orgs/{org}/copilot-spaces` | read | link_header | github |
| `copilot_spaces` | `org_copilot_space_resource_create` | `POST /orgs/{org}/copilot-spaces/{space_number}/resources` | write | — | github |
| `copilot_spaces` | `org_copilot_space_resource_delete` | `DELETE /orgs/{org}/copilot-spaces/{space_number}/resources/{space_resource_id}` | write | — | github |
| `copilot_spaces` | `org_copilot_space_resource_get` | `GET /orgs/{org}/copilot-spaces/{space_number}/resources/{space_resource_id}` | read | — | github |
| `copilot_spaces` | `org_copilot_space_resource_list` | `GET /orgs/{org}/copilot-spaces/{space_number}/resources` | read | — | github |
| `copilot_spaces` | `org_copilot_space_resource_update` | `PUT /orgs/{org}/copilot-spaces/{space_number}/resources/{space_resource_id}` | write | — | github |
| `copilot_spaces` | `org_copilot_space_update` | `PUT /orgs/{org}/copilot-spaces/{space_number}` | write | — | github |
| `copilot_spaces` | `users_copilot_space_collaborator_add` | `POST /users/{username}/copilot-spaces/{space_number}/collaborators` | write | — | github |
| `copilot_spaces` | `users_copilot_space_collaborator_list` | `GET /users/{username}/copilot-spaces/{space_number}/collaborators` | read | — | github |
| `copilot_spaces` | `users_copilot_space_collaborator_remove` | `DELETE /users/{username}/copilot-spaces/{space_number}/collaborators/{actor_type}/{actor_identifier}` | write | — | github |
| `copilot_spaces` | `users_copilot_space_collaborator_update` | `PUT /users/{username}/copilot-spaces/{space_number}/collaborators/{actor_type}/{actor_identifier}` | write | — | github |
| `copilot_spaces` | `users_copilot_space_create` | `POST /users/{username}/copilot-spaces` | write | — | github |
| `copilot_spaces` | `users_copilot_space_delete` | `DELETE /users/{username}/copilot-spaces/{space_number}` | write | — | github |
| `copilot_spaces` | `users_copilot_space_get` | `GET /users/{username}/copilot-spaces/{space_number}` | read | — | github |
| `copilot_spaces` | `users_copilot_space_list` | `GET /users/{username}/copilot-spaces` | read | link_header | github |
| `copilot_spaces` | `users_copilot_space_resource_create` | `POST /users/{username}/copilot-spaces/{space_number}/resources` | write | — | github |
| `copilot_spaces` | `users_copilot_space_resource_delete` | `DELETE /users/{username}/copilot-spaces/{space_number}/resources/{space_resource_id}` | write | — | github |
| `copilot_spaces` | `users_copilot_space_resource_get` | `GET /users/{username}/copilot-spaces/{space_number}/resources/{space_resource_id}` | read | — | github |
| `copilot_spaces` | `users_copilot_space_resource_list` | `GET /users/{username}/copilot-spaces/{space_number}/resources` | read | — | github |
| `copilot_spaces` | `users_copilot_space_resource_update` | `PUT /users/{username}/copilot-spaces/{space_number}/resources/{space_resource_id}` | write | — | github |
| `copilot_spaces` | `users_copilot_space_update` | `PUT /users/{username}/copilot-spaces/{space_number}` | write | — | github |
| `dependabot` | `enterprise_dependabot_alert_list` | `GET /enterprises/{enterprise}/dependabot/alerts` | read | link_header | github |
| `dependabot` | `enterprise_dependabot_repository_access_default_level_update` | `PUT /enterprises/{enterprise}/dependabot/repository-access/default-level` | write | — | github |
| `dependabot` | `enterprise_dependabot_repository_access_get` | `GET /enterprises/{enterprise}/dependabot/repository-access` | read | page_number | github |
| `dependabot` | `enterprise_dependabot_repository_access_update` | `PATCH /enterprises/{enterprise}/dependabot/repository-access` | write | — | github |
| `dependabot` | `org_dependabot_alert_list` | `GET /orgs/{org}/dependabot/alerts` | read | link_header | github |
| `dependabot` | `org_dependabot_repository_access_default_level_update` | `PUT /orgs/{org}/dependabot/repository-access/default-level` | write | — | github |
| `dependabot` | `org_dependabot_repository_access_get` | `GET /orgs/{org}/dependabot/repository-access` | read | page_number | github |
| `dependabot` | `org_dependabot_repository_access_update` | `PATCH /orgs/{org}/dependabot/repository-access` | write | — | github |
| `dependabot` | `org_dependabot_secret_delete` | `DELETE /orgs/{org}/dependabot/secrets/{secret_name}` | write | — | github |
| `dependabot` | `org_dependabot_secret_get` | `GET /orgs/{org}/dependabot/secrets/{secret_name}` | read | — | github |
| `dependabot` | `org_dependabot_secret_list` | `GET /orgs/{org}/dependabot/secrets` | read | link_header | github |
| `dependabot` | `org_dependabot_secret_public_key_get` | `GET /orgs/{org}/dependabot/secrets/public-key` | read | — | github |
| `dependabot` | `org_dependabot_secret_repository_add` | `PUT /orgs/{org}/dependabot/secrets/{secret_name}/repositories/{repository_id}` | write | — | github |
| `dependabot` | `org_dependabot_secret_repository_list` | `GET /orgs/{org}/dependabot/secrets/{secret_name}/repositories` | read | page_number | github |
| `dependabot` | `org_dependabot_secret_repository_remove` | `DELETE /orgs/{org}/dependabot/secrets/{secret_name}/repositories/{repository_id}` | write | — | github |
| `dependabot` | `org_dependabot_secret_repository_set` | `PUT /orgs/{org}/dependabot/secrets/{secret_name}/repositories` | write | — | github |
| `dependabot` | `org_dependabot_secret_update` | `PUT /orgs/{org}/dependabot/secrets/{secret_name}` | write | — | github |
| `dependabot` | `repo_dependabot_alert_get` | `GET /repos/{owner}/{repo}/dependabot/alerts/{alert_number}` | read | — | github |
| `dependabot` | `repo_dependabot_alert_list` | `GET /repos/{owner}/{repo}/dependabot/alerts` | read | link_header | github |
| `dependabot` | `repo_dependabot_alert_update` | `PATCH /repos/{owner}/{repo}/dependabot/alerts/{alert_number}` | write | — | github |
| `dependabot` | `repo_dependabot_runner_setting_get` | `GET /repos/{owner}/{repo}/dependabot/runner-settings` | read | — | github |
| `dependabot` | `repo_dependabot_runner_setting_update` | `PUT /repos/{owner}/{repo}/dependabot/runner-settings` | write | — | github |
| `dependabot` | `repo_dependabot_secret_delete` | `DELETE /repos/{owner}/{repo}/dependabot/secrets/{secret_name}` | write | — | github |
| `dependabot` | `repo_dependabot_secret_get` | `GET /repos/{owner}/{repo}/dependabot/secrets/{secret_name}` | read | — | github |
| `dependabot` | `repo_dependabot_secret_list` | `GET /repos/{owner}/{repo}/dependabot/secrets` | read | link_header | github |
| `dependabot` | `repo_dependabot_secret_public_key_get` | `GET /repos/{owner}/{repo}/dependabot/secrets/public-key` | read | — | github |
| `dependabot` | `repo_dependabot_secret_update` | `PUT /repos/{owner}/{repo}/dependabot/secrets/{secret_name}` | write | — | github |
| `dependency_graph` | `repo_dependency_graph_compare_get` | `GET /repos/{owner}/{repo}/dependency-graph/compare/{basehead}` | read | link_header | github |
| `dependency_graph` | `repo_dependency_graph_sbom_fetch_report_get` | `GET /repos/{owner}/{repo}/dependency-graph/sbom/fetch-report/{sbom_uuid}` | read | — | github |
| `dependency_graph` | `repo_dependency_graph_sbom_generate_report_request` | `GET /repos/{owner}/{repo}/dependency-graph/sbom/generate-report` | read | — | github |
| `dependency_graph` | `repo_dependency_graph_snapshot_create` | `POST /repos/{owner}/{repo}/dependency-graph/snapshots` | write | — | github |
| `emojis` | `emoji_list` | `GET /emojis` | read | — | github |
| `gists` | `gist_comment_create` | `POST /gists/{gist_id}/comments` | write | — | github |
| `gists` | `gist_comment_delete` | `DELETE /gists/{gist_id}/comments/{comment_id}` | write | — | github |
| `gists` | `gist_comment_get` | `GET /gists/{gist_id}/comments/{comment_id}` | read | — | github |
| `gists` | `gist_comment_list` | `GET /gists/{gist_id}/comments` | read | link_header | github |
| `gists` | `gist_comment_update` | `PATCH /gists/{gist_id}/comments/{comment_id}` | write | — | github |
| `gists` | `gist_commit_list` | `GET /gists/{gist_id}/commits` | read | link_header | github |
| `gists` | `gist_create` | `POST /gists` | write | — | github |
| `gists` | `gist_delete` | `DELETE /gists/{gist_id}` | write | — | github |
| `gists` | `gist_fork_create` | `POST /gists/{gist_id}/forks` | write | — | github |
| `gists` | `gist_fork_list` | `GET /gists/{gist_id}/forks` | read | link_header | github |
| `gists` | `gist_get` | `GET /gists/{gist_id}` | read | — | github |
| `gists` | `gist_list` | `GET /gists` | read | link_header | github |
| `gists` | `gist_public_list` | `GET /gists/public` | read | link_header | github |
| `gists` | `gist_revision_get` | `GET /gists/{gist_id}/{sha}` | read | — | github |
| `gists` | `gist_star_add` | `PUT /gists/{gist_id}/star` | write | — | github |
| `gists` | `gist_star_check` | `GET /gists/{gist_id}/star` | read | — | github |
| `gists` | `gist_star_remove` | `DELETE /gists/{gist_id}/star` | write | — | github |
| `gists` | `gist_starred_list` | `GET /gists/starred` | read | link_header | github |
| `gists` | `gist_update` | `PATCH /gists/{gist_id}` | write | — | github |
| `gists` | `users_gist_list` | `GET /users/{username}/gists` | read | link_header | github |
| `git` | `repo_git_blob_create` | `POST /repos/{owner}/{repo}/git/blobs` | write | — | github |
| `git` | `repo_git_blob_get` | `GET /repos/{owner}/{repo}/git/blobs/{file_sha}` | read | — | github |
| `git` | `repo_git_commit_create` | `POST /repos/{owner}/{repo}/git/commits` | write | — | github |
| `git` | `repo_git_commit_get` | `GET /repos/{owner}/{repo}/git/commits/{commit_sha}` | read | — | github |
| `git` | `repo_git_matching_ref_list` | `GET /repos/{owner}/{repo}/git/matching-refs/{ref}` | read | link_header | github |
| `git` | `repo_git_ref_create` | `POST /repos/{owner}/{repo}/git/refs` | write | — | github |
| `git` | `repo_git_ref_delete` | `DELETE /repos/{owner}/{repo}/git/refs/{ref}` | write | — | github |
| `git` | `repo_git_ref_get` | `GET /repos/{owner}/{repo}/git/ref/{ref}` | read | — | github |
| `git` | `repo_git_ref_update` | `PATCH /repos/{owner}/{repo}/git/refs/{ref}` | write | — | github |
| `git` | `repo_git_tag_create` | `POST /repos/{owner}/{repo}/git/tags` | write | — | github |
| `git` | `repo_git_tag_get` | `GET /repos/{owner}/{repo}/git/tags/{tag_sha}` | read | — | github |
| `git` | `repo_git_tree_create` | `POST /repos/{owner}/{repo}/git/trees` | write | — | github |
| `git` | `repo_git_tree_get` | `GET /repos/{owner}/{repo}/git/trees/{tree_sha}` | read | — | github |
| `gitignore` | `gitignore_template_get` | `GET /gitignore/templates/{name}` | read | — | github |
| `gitignore` | `gitignore_template_list` | `GET /gitignore/templates` | read | — | github |
| `hosted_compute` | `org_setting_network_configuration_create` | `POST /orgs/{org}/settings/network-configurations` | write | — | github |
| `hosted_compute` | `org_setting_network_configuration_delete` | `DELETE /orgs/{org}/settings/network-configurations/{network_configuration_id}` | write | — | github |
| `hosted_compute` | `org_setting_network_configuration_get` | `GET /orgs/{org}/settings/network-configurations/{network_configuration_id}` | read | link_header | github |
| `hosted_compute` | `org_setting_network_configuration_list` | `GET /orgs/{org}/settings/network-configurations` | read | link_header | github |
| `hosted_compute` | `org_setting_network_configuration_update` | `PATCH /orgs/{org}/settings/network-configurations/{network_configuration_id}` | write | — | github |
| `hosted_compute` | `org_setting_network_setting_get` | `GET /orgs/{org}/settings/network-settings/{network_settings_id}` | read | link_header | github |
| `interactions` | `org_interaction_limit_delete` | `DELETE /orgs/{org}/interaction-limits` | write | — | github |
| `interactions` | `org_interaction_limit_get` | `GET /orgs/{org}/interaction-limits` | read | — | github |
| `interactions` | `org_interaction_limit_pull_creation_cap_get` | `GET /orgs/{org}/interaction-limits/pulls/creation-cap` | read | — | github |
| `interactions` | `org_interaction_limit_pull_creation_cap_update` | `PATCH /orgs/{org}/interaction-limits/pulls/creation-cap` | write | — | github |
| `interactions` | `org_interaction_limit_set` | `PUT /orgs/{org}/interaction-limits` | write | — | github |
| `interactions` | `repo_interaction_limit_delete` | `DELETE /repos/{owner}/{repo}/interaction-limits` | write | — | github |
| `interactions` | `repo_interaction_limit_get` | `GET /repos/{owner}/{repo}/interaction-limits` | read | — | github |
| `interactions` | `repo_interaction_limit_pull_bypass_list_add` | `PUT /repos/{owner}/{repo}/interaction-limits/pulls/bypass-list` | write | — | github |
| `interactions` | `repo_interaction_limit_pull_bypass_list_get` | `GET /repos/{owner}/{repo}/interaction-limits/pulls/bypass-list` | read | — | github |
| `interactions` | `repo_interaction_limit_pull_bypass_list_remove` | `DELETE /repos/{owner}/{repo}/interaction-limits/pulls/bypass-list` | write | — | github |
| `interactions` | `repo_interaction_limit_pull_creation_cap_get` | `GET /repos/{owner}/{repo}/interaction-limits/pulls/creation-cap` | read | — | github |
| `interactions` | `repo_interaction_limit_pull_creation_cap_update` | `PATCH /repos/{owner}/{repo}/interaction-limits/pulls/creation-cap` | write | — | github |
| `interactions` | `repo_interaction_limit_set` | `PUT /repos/{owner}/{repo}/interaction-limits` | write | — | github |
| `interactions` | `user_interaction_limit_delete` | `DELETE /user/interaction-limits` | write | — | github |
| `interactions` | `user_interaction_limit_get` | `GET /user/interaction-limits` | read | — | github |
| `interactions` | `user_interaction_limit_set` | `PUT /user/interaction-limits` | write | — | github |
| `issues` | `issue_list` | `GET /issues` | read | link_header | github |
| `issues` | `org_issue_list` | `GET /orgs/{org}/issues` | read | link_header | github |
| `issues` | `repo_assignee_check` | `GET /repos/{owner}/{repo}/assignees/{assignee}` | read | — | github |
| `issues` | `repo_assignee_list` | `GET /repos/{owner}/{repo}/assignees` | read | link_header | github |
| `issues` | `repo_issue_artifact_create` | `POST /repos/{owner}/{repo}/issues/{issue_number}/artifacts` | write | — | github |
| `issues` | `repo_issue_artifact_delete` | `DELETE /repos/{owner}/{repo}/issues/{issue_number}/artifacts/{artifact_number}` | write | — | github |
| `issues` | `repo_issue_artifact_get` | `GET /repos/{owner}/{repo}/issues/{issue_number}/artifacts/{artifact_number}` | read | page_number | github |
| `issues` | `repo_issue_artifact_list` | `GET /repos/{owner}/{repo}/issues/{issue_number}/artifacts` | read | page_number | github |
| `issues` | `repo_issue_artifact_update` | `PATCH /repos/{owner}/{repo}/issues/{issue_number}/artifacts/{artifact_number}` | write | — | github |
| `issues` | `repo_issue_assignee_add` | `POST /repos/{owner}/{repo}/issues/{issue_number}/assignees` | write | — | github |
| `issues` | `repo_issue_assignee_check` | `GET /repos/{owner}/{repo}/issues/{issue_number}/assignees/{assignee}` | read | — | github |
| `issues` | `repo_issue_assignee_remove` | `DELETE /repos/{owner}/{repo}/issues/{issue_number}/assignees` | write | — | github |
| `issues` | `repo_issue_comment_create` | `POST /repos/{owner}/{repo}/issues/{issue_number}/comments` | write | — | github |
| `issues` | `repo_issue_comment_delete` | `DELETE /repos/{owner}/{repo}/issues/comments/{comment_id}` | write | — | github |
| `issues` | `repo_issue_comment_get` | `GET /repos/{owner}/{repo}/issues/comments/{comment_id}` | read | — | github |
| `issues` | `repo_issue_comment_list` | `GET /repos/{owner}/{repo}/issues/{issue_number}/comments` | read | link_header | github |
| `issues` | `repo_issue_comment_list_all` | `GET /repos/{owner}/{repo}/issues/comments` | read | link_header | github |
| `issues` | `repo_issue_comment_pin` | `PUT /repos/{owner}/{repo}/issues/comments/{comment_id}/pin` | write | — | github |
| `issues` | `repo_issue_comment_unpin` | `DELETE /repos/{owner}/{repo}/issues/comments/{comment_id}/pin` | write | — | github |
| `issues` | `repo_issue_comment_update` | `PATCH /repos/{owner}/{repo}/issues/comments/{comment_id}` | write | — | github |
| `issues` | `repo_issue_create` | `POST /repos/{owner}/{repo}/issues` | write | — | github |
| `issues` | `repo_issue_dependency_blocked_by_add` | `POST /repos/{owner}/{repo}/issues/{issue_number}/dependencies/blocked_by` | write | — | github |
| `issues` | `repo_issue_dependency_blocked_by_list` | `GET /repos/{owner}/{repo}/issues/{issue_number}/dependencies/blocked_by` | read | link_header | github |
| `issues` | `repo_issue_dependency_blocked_by_remove` | `DELETE /repos/{owner}/{repo}/issues/{issue_number}/dependencies/blocked_by/{issue_id}` | write | — | github |
| `issues` | `repo_issue_dependency_blocking_list` | `GET /repos/{owner}/{repo}/issues/{issue_number}/dependencies/blocking` | read | link_header | github |
| `issues` | `repo_issue_event_get` | `GET /repos/{owner}/{repo}/issues/events/{event_id}` | read | — | github |
| `issues` | `repo_issue_event_list` | `GET /repos/{owner}/{repo}/issues/{issue_number}/events` | read | link_header | github |
| `issues` | `repo_issue_event_list_all` | `GET /repos/{owner}/{repo}/issues/events` | read | link_header | github |
| `issues` | `repo_issue_field_value_add` | `POST /repos/{owner}/{repo}/issues/{issue_number}/issue-field-values` | write | — | github |
| `issues` | `repo_issue_field_value_delete` | `DELETE /repos/{owner}/{repo}/issues/{issue_number}/issue-field-values/{issue_field_id}` | write | — | github |
| `issues` | `repo_issue_field_value_list` | `GET /repos/{owner}/{repo}/issues/{issue_number}/issue-field-values` | read | link_header | github |
| `issues` | `repo_issue_field_value_set` | `PUT /repos/{owner}/{repo}/issues/{issue_number}/issue-field-values` | write | — | github |
| `issues` | `repo_issue_get` | `GET /repos/{owner}/{repo}/issues/{issue_number}` | read | — | github |
| `issues` | `repo_issue_label_add` | `POST /repos/{owner}/{repo}/issues/{issue_number}/labels` | write | — | github |
| `issues` | `repo_issue_label_clear` | `DELETE /repos/{owner}/{repo}/issues/{issue_number}/labels` | write | — | github |
| `issues` | `repo_issue_label_list` | `GET /repos/{owner}/{repo}/issues/{issue_number}/labels` | read | link_header | github |
| `issues` | `repo_issue_label_remove` | `DELETE /repos/{owner}/{repo}/issues/{issue_number}/labels/{name}` | write | — | github |
| `issues` | `repo_issue_label_set` | `PUT /repos/{owner}/{repo}/issues/{issue_number}/labels` | write | — | github |
| `issues` | `repo_issue_list` | `GET /repos/{owner}/{repo}/issues` | read | link_header | github |
| `issues` | `repo_issue_lock` | `PUT /repos/{owner}/{repo}/issues/{issue_number}/lock` | write | — | github |
| `issues` | `repo_issue_parent_get` | `GET /repos/{owner}/{repo}/issues/{issue_number}/parent` | read | — | github |
| `issues` | `repo_issue_related_add` | `POST /repos/{owner}/{repo}/issues/{issue_number}/relates_to` | write | — | github |
| `issues` | `repo_issue_related_list` | `GET /repos/{owner}/{repo}/issues/{issue_number}/relates_to` | read | link_header | github |
| `issues` | `repo_issue_related_remove` | `DELETE /repos/{owner}/{repo}/issues/{issue_number}/relates_to/{issue_id}` | write | — | github |
| `issues` | `repo_issue_sub_issue_add` | `POST /repos/{owner}/{repo}/issues/{issue_number}/sub_issues` | write | — | github |
| `issues` | `repo_issue_sub_issue_list` | `GET /repos/{owner}/{repo}/issues/{issue_number}/sub_issues` | read | link_header | github |
| `issues` | `repo_issue_sub_issue_remove` | `DELETE /repos/{owner}/{repo}/issues/{issue_number}/sub_issue` | write | — | github |
| `issues` | `repo_issue_sub_issue_reprioritize` | `PATCH /repos/{owner}/{repo}/issues/{issue_number}/sub_issues/priority` | write | — | github |
| `issues` | `repo_issue_suggestion_approve` | `POST /repos/{owner}/{repo}/issues/{issue_number}/suggestions/{suggestion_id}/approve` | write | — | github |
| `issues` | `repo_issue_suggestion_dismiss` | `POST /repos/{owner}/{repo}/issues/{issue_number}/suggestions/{suggestion_id}/dismiss` | write | — | github |
| `issues` | `repo_issue_suggestion_list` | `GET /repos/{owner}/{repo}/issues/{issue_number}/suggestions` | read | link_header | github |
| `issues` | `repo_issue_timeline_list` | `GET /repos/{owner}/{repo}/issues/{issue_number}/timeline` | read | link_header | github |
| `issues` | `repo_issue_unlock` | `DELETE /repos/{owner}/{repo}/issues/{issue_number}/lock` | write | — | github |
| `issues` | `repo_issue_update` | `PATCH /repos/{owner}/{repo}/issues/{issue_number}` | write | — | github |
| `issues` | `repo_label_create` | `POST /repos/{owner}/{repo}/labels` | write | — | github |
| `issues` | `repo_label_delete` | `DELETE /repos/{owner}/{repo}/labels/{name}` | write | — | github |
| `issues` | `repo_label_get` | `GET /repos/{owner}/{repo}/labels/{name}` | read | — | github |
| `issues` | `repo_label_list` | `GET /repos/{owner}/{repo}/labels` | read | link_header | github |
| `issues` | `repo_label_update` | `PATCH /repos/{owner}/{repo}/labels/{name}` | write | — | github |
| `issues` | `repo_milestone_create` | `POST /repos/{owner}/{repo}/milestones` | write | — | github |
| `issues` | `repo_milestone_delete` | `DELETE /repos/{owner}/{repo}/milestones/{milestone_number}` | write | — | github |
| `issues` | `repo_milestone_get` | `GET /repos/{owner}/{repo}/milestones/{milestone_number}` | read | — | github |
| `issues` | `repo_milestone_label_list` | `GET /repos/{owner}/{repo}/milestones/{milestone_number}/labels` | read | link_header | github |
| `issues` | `repo_milestone_list` | `GET /repos/{owner}/{repo}/milestones` | read | link_header | github |
| `issues` | `repo_milestone_update` | `PATCH /repos/{owner}/{repo}/milestones/{milestone_number}` | write | — | github |
| `issues` | `user_issue_list` | `GET /user/issues` | read | link_header | github |
| `licenses` | `license_get` | `GET /licenses/{license}` | read | — | github |
| `licenses` | `license_list` | `GET /licenses` | read | page_number | github |
| `licenses` | `repo_license_get` | `GET /repos/{owner}/{repo}/license` | read | — | github |
| `markdown` | `markdown_render` | `POST /markdown` | write | — | github |
| `meta` | `meta_get` | `GET /meta` | read | — | github |
| `meta` | `octocat_get` | `GET /octocat` | read | — | github |
| `meta` | `root_get` | `GET /` | read | — | github |
| `meta` | `version_list` | `GET /versions` | read | — | github |
| `meta` | `zen_get` | `GET /zen` | read | — | github |
| `migrations` | `org_migration_archive_delete` | `DELETE /orgs/{org}/migrations/{migration_id}/archive` | write | — | github |
| `migrations` | `org_migration_create` | `POST /orgs/{org}/migrations` | write | — | github |
| `migrations` | `org_migration_get` | `GET /orgs/{org}/migrations/{migration_id}` | read | — | github |
| `migrations` | `org_migration_list` | `GET /orgs/{org}/migrations` | read | link_header | github |
| `migrations` | `org_migration_repo_unlock` | `DELETE /orgs/{org}/migrations/{migration_id}/repos/{repo_name}/lock` | write | — | github |
| `migrations` | `org_migration_repository_list` | `GET /orgs/{org}/migrations/{migration_id}/repositories` | read | link_header | github |
| `migrations` | `user_migration_archive_delete` | `DELETE /user/migrations/{migration_id}/archive` | write | — | github |
| `migrations` | `user_migration_create` | `POST /user/migrations` | write | — | github |
| `migrations` | `user_migration_get` | `GET /user/migrations/{migration_id}` | read | — | github |
| `migrations` | `user_migration_list` | `GET /user/migrations` | read | link_header | github |
| `migrations` | `user_migration_repo_unlock` | `DELETE /user/migrations/{migration_id}/repos/{repo_name}/lock` | write | — | github |
| `migrations` | `user_migration_repository_list` | `GET /user/migrations/{migration_id}/repositories` | read | link_header | github |
| `oidc` | `enterprise_action_oidc_customization_property_repo_create` | `POST /enterprises/{enterprise}/actions/oidc/customization/properties/repo` | write | — | github |
| `oidc` | `enterprise_action_oidc_customization_property_repo_delete` | `DELETE /enterprises/{enterprise}/actions/oidc/customization/properties/repo/{custom_property_name}` | write | — | github |
| `oidc` | `enterprise_action_oidc_customization_property_repo_list` | `GET /enterprises/{enterprise}/actions/oidc/customization/properties/repo` | read | — | github |
| `oidc` | `org_action_oidc_customization_property_repo_create` | `POST /orgs/{org}/actions/oidc/customization/properties/repo` | write | — | github |
| `oidc` | `org_action_oidc_customization_property_repo_delete` | `DELETE /orgs/{org}/actions/oidc/customization/properties/repo/{custom_property_name}` | write | — | github |
| `oidc` | `org_action_oidc_customization_property_repo_list` | `GET /orgs/{org}/actions/oidc/customization/properties/repo` | read | — | github |
| `oidc` | `org_action_oidc_customization_sub_get` | `GET /orgs/{org}/actions/oidc/customization/sub` | read | — | github |
| `oidc` | `org_action_oidc_customization_sub_update` | `PUT /orgs/{org}/actions/oidc/customization/sub` | write | — | github |
| `orgs` | `org_artifact_metadata_deployment_record_cluster_job_create` | `POST /orgs/{org}/artifacts/metadata/deployment-record/cluster/{cluster}/jobs` | write | — | github |
| `orgs` | `org_artifact_metadata_deployment_record_cluster_job_get` | `GET /orgs/{org}/artifacts/metadata/deployment-record/cluster/{cluster}/jobs/{job_id}` | read | — | github |
| `orgs` | `org_artifact_metadata_deployment_record_cluster_set` | `POST /orgs/{org}/artifacts/metadata/deployment-record/cluster/{cluster}` | write | — | github |
| `orgs` | `org_artifact_metadata_deployment_record_create` | `POST /orgs/{org}/artifacts/metadata/deployment-record` | write | — | github |
| `orgs` | `org_artifact_metadata_deployment_record_list` | `GET /orgs/{org}/artifacts/{subject_digest}/metadata/deployment-records` | read | — | github |
| `orgs` | `org_artifact_metadata_storage_record_create` | `POST /orgs/{org}/artifacts/metadata/storage-record` | write | — | github |
| `orgs` | `org_artifact_metadata_storage_record_list` | `GET /orgs/{org}/artifacts/{subject_digest}/metadata/storage-records` | read | — | github |
| `orgs` | `org_attestation_bulk_delete` | `POST /orgs/{org}/attestations/delete-request` | write | — | github |
| `orgs` | `org_attestation_bulk_list` | `POST /orgs/{org}/attestations/bulk-list` | write | link_header | github |
| `orgs` | `org_attestation_delete` | `DELETE /orgs/{org}/attestations/{attestation_id}` | write | — | github |
| `orgs` | `org_attestation_digest_delete` | `DELETE /orgs/{org}/attestations/digest/{subject_digest}` | write | — | github |
| `orgs` | `org_attestation_list` | `GET /orgs/{org}/attestations/{subject_digest}` | read | link_header | github |
| `orgs` | `org_attestation_repository_list` | `GET /orgs/{org}/attestations/repositories` | read | link_header | github |
| `orgs` | `org_block_add` | `PUT /orgs/{org}/blocks/{username}` | write | — | github |
| `orgs` | `org_block_check` | `GET /orgs/{org}/blocks/{username}` | read | — | github |
| `orgs` | `org_block_list` | `GET /orgs/{org}/blocks` | read | page_number | github |
| `orgs` | `org_block_remove` | `DELETE /orgs/{org}/blocks/{username}` | write | — | github |
| `orgs` | `org_delete` | `DELETE /orgs/{org}` | write | — | github |
| `orgs` | `org_failed_invitation_list` | `GET /orgs/{org}/failed_invitations` | read | link_header | github |
| `orgs` | `org_get` | `GET /orgs/{org}` | read | — | github |
| `orgs` | `org_hook_config_get` | `GET /orgs/{org}/hooks/{hook_id}/config` | read | — | github |
| `orgs` | `org_hook_config_update` | `PATCH /orgs/{org}/hooks/{hook_id}/config` | write | — | github |
| `orgs` | `org_hook_create` | `POST /orgs/{org}/hooks` | write | — | github |
| `orgs` | `org_hook_delete` | `DELETE /orgs/{org}/hooks/{hook_id}` | write | — | github |
| `orgs` | `org_hook_delivery_get` | `GET /orgs/{org}/hooks/{hook_id}/deliveries/{delivery_id}` | read | — | github |
| `orgs` | `org_hook_delivery_list` | `GET /orgs/{org}/hooks/{hook_id}/deliveries` | read | link_header | github |
| `orgs` | `org_hook_delivery_redeliver` | `POST /orgs/{org}/hooks/{hook_id}/deliveries/{delivery_id}/attempts` | write | — | github |
| `orgs` | `org_hook_get` | `GET /orgs/{org}/hooks/{hook_id}` | read | — | github |
| `orgs` | `org_hook_list` | `GET /orgs/{org}/hooks` | read | link_header | github |
| `orgs` | `org_hook_ping` | `POST /orgs/{org}/hooks/{hook_id}/pings` | write | — | github |
| `orgs` | `org_hook_update` | `PATCH /orgs/{org}/hooks/{hook_id}` | write | — | github |
| `orgs` | `org_insight_api_route_stat_list` | `GET /orgs/{org}/insights/api/route-stats/{actor_type}/{actor_id}` | read | page_number | github |
| `orgs` | `org_insight_api_subject_stat_list` | `GET /orgs/{org}/insights/api/subject-stats` | read | page_number | github |
| `orgs` | `org_insight_api_summary_stat_actor_get` | `GET /orgs/{org}/insights/api/summary-stats/{actor_type}/{actor_id}` | read | — | github |
| `orgs` | `org_insight_api_summary_stat_get` | `GET /orgs/{org}/insights/api/summary-stats` | read | — | github |
| `orgs` | `org_insight_api_summary_stat_user_get` | `GET /orgs/{org}/insights/api/summary-stats/users/{user_id}` | read | — | github |
| `orgs` | `org_insight_api_time_stat_actor_list` | `GET /orgs/{org}/insights/api/time-stats/{actor_type}/{actor_id}` | read | — | github |
| `orgs` | `org_insight_api_time_stat_list` | `GET /orgs/{org}/insights/api/time-stats` | read | — | github |
| `orgs` | `org_insight_api_time_stat_user_list` | `GET /orgs/{org}/insights/api/time-stats/users/{user_id}` | read | — | github |
| `orgs` | `org_insight_api_user_stat_list` | `GET /orgs/{org}/insights/api/user-stats/{user_id}` | read | page_number | github |
| `orgs` | `org_installation_list` | `GET /orgs/{org}/installations` | read | link_header | github |
| `orgs` | `org_invitation_cancel` | `DELETE /orgs/{org}/invitations/{invitation_id}` | write | — | github |
| `orgs` | `org_invitation_create` | `POST /orgs/{org}/invitations` | write | — | github |
| `orgs` | `org_invitation_list` | `GET /orgs/{org}/invitations` | read | link_header | github |
| `orgs` | `org_invitation_team_list` | `GET /orgs/{org}/invitations/{invitation_id}/teams` | read | link_header | github |
| `orgs` | `org_issue_field_create` | `POST /orgs/{org}/issue-fields` | write | — | github |
| `orgs` | `org_issue_field_delete` | `DELETE /orgs/{org}/issue-fields/{issue_field_id}` | write | — | github |
| `orgs` | `org_issue_field_list` | `GET /orgs/{org}/issue-fields` | read | — | github |
| `orgs` | `org_issue_field_update` | `PATCH /orgs/{org}/issue-fields/{issue_field_id}` | write | — | github |
| `orgs` | `org_issue_type_create` | `POST /orgs/{org}/issue-types` | write | — | github |
| `orgs` | `org_issue_type_delete` | `DELETE /orgs/{org}/issue-types/{issue_type_id}` | write | — | github |
| `orgs` | `org_issue_type_list` | `GET /orgs/{org}/issue-types` | read | — | github |
| `orgs` | `org_issue_type_update` | `PUT /orgs/{org}/issue-types/{issue_type_id}` | write | — | github |
| `orgs` | `org_member_check` | `GET /orgs/{org}/members/{username}` | read | — | github |
| `orgs` | `org_member_list` | `GET /orgs/{org}/members` | read | link_header | github |
| `orgs` | `org_member_remove` | `DELETE /orgs/{org}/members/{username}` | write | — | github |
| `orgs` | `org_membership_get` | `GET /orgs/{org}/memberships/{username}` | read | — | github |
| `orgs` | `org_membership_remove` | `DELETE /orgs/{org}/memberships/{username}` | write | — | github |
| `orgs` | `org_membership_set` | `PUT /orgs/{org}/memberships/{username}` | write | — | github |
| `orgs` | `org_outside_collaborator_convert` | `PUT /orgs/{org}/outside_collaborators/{username}` | write | — | github |
| `orgs` | `org_outside_collaborator_list` | `GET /orgs/{org}/outside_collaborators` | read | link_header | github |
| `orgs` | `org_outside_collaborator_remove` | `DELETE /orgs/{org}/outside_collaborators/{username}` | write | — | github |
| `orgs` | `org_personal_access_token_list` | `GET /orgs/{org}/personal-access-tokens` | read | link_header | github |
| `orgs` | `org_personal_access_token_repository_list` | `GET /orgs/{org}/personal-access-tokens/{pat_id}/repositories` | read | link_header | github |
| `orgs` | `org_personal_access_token_request_list` | `GET /orgs/{org}/personal-access-token-requests` | read | link_header | github |
| `orgs` | `org_personal_access_token_request_repository_list` | `GET /orgs/{org}/personal-access-token-requests/{pat_request_id}/repositories` | read | link_header | github |
| `orgs` | `org_personal_access_token_request_review` | `POST /orgs/{org}/personal-access-token-requests/{pat_request_id}` | write | — | github |
| `orgs` | `org_personal_access_token_request_review_bulk` | `POST /orgs/{org}/personal-access-token-requests` | write | — | github |
| `orgs` | `org_personal_access_token_update` | `POST /orgs/{org}/personal-access-tokens/{pat_id}` | write | — | github |
| `orgs` | `org_personal_access_token_update_bulk` | `POST /orgs/{org}/personal-access-tokens` | write | — | github |
| `orgs` | `org_property_installation_create` | `POST /orgs/{org}/properties/installations` | write | — | github |
| `orgs` | `org_property_installation_list` | `GET /orgs/{org}/properties/installations` | read | — | github |
| `orgs` | `org_property_installation_schema_get` | `GET /orgs/{org}/properties/installations/schema` | read | — | github |
| `orgs` | `org_property_installation_value_delete` | `DELETE /orgs/{org}/properties/installations/values/{property_name}` | write | — | github |
| `orgs` | `org_property_installation_value_property_update` | `PATCH /orgs/{org}/properties/installations/values/{property_name}` | write | — | github |
| `orgs` | `org_property_installation_value_update` | `PATCH /orgs/{org}/properties/installations/values` | write | — | github |
| `orgs` | `org_property_schema_delete` | `DELETE /orgs/{org}/properties/schema/{custom_property_name}` | write | — | github |
| `orgs` | `org_property_schema_get` | `GET /orgs/{org}/properties/schema/{custom_property_name}` | read | — | github |
| `orgs` | `org_property_schema_list` | `GET /orgs/{org}/properties/schema` | read | — | github |
| `orgs` | `org_property_schema_update` | `PUT /orgs/{org}/properties/schema/{custom_property_name}` | write | — | github |
| `orgs` | `org_property_schema_update_bulk` | `PATCH /orgs/{org}/properties/schema` | write | — | github |
| `orgs` | `org_property_value_list` | `GET /orgs/{org}/properties/values` | read | link_header | github |
| `orgs` | `org_property_value_update` | `PATCH /orgs/{org}/properties/values` | write | — | github |
| `orgs` | `org_public_member_check` | `GET /orgs/{org}/public_members/{username}` | read | — | github |
| `orgs` | `org_public_member_conceal` | `DELETE /orgs/{org}/public_members/{username}` | write | — | github |
| `orgs` | `org_public_member_list` | `GET /orgs/{org}/public_members` | read | link_header | github |
| `orgs` | `org_public_member_publicize` | `PUT /orgs/{org}/public_members/{username}` | write | — | github |
| `orgs` | `org_role_get` | `GET /orgs/{org}/organization-roles/{role_id}` | read | — | github |
| `orgs` | `org_role_list` | `GET /orgs/{org}/organization-roles` | read | — | github |
| `orgs` | `org_role_team_assign` | `PUT /orgs/{org}/organization-roles/teams/{team_slug}/{role_id}` | write | — | github |
| `orgs` | `org_role_team_clear` | `DELETE /orgs/{org}/organization-roles/teams/{team_slug}` | write | — | github |
| `orgs` | `org_role_team_list` | `GET /orgs/{org}/organization-roles/{role_id}/teams` | read | link_header | github |
| `orgs` | `org_role_team_remove` | `DELETE /orgs/{org}/organization-roles/teams/{team_slug}/{role_id}` | write | — | github |
| `orgs` | `org_role_user_assign` | `PUT /orgs/{org}/organization-roles/users/{username}/{role_id}` | write | — | github |
| `orgs` | `org_role_user_clear` | `DELETE /orgs/{org}/organization-roles/users/{username}` | write | — | github |
| `orgs` | `org_role_user_list` | `GET /orgs/{org}/organization-roles/{role_id}/users` | read | link_header | github |
| `orgs` | `org_role_user_remove` | `DELETE /orgs/{org}/organization-roles/users/{username}/{role_id}` | write | — | github |
| `orgs` | `org_ruleset_history_list` | `GET /orgs/{org}/rulesets/{ruleset_id}/history` | read | page_number | github |
| `orgs` | `org_ruleset_version_get` | `GET /orgs/{org}/rulesets/{ruleset_id}/history/{version_id}` | read | — | github |
| `orgs` | `org_setting_immutable_release_get` | `GET /orgs/{org}/settings/immutable-releases` | read | — | github |
| `orgs` | `org_setting_immutable_release_repository_add` | `PUT /orgs/{org}/settings/immutable-releases/repositories/{repository_id}` | write | — | github |
| `orgs` | `org_setting_immutable_release_repository_list` | `GET /orgs/{org}/settings/immutable-releases/repositories` | read | page_number | github |
| `orgs` | `org_setting_immutable_release_repository_remove` | `DELETE /orgs/{org}/settings/immutable-releases/repositories/{repository_id}` | write | — | github |
| `orgs` | `org_setting_immutable_release_repository_set` | `PUT /orgs/{org}/settings/immutable-releases/repositories` | write | — | github |
| `orgs` | `org_setting_immutable_release_update` | `PUT /orgs/{org}/settings/immutable-releases` | write | — | github |
| `orgs` | `org_update` | `PATCH /orgs/{org}` | write | — | github |
| `orgs` | `organization_list` | `GET /organizations` | read | link_header | github |
| `orgs` | `user_membership_org_get` | `GET /user/memberships/orgs/{org}` | read | — | github |
| `orgs` | `user_membership_org_list` | `GET /user/memberships/orgs` | read | link_header | github |
| `orgs` | `user_membership_org_update` | `PATCH /user/memberships/orgs/{org}` | write | — | github |
| `orgs` | `user_org_list` | `GET /user/orgs` | read | link_header | github |
| `orgs` | `users_org_list` | `GET /users/{username}/orgs` | read | link_header | github |
| `packages` | `org_docker_conflict_list` | `GET /orgs/{org}/docker/conflicts` | read | — | github |
| `packages` | `org_package_delete` | `DELETE /orgs/{org}/packages/{package_type}/{package_name}` | write | — | github |
| `packages` | `org_package_get` | `GET /orgs/{org}/packages/{package_type}/{package_name}` | read | — | github |
| `packages` | `org_package_list` | `GET /orgs/{org}/packages` | read | page_number | github |
| `packages` | `org_package_restore` | `POST /orgs/{org}/packages/{package_type}/{package_name}/restore` | write | — | github |
| `packages` | `org_package_version_delete` | `DELETE /orgs/{org}/packages/{package_type}/{package_name}/versions/{package_version_id}` | write | — | github |
| `packages` | `org_package_version_get` | `GET /orgs/{org}/packages/{package_type}/{package_name}/versions/{package_version_id}` | read | — | github |
| `packages` | `org_package_version_list` | `GET /orgs/{org}/packages/{package_type}/{package_name}/versions` | read | page_number | github |
| `packages` | `org_package_version_restore` | `POST /orgs/{org}/packages/{package_type}/{package_name}/versions/{package_version_id}/restore` | write | — | github |
| `packages` | `user_docker_conflict_list` | `GET /user/docker/conflicts` | read | — | github |
| `packages` | `user_package_delete` | `DELETE /user/packages/{package_type}/{package_name}` | write | — | github |
| `packages` | `user_package_get` | `GET /user/packages/{package_type}/{package_name}` | read | — | github |
| `packages` | `user_package_list` | `GET /user/packages` | read | page_number | github |
| `packages` | `user_package_restore` | `POST /user/packages/{package_type}/{package_name}/restore` | write | — | github |
| `packages` | `user_package_version_delete` | `DELETE /user/packages/{package_type}/{package_name}/versions/{package_version_id}` | write | — | github |
| `packages` | `user_package_version_get` | `GET /user/packages/{package_type}/{package_name}/versions/{package_version_id}` | read | — | github |
| `packages` | `user_package_version_list` | `GET /user/packages/{package_type}/{package_name}/versions` | read | page_number | github |
| `packages` | `user_package_version_restore` | `POST /user/packages/{package_type}/{package_name}/versions/{package_version_id}/restore` | write | — | github |
| `packages` | `users_docker_conflict_list` | `GET /users/{username}/docker/conflicts` | read | — | github |
| `packages` | `users_package_delete` | `DELETE /users/{username}/packages/{package_type}/{package_name}` | write | — | github |
| `packages` | `users_package_get` | `GET /users/{username}/packages/{package_type}/{package_name}` | read | — | github |
| `packages` | `users_package_list` | `GET /users/{username}/packages` | read | page_number | github |
| `packages` | `users_package_restore` | `POST /users/{username}/packages/{package_type}/{package_name}/restore` | write | — | github |
| `packages` | `users_package_version_delete` | `DELETE /users/{username}/packages/{package_type}/{package_name}/versions/{package_version_id}` | write | — | github |
| `packages` | `users_package_version_get` | `GET /users/{username}/packages/{package_type}/{package_name}/versions/{package_version_id}` | read | — | github |
| `packages` | `users_package_version_list` | `GET /users/{username}/packages/{package_type}/{package_name}/versions` | read | — | github |
| `packages` | `users_package_version_restore` | `POST /users/{username}/packages/{package_type}/{package_name}/versions/{package_version_id}/restore` | write | — | github |
| `private_registries` | `org_private_registry_create` | `POST /orgs/{org}/private-registries` | write | — | github |
| `private_registries` | `org_private_registry_delete` | `DELETE /orgs/{org}/private-registries/{secret_name}` | write | — | github |
| `private_registries` | `org_private_registry_get` | `GET /orgs/{org}/private-registries/{secret_name}` | read | — | github |
| `private_registries` | `org_private_registry_list` | `GET /orgs/{org}/private-registries` | read | link_header | github |
| `private_registries` | `org_private_registry_public_key_get` | `GET /orgs/{org}/private-registries/public-key` | read | link_header | github |
| `private_registries` | `org_private_registry_update` | `PATCH /orgs/{org}/private-registries/{secret_name}` | write | — | github |
| `projects` | `org_project_draft_create` | `POST /orgs/{org}/projectsV2/{project_number}/drafts` | write | — | github |
| `projects` | `org_project_field_create` | `POST /orgs/{org}/projectsV2/{project_number}/fields` | write | — | github |
| `projects` | `org_project_field_get` | `GET /orgs/{org}/projectsV2/{project_number}/fields/{field_id}` | read | link_header | github |
| `projects` | `org_project_field_list` | `GET /orgs/{org}/projectsV2/{project_number}/fields` | read | link_header | github |
| `projects` | `org_project_get` | `GET /orgs/{org}/projectsV2/{project_number}` | read | link_header | github |
| `projects` | `org_project_item_add` | `POST /orgs/{org}/projectsV2/{project_number}/items` | write | — | github |
| `projects` | `org_project_item_delete` | `DELETE /orgs/{org}/projectsV2/{project_number}/items/{item_id}` | write | — | github |
| `projects` | `org_project_item_get` | `GET /orgs/{org}/projectsV2/{project_number}/items/{item_id}` | read | link_header | github |
| `projects` | `org_project_item_list` | `GET /orgs/{org}/projectsV2/{project_number}/items` | read | link_header | github |
| `projects` | `org_project_item_update` | `PATCH /orgs/{org}/projectsV2/{project_number}/items/{item_id}` | write | — | github |
| `projects` | `org_project_list` | `GET /orgs/{org}/projectsV2` | read | link_header | github |
| `projects` | `org_project_view_create` | `POST /orgs/{org}/projectsV2/{project_number}/views` | write | — | github |
| `projects` | `org_project_view_item_list` | `GET /orgs/{org}/projectsV2/{project_number}/views/{view_number}/items` | read | link_header | github |
| `projects` | `users_project_draft_create` | `POST /user/{user_id}/projectsV2/{project_number}/drafts` | write | — | github |
| `projects` | `users_project_field_create` | `POST /users/{username}/projectsV2/{project_number}/fields` | write | — | github |
| `projects` | `users_project_field_get` | `GET /users/{username}/projectsV2/{project_number}/fields/{field_id}` | read | link_header | github |
| `projects` | `users_project_field_list` | `GET /users/{username}/projectsV2/{project_number}/fields` | read | link_header | github |
| `projects` | `users_project_get` | `GET /users/{username}/projectsV2/{project_number}` | read | link_header | github |
| `projects` | `users_project_item_add` | `POST /users/{username}/projectsV2/{project_number}/items` | write | — | github |
| `projects` | `users_project_item_delete` | `DELETE /users/{username}/projectsV2/{project_number}/items/{item_id}` | write | — | github |
| `projects` | `users_project_item_get` | `GET /users/{username}/projectsV2/{project_number}/items/{item_id}` | read | link_header | github |
| `projects` | `users_project_item_list` | `GET /users/{username}/projectsV2/{project_number}/items` | read | link_header | github |
| `projects` | `users_project_item_update` | `PATCH /users/{username}/projectsV2/{project_number}/items/{item_id}` | write | — | github |
| `projects` | `users_project_list` | `GET /users/{username}/projectsV2` | read | link_header | github |
| `projects` | `users_project_view_create` | `POST /users/{user_id}/projectsV2/{project_number}/views` | write | — | github |
| `projects` | `users_project_view_item_list` | `GET /users/{username}/projectsV2/{project_number}/views/{view_number}/items` | read | link_header | github |
| `pulls` | `repo_pull_branch_update` | `PUT /repos/{owner}/{repo}/pulls/{pull_number}/update-branch` | write | — | github |
| `pulls` | `repo_pull_comment_create` | `POST /repos/{owner}/{repo}/pulls/{pull_number}/comments` | write | — | github |
| `pulls` | `repo_pull_comment_delete` | `DELETE /repos/{owner}/{repo}/pulls/comments/{comment_id}` | write | — | github |
| `pulls` | `repo_pull_comment_get` | `GET /repos/{owner}/{repo}/pulls/comments/{comment_id}` | read | — | github |
| `pulls` | `repo_pull_comment_list` | `GET /repos/{owner}/{repo}/pulls/{pull_number}/comments` | read | link_header | github |
| `pulls` | `repo_pull_comment_list_all` | `GET /repos/{owner}/{repo}/pulls/comments` | read | link_header | github |
| `pulls` | `repo_pull_comment_reply` | `POST /repos/{owner}/{repo}/pulls/{pull_number}/comments/{comment_id}/replies` | write | — | github |
| `pulls` | `repo_pull_comment_update` | `PATCH /repos/{owner}/{repo}/pulls/comments/{comment_id}` | write | — | github |
| `pulls` | `repo_pull_commit_list` | `GET /repos/{owner}/{repo}/pulls/{pull_number}/commits` | read | link_header | github |
| `pulls` | `repo_pull_copilot_review_request` | `POST /repos/{owner}/{repo}/pulls/{pull_number}/copilot-code-review` | write | — | github |
| `pulls` | `repo_pull_create` | `POST /repos/{owner}/{repo}/pulls` | write | — | github |
| `pulls` | `repo_pull_file_list` | `GET /repos/{owner}/{repo}/pulls/{pull_number}/files` | read | link_header | github |
| `pulls` | `repo_pull_get` | `GET /repos/{owner}/{repo}/pulls/{pull_number}` | read | — | github |
| `pulls` | `repo_pull_list` | `GET /repos/{owner}/{repo}/pulls` | read | link_header | github |
| `pulls` | `repo_pull_merge` | `PUT /repos/{owner}/{repo}/pulls/{pull_number}/merge` | write | — | github |
| `pulls` | `repo_pull_merge_async` | `PUT /repos/{owner}/{repo}/pulls/{pull_number}/merge-async` | write | — | github |
| `pulls` | `repo_pull_merge_async_get` | `GET /repos/{owner}/{repo}/pulls/{pull_number}/merge-async/{uuid}` | read | — | github |
| `pulls` | `repo_pull_merged_check` | `GET /repos/{owner}/{repo}/pulls/{pull_number}/merge` | read | — | github |
| `pulls` | `repo_pull_requested_reviewer_add` | `POST /repos/{owner}/{repo}/pulls/{pull_number}/requested_reviewers` | write | — | github |
| `pulls` | `repo_pull_requested_reviewer_list` | `GET /repos/{owner}/{repo}/pulls/{pull_number}/requested_reviewers` | read | link_header | github |
| `pulls` | `repo_pull_requested_reviewer_remove` | `DELETE /repos/{owner}/{repo}/pulls/{pull_number}/requested_reviewers` | write | — | github |
| `pulls` | `repo_pull_requested_reviewer_rerequest` | `POST /repos/{owner}/{repo}/pulls/{pull_number}/requested_reviewers/rerequest` | write | — | github |
| `pulls` | `repo_pull_review_comment_list` | `GET /repos/{owner}/{repo}/pulls/{pull_number}/reviews/{review_id}/comments` | read | link_header | github |
| `pulls` | `repo_pull_review_create` | `POST /repos/{owner}/{repo}/pulls/{pull_number}/reviews` | write | — | github |
| `pulls` | `repo_pull_review_delete` | `DELETE /repos/{owner}/{repo}/pulls/{pull_number}/reviews/{review_id}` | write | — | github |
| `pulls` | `repo_pull_review_dismiss` | `PUT /repos/{owner}/{repo}/pulls/{pull_number}/reviews/{review_id}/dismissals` | write | — | github |
| `pulls` | `repo_pull_review_get` | `GET /repos/{owner}/{repo}/pulls/{pull_number}/reviews/{review_id}` | read | — | github |
| `pulls` | `repo_pull_review_list` | `GET /repos/{owner}/{repo}/pulls/{pull_number}/reviews` | read | link_header | github |
| `pulls` | `repo_pull_review_submit` | `POST /repos/{owner}/{repo}/pulls/{pull_number}/reviews/{review_id}/events` | write | — | github |
| `pulls` | `repo_pull_review_update` | `PUT /repos/{owner}/{repo}/pulls/{pull_number}/reviews/{review_id}` | write | — | github |
| `pulls` | `repo_pull_update` | `PATCH /repos/{owner}/{repo}/pulls/{pull_number}` | write | — | github |
| `pulls` | `repo_stack_add` | `POST /repos/{owner}/{repo}/stacks/{stack_number}/add` | write | — | github |
| `pulls` | `repo_stack_create` | `POST /repos/{owner}/{repo}/stacks` | write | — | github |
| `pulls` | `repo_stack_get` | `GET /repos/{owner}/{repo}/stacks/{stack_number}` | read | — | github |
| `pulls` | `repo_stack_list` | `GET /repos/{owner}/{repo}/stacks` | read | page_number | github |
| `pulls` | `repo_stack_remove` | `POST /repos/{owner}/{repo}/stacks/{stack_number}/unstack` | write | — | github |
| `rate_limit` | `rate_limit_get` | `GET /rate_limit` | read | — | github |
| `reactions` | `repo_comment_reaction_create` | `POST /repos/{owner}/{repo}/comments/{comment_id}/reactions` | write | — | github |
| `reactions` | `repo_comment_reaction_delete` | `DELETE /repos/{owner}/{repo}/comments/{comment_id}/reactions/{reaction_id}` | write | — | github |
| `reactions` | `repo_comment_reaction_list` | `GET /repos/{owner}/{repo}/comments/{comment_id}/reactions` | read | link_header | github |
| `reactions` | `repo_issue_comment_reaction_create` | `POST /repos/{owner}/{repo}/issues/comments/{comment_id}/reactions` | write | — | github |
| `reactions` | `repo_issue_comment_reaction_delete` | `DELETE /repos/{owner}/{repo}/issues/comments/{comment_id}/reactions/{reaction_id}` | write | — | github |
| `reactions` | `repo_issue_comment_reaction_list` | `GET /repos/{owner}/{repo}/issues/comments/{comment_id}/reactions` | read | link_header | github |
| `reactions` | `repo_issue_reaction_create` | `POST /repos/{owner}/{repo}/issues/{issue_number}/reactions` | write | — | github |
| `reactions` | `repo_issue_reaction_delete` | `DELETE /repos/{owner}/{repo}/issues/{issue_number}/reactions/{reaction_id}` | write | — | github |
| `reactions` | `repo_issue_reaction_list` | `GET /repos/{owner}/{repo}/issues/{issue_number}/reactions` | read | link_header | github |
| `reactions` | `repo_pull_comment_reaction_create` | `POST /repos/{owner}/{repo}/pulls/comments/{comment_id}/reactions` | write | — | github |
| `reactions` | `repo_pull_comment_reaction_delete` | `DELETE /repos/{owner}/{repo}/pulls/comments/{comment_id}/reactions/{reaction_id}` | write | — | github |
| `reactions` | `repo_pull_comment_reaction_list` | `GET /repos/{owner}/{repo}/pulls/comments/{comment_id}/reactions` | read | link_header | github |
| `reactions` | `repo_release_reaction_create` | `POST /repos/{owner}/{repo}/releases/{release_id}/reactions` | write | — | github |
| `reactions` | `repo_release_reaction_delete` | `DELETE /repos/{owner}/{repo}/releases/{release_id}/reactions/{reaction_id}` | write | — | github |
| `reactions` | `repo_release_reaction_list` | `GET /repos/{owner}/{repo}/releases/{release_id}/reactions` | read | link_header | github |
| `repos` | `org_repo_create` | `POST /orgs/{org}/repos` | write | — | github |
| `repos` | `org_repo_list` | `GET /orgs/{org}/repos` | read | link_header | github |
| `repos` | `org_ruleset_create` | `POST /orgs/{org}/rulesets` | write | — | github |
| `repos` | `org_ruleset_delete` | `DELETE /orgs/{org}/rulesets/{ruleset_id}` | write | — | github |
| `repos` | `org_ruleset_get` | `GET /orgs/{org}/rulesets/{ruleset_id}` | read | — | github |
| `repos` | `org_ruleset_list` | `GET /orgs/{org}/rulesets` | read | page_number | github |
| `repos` | `org_ruleset_rule_suite_get` | `GET /orgs/{org}/rulesets/rule-suites/{rule_suite_id}` | read | — | github |
| `repos` | `org_ruleset_rule_suite_list` | `GET /orgs/{org}/rulesets/rule-suites` | read | page_number | github |
| `repos` | `org_ruleset_update` | `PUT /orgs/{org}/rulesets/{ruleset_id}` | write | — | github |
| `repos` | `repo_activity_list` | `GET /repos/{owner}/{repo}/activity` | read | link_header | github |
| `repos` | `repo_attestation_create` | `POST /repos/{owner}/{repo}/attestations` | write | — | github |
| `repos` | `repo_attestation_list` | `GET /repos/{owner}/{repo}/attestations/{subject_digest}` | read | link_header | github |
| `repos` | `repo_autolink_create` | `POST /repos/{owner}/{repo}/autolinks` | write | — | github |
| `repos` | `repo_autolink_delete` | `DELETE /repos/{owner}/{repo}/autolinks/{autolink_id}` | write | — | github |
| `repos` | `repo_autolink_get` | `GET /repos/{owner}/{repo}/autolinks/{autolink_id}` | read | — | github |
| `repos` | `repo_autolink_list` | `GET /repos/{owner}/{repo}/autolinks` | read | — | github |
| `repos` | `repo_automated_security_fix_disable` | `DELETE /repos/{owner}/{repo}/automated-security-fixes` | write | — | github |
| `repos` | `repo_automated_security_fix_enable` | `PUT /repos/{owner}/{repo}/automated-security-fixes` | write | — | github |
| `repos` | `repo_automated_security_fix_get` | `GET /repos/{owner}/{repo}/automated-security-fixes` | read | — | github |
| `repos` | `repo_branch_get` | `GET /repos/{owner}/{repo}/branches/{branch}` | read | — | github |
| `repos` | `repo_branch_list` | `GET /repos/{owner}/{repo}/branches` | read | link_header | github |
| `repos` | `repo_branch_protection_delete` | `DELETE /repos/{owner}/{repo}/branches/{branch}/protection` | write | — | github |
| `repos` | `repo_branch_protection_enforce_admin_delete` | `DELETE /repos/{owner}/{repo}/branches/{branch}/protection/enforce_admins` | write | — | github |
| `repos` | `repo_branch_protection_enforce_admin_get` | `GET /repos/{owner}/{repo}/branches/{branch}/protection/enforce_admins` | read | — | github |
| `repos` | `repo_branch_protection_enforce_admin_set` | `POST /repos/{owner}/{repo}/branches/{branch}/protection/enforce_admins` | write | — | github |
| `repos` | `repo_branch_protection_get` | `GET /repos/{owner}/{repo}/branches/{branch}/protection` | read | — | github |
| `repos` | `repo_branch_protection_required_pull_request_review_delete` | `DELETE /repos/{owner}/{repo}/branches/{branch}/protection/required_pull_request_reviews` | write | — | github |
| `repos` | `repo_branch_protection_required_pull_request_review_get` | `GET /repos/{owner}/{repo}/branches/{branch}/protection/required_pull_request_reviews` | read | — | github |
| `repos` | `repo_branch_protection_required_pull_request_review_update` | `PATCH /repos/{owner}/{repo}/branches/{branch}/protection/required_pull_request_reviews` | write | — | github |
| `repos` | `repo_branch_protection_required_signature_create` | `POST /repos/{owner}/{repo}/branches/{branch}/protection/required_signatures` | write | — | github |
| `repos` | `repo_branch_protection_required_signature_delete` | `DELETE /repos/{owner}/{repo}/branches/{branch}/protection/required_signatures` | write | — | github |
| `repos` | `repo_branch_protection_required_signature_get` | `GET /repos/{owner}/{repo}/branches/{branch}/protection/required_signatures` | read | — | github |
| `repos` | `repo_branch_protection_required_status_check_context_add` | `POST /repos/{owner}/{repo}/branches/{branch}/protection/required_status_checks/contexts` | write | — | github |
| `repos` | `repo_branch_protection_required_status_check_context_list` | `GET /repos/{owner}/{repo}/branches/{branch}/protection/required_status_checks/contexts` | read | — | github |
| `repos` | `repo_branch_protection_required_status_check_context_remove` | `DELETE /repos/{owner}/{repo}/branches/{branch}/protection/required_status_checks/contexts` | write | — | github |
| `repos` | `repo_branch_protection_required_status_check_context_set` | `PUT /repos/{owner}/{repo}/branches/{branch}/protection/required_status_checks/contexts` | write | — | github |
| `repos` | `repo_branch_protection_required_status_check_delete` | `DELETE /repos/{owner}/{repo}/branches/{branch}/protection/required_status_checks` | write | — | github |
| `repos` | `repo_branch_protection_required_status_check_get` | `GET /repos/{owner}/{repo}/branches/{branch}/protection/required_status_checks` | read | — | github |
| `repos` | `repo_branch_protection_required_status_check_update` | `PATCH /repos/{owner}/{repo}/branches/{branch}/protection/required_status_checks` | write | — | github |
| `repos` | `repo_branch_protection_restriction_app_add` | `POST /repos/{owner}/{repo}/branches/{branch}/protection/restrictions/apps` | write | — | github |
| `repos` | `repo_branch_protection_restriction_app_list` | `GET /repos/{owner}/{repo}/branches/{branch}/protection/restrictions/apps` | read | — | github |
| `repos` | `repo_branch_protection_restriction_app_remove` | `DELETE /repos/{owner}/{repo}/branches/{branch}/protection/restrictions/apps` | write | — | github |
| `repos` | `repo_branch_protection_restriction_app_set` | `PUT /repos/{owner}/{repo}/branches/{branch}/protection/restrictions/apps` | write | — | github |
| `repos` | `repo_branch_protection_restriction_delete` | `DELETE /repos/{owner}/{repo}/branches/{branch}/protection/restrictions` | write | — | github |
| `repos` | `repo_branch_protection_restriction_get` | `GET /repos/{owner}/{repo}/branches/{branch}/protection/restrictions` | read | — | github |
| `repos` | `repo_branch_protection_restriction_team_add` | `POST /repos/{owner}/{repo}/branches/{branch}/protection/restrictions/teams` | write | — | github |
| `repos` | `repo_branch_protection_restriction_team_list` | `GET /repos/{owner}/{repo}/branches/{branch}/protection/restrictions/teams` | read | — | github |
| `repos` | `repo_branch_protection_restriction_team_remove` | `DELETE /repos/{owner}/{repo}/branches/{branch}/protection/restrictions/teams` | write | — | github |
| `repos` | `repo_branch_protection_restriction_team_set` | `PUT /repos/{owner}/{repo}/branches/{branch}/protection/restrictions/teams` | write | — | github |
| `repos` | `repo_branch_protection_restriction_user_add` | `POST /repos/{owner}/{repo}/branches/{branch}/protection/restrictions/users` | write | — | github |
| `repos` | `repo_branch_protection_restriction_user_list` | `GET /repos/{owner}/{repo}/branches/{branch}/protection/restrictions/users` | read | — | github |
| `repos` | `repo_branch_protection_restriction_user_remove` | `DELETE /repos/{owner}/{repo}/branches/{branch}/protection/restrictions/users` | write | — | github |
| `repos` | `repo_branch_protection_restriction_user_set` | `PUT /repos/{owner}/{repo}/branches/{branch}/protection/restrictions/users` | write | — | github |
| `repos` | `repo_branch_protection_update` | `PUT /repos/{owner}/{repo}/branches/{branch}/protection` | write | — | github |
| `repos` | `repo_branch_rename` | `POST /repos/{owner}/{repo}/branches/{branch}/rename` | write | — | github |
| `repos` | `repo_codeowner_error_list` | `GET /repos/{owner}/{repo}/codeowners/errors` | read | — | github |
| `repos` | `repo_collaborator_add` | `PUT /repos/{owner}/{repo}/collaborators/{username}` | write | — | github |
| `repos` | `repo_collaborator_check` | `GET /repos/{owner}/{repo}/collaborators/{username}` | read | — | github |
| `repos` | `repo_collaborator_list` | `GET /repos/{owner}/{repo}/collaborators` | read | link_header | github |
| `repos` | `repo_collaborator_permission_get` | `GET /repos/{owner}/{repo}/collaborators/{username}/permission` | read | — | github |
| `repos` | `repo_collaborator_remove` | `DELETE /repos/{owner}/{repo}/collaborators/{username}` | write | — | github |
| `repos` | `repo_comment_delete` | `DELETE /repos/{owner}/{repo}/comments/{comment_id}` | write | — | github |
| `repos` | `repo_comment_get` | `GET /repos/{owner}/{repo}/comments/{comment_id}` | read | — | github |
| `repos` | `repo_comment_list` | `GET /repos/{owner}/{repo}/comments` | read | link_header | github |
| `repos` | `repo_comment_update` | `PATCH /repos/{owner}/{repo}/comments/{comment_id}` | write | — | github |
| `repos` | `repo_commit_branch_head_list` | `GET /repos/{owner}/{repo}/commits/{commit_sha}/branches-where-head` | read | — | github |
| `repos` | `repo_commit_comment_create` | `POST /repos/{owner}/{repo}/commits/{commit_sha}/comments` | write | — | github |
| `repos` | `repo_commit_comment_list` | `GET /repos/{owner}/{repo}/commits/{commit_sha}/comments` | read | link_header | github |
| `repos` | `repo_commit_get` | `GET /repos/{owner}/{repo}/commits/{ref}` | read | page_number | github |
| `repos` | `repo_commit_list` | `GET /repos/{owner}/{repo}/commits` | read | link_header | github |
| `repos` | `repo_commit_pull_list` | `GET /repos/{owner}/{repo}/commits/{commit_sha}/pulls` | read | link_header | github |
| `repos` | `repo_commit_status_combined_get` | `GET /repos/{owner}/{repo}/commits/{ref}/status` | read | page_number | github |
| `repos` | `repo_commit_status_list` | `GET /repos/{owner}/{repo}/commits/{ref}/statuses` | read | link_header | github |
| `repos` | `repo_community_profile_get` | `GET /repos/{owner}/{repo}/community/profile` | read | — | github |
| `repos` | `repo_compare_get` | `GET /repos/{owner}/{repo}/compare/{basehead}` | read | page_number | github |
| `repos` | `repo_content_delete` | `DELETE /repos/{owner}/{repo}/contents/{path}` | write | — | github |
| `repos` | `repo_content_update` | `PUT /repos/{owner}/{repo}/contents/{path}` | write | — | github |
| `repos` | `repo_contributor_list` | `GET /repos/{owner}/{repo}/contributors` | read | link_header | github |
| `repos` | `repo_delete` | `DELETE /repos/{owner}/{repo}` | write | — | github |
| `repos` | `repo_deployment_create` | `POST /repos/{owner}/{repo}/deployments` | write | — | github |
| `repos` | `repo_deployment_delete` | `DELETE /repos/{owner}/{repo}/deployments/{deployment_id}` | write | — | github |
| `repos` | `repo_deployment_get` | `GET /repos/{owner}/{repo}/deployments/{deployment_id}` | read | — | github |
| `repos` | `repo_deployment_list` | `GET /repos/{owner}/{repo}/deployments` | read | link_header | github |
| `repos` | `repo_deployment_status_create` | `POST /repos/{owner}/{repo}/deployments/{deployment_id}/statuses` | write | — | github |
| `repos` | `repo_deployment_status_get` | `GET /repos/{owner}/{repo}/deployments/{deployment_id}/statuses/{status_id}` | read | — | github |
| `repos` | `repo_deployment_status_list` | `GET /repos/{owner}/{repo}/deployments/{deployment_id}/statuses` | read | link_header | github |
| `repos` | `repo_dispatch` | `POST /repos/{owner}/{repo}/dispatches` | write | — | github |
| `repos` | `repo_environment_delete` | `DELETE /repos/{owner}/{repo}/environments/{environment_name}` | write | — | github |
| `repos` | `repo_environment_deployment_branch_policy_create` | `POST /repos/{owner}/{repo}/environments/{environment_name}/deployment-branch-policies` | write | — | github |
| `repos` | `repo_environment_deployment_branch_policy_delete` | `DELETE /repos/{owner}/{repo}/environments/{environment_name}/deployment-branch-policies/{branch_policy_id}` | write | — | github |
| `repos` | `repo_environment_deployment_branch_policy_get` | `GET /repos/{owner}/{repo}/environments/{environment_name}/deployment-branch-policies/{branch_policy_id}` | read | — | github |
| `repos` | `repo_environment_deployment_branch_policy_list` | `GET /repos/{owner}/{repo}/environments/{environment_name}/deployment-branch-policies` | read | page_number | github |
| `repos` | `repo_environment_deployment_branch_policy_update` | `PUT /repos/{owner}/{repo}/environments/{environment_name}/deployment-branch-policies/{branch_policy_id}` | write | — | github |
| `repos` | `repo_environment_deployment_protection_rule_app_list` | `GET /repos/{owner}/{repo}/environments/{environment_name}/deployment_protection_rules/apps` | read | page_number | github |
| `repos` | `repo_environment_deployment_protection_rule_create` | `POST /repos/{owner}/{repo}/environments/{environment_name}/deployment_protection_rules` | write | — | github |
| `repos` | `repo_environment_deployment_protection_rule_disable` | `DELETE /repos/{owner}/{repo}/environments/{environment_name}/deployment_protection_rules/{protection_rule_id}` | write | — | github |
| `repos` | `repo_environment_deployment_protection_rule_get` | `GET /repos/{owner}/{repo}/environments/{environment_name}/deployment_protection_rules/{protection_rule_id}` | read | — | github |
| `repos` | `repo_environment_deployment_protection_rule_list` | `GET /repos/{owner}/{repo}/environments/{environment_name}/deployment_protection_rules` | read | — | github |
| `repos` | `repo_environment_get` | `GET /repos/{owner}/{repo}/environments/{environment_name}` | read | — | github |
| `repos` | `repo_environment_list` | `GET /repos/{owner}/{repo}/environments` | read | page_number | github |
| `repos` | `repo_environment_update` | `PUT /repos/{owner}/{repo}/environments/{environment_name}` | write | — | github |
| `repos` | `repo_fork_create` | `POST /repos/{owner}/{repo}/forks` | write | — | github |
| `repos` | `repo_fork_list` | `GET /repos/{owner}/{repo}/forks` | read | link_header | github |
| `repos` | `repo_get` | `GET /repos/{owner}/{repo}` | read | — | github |
| `repos` | `repo_hash_algorithm_get` | `GET /repos/{owner}/{repo}/hash-algorithm` | read | — | github |
| `repos` | `repo_hook_config_get` | `GET /repos/{owner}/{repo}/hooks/{hook_id}/config` | read | — | github |
| `repos` | `repo_hook_config_update` | `PATCH /repos/{owner}/{repo}/hooks/{hook_id}/config` | write | — | github |
| `repos` | `repo_hook_create` | `POST /repos/{owner}/{repo}/hooks` | write | — | github |
| `repos` | `repo_hook_delete` | `DELETE /repos/{owner}/{repo}/hooks/{hook_id}` | write | — | github |
| `repos` | `repo_hook_delivery_get` | `GET /repos/{owner}/{repo}/hooks/{hook_id}/deliveries/{delivery_id}` | read | — | github |
| `repos` | `repo_hook_delivery_list` | `GET /repos/{owner}/{repo}/hooks/{hook_id}/deliveries` | read | link_header | github |
| `repos` | `repo_hook_delivery_redeliver` | `POST /repos/{owner}/{repo}/hooks/{hook_id}/deliveries/{delivery_id}/attempts` | write | — | github |
| `repos` | `repo_hook_get` | `GET /repos/{owner}/{repo}/hooks/{hook_id}` | read | — | github |
| `repos` | `repo_hook_list` | `GET /repos/{owner}/{repo}/hooks` | read | link_header | github |
| `repos` | `repo_hook_ping` | `POST /repos/{owner}/{repo}/hooks/{hook_id}/pings` | write | — | github |
| `repos` | `repo_hook_test` | `POST /repos/{owner}/{repo}/hooks/{hook_id}/tests` | write | — | github |
| `repos` | `repo_hook_update` | `PATCH /repos/{owner}/{repo}/hooks/{hook_id}` | write | — | github |
| `repos` | `repo_immutable_release_disable` | `DELETE /repos/{owner}/{repo}/immutable-releases` | write | — | github |
| `repos` | `repo_immutable_release_enable` | `PUT /repos/{owner}/{repo}/immutable-releases` | write | — | github |
| `repos` | `repo_immutable_release_get` | `GET /repos/{owner}/{repo}/immutable-releases` | read | — | github |
| `repos` | `repo_invitation_delete` | `DELETE /repos/{owner}/{repo}/invitations/{invitation_id}` | write | — | github |
| `repos` | `repo_invitation_list` | `GET /repos/{owner}/{repo}/invitations` | read | link_header | github |
| `repos` | `repo_invitation_update` | `PATCH /repos/{owner}/{repo}/invitations/{invitation_id}` | write | — | github |
| `repos` | `repo_issue_type_list` | `GET /repos/{owner}/{repo}/issue-types` | read | — | github |
| `repos` | `repo_key_create` | `POST /repos/{owner}/{repo}/keys` | write | — | github |
| `repos` | `repo_key_delete` | `DELETE /repos/{owner}/{repo}/keys/{key_id}` | write | — | github |
| `repos` | `repo_key_get` | `GET /repos/{owner}/{repo}/keys/{key_id}` | read | — | github |
| `repos` | `repo_key_list` | `GET /repos/{owner}/{repo}/keys` | read | link_header | github |
| `repos` | `repo_language_list` | `GET /repos/{owner}/{repo}/languages` | read | — | github |
| `repos` | `repo_merge` | `POST /repos/{owner}/{repo}/merges` | write | — | github |
| `repos` | `repo_merge_upstream` | `POST /repos/{owner}/{repo}/merge-upstream` | write | — | github |
| `repos` | `repo_page_build_create` | `POST /repos/{owner}/{repo}/pages/builds` | write | — | github |
| `repos` | `repo_page_build_get` | `GET /repos/{owner}/{repo}/pages/builds/{build_id}` | read | — | github |
| `repos` | `repo_page_build_latest_get` | `GET /repos/{owner}/{repo}/pages/builds/latest` | read | — | github |
| `repos` | `repo_page_build_list` | `GET /repos/{owner}/{repo}/pages/builds` | read | link_header | github |
| `repos` | `repo_page_create` | `POST /repos/{owner}/{repo}/pages` | write | — | github |
| `repos` | `repo_page_delete` | `DELETE /repos/{owner}/{repo}/pages` | write | — | github |
| `repos` | `repo_page_deployment_cancel` | `POST /repos/{owner}/{repo}/pages/deployments/{pages_deployment_id}/cancel` | write | — | github |
| `repos` | `repo_page_deployment_get` | `GET /repos/{owner}/{repo}/pages/deployments/{pages_deployment_id}` | read | — | github |
| `repos` | `repo_page_get` | `GET /repos/{owner}/{repo}/pages` | read | — | github |
| `repos` | `repo_page_health_get` | `GET /repos/{owner}/{repo}/pages/health` | read | — | github |
| `repos` | `repo_page_update` | `PUT /repos/{owner}/{repo}/pages` | write | — | github |
| `repos` | `repo_planning_status_list` | `GET /repos/{owner}/{repo}/planning-statuses` | read | — | github |
| `repos` | `repo_private_vulnerability_reporting_disable` | `DELETE /repos/{owner}/{repo}/private-vulnerability-reporting` | write | — | github |
| `repos` | `repo_private_vulnerability_reporting_enable` | `PUT /repos/{owner}/{repo}/private-vulnerability-reporting` | write | — | github |
| `repos` | `repo_private_vulnerability_reporting_get` | `GET /repos/{owner}/{repo}/private-vulnerability-reporting` | read | — | github |
| `repos` | `repo_property_value_list` | `GET /repos/{owner}/{repo}/properties/values` | read | — | github |
| `repos` | `repo_property_value_update` | `PATCH /repos/{owner}/{repo}/properties/values` | write | — | github |
| `repos` | `repo_readme_directory_get` | `GET /repos/{owner}/{repo}/readme/{dir}` | read | — | github |
| `repos` | `repo_readme_get` | `GET /repos/{owner}/{repo}/readme` | read | — | github |
| `repos` | `repo_release_asset_delete` | `DELETE /repos/{owner}/{repo}/releases/assets/{asset_id}` | write | — | github |
| `repos` | `repo_release_asset_get` | `GET /repos/{owner}/{repo}/releases/assets/{asset_id}` | read | — | github |
| `repos` | `repo_release_asset_list` | `GET /repos/{owner}/{repo}/releases/{release_id}/assets` | read | link_header | github |
| `repos` | `repo_release_asset_update` | `PATCH /repos/{owner}/{repo}/releases/assets/{asset_id}` | write | — | github |
| `repos` | `repo_release_create` | `POST /repos/{owner}/{repo}/releases` | write | — | github |
| `repos` | `repo_release_delete` | `DELETE /repos/{owner}/{repo}/releases/{release_id}` | write | — | github |
| `repos` | `repo_release_get` | `GET /repos/{owner}/{repo}/releases/{release_id}` | read | — | github |
| `repos` | `repo_release_latest_get` | `GET /repos/{owner}/{repo}/releases/latest` | read | — | github |
| `repos` | `repo_release_list` | `GET /repos/{owner}/{repo}/releases` | read | link_header | github |
| `repos` | `repo_release_notes_generate` | `POST /repos/{owner}/{repo}/releases/generate-notes` | write | — | github |
| `repos` | `repo_release_tag_get` | `GET /repos/{owner}/{repo}/releases/tags/{tag}` | read | — | github |
| `repos` | `repo_release_update` | `PATCH /repos/{owner}/{repo}/releases/{release_id}` | write | — | github |
| `repos` | `repo_rule_branch_list` | `GET /repos/{owner}/{repo}/rules/branches/{branch}` | read | page_number | github |
| `repos` | `repo_ruleset_create` | `POST /repos/{owner}/{repo}/rulesets` | write | — | github |
| `repos` | `repo_ruleset_delete` | `DELETE /repos/{owner}/{repo}/rulesets/{ruleset_id}` | write | — | github |
| `repos` | `repo_ruleset_get` | `GET /repos/{owner}/{repo}/rulesets/{ruleset_id}` | read | — | github |
| `repos` | `repo_ruleset_history_list` | `GET /repos/{owner}/{repo}/rulesets/{ruleset_id}/history` | read | page_number | github |
| `repos` | `repo_ruleset_list` | `GET /repos/{owner}/{repo}/rulesets` | read | page_number | github |
| `repos` | `repo_ruleset_rule_suite_get` | `GET /repos/{owner}/{repo}/rulesets/rule-suites/{rule_suite_id}` | read | — | github |
| `repos` | `repo_ruleset_rule_suite_list` | `GET /repos/{owner}/{repo}/rulesets/rule-suites` | read | page_number | github |
| `repos` | `repo_ruleset_update` | `PUT /repos/{owner}/{repo}/rulesets/{ruleset_id}` | write | — | github |
| `repos` | `repo_ruleset_version_get` | `GET /repos/{owner}/{repo}/rulesets/{ruleset_id}/history/{version_id}` | read | — | github |
| `repos` | `repo_stat_code_frequency_get` | `GET /repos/{owner}/{repo}/stats/code_frequency` | read | — | github |
| `repos` | `repo_stat_commit_activity_get` | `GET /repos/{owner}/{repo}/stats/commit_activity` | read | — | github |
| `repos` | `repo_stat_contributor_list` | `GET /repos/{owner}/{repo}/stats/contributors` | read | — | github |
| `repos` | `repo_stat_participation_get` | `GET /repos/{owner}/{repo}/stats/participation` | read | — | github |
| `repos` | `repo_stat_punch_card_get` | `GET /repos/{owner}/{repo}/stats/punch_card` | read | — | github |
| `repos` | `repo_status_create` | `POST /repos/{owner}/{repo}/statuses/{sha}` | write | — | github |
| `repos` | `repo_tag_list` | `GET /repos/{owner}/{repo}/tags` | read | link_header | github |
| `repos` | `repo_team_list` | `GET /repos/{owner}/{repo}/teams` | read | link_header | github |
| `repos` | `repo_template_generate` | `POST /repos/{template_owner}/{template_repo}/generate` | write | — | github |
| `repos` | `repo_topic_list` | `GET /repos/{owner}/{repo}/topics` | read | page_number | github |
| `repos` | `repo_topic_replace` | `PUT /repos/{owner}/{repo}/topics` | write | — | github |
| `repos` | `repo_traffic_clone_list` | `GET /repos/{owner}/{repo}/traffic/clones` | read | — | github |
| `repos` | `repo_traffic_popular_path_list` | `GET /repos/{owner}/{repo}/traffic/popular/paths` | read | — | github |
| `repos` | `repo_traffic_popular_referrer_list` | `GET /repos/{owner}/{repo}/traffic/popular/referrers` | read | — | github |
| `repos` | `repo_traffic_view_list` | `GET /repos/{owner}/{repo}/traffic/views` | read | — | github |
| `repos` | `repo_transfer` | `POST /repos/{owner}/{repo}/transfer` | write | — | github |
| `repos` | `repo_update` | `PATCH /repos/{owner}/{repo}` | write | — | github |
| `repos` | `repo_vulnerability_alert_disable` | `DELETE /repos/{owner}/{repo}/vulnerability-alerts` | write | — | github |
| `repos` | `repo_vulnerability_alert_enable` | `PUT /repos/{owner}/{repo}/vulnerability-alerts` | write | — | github |
| `repos` | `repo_vulnerability_alert_get` | `GET /repos/{owner}/{repo}/vulnerability-alerts` | read | — | github |
| `repos` | `repository_list` | `GET /repositories` | read | link_header | github |
| `repos` | `user_repo_create` | `POST /user/repos` | write | — | github |
| `repos` | `user_repo_list` | `GET /user/repos` | read | link_header | github |
| `repos` | `user_repository_invitation_accept` | `PATCH /user/repository_invitations/{invitation_id}` | write | — | github |
| `repos` | `user_repository_invitation_decline` | `DELETE /user/repository_invitations/{invitation_id}` | write | — | github |
| `repos` | `user_repository_invitation_list` | `GET /user/repository_invitations` | read | link_header | github |
| `repos` | `users_repo_list` | `GET /users/{username}/repos` | read | link_header | github |
| `search` | `search_code` | `GET /search/code` | read | page_number | github |
| `search` | `search_commits` | `GET /search/commits` | read | page_number | github |
| `search` | `search_issues` | `GET /search/issues` | read | page_number | github |
| `search` | `search_labels` | `GET /search/labels` | read | page_number | github |
| `search` | `search_repositories` | `GET /search/repositories` | read | page_number | github |
| `search` | `search_topics` | `GET /search/topics` | read | page_number | github |
| `search` | `search_users` | `GET /search/users` | read | page_number | github |
| `secret_scanning` | `org_secret_scanning_alert_list` | `GET /orgs/{org}/secret-scanning/alerts` | read | link_header | github |
| `secret_scanning` | `org_secret_scanning_custom_pattern_create` | `POST /orgs/{org}/secret-scanning/custom-patterns` | write | — | github |
| `secret_scanning` | `org_secret_scanning_custom_pattern_delete` | `DELETE /orgs/{org}/secret-scanning/custom-patterns` | write | — | github |
| `secret_scanning` | `org_secret_scanning_custom_pattern_list` | `GET /orgs/{org}/secret-scanning/custom-patterns` | read | link_header | github |
| `secret_scanning` | `org_secret_scanning_custom_pattern_update` | `PATCH /orgs/{org}/secret-scanning/custom-patterns/{pattern_id}` | write | — | github |
| `secret_scanning` | `org_secret_scanning_pattern_configuration_list` | `GET /orgs/{org}/secret-scanning/pattern-configurations` | read | — | github |
| `secret_scanning` | `org_secret_scanning_pattern_configuration_update` | `PATCH /orgs/{org}/secret-scanning/pattern-configurations` | write | — | github |
| `secret_scanning` | `repo_secret_scanning_alert_get` | `GET /repos/{owner}/{repo}/secret-scanning/alerts/{alert_number}` | read | — | github |
| `secret_scanning` | `repo_secret_scanning_alert_list` | `GET /repos/{owner}/{repo}/secret-scanning/alerts` | read | link_header | github |
| `secret_scanning` | `repo_secret_scanning_alert_location_list` | `GET /repos/{owner}/{repo}/secret-scanning/alerts/{alert_number}/locations` | read | link_header | github |
| `secret_scanning` | `repo_secret_scanning_alert_update` | `PATCH /repos/{owner}/{repo}/secret-scanning/alerts/{alert_number}` | write | — | github |
| `secret_scanning` | `repo_secret_scanning_custom_pattern_create` | `POST /repos/{owner}/{repo}/secret-scanning/custom-patterns` | write | — | github |
| `secret_scanning` | `repo_secret_scanning_custom_pattern_delete` | `DELETE /repos/{owner}/{repo}/secret-scanning/custom-patterns` | write | — | github |
| `secret_scanning` | `repo_secret_scanning_custom_pattern_list` | `GET /repos/{owner}/{repo}/secret-scanning/custom-patterns` | read | link_header | github |
| `secret_scanning` | `repo_secret_scanning_custom_pattern_update` | `PATCH /repos/{owner}/{repo}/secret-scanning/custom-patterns/{pattern_id}` | write | — | github |
| `secret_scanning` | `repo_secret_scanning_push_protection_bypass_create` | `POST /repos/{owner}/{repo}/secret-scanning/push-protection-bypasses` | write | — | github |
| `secret_scanning` | `repo_secret_scanning_scan_history_get` | `GET /repos/{owner}/{repo}/secret-scanning/scan-history` | read | — | github |
| `security_advisories` | `advisory_get` | `GET /advisories/{ghsa_id}` | read | — | github |
| `security_advisories` | `advisory_list` | `GET /advisories` | read | link_header | github |
| `security_advisories` | `org_security_advisory_list` | `GET /orgs/{org}/security-advisories` | read | link_header | github |
| `security_advisories` | `repo_security_advisory_comment_create` | `POST /repos/{owner}/{repo}/security-advisories/{ghsa_id}/comments` | write | — | github |
| `security_advisories` | `repo_security_advisory_comment_get` | `GET /repos/{owner}/{repo}/security-advisories/{ghsa_id}/comments/{comment_id}` | read | — | github |
| `security_advisories` | `repo_security_advisory_comment_list` | `GET /repos/{owner}/{repo}/security-advisories/{ghsa_id}/comments` | read | link_header | github |
| `security_advisories` | `repo_security_advisory_comment_update` | `PATCH /repos/{owner}/{repo}/security-advisories/{ghsa_id}/comments/{comment_id}` | write | — | github |
| `security_advisories` | `repo_security_advisory_create` | `POST /repos/{owner}/{repo}/security-advisories` | write | — | github |
| `security_advisories` | `repo_security_advisory_cve_request` | `POST /repos/{owner}/{repo}/security-advisories/{ghsa_id}/cve` | write | — | github |
| `security_advisories` | `repo_security_advisory_fork_create` | `POST /repos/{owner}/{repo}/security-advisories/{ghsa_id}/forks` | write | — | github |
| `security_advisories` | `repo_security_advisory_get` | `GET /repos/{owner}/{repo}/security-advisories/{ghsa_id}` | read | — | github |
| `security_advisories` | `repo_security_advisory_list` | `GET /repos/{owner}/{repo}/security-advisories` | read | link_header | github |
| `security_advisories` | `repo_security_advisory_report` | `POST /repos/{owner}/{repo}/security-advisories/reports` | write | — | github |
| `security_advisories` | `repo_security_advisory_update` | `PATCH /repos/{owner}/{repo}/security-advisories/{ghsa_id}` | write | — | github |
| `teams` | `org_team_child_list` | `GET /orgs/{org}/teams/{team_slug}/teams` | read | link_header | github |
| `teams` | `org_team_create` | `POST /orgs/{org}/teams` | write | — | github |
| `teams` | `org_team_delete` | `DELETE /orgs/{org}/teams/{team_slug}` | write | — | github |
| `teams` | `org_team_get` | `GET /orgs/{org}/teams/{team_slug}` | read | — | github |
| `teams` | `org_team_invitation_list` | `GET /orgs/{org}/teams/{team_slug}/invitations` | read | link_header | github |
| `teams` | `org_team_list` | `GET /orgs/{org}/teams` | read | link_header | github |
| `teams` | `org_team_member_list` | `GET /orgs/{org}/teams/{team_slug}/members` | read | link_header | github |
| `teams` | `org_team_membership_get` | `GET /orgs/{org}/teams/{team_slug}/memberships/{username}` | read | — | github |
| `teams` | `org_team_membership_remove` | `DELETE /orgs/{org}/teams/{team_slug}/memberships/{username}` | write | — | github |
| `teams` | `org_team_membership_set` | `PUT /orgs/{org}/teams/{team_slug}/memberships/{username}` | write | — | github |
| `teams` | `org_team_repo_check` | `GET /orgs/{org}/teams/{team_slug}/repos/{owner}/{repo}` | read | — | github |
| `teams` | `org_team_repo_list` | `GET /orgs/{org}/teams/{team_slug}/repos` | read | link_header | github |
| `teams` | `org_team_repo_remove` | `DELETE /orgs/{org}/teams/{team_slug}/repos/{owner}/{repo}` | write | — | github |
| `teams` | `org_team_repo_set` | `PUT /orgs/{org}/teams/{team_slug}/repos/{owner}/{repo}` | write | — | github |
| `teams` | `org_team_update` | `PATCH /orgs/{org}/teams/{team_slug}` | write | — | github |
| `teams` | `user_team_list` | `GET /user/teams` | read | link_header | github |
| `users` | `user_block_add` | `PUT /user/blocks/{username}` | write | — | github |
| `users` | `user_block_check` | `GET /user/blocks/{username}` | read | — | github |
| `users` | `user_block_list` | `GET /user/blocks` | read | page_number | github |
| `users` | `user_block_remove` | `DELETE /user/blocks/{username}` | write | — | github |
| `users` | `user_by_id_get` | `GET /user/{account_id}` | read | — | github |
| `users` | `user_email_add` | `POST /user/emails` | write | — | github |
| `users` | `user_email_delete` | `DELETE /user/emails` | write | — | github |
| `users` | `user_email_list` | `GET /user/emails` | read | link_header | github |
| `users` | `user_email_visibility_update` | `PATCH /user/email/visibility` | write | — | github |
| `users` | `user_follow` | `PUT /user/following/{username}` | write | — | github |
| `users` | `user_follower_list` | `GET /user/followers` | read | link_header | github |
| `users` | `user_following_check` | `GET /user/following/{username}` | read | — | github |
| `users` | `user_following_list` | `GET /user/following` | read | link_header | github |
| `users` | `user_get` | `GET /user` | read | — | github |
| `users` | `user_gpg_key_create` | `POST /user/gpg_keys` | write | — | github |
| `users` | `user_gpg_key_delete` | `DELETE /user/gpg_keys/{gpg_key_id}` | write | — | github |
| `users` | `user_gpg_key_get` | `GET /user/gpg_keys/{gpg_key_id}` | read | — | github |
| `users` | `user_gpg_key_list` | `GET /user/gpg_keys` | read | link_header | github |
| `users` | `user_issue_field_create` | `POST /user/issue-fields` | write | — | github |
| `users` | `user_issue_field_delete` | `DELETE /user/issue-fields/{issue_field_id}` | write | — | github |
| `users` | `user_issue_field_list` | `GET /user/issue-fields` | read | — | github |
| `users` | `user_issue_field_update` | `PATCH /user/issue-fields/{issue_field_id}` | write | — | github |
| `users` | `user_issue_type_create` | `POST /user/issue-types` | write | — | github |
| `users` | `user_issue_type_delete` | `DELETE /user/issue-types/{issue_type_id}` | write | — | github |
| `users` | `user_issue_type_list` | `GET /user/issue-types` | read | — | github |
| `users` | `user_issue_type_update` | `PUT /user/issue-types/{issue_type_id}` | write | — | github |
| `users` | `user_key_create` | `POST /user/keys` | write | — | github |
| `users` | `user_key_delete` | `DELETE /user/keys/{key_id}` | write | — | github |
| `users` | `user_key_get` | `GET /user/keys/{key_id}` | read | — | github |
| `users` | `user_key_list` | `GET /user/keys` | read | link_header | github |
| `users` | `user_list` | `GET /users` | read | link_header | github |
| `users` | `user_public_email_list` | `GET /user/public_emails` | read | link_header | github |
| `users` | `user_social_account_add` | `POST /user/social_accounts` | write | — | github |
| `users` | `user_social_account_delete` | `DELETE /user/social_accounts` | write | — | github |
| `users` | `user_social_account_list` | `GET /user/social_accounts` | read | link_header | github |
| `users` | `user_ssh_signing_key_create` | `POST /user/ssh_signing_keys` | write | — | github |
| `users` | `user_ssh_signing_key_delete` | `DELETE /user/ssh_signing_keys/{ssh_signing_key_id}` | write | — | github |
| `users` | `user_ssh_signing_key_get` | `GET /user/ssh_signing_keys/{ssh_signing_key_id}` | read | — | github |
| `users` | `user_ssh_signing_key_list` | `GET /user/ssh_signing_keys` | read | link_header | github |
| `users` | `user_unfollow` | `DELETE /user/following/{username}` | write | — | github |
| `users` | `user_update` | `PATCH /user` | write | — | github |
| `users` | `users_attestation_bulk_delete` | `POST /users/{username}/attestations/delete-request` | write | — | github |
| `users` | `users_attestation_bulk_list` | `POST /users/{username}/attestations/bulk-list` | write | link_header | github |
| `users` | `users_attestation_delete` | `DELETE /users/{username}/attestations/{attestation_id}` | write | — | github |
| `users` | `users_attestation_digest_delete` | `DELETE /users/{username}/attestations/digest/{subject_digest}` | write | — | github |
| `users` | `users_attestation_list` | `GET /users/{username}/attestations/{subject_digest}` | read | link_header | github |
| `users` | `users_follower_list` | `GET /users/{username}/followers` | read | link_header | github |
| `users` | `users_following_check` | `GET /users/{username}/following/{target_user}` | read | — | github |
| `users` | `users_following_list` | `GET /users/{username}/following` | read | link_header | github |
| `users` | `users_get` | `GET /users/{username}` | read | — | github |
| `users` | `users_gpg_key_list` | `GET /users/{username}/gpg_keys` | read | link_header | github |
| `users` | `users_hovercard_get` | `GET /users/{username}/hovercard` | read | — | github |
| `users` | `users_key_list` | `GET /users/{username}/keys` | read | link_header | github |
| `users` | `users_social_account_list` | `GET /users/{username}/social_accounts` | read | link_header | github |
| `users` | `users_ssh_signing_key_list` | `GET /users/{username}/ssh_signing_keys` | read | link_header | github |

Écrites à la main et gardées : `installation_whoami`, `notification_changes`, `repo_content_get`, `repo_event_changes`, `user_whoami`.

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `DELETE /app/installations/{installation_id}` | authentification par le jeton JWT de l'application, jamais par une connexion | réglages |
| `DELETE /app/installations/{installation_id}/suspended` | authentification par le jeton JWT de l'application, jamais par une connexion | réglages |
| `DELETE /applications/{client_id}/grant` | authentification Basic du client OAuth (identifiant et secret de l'application), jamais par une connexion | réglages |
| `DELETE /applications/{client_id}/token` | authentification Basic du client OAuth (identifiant et secret de l'application), jamais par une connexion | réglages |
| `DELETE /installation/token` | révocation du jeton d'installation en service : cycle de vie de la connexion (Rust) | réglages |
| `DELETE /orgs/{org}/codespaces/access/selected_users` | dépréciée par la spécification | automatique |
| `DELETE /orgs/{org}/security-managers/teams/{team_slug}` | dépréciée par la spécification | automatique |
| `DELETE /repos/{owner}/{repo}/import` | dépréciée par la spécification | automatique |
| `DELETE /teams/{team_id}` | dépréciée par la spécification | automatique |
| `DELETE /teams/{team_id}/members/{username}` | dépréciée par la spécification | automatique |
| `DELETE /teams/{team_id}/memberships/{username}` | dépréciée par la spécification | automatique |
| `DELETE /teams/{team_id}/repos/{owner}/{repo}` | dépréciée par la spécification | automatique |
| `GET /app` | authentification par le jeton JWT de l'application (signé par Rust, §5.7 du plan), jamais par une connexion | réglages |
| `GET /app/hook/config` | authentification par le jeton JWT de l'application, jamais par une connexion | réglages |
| `GET /app/hook/deliveries` | authentification par le jeton JWT de l'application, jamais par une connexion | réglages |
| `GET /app/hook/deliveries/{delivery_id}` | authentification par le jeton JWT de l'application, jamais par une connexion | réglages |
| `GET /app/installation-requests` | authentification par le jeton JWT de l'application, jamais par une connexion | réglages |
| `GET /app/installations` | authentification par le jeton JWT de l'application, jamais par une connexion | réglages |
| `GET /app/installations/{installation_id}` | authentification par le jeton JWT de l'application, jamais par une connexion | réglages |
| `GET /assignments/{assignment_id}` | dépréciée par la spécification | automatique |
| `GET /assignments/{assignment_id}/accepted_assignments` | dépréciée par la spécification | automatique |
| `GET /assignments/{assignment_id}/grades` | dépréciée par la spécification | automatique |
| `GET /classrooms` | dépréciée par la spécification | automatique |
| `GET /classrooms/{classroom_id}` | dépréciée par la spécification | automatique |
| `GET /classrooms/{classroom_id}/assignments` | dépréciée par la spécification | automatique |
| `GET /enterprises/{enterprise}/copilot/metrics/reports/enterprise-1-day` | adresses signées des rapports (download_links), seul objet de l'opération : jamais par la sortie d'une opération | réglages |
| `GET /enterprises/{enterprise}/copilot/metrics/reports/enterprise-28-day/latest` | adresses signées des rapports (download_links), seul objet de l'opération : jamais par la sortie d'une opération | réglages |
| `GET /enterprises/{enterprise}/copilot/metrics/reports/repos-1-day` | adresses signées des rapports (download_links), seul objet de l'opération : jamais par la sortie d'une opération | réglages |
| `GET /enterprises/{enterprise}/copilot/metrics/reports/user-teams-1-day` | adresses signées des rapports (download_links), seul objet de l'opération : jamais par la sortie d'une opération | réglages |
| `GET /enterprises/{enterprise}/copilot/metrics/reports/users-1-day` | adresses signées des rapports (download_links), seul objet de l'opération : jamais par la sortie d'une opération | réglages |
| `GET /enterprises/{enterprise}/copilot/metrics/reports/users-28-day/latest` | adresses signées des rapports (download_links), seul objet de l'opération : jamais par la sortie d'une opération | réglages |
| `GET /feeds` | adresses de flux privés rendues avec leur jeton (?token=…) : un secret ne passe jamais par une opération déclarée | réglages |
| `GET /marketplace_listing/accounts/{account_id}` | authentification par le jeton JWT de l'application, jamais par une connexion | réglages |
| `GET /marketplace_listing/plans` | authentification par le jeton JWT de l'application, jamais par une connexion | réglages |
| `GET /marketplace_listing/plans/{plan_id}/accounts` | authentification par le jeton JWT de l'application, jamais par une connexion | réglages |
| `GET /marketplace_listing/stubbed/accounts/{account_id}` | authentification par le jeton JWT de l'application, jamais par une connexion | réglages |
| `GET /marketplace_listing/stubbed/plans` | authentification par le jeton JWT de l'application, jamais par une connexion | réglages |
| `GET /marketplace_listing/stubbed/plans/{plan_id}/accounts` | authentification par le jeton JWT de l'application, jamais par une connexion | réglages |
| `GET /orgs/{org}/copilot/metrics/reports/organization-1-day` | adresses signées des rapports (download_links), seul objet de l'opération : jamais par la sortie d'une opération | réglages |
| `GET /orgs/{org}/copilot/metrics/reports/organization-28-day/latest` | adresses signées des rapports (download_links), seul objet de l'opération : jamais par la sortie d'une opération | réglages |
| `GET /orgs/{org}/copilot/metrics/reports/repos-1-day` | adresses signées des rapports (download_links), seul objet de l'opération : jamais par la sortie d'une opération | réglages |
| `GET /orgs/{org}/copilot/metrics/reports/user-teams-1-day` | adresses signées des rapports (download_links), seul objet de l'opération : jamais par la sortie d'une opération | réglages |
| `GET /orgs/{org}/copilot/metrics/reports/users-1-day` | adresses signées des rapports (download_links), seul objet de l'opération : jamais par la sortie d'une opération | réglages |
| `GET /orgs/{org}/copilot/metrics/reports/users-28-day/latest` | adresses signées des rapports (download_links), seul objet de l'opération : jamais par la sortie d'une opération | réglages |
| `GET /orgs/{org}/migrations/{migration_id}/archive` | réponse 302 seule vers une adresse de téléchargement temporaire : lyxal_outbound ne suit aucune redirection et les opérations déclarées ne rendent pas l'en-tête Location (à écrire à la main si un besoin se présente) | réglages |
| `GET /orgs/{org}/security-managers` | dépréciée par la spécification | automatique |
| `GET /repos/{owner}/{repo}/actions/artifacts/{artifact_id}/{archive_format}` | réponse 302 seule vers une adresse de téléchargement temporaire : lyxal_outbound ne suit aucune redirection et les opérations déclarées ne rendent pas l'en-tête Location (à écrire à la main si un besoin se présente) | réglages |
| `GET /repos/{owner}/{repo}/actions/jobs/{job_id}/logs` | réponse 302 seule vers une adresse de téléchargement temporaire : lyxal_outbound ne suit aucune redirection et les opérations déclarées ne rendent pas l'en-tête Location (à écrire à la main si un besoin se présente) | réglages |
| `GET /repos/{owner}/{repo}/actions/jobs/{job_id}/steps/{step_number}/logs` | réponse 302 seule vers une adresse de téléchargement temporaire : lyxal_outbound ne suit aucune redirection et les opérations déclarées ne rendent pas l'en-tête Location (à écrire à la main si un besoin se présente) | réglages |
| `GET /repos/{owner}/{repo}/actions/runs/{run_id}/attempts/{attempt_number}/logs` | réponse 302 seule vers une adresse de téléchargement temporaire : lyxal_outbound ne suit aucune redirection et les opérations déclarées ne rendent pas l'en-tête Location (à écrire à la main si un besoin se présente) | réglages |
| `GET /repos/{owner}/{repo}/actions/runs/{run_id}/logs` | réponse 302 seule vers une adresse de téléchargement temporaire : lyxal_outbound ne suit aucune redirection et les opérations déclarées ne rendent pas l'en-tête Location (à écrire à la main si un besoin se présente) | réglages |
| `GET /repos/{owner}/{repo}/contents/{path}` | écrite à la main (repo_content_get) : la spécification déclare à tort un corps de requête d'exemple sur GET | réglages |
| `GET /repos/{owner}/{repo}/dependency-graph/sbom` | dépréciée par la spécification | automatique |
| `GET /repos/{owner}/{repo}/import` | dépréciée par la spécification | automatique |
| `GET /repos/{owner}/{repo}/import/authors` | dépréciée par la spécification | automatique |
| `GET /repos/{owner}/{repo}/import/large_files` | dépréciée par la spécification | automatique |
| `GET /repos/{owner}/{repo}/tarball/{ref}` | réponse 302 seule vers une adresse de téléchargement temporaire : lyxal_outbound ne suit aucune redirection et les opérations déclarées ne rendent pas l'en-tête Location (à écrire à la main si un besoin se présente) | réglages |
| `GET /repos/{owner}/{repo}/zipball/{ref}` | réponse 302 seule vers une adresse de téléchargement temporaire : lyxal_outbound ne suit aucune redirection et les opérations déclarées ne rendent pas l'en-tête Location (à écrire à la main si un besoin se présente) | réglages |
| `GET /teams/{team_id}` | dépréciée par la spécification | automatique |
| `GET /teams/{team_id}/invitations` | dépréciée par la spécification | automatique |
| `GET /teams/{team_id}/members` | dépréciée par la spécification | automatique |
| `GET /teams/{team_id}/members/{username}` | dépréciée par la spécification | automatique |
| `GET /teams/{team_id}/memberships/{username}` | dépréciée par la spécification | automatique |
| `GET /teams/{team_id}/repos` | dépréciée par la spécification | automatique |
| `GET /teams/{team_id}/repos/{owner}/{repo}` | dépréciée par la spécification | automatique |
| `GET /teams/{team_id}/teams` | dépréciée par la spécification | automatique |
| `GET /user/migrations/{migration_id}/archive` | réponse 302 seule vers une adresse de téléchargement temporaire : lyxal_outbound ne suit aucune redirection et les opérations déclarées ne rendent pas l'en-tête Location (à écrire à la main si un besoin se présente) | réglages |
| `PATCH /app/hook/config` | authentification par le jeton JWT de l'application, jamais par une connexion | réglages |
| `PATCH /applications/{client_id}/token` | authentification Basic du client OAuth (identifiant et secret de l'application), jamais par une connexion | réglages |
| `PATCH /repos/{owner}/{repo}/import` | dépréciée par la spécification | automatique |
| `PATCH /repos/{owner}/{repo}/import/authors/{author_id}` | dépréciée par la spécification | automatique |
| `PATCH /repos/{owner}/{repo}/import/lfs` | dépréciée par la spécification | automatique |
| `PATCH /teams/{team_id}` | dépréciée par la spécification | automatique |
| `POST /app-manifests/{code}/conversions` | création d'une application depuis un manifeste : parcours d'installation, sans connexion | réglages |
| `POST /app/hook/deliveries/{delivery_id}/attempts` | authentification par le jeton JWT de l'application, jamais par une connexion | réglages |
| `POST /app/installations/{installation_id}/access_tokens` | jeton d'installation : demandé par Rust (moyen github_app_installation), jamais une opération | réglages |
| `POST /applications/{client_id}/token` | authentification Basic du client OAuth (identifiant et secret de l'application), jamais par une connexion | réglages |
| `POST /applications/{client_id}/token/scoped` | authentification Basic du client OAuth (identifiant et secret de l'application), jamais par une connexion | réglages |
| `POST /credentials/revoke` | demande un secret, sans quoi l'opération ne sert à rien : un secret ne passe jamais par une opération | réglages |
| `POST /markdown/raw` | corps text/plain ; même rendu que POST /markdown (markdown_render, corps JSON) | réglages |
| `POST /orgs/{org}/actions/runners/generate-jitconfig` | configuration d'inscription d'un exécuteur (encoded_jit_config, un secret), seul objet de l'opération : jamais par la sortie d'une opération | réglages |
| `POST /orgs/{org}/actions/runners/registration-token` | jeton d'inscription ou de retrait d'un exécuteur, seul objet de l'opération : jamais par la sortie d'une opération | réglages |
| `POST /orgs/{org}/actions/runners/remove-token` | jeton d'inscription ou de retrait d'un exécuteur, seul objet de l'opération : jamais par la sortie d'une opération | réglages |
| `POST /orgs/{org}/codespaces/access/selected_users` | dépréciée par la spécification | automatique |
| `POST /orgs/{org}/{security_product}/{enablement}` | dépréciée par la spécification | automatique |
| `POST /repos/{owner}/{repo}/actions/runners/generate-jitconfig` | configuration d'inscription d'un exécuteur (encoded_jit_config, un secret), seul objet de l'opération : jamais par la sortie d'une opération | réglages |
| `POST /repos/{owner}/{repo}/actions/runners/registration-token` | jeton d'inscription ou de retrait d'un exécuteur, seul objet de l'opération : jamais par la sortie d'une opération | réglages |
| `POST /repos/{owner}/{repo}/actions/runners/remove-token` | jeton d'inscription ou de retrait d'un exécuteur, seul objet de l'opération : jamais par la sortie d'une opération | réglages |
| `POST /repos/{owner}/{repo}/pages/deployments` | exige le jeton OIDC d'un travail GitHub Actions, seul appelant prévu : un secret ne passe jamais par une opération | réglages |
| `POST /repos/{owner}/{repo}/releases/{release_id}/assets` | envoi d'un fichier joint sur uploads.github.com en application/octet-stream : reporté (hôte et corps binaire propres, signalé au CTO) | réglages |
| `PUT /app/installations/{installation_id}/suspended` | authentification par le jeton JWT de l'application, jamais par une connexion | réglages |
| `PUT /orgs/{org}/codespaces/access` | dépréciée par la spécification | automatique |
| `PUT /orgs/{org}/security-managers/teams/{team_slug}` | dépréciée par la spécification | automatique |
| `PUT /repos/{owner}/{repo}/import` | dépréciée par la spécification | automatique |
| `PUT /teams/{team_id}/members/{username}` | dépréciée par la spécification | automatique |
| `PUT /teams/{team_id}/memberships/{username}` | dépréciée par la spécification | automatique |
| `PUT /teams/{team_id}/repos/{owner}/{repo}` | dépréciée par la spécification | automatique |

## Écarts depuis la génération précédente

Version `0.1.0` (spécification `1.1.4`) : rupture (opération retirée ou entrée obligatoire ajoutée).
* Retirées : `credential_revoke`, `repo_page_deployment_create`
* Modifiées : `org_hook_config_update`, `org_hook_create`, `org_hook_update`, `org_package_restore`, `repo_hook_config_update`, `repo_hook_create`, `repo_hook_update`, `user_package_restore`, `users_package_restore`
* En-tête modifié (`connector.json`).

## Points à relire

- [x] `auth` : moyens oauth2_code, github_app_installation, bearer : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai user_whoami ; « qui suis-je » user_whoami
- [x] `cases` : org_action_hosted_runner_image_custom_list : exemple de réponse sans /images : liste vide ajoutée au cas ; org_action_hosted_runner_image_custom_version_delete : entrées du cas fixées par les réglages (version) ; org_action_hosted_runner_image_custom_version_get : entrées du cas fixées par les réglages (version) ; org_action_hosted_runner_image_github_owned_list : exemple de réponse sans /images : liste vide ajoutée au cas ; org_action_hosted_runner_image_partner_list : exemple de réponse sans /images : liste vide ajoutée au cas ; org_action_hosted_runner_machine_size_list : exemple de réponse sans /machine_specs : liste vide ajoutée au cas ; org_artifact_metadata_deployment_record_list : entrées du cas fixées par les réglages (subject_digest) ; org_copilot_space_update : entrées du cas fixées par les réglages (resources_attributes) ; org_personal_access_token_list : entrées du cas fixées par les réglages (owner, token_id) ; org_personal_access_token_request_list : entrées du cas fixées par les réglages (owner, token_id) ; organization_setting_billing_budget_create : entrées du cas fixées par les réglages (budget_entity_name, budget_type) ; repo_environment_deployment_protection_rule_app_list : exemple de réponse d'une autre forme que le schéma : réponse synthétisée ; repo_git_commit_create : entrées du cas fixées par les réglages (signature) ; user_codespace_secret_repository_set : entrées du cas fixées par les réglages (selected_repository_ids) ; user_key_create : entrées du cas fixées par les réglages (key) ; user_ssh_signing_key_create : entrées du cas fixées par les réglages (key) ; users_copilot_space_update : entrées du cas fixées par les réglages (resources_attributes)
- [x] `excluded` : exclusions automatiques à confirmer (ou opérations à écrire à la main) : DELETE /orgs/{org}/codespaces/access/selected_users, DELETE /orgs/{org}/security-managers/teams/{team_slug}, DELETE /repos/{owner}/{repo}/import, DELETE /teams/{team_id}, DELETE /teams/{team_id}/members/{username}, DELETE /teams/{team_id}/memberships/{username}, DELETE /teams/{team_id}/repos/{owner}/{repo}, GET /assignments/{assignment_id}, GET /assignments/{assignment_id}/accepted_assignments, GET /assignments/{assignment_id}/grades, GET /classrooms, GET /classrooms/{classroom_id}, GET /classrooms/{classroom_id}/assignments, GET /orgs/{org}/security-managers, GET /repos/{owner}/{repo}/dependency-graph/sbom, GET /repos/{owner}/{repo}/import, GET /repos/{owner}/{repo}/import/authors, GET /repos/{owner}/{repo}/import/large_files, GET /teams/{team_id}, GET /teams/{team_id}/invitations, GET /teams/{team_id}/members, GET /teams/{team_id}/members/{username}, GET /teams/{team_id}/memberships/{username}, GET /teams/{team_id}/repos, GET /teams/{team_id}/repos/{owner}/{repo}, GET /teams/{team_id}/teams, PATCH /repos/{owner}/{repo}/import, PATCH /repos/{owner}/{repo}/import/authors/{author_id}, PATCH /repos/{owner}/{repo}/import/lfs, PATCH /teams/{team_id}, POST /orgs/{org}/codespaces/access/selected_users, POST /orgs/{org}/{security_product}/{enablement}, PUT /orgs/{org}/codespaces/access, PUT /orgs/{org}/security-managers/teams/{team_slug}, PUT /repos/{owner}/{repo}/import, PUT /teams/{team_id}/members/{username}, PUT /teams/{team_id}/memberships/{username}, PUT /teams/{team_id}/repos/{owner}/{repo}
- [x] `i18n` : clés lyxal_i18n connect.github.name, connect.github.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : PATCH /orgs/{org}/hooks/{hook_id} : propriétés du corps non reprises (réglages [inputs.body_omitted]) : config/secret ; PATCH /orgs/{org}/hooks/{hook_id}/config : propriétés du corps non reprises (réglages [inputs.body_omitted]) : secret ; PATCH /repos/{owner}/{repo}/hooks/{hook_id} : propriétés du corps non reprises (réglages [inputs.body_omitted]) : config/secret ; PATCH /repos/{owner}/{repo}/hooks/{hook_id}/config : propriétés du corps non reprises (réglages [inputs.body_omitted]) : secret ; POST /orgs/{org}/hooks : propriétés du corps non reprises (réglages [inputs.body_omitted]) : config/password, config/secret, config/username ; POST /repos/{owner}/{repo}/hooks : propriétés du corps non reprises (réglages [inputs.body_omitted]) : config/secret ; advisory_list.affects : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; advisory_list.cwes : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; agent_repo_automation_create.reasoning_effort : oneOf : première forme retenue ; agent_repo_automation_update.reasoning_effort : oneOf : première forme retenue ; enterprise_dependabot_alert_list.has : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; gist_create.public : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; markdown_render.text : longueur admise 200000 (réglages [inputs.text_lengths]) ; org_action_policy_create.conditions : oneOf : forme la plus large (taille sérialisée bornée) ; org_action_policy_update.conditions : oneOf : forme la plus large (taille sérialisée bornée) ; org_copilot_space_create.resources_attributes[].metadata.text : longueur admise 200000 (réglages [inputs.text_lengths]) ; org_copilot_space_update.resources_attributes[].metadata.text : longueur admise 200000 (réglages [inputs.text_lengths]) ; org_dependabot_alert_list.has : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; org_hook_config_update.insecure_ssl : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; org_hook_create.config.insecure_ssl : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; org_hook_update.config.insecure_ssl : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; org_project_draft_create.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; org_project_item_get.fields : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; org_project_item_list.fields : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; org_project_item_update.fields[].value : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; org_project_view_item_list.fields : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; org_property_installation_value_update.properties[].value : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; org_property_schema_update.default_value : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; org_property_schema_update_bulk.properties[].default_value : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; org_property_value_update.properties[].value : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; org_ruleset_create.conditions : oneOf : forme la plus large (taille sérialisée bornée) ; org_ruleset_update.conditions : oneOf : forme la plus large (taille sérialisée bornée) ; organization_setting_billing_budget_create.budget_type : oneOf : première forme retenue ; organization_setting_billing_budget_update.expires_at : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; paramètre token non repris (réglages [inputs] query_omitted) ; repo_action_policy_create.conditions : oneOf : forme la plus large (taille sérialisée bornée) ; repo_action_policy_update.conditions : oneOf : forme la plus large (taille sérialisée bornée) ; repo_action_workflow_disable.workflow_id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; repo_action_workflow_dispatch.workflow_id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; repo_action_workflow_enable.workflow_id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; repo_action_workflow_get.workflow_id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; repo_action_workflow_run_list.workflow_id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; repo_action_workflow_timing_get.workflow_id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; repo_code_scanning_alert_autofix_commit_create.message : longueur admise 200000 (réglages [inputs.text_lengths]) ; repo_comment_update.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; repo_commit_comment_create.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; repo_content_delete.message : longueur admise 200000 (réglages [inputs.text_lengths]) ; repo_content_update.content : longueur admise 1000000 (réglages [inputs.text_lengths]) ; repo_content_update.message : longueur admise 200000 (réglages [inputs.text_lengths]) ; repo_dependabot_alert_list.has : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; repo_deployment_create.payload : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; repo_git_blob_create.content : longueur admise 1000000 (réglages [inputs.text_lengths]) ; repo_git_commit_create.message : longueur admise 200000 (réglages [inputs.text_lengths]) ; repo_git_tag_create.message : longueur admise 200000 (réglages [inputs.text_lengths]) ; repo_git_tree_create.tree[].content : longueur admise 1000000 (réglages [inputs.text_lengths]) ; repo_hook_config_update.insecure_ssl : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; repo_hook_create.config.insecure_ssl : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; repo_hook_update.config.insecure_ssl : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; repo_issue_artifact_create.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; repo_issue_comment_create.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; repo_issue_comment_update.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; repo_issue_create.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; repo_issue_create.issue_field_values[].value : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; repo_issue_create.milestone : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; repo_issue_create.title : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; repo_issue_field_value_add.issue_field_values[].value : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; repo_issue_field_value_set.issue_field_values[].value : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; repo_issue_update.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; repo_issue_update.issue_field_values[].value : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; repo_issue_update.milestone : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; repo_issue_update.title : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; repo_issue_update.type : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; repo_merge.commit_message : longueur admise 200000 (réglages [inputs.text_lengths]) ; repo_page_deployment_cancel.pages_deployment_id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; repo_page_deployment_get.pages_deployment_id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; repo_property_value_update.properties[].value : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; repo_pull_comment_create.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; repo_pull_comment_reply.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; repo_pull_comment_update.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; repo_pull_create.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; repo_pull_merge.commit_message : longueur admise 200000 (réglages [inputs.text_lengths]) ; repo_pull_merge_async.commit_message : longueur admise 200000 (réglages [inputs.text_lengths]) ; repo_pull_review_create.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; repo_pull_review_create.comments[].body : longueur admise 200000 (réglages [inputs.text_lengths]) ; repo_pull_review_dismiss.message : longueur admise 200000 (réglages [inputs.text_lengths]) ; repo_pull_review_submit.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; repo_pull_review_update.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; repo_pull_update.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; repo_release_create.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; repo_release_update.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; repo_security_advisory_comment_create.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; repo_security_advisory_comment_update.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; users_copilot_space_create.resources_attributes[].metadata.text : longueur admise 200000 (réglages [inputs.text_lengths]) ; users_copilot_space_update.resources_attributes[].metadata.text : longueur admise 200000 (réglages [inputs.text_lengths]) ; users_project_draft_create.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; users_project_item_get.fields : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; users_project_item_list.fields : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; users_project_item_update.fields[].value : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; users_project_view_item_list.fields : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée)
- [x] `license` : licence de la spécification : MIT (Copyright (c) 2020 GitHub), recopiée avec sa licence dans crates/lyxal_connect/specs/github/LICENSE.md
- [x] `output` : 8 succès dont la description ne dit pas le contenu, rendus tels quels sauf une page HTML (output.format any) : org_attestation_bulk_delete, org_attestation_delete, org_attestation_digest_delete, repo_dependency_graph_sbom_fetch_report_get, repo_vulnerability_alert_enable, users_attestation_bulk_delete, users_attestation_delete, users_attestation_digest_delete ; agent_repo_pull_agent_merge_get : réponse entière (created_at, updated_at, user à côté de allowed_actions) ; markdown_render : réponse en texte (output.format) ; octocat_get : réponse en texte (output.format) ; org_action_oidc_customization_sub_get : réponse entière (use_immutable_subject à côté de include_claim_keys) ; org_action_permission_selected_action_get : réponse entière (github_owned_allowed, verified_allowed à côté de patterns_allowed) ; org_copilot_code_review_runner_get : réponse entière (allow_repository_customization, configured_by, runner_group_name, runner_type à côté de runner_labels) ; org_copilot_code_review_setting_get : réponse entière (default_review_effort à côté de available_review_efforts) ; organization_setting_billing_ai_credit_usage_get : réponse entière (model, organization, product, timePeriod, user à côté de usageItems) ; organization_setting_billing_premium_request_usage_get : réponse entière (model, organization, product, timePeriod, user à côté de usageItems) ; organization_setting_billing_usage_summary_get : réponse entière (organization, product, repository, sku, timePeriod à côté de usageItems) ; repo_action_oidc_customization_sub_get : réponse entière (sub_claim_prefix, use_default, use_immutable_subject à côté de include_claim_keys) ; repo_action_permission_selected_action_get : réponse entière (github_owned_allowed, verified_allowed à côté de patterns_allowed) ; repo_code_quality_setup_get : réponse entière (ai_findings_option, runner_label, runner_type, schedule, state, updated_at à côté de languages) ; repo_code_scanning_default_setup_get : réponse entière (query_suite, runner_label, runner_type, schedule, state, threat_model… à côté de languages) ; repo_copilot_code_review_setting_get : réponse entière (cross_repo_context_enabled, custom_instructions_enabled, mcp_enabled, review_effort, severity_filter à côté de available_review_efforts) ; repo_dependabot_runner_setting_get : réponse entière (runner_group, runner_type à côté de runner_labels) ; repo_release_latest_get : réponse entière (assets_url, author, body, body_html, body_text, created_at… à côté de assets) ; repo_traffic_clone_list : réponse entière (uniques à côté de clones) ; repo_traffic_view_list : réponse entière (uniques à côté de views) ; users_setting_billing_ai_credit_usage_get : réponse entière (model, product, timePeriod, user à côté de usageItems) ; users_setting_billing_premium_request_usage_get : réponse entière (model, product, timePeriod, user à côté de usageItems) ; users_setting_billing_usage_summary_get : réponse entière (product, repository, sku, timePeriod, user à côté de usageItems) ; zen_get : réponse en texte (output.format)
- [x] `pagination` : org_action_hosted_runner_image_custom_list : liste sans pagination reconnue (none) ; org_action_hosted_runner_image_custom_version_list : liste sans pagination reconnue (none) ; org_action_hosted_runner_image_github_owned_list : liste sans pagination reconnue (none) ; org_action_hosted_runner_image_partner_list : liste sans pagination reconnue (none) ; org_action_hosted_runner_machine_size_list : liste sans pagination reconnue (none) ; org_action_hosted_runner_platform_list : liste sans pagination reconnue (none) ; org_action_runner_label_list : liste sans pagination reconnue (none) ; org_artifact_metadata_deployment_record_list : liste sans pagination reconnue (none) ; org_artifact_metadata_storage_record_list : liste sans pagination reconnue (none) ; org_copilot_space_collaborator_list : liste sans pagination reconnue (none) ; org_copilot_space_resource_list : liste sans pagination reconnue (none) ; org_role_list : liste sans pagination reconnue (none) ; organization_setting_billing_usage_get : liste sans pagination reconnue (none) ; repo_action_runner_label_list : liste sans pagination reconnue (none) ; repo_codeowner_error_list : liste sans pagination reconnue (none) ; repo_codespace_machine_list : liste sans pagination reconnue (none) ; repo_copilot_cloud_agent_configuration_get : liste sans pagination reconnue (none) ; repo_environment_deployment_protection_rule_list : liste sans pagination reconnue (none) ; user_codespace_machine_list : liste sans pagination reconnue (none) ; user_codespace_secret_repository_list : liste sans pagination reconnue (none) ; users_copilot_space_collaborator_list : liste sans pagination reconnue (none) ; users_copilot_space_resource_list : liste sans pagination reconnue (none) ; users_hovercard_get : liste sans pagination reconnue (none) ; users_setting_billing_usage_get : liste sans pagination reconnue (none)
- [x] `polling` : déclencheurs polling proposés (opération de liste à réponse propre { items, cursor }, CONNECTORS.md §15) : agent_repo_task_list (since); agent_task_list (since)
- [x] `rate_limit` : débit déclaré : {"burst": 100, "level": "connection", "per_second": 1} (documentation du service) et limites des réponses (4 Mio)
- [x] `secrets` : champs au nom secret acceptés avec leur raison ([secrets.exceptions]) : *_runner_download_list:download_url, *hook*:secret, SENTRY_ACCESS_TOKEN, access_tokens_url, archive_download_url, browser_download_url, commit_signing_keys, emoji_list:safety_pin, emoji_list:secret, secret_scanning*, upload_url ; champs secrets retirés des réponses (output.redact) : bundle_url (5), download_url (5), secret (4), temp_clone_token (132), temp_download_token (2) ; entrées au nom secret acceptées avec leur raison ([secrets.inputs]) : org_update:secret_scanning_push_protection_custom_link, secret_scanning_delegated_bypass_options, security_and_analysis.secret_scanning*, triggers.secret_scanning_alert
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : agent_repo_automation_delete, agent_repo_automation_tag_delete, agent_repo_automation_tag_detach, agent_repo_pull_agent_merge_delete, enterprise_action_oidc_customization_property_repo_delete, enterprise_code_security_configuration_delete, enterprise_copilot_policy_coding_agent_organization_remove, gist_comment_delete, gist_delete, gist_star_remove, notification_thread_mark_done, notification_thread_subscription_delete, org_action_hosted_runner_delete, org_action_hosted_runner_image_custom_delete, org_action_hosted_runner_image_custom_version_delete, org_action_oidc_customization_property_repo_delete, org_action_permission_repository_remove, org_action_permission_self_hosted_runner_repository_remove, org_action_policy_delete, org_action_runner_delete, org_action_runner_group_delete, org_action_runner_group_repository_remove, org_action_runner_group_runner_remove, org_action_runner_label_clear, org_action_runner_label_remove, org_action_secret_delete, org_action_secret_repository_remove, org_action_variable_delete, org_action_variable_repository_remove, org_agent_secret_delete, org_agent_secret_repository_remove, org_agent_variable_delete, org_agent_variable_repository_remove, org_attestation_delete, org_attestation_digest_delete, org_block_remove, org_campaign_delete, org_code_security_configuration_delete, org_code_security_configuration_detach, org_codespace_secret_delete, org_codespace_secret_repository_remove, org_copilot_billing_selected_team_remove, org_copilot_billing_selected_user_remove, org_copilot_coding_agent_permission_repository_remove, org_copilot_space_collaborator_remove, org_copilot_space_delete, org_copilot_space_resource_delete, org_delete, org_dependabot_secret_delete, org_dependabot_secret_repository_remove, org_hook_delete, org_interaction_limit_delete, org_invitation_cancel, org_issue_field_delete, org_issue_type_delete, org_member_codespace_delete, org_member_remove, org_membership_remove, org_migration_archive_delete, org_migration_repo_unlock, org_outside_collaborator_remove, org_package_delete, org_package_version_delete, org_private_registry_delete, org_project_item_delete, org_property_installation_value_delete, org_property_schema_delete, org_public_member_conceal, org_role_team_clear, org_role_team_remove, org_role_user_clear, org_role_user_remove, org_ruleset_delete, org_secret_scanning_custom_pattern_delete, org_setting_immutable_release_repository_remove, org_setting_network_configuration_delete, org_team_copilot_customization_delete, org_team_delete, org_team_membership_remove, org_team_repo_remove, organization_setting_billing_budget_delete, repo_action_artifact_delete, repo_action_cache_delete, repo_action_cache_delete_by_key, repo_action_policy_delete, repo_action_run_delete, repo_action_run_log_delete, repo_action_runner_delete, repo_action_runner_label_clear, repo_action_runner_label_remove, repo_action_secret_delete, repo_action_variable_delete, repo_agent_secret_delete, repo_agent_variable_delete, repo_autolink_delete, repo_automated_security_fix_disable, repo_branch_protection_delete, repo_branch_protection_enforce_admin_delete, repo_branch_protection_required_pull_request_review_delete, repo_branch_protection_required_signature_delete, repo_branch_protection_required_status_check_context_remove, repo_branch_protection_required_status_check_delete, repo_branch_protection_restriction_app_remove, repo_branch_protection_restriction_delete, repo_branch_protection_restriction_team_remove, repo_branch_protection_restriction_user_remove, repo_code_scanning_analysis_delete, repo_code_scanning_codeql_database_delete, repo_codespace_secret_delete, repo_collaborator_remove, repo_comment_delete, repo_comment_reaction_delete, repo_content_delete, repo_delete, repo_dependabot_secret_delete, repo_deployment_delete, repo_environment_delete, repo_environment_deployment_branch_policy_delete, repo_environment_deployment_protection_rule_disable, repo_environment_secret_delete, repo_environment_variable_delete, repo_git_ref_delete, repo_hook_delete, repo_immutable_release_disable, repo_interaction_limit_delete, repo_interaction_limit_pull_bypass_list_remove, repo_invitation_delete, repo_issue_artifact_delete, repo_issue_assignee_remove, repo_issue_comment_delete, repo_issue_comment_reaction_delete, repo_issue_comment_unpin, repo_issue_dependency_blocked_by_remove, repo_issue_field_value_delete, repo_issue_label_clear, repo_issue_label_remove, repo_issue_reaction_delete, repo_issue_related_remove, repo_issue_sub_issue_remove, repo_issue_unlock, repo_key_delete, repo_label_delete, repo_milestone_delete, repo_page_delete, repo_private_vulnerability_reporting_disable, repo_pull_comment_delete, repo_pull_comment_reaction_delete, repo_pull_requested_reviewer_remove, repo_pull_review_delete, repo_release_asset_delete, repo_release_delete, repo_release_reaction_delete, repo_ruleset_delete, repo_secret_scanning_custom_pattern_delete, repo_subscription_delete, repo_transfer, repo_vulnerability_alert_disable, user_block_remove, user_codespace_delete, user_codespace_secret_delete, user_codespace_secret_repository_remove, user_email_delete, user_gpg_key_delete, user_installation_repository_remove, user_interaction_limit_delete, user_issue_field_delete, user_issue_type_delete, user_key_delete, user_migration_archive_delete, user_migration_repo_unlock, user_package_delete, user_package_version_delete, user_repository_invitation_decline, user_social_account_delete, user_ssh_signing_key_delete, user_starred_remove, user_unfollow, users_attestation_delete, users_attestation_digest_delete, users_copilot_space_collaborator_remove, users_copilot_space_delete, users_copilot_space_resource_delete, users_package_delete, users_package_version_delete, users_project_item_delete
