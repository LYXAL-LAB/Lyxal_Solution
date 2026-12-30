# Couverture du connecteur `scaleway`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : 13 descriptions OpenAPI, version `v1, v1alpha1, v2, v2beta1` (OpenAPI en 13 fichiers)
* Empreinte de la spécification : `sha256:0197a6a8977132933dc33c291bbcacb21b44877be0668371712d4914fe3427ba`
* Source : https://www.scaleway.com/en/developers/api/ (13 descriptions OpenAPI 3.1 par produit, téléchargées le 2026-12-23, non recopiées)
* Licence de la spécification : aucune licence déclarée par les descriptions (conditions d'utilisation de Scaleway seulement) : non recopiées dans le dépôt, lues pour les noms, chemins et schémas
* Version du connecteur : `0.1.0`
* Opérations : 331 générées, 62 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `billing` | `billing_consumption_list` | `GET /billing/v2beta1/consumptions` | read | page_number | http_status |
| `billing` | `billing_discount_list` | `GET /billing/v2beta1/discounts` | read | page_number | http_status |
| `billing` | `billing_invoice_discount_line_list` | `GET /billing/v2beta1/invoices/{invoice_id}/discount-lines` | read | page_number | http_status |
| `billing` | `billing_invoice_download` | `GET /billing/v2beta1/invoices/{invoice_id}/download` | read | — | http_status |
| `billing` | `billing_invoice_export` | `GET /billing/v2beta1/export-invoices` | read | — | http_status |
| `billing` | `billing_invoice_get` | `GET /billing/v2beta1/invoices/{invoice_id}` | read | — | http_status |
| `billing` | `billing_invoice_line_list` | `GET /billing/v2beta1/invoices/{invoice_id}/lines` | read | page_number | http_status |
| `billing` | `billing_invoice_list` | `GET /billing/v2beta1/invoices` | read | page_number | http_status |
| `billing` | `billing_tax_list` | `GET /billing/v2beta1/taxes` | read | page_number | http_status |
| `block` | `block_snapshot_create` | `POST /block/v1/zones/{zone}/snapshots` | write | — | http_status |
| `block` | `block_snapshot_delete` | `DELETE /block/v1/zones/{zone}/snapshots/{snapshot_id}` | write | — | http_status |
| `block` | `block_snapshot_export_to_object_storage` | `POST /block/v1/zones/{zone}/snapshots/{snapshot_id}/export-to-object-storage` | write | — | http_status |
| `block` | `block_snapshot_get` | `GET /block/v1/zones/{zone}/snapshots/{snapshot_id}` | read | — | http_status |
| `block` | `block_snapshot_import_from_object_storage` | `POST /block/v1/zones/{zone}/snapshots/import-from-object-storage` | write | — | http_status |
| `block` | `block_snapshot_list` | `GET /block/v1/zones/{zone}/snapshots` | read | page_number | http_status |
| `block` | `block_snapshot_update` | `PATCH /block/v1/zones/{zone}/snapshots/{snapshot_id}` | write | — | http_status |
| `block` | `block_volume_create` | `POST /block/v1/zones/{zone}/volumes` | write | — | http_status |
| `block` | `block_volume_delete` | `DELETE /block/v1/zones/{zone}/volumes/{volume_id}` | write | — | http_status |
| `block` | `block_volume_get` | `GET /block/v1/zones/{zone}/volumes/{volume_id}` | read | — | http_status |
| `block` | `block_volume_list` | `GET /block/v1/zones/{zone}/volumes` | read | page_number | http_status |
| `block` | `block_volume_type_list` | `GET /block/v1/zones/{zone}/volume-types` | read | page_number | http_status |
| `block` | `block_volume_update` | `PATCH /block/v1/zones/{zone}/volumes/{volume_id}` | write | — | http_status |
| `database` | `rdb_database_engine_list` | `GET /rdb/v1/regions/{region}/database-engines` | read | page_number | http_status |
| `database` | `rdb_endpoint_delete` | `DELETE /rdb/v1/regions/{region}/endpoints/{endpoint_id}` | write | — | http_status |
| `database` | `rdb_endpoint_get` | `GET /rdb/v1/regions/{region}/endpoints/{endpoint_id}` | read | — | http_status |
| `database` | `rdb_endpoint_migrate` | `POST /rdb/v1/regions/{region}/endpoints/{endpoint_id}/migrate` | write | — | http_status |
| `database` | `rdb_instance_acl_add` | `POST /rdb/v1/regions/{region}/instances/{instance_id}/acls` | write | — | http_status |
| `database` | `rdb_instance_acl_delete` | `DELETE /rdb/v1/regions/{region}/instances/{instance_id}/acls` | write | — | http_status |
| `database` | `rdb_instance_acl_list` | `GET /rdb/v1/regions/{region}/instances/{instance_id}/acls` | read | page_number | http_status |
| `database` | `rdb_instance_acl_set` | `PUT /rdb/v1/regions/{region}/instances/{instance_id}/acls` | write | — | http_status |
| `database` | `rdb_instance_certificate_get` | `GET /rdb/v1/regions/{region}/instances/{instance_id}/certificate` | read | — | http_status |
| `database` | `rdb_instance_certificate_renew` | `POST /rdb/v1/regions/{region}/instances/{instance_id}/renew-certificate` | write | — | http_status |
| `database` | `rdb_instance_clone` | `POST /rdb/v1/regions/{region}/instances/{instance_id}/clone` | write | — | http_status |
| `database` | `rdb_instance_database_create` | `POST /rdb/v1/regions/{region}/instances/{instance_id}/databases` | write | — | http_status |
| `database` | `rdb_instance_database_delete` | `DELETE /rdb/v1/regions/{region}/instances/{instance_id}/databases/{name}` | write | — | http_status |
| `database` | `rdb_instance_database_list` | `GET /rdb/v1/regions/{region}/instances/{instance_id}/databases` | read | page_number | http_status |
| `database` | `rdb_instance_delete` | `DELETE /rdb/v1/regions/{region}/instances/{instance_id}` | write | — | http_status |
| `database` | `rdb_instance_endpoint_create` | `POST /rdb/v1/regions/{region}/instances/{instance_id}/endpoints` | write | — | http_status |
| `database` | `rdb_instance_get` | `GET /rdb/v1/regions/{region}/instances/{instance_id}` | read | — | http_status |
| `database` | `rdb_instance_list` | `GET /rdb/v1/regions/{region}/instances` | read | page_number | http_status |
| `database` | `rdb_instance_logs_detail_list` | `GET /rdb/v1/regions/{region}/instances/{instance_id}/logs-details` | read | — | http_status |
| `database` | `rdb_instance_logs_purge` | `POST /rdb/v1/regions/{region}/instances/{instance_id}/purge-logs` | write | — | http_status |
| `database` | `rdb_instance_maintenance_apply` | `POST /rdb/v1/regions/{region}/instances/{instance_id}/apply-maintenance` | write | — | http_status |
| `database` | `rdb_instance_privilege_list` | `GET /rdb/v1/regions/{region}/instances/{instance_id}/privileges` | read | page_number | http_status |
| `database` | `rdb_instance_privilege_set` | `PUT /rdb/v1/regions/{region}/instances/{instance_id}/privileges` | write | — | http_status |
| `database` | `rdb_instance_restart` | `POST /rdb/v1/regions/{region}/instances/{instance_id}/restart` | write | — | http_status |
| `database` | `rdb_instance_setting_add` | `POST /rdb/v1/regions/{region}/instances/{instance_id}/settings` | write | — | http_status |
| `database` | `rdb_instance_setting_delete` | `DELETE /rdb/v1/regions/{region}/instances/{instance_id}/settings` | write | — | http_status |
| `database` | `rdb_instance_setting_set` | `PUT /rdb/v1/regions/{region}/instances/{instance_id}/settings` | write | — | http_status |
| `database` | `rdb_instance_snapshot_create` | `POST /rdb/v1/regions/{region}/instances/{instance_id}/snapshots` | write | — | http_status |
| `database` | `rdb_instance_update` | `PATCH /rdb/v1/regions/{region}/instances/{instance_id}` | write | — | http_status |
| `database` | `rdb_instance_upgrade` | `POST /rdb/v1/regions/{region}/instances/{instance_id}/upgrade` | write | — | http_status |
| `database` | `rdb_instance_user_delete` | `DELETE /rdb/v1/regions/{region}/instances/{instance_id}/users/{name}` | write | — | http_status |
| `database` | `rdb_instance_user_list` | `GET /rdb/v1/regions/{region}/instances/{instance_id}/users` | read | page_number | http_status |
| `database` | `rdb_node_type_list` | `GET /rdb/v1/regions/{region}/node-types` | read | page_number | http_status |
| `database` | `rdb_read_replica_create` | `POST /rdb/v1/regions/{region}/read-replicas` | write | — | http_status |
| `database` | `rdb_read_replica_delete` | `DELETE /rdb/v1/regions/{region}/read-replicas/{read_replica_id}` | write | — | http_status |
| `database` | `rdb_read_replica_endpoint_create` | `POST /rdb/v1/regions/{region}/read-replicas/{read_replica_id}/endpoints` | write | — | http_status |
| `database` | `rdb_read_replica_get` | `GET /rdb/v1/regions/{region}/read-replicas/{read_replica_id}` | read | — | http_status |
| `database` | `rdb_read_replica_promote` | `POST /rdb/v1/regions/{region}/read-replicas/{read_replica_id}/promote` | write | — | http_status |
| `database` | `rdb_read_replica_reset` | `POST /rdb/v1/regions/{region}/read-replicas/{read_replica_id}/reset` | write | — | http_status |
| `database` | `rdb_snapshot_delete` | `DELETE /rdb/v1/regions/{region}/snapshots/{snapshot_id}` | write | — | http_status |
| `database` | `rdb_snapshot_get` | `GET /rdb/v1/regions/{region}/snapshots/{snapshot_id}` | read | — | http_status |
| `database` | `rdb_snapshot_instance_create` | `POST /rdb/v1/regions/{region}/snapshots/{snapshot_id}/create-instance` | write | — | http_status |
| `database` | `rdb_snapshot_list` | `GET /rdb/v1/regions/{region}/snapshots` | read | page_number | http_status |
| `database` | `rdb_snapshot_update` | `PATCH /rdb/v1/regions/{region}/snapshots/{snapshot_id}` | write | — | http_status |
| `dns` | `dns_zone_clone` | `POST /domain/v2beta1/dns-zones/{dns_zone}/clone` | write | — | http_status |
| `dns` | `dns_zone_create` | `POST /domain/v2beta1/dns-zones` | write | — | http_status |
| `dns` | `dns_zone_delete` | `DELETE /domain/v2beta1/dns-zones/{dns_zone}` | write | — | http_status |
| `dns` | `dns_zone_list` | `GET /domain/v2beta1/dns-zones` | read | page_number | http_status |
| `dns` | `dns_zone_nameserver_list` | `GET /domain/v2beta1/dns-zones/{dns_zone}/nameservers` | read | — | http_status |
| `dns` | `dns_zone_nameserver_update` | `PUT /domain/v2beta1/dns-zones/{dns_zone}/nameservers` | write | — | http_status |
| `dns` | `dns_zone_raw_export` | `GET /domain/v2beta1/dns-zones/{dns_zone}/raw` | read | — | http_status |
| `dns` | `dns_zone_record_clear` | `DELETE /domain/v2beta1/dns-zones/{dns_zone}/records` | write | — | http_status |
| `dns` | `dns_zone_record_list` | `GET /domain/v2beta1/dns-zones/{dns_zone}/records` | read | page_number | http_status |
| `dns` | `dns_zone_record_update` | `PATCH /domain/v2beta1/dns-zones/{dns_zone}/records` | write | — | http_status |
| `dns` | `dns_zone_refresh` | `POST /domain/v2beta1/dns-zones/{dns_zone}/refresh` | write | — | http_status |
| `dns` | `dns_zone_update` | `PATCH /domain/v2beta1/dns-zones/{dns_zone}` | write | — | http_status |
| `dns` | `dns_zone_version_diff_get` | `GET /domain/v2beta1/dns-zones/version/{dns_zone_version_id}/diff` | read | — | http_status |
| `dns` | `dns_zone_version_list` | `GET /domain/v2beta1/dns-zones/{dns_zone}/versions` | read | page_number | http_status |
| `dns` | `dns_zone_version_record_list` | `GET /domain/v2beta1/dns-zones/version/{dns_zone_version_id}` | read | page_number | http_status |
| `dns` | `dns_zone_version_restore` | `POST /domain/v2beta1/dns-zones/version/{dns_zone_version_id}/restore` | write | — | http_status |
| `iam` | `iam_application_create` | `POST /iam/v1alpha1/applications` | write | — | http_status |
| `iam` | `iam_application_delete` | `DELETE /iam/v1alpha1/applications/{application_id}` | write | — | http_status |
| `iam` | `iam_application_get` | `GET /iam/v1alpha1/applications/{application_id}` | read | — | http_status |
| `iam` | `iam_application_list` | `GET /iam/v1alpha1/applications` | read | page_number | http_status |
| `iam` | `iam_application_update` | `PATCH /iam/v1alpha1/applications/{application_id}` | write | — | http_status |
| `iam` | `iam_grace_period_list` | `GET /iam/v1alpha1/grace-periods` | read | — | http_status |
| `iam` | `iam_group_create` | `POST /iam/v1alpha1/groups` | write | — | http_status |
| `iam` | `iam_group_delete` | `DELETE /iam/v1alpha1/groups/{group_id}` | write | — | http_status |
| `iam` | `iam_group_get` | `GET /iam/v1alpha1/groups/{group_id}` | read | — | http_status |
| `iam` | `iam_group_list` | `GET /iam/v1alpha1/groups` | read | page_number | http_status |
| `iam` | `iam_group_member_add` | `POST /iam/v1alpha1/groups/{group_id}/add-member` | write | — | http_status |
| `iam` | `iam_group_member_remove` | `POST /iam/v1alpha1/groups/{group_id}/remove-member` | write | — | http_status |
| `iam` | `iam_group_members_add` | `POST /iam/v1alpha1/groups/{group_id}/add-members` | write | — | http_status |
| `iam` | `iam_group_members_set` | `PUT /iam/v1alpha1/groups/{group_id}/members` | write | — | http_status |
| `iam` | `iam_group_update` | `PATCH /iam/v1alpha1/groups/{group_id}` | write | — | http_status |
| `iam` | `iam_log_get` | `GET /iam/v1alpha1/logs/{log_id}` | read | — | http_status |
| `iam` | `iam_log_list` | `GET /iam/v1alpha1/logs` | read | page_number | http_status |
| `iam` | `iam_organization_alias_set` | `PUT /iam/v1alpha1/organizations/{organization_id}/alias` | write | — | http_status |
| `iam` | `iam_organization_get` | `GET /iam/v1alpha1/organizations/{organization_id}` | read | — | http_status |
| `iam` | `iam_organization_login_methods_set` | `PATCH /iam/v1alpha1/organizations/{organization_id}/login-methods` | write | — | http_status |
| `iam` | `iam_organization_security_settings_get` | `GET /iam/v1alpha1/organizations/{organization_id}/security-settings` | read | — | http_status |
| `iam` | `iam_organization_security_settings_update` | `PATCH /iam/v1alpha1/organizations/{organization_id}/security-settings` | write | — | http_status |
| `iam` | `iam_permission_set_list` | `GET /iam/v1alpha1/permission-sets` | read | page_number | http_status |
| `iam` | `iam_policy_clone` | `POST /iam/v1alpha1/policies/{policy_id}/clone` | write | — | http_status |
| `iam` | `iam_policy_create` | `POST /iam/v1alpha1/policies` | write | — | http_status |
| `iam` | `iam_policy_delete` | `DELETE /iam/v1alpha1/policies/{policy_id}` | write | — | http_status |
| `iam` | `iam_policy_get` | `GET /iam/v1alpha1/policies/{policy_id}` | read | — | http_status |
| `iam` | `iam_policy_list` | `GET /iam/v1alpha1/policies` | read | page_number | http_status |
| `iam` | `iam_policy_update` | `PATCH /iam/v1alpha1/policies/{policy_id}` | write | — | http_status |
| `iam` | `iam_quota_get` | `GET /iam/v1alpha1/quota/{quotum_name}` | read | — | http_status |
| `iam` | `iam_quota_list` | `GET /iam/v1alpha1/quota` | read | page_number | http_status |
| `iam` | `iam_rule_list` | `GET /iam/v1alpha1/rules` | read | page_number | http_status |
| `iam` | `iam_rule_set` | `PUT /iam/v1alpha1/rules` | write | — | http_status |
| `iam` | `iam_ssh_key_create` | `POST /iam/v1alpha1/ssh-keys` | write | — | http_status |
| `iam` | `iam_ssh_key_delete` | `DELETE /iam/v1alpha1/ssh-keys/{ssh_key_id}` | write | — | http_status |
| `iam` | `iam_ssh_key_get` | `GET /iam/v1alpha1/ssh-keys/{ssh_key_id}` | read | — | http_status |
| `iam` | `iam_ssh_key_list` | `GET /iam/v1alpha1/ssh-keys` | read | page_number | http_status |
| `iam` | `iam_ssh_key_update` | `PATCH /iam/v1alpha1/ssh-keys/{ssh_key_id}` | write | — | http_status |
| `iam` | `iam_user_delete` | `DELETE /iam/v1alpha1/users/{user_id}` | write | — | http_status |
| `iam` | `iam_user_get` | `GET /iam/v1alpha1/users/{user_id}` | read | — | http_status |
| `iam` | `iam_user_list` | `GET /iam/v1alpha1/users` | read | page_number | http_status |
| `iam` | `iam_user_lock` | `POST /iam/v1alpha1/users/{user_id}/lock` | write | — | http_status |
| `iam` | `iam_user_unlock` | `POST /iam/v1alpha1/users/{user_id}/unlock` | write | — | http_status |
| `iam` | `iam_user_update` | `PATCH /iam/v1alpha1/users/{user_id}` | write | — | http_status |
| `iam` | `iam_user_username_update` | `POST /iam/v1alpha1/users/{user_id}/update-username` | write | — | http_status |
| `ipam` | `ipam_ip_attach` | `POST /ipam/v1/regions/{region}/ips/{ip_id}/attach` | write | — | http_status |
| `ipam` | `ipam_ip_book` | `POST /ipam/v1/regions/{region}/ips` | write | — | http_status |
| `ipam` | `ipam_ip_detach` | `POST /ipam/v1/regions/{region}/ips/{ip_id}/detach` | write | — | http_status |
| `ipam` | `ipam_ip_get` | `GET /ipam/v1/regions/{region}/ips/{ip_id}` | read | — | http_status |
| `ipam` | `ipam_ip_list` | `GET /ipam/v1/regions/{region}/ips` | read | page_number | http_status |
| `ipam` | `ipam_ip_move` | `POST /ipam/v1/regions/{region}/ips/{ip_id}/move` | write | — | http_status |
| `ipam` | `ipam_ip_release` | `DELETE /ipam/v1/regions/{region}/ips/{ip_id}` | write | — | http_status |
| `ipam` | `ipam_ip_set_release` | `POST /ipam/v1/regions/{region}/ip-sets/release` | write | — | http_status |
| `ipam` | `ipam_ip_update` | `PATCH /ipam/v1/regions/{region}/ips/{ip_id}` | write | — | http_status |
| `kubernetes` | `k8s_acl_delete` | `DELETE /k8s/v1/regions/{region}/acls/{acl_id}` | write | — | http_status |
| `kubernetes` | `k8s_cluster_acl_add` | `POST /k8s/v1/regions/{region}/clusters/{cluster_id}/acls` | write | — | http_status |
| `kubernetes` | `k8s_cluster_acl_list` | `GET /k8s/v1/regions/{region}/clusters/{cluster_id}/acls` | read | page_number | http_status |
| `kubernetes` | `k8s_cluster_acl_set` | `PUT /k8s/v1/regions/{region}/clusters/{cluster_id}/acls` | write | — | http_status |
| `kubernetes` | `k8s_cluster_available_type_list` | `GET /k8s/v1/regions/{region}/clusters/{cluster_id}/available-types` | read | — | http_status |
| `kubernetes` | `k8s_cluster_available_version_list` | `GET /k8s/v1/regions/{region}/clusters/{cluster_id}/available-versions` | read | — | http_status |
| `kubernetes` | `k8s_cluster_create` | `POST /k8s/v1/regions/{region}/clusters` | write | — | http_status |
| `kubernetes` | `k8s_cluster_delete` | `DELETE /k8s/v1/regions/{region}/clusters/{cluster_id}` | write | — | http_status |
| `kubernetes` | `k8s_cluster_get` | `GET /k8s/v1/regions/{region}/clusters/{cluster_id}` | read | — | http_status |
| `kubernetes` | `k8s_cluster_list` | `GET /k8s/v1/regions/{region}/clusters` | read | page_number | http_status |
| `kubernetes` | `k8s_cluster_node_list` | `GET /k8s/v1/regions/{region}/clusters/{cluster_id}/nodes` | read | page_number | http_status |
| `kubernetes` | `k8s_cluster_pool_list` | `GET /k8s/v1/regions/{region}/clusters/{cluster_id}/pools` | read | page_number | http_status |
| `kubernetes` | `k8s_cluster_type_list` | `GET /k8s/v1/regions/{region}/cluster-types` | read | page_number | http_status |
| `kubernetes` | `k8s_cluster_type_set` | `POST /k8s/v1/regions/{region}/clusters/{cluster_id}/set-type` | write | — | http_status |
| `kubernetes` | `k8s_cluster_update` | `PATCH /k8s/v1/regions/{region}/clusters/{cluster_id}` | write | — | http_status |
| `kubernetes` | `k8s_cluster_upgrade` | `POST /k8s/v1/regions/{region}/clusters/{cluster_id}/upgrade` | write | — | http_status |
| `kubernetes` | `k8s_node_delete` | `DELETE /k8s/v1/regions/{region}/nodes/{node_id}` | write | — | http_status |
| `kubernetes` | `k8s_node_get` | `GET /k8s/v1/regions/{region}/nodes/{node_id}` | read | — | http_status |
| `kubernetes` | `k8s_node_reboot` | `POST /k8s/v1/regions/{region}/nodes/{node_id}/reboot` | write | — | http_status |
| `kubernetes` | `k8s_node_replace` | `POST /k8s/v1/regions/{region}/nodes/{node_id}/replace` | write | — | http_status |
| `kubernetes` | `k8s_pool_create` | `POST /k8s/v1/regions/{region}/clusters/{cluster_id}/pools` | write | — | http_status |
| `kubernetes` | `k8s_pool_delete` | `DELETE /k8s/v1/regions/{region}/pools/{pool_id}` | write | — | http_status |
| `kubernetes` | `k8s_pool_get` | `GET /k8s/v1/regions/{region}/pools/{pool_id}` | read | — | http_status |
| `kubernetes` | `k8s_pool_label_set` | `PUT /k8s/v1/regions/{region}/pools/{pool_id}/set-labels` | write | — | http_status |
| `kubernetes` | `k8s_pool_startup_taint_set` | `PUT /k8s/v1/regions/{region}/pools/{pool_id}/set-startup-taints` | write | — | http_status |
| `kubernetes` | `k8s_pool_taint_set` | `PUT /k8s/v1/regions/{region}/pools/{pool_id}/set-taints` | write | — | http_status |
| `kubernetes` | `k8s_pool_update` | `PATCH /k8s/v1/regions/{region}/pools/{pool_id}` | write | — | http_status |
| `kubernetes` | `k8s_pool_upgrade` | `POST /k8s/v1/regions/{region}/pools/{pool_id}/upgrade` | write | — | http_status |
| `kubernetes` | `k8s_version_get` | `GET /k8s/v1/regions/{region}/versions/{version_name}` | read | — | http_status |
| `kubernetes` | `k8s_version_list` | `GET /k8s/v1/regions/{region}/versions` | read | — | http_status |
| `load_balancer` | `lb_acl_delete` | `DELETE /lb/v1/zones/{zone}/acls/{acl_id}` | write | — | http_status |
| `load_balancer` | `lb_acl_get` | `GET /lb/v1/zones/{zone}/acls/{acl_id}` | read | — | http_status |
| `load_balancer` | `lb_acl_update` | `PUT /lb/v1/zones/{zone}/acls/{acl_id}` | write | — | http_status |
| `load_balancer` | `lb_backend_create` | `POST /lb/v1/zones/{zone}/lbs/{lb_id}/backends` | write | — | http_status |
| `load_balancer` | `lb_backend_delete` | `DELETE /lb/v1/zones/{zone}/backends/{backend_id}` | write | — | http_status |
| `load_balancer` | `lb_backend_get` | `GET /lb/v1/zones/{zone}/backends/{backend_id}` | read | — | http_status |
| `load_balancer` | `lb_backend_healthcheck_update` | `PUT /lb/v1/zones/{zone}/backends/{backend_id}/healthcheck` | write | — | http_status |
| `load_balancer` | `lb_backend_list` | `GET /lb/v1/zones/{zone}/lbs/{lb_id}/backends` | read | page_number | http_status |
| `load_balancer` | `lb_backend_server_add` | `POST /lb/v1/zones/{zone}/backends/{backend_id}/servers` | write | — | http_status |
| `load_balancer` | `lb_backend_server_remove` | `DELETE /lb/v1/zones/{zone}/backends/{backend_id}/servers` | write | — | http_status |
| `load_balancer` | `lb_backend_server_set` | `PUT /lb/v1/zones/{zone}/backends/{backend_id}/servers` | write | — | http_status |
| `load_balancer` | `lb_backend_stat_list` | `GET /lb/v1/zones/{zone}/lbs/{lb_id}/backend-stats` | read | page_number | http_status |
| `load_balancer` | `lb_backend_update` | `PUT /lb/v1/zones/{zone}/backends/{backend_id}` | write | — | http_status |
| `load_balancer` | `lb_certificate_delete` | `DELETE /lb/v1/zones/{zone}/certificates/{certificate_id}` | write | — | http_status |
| `load_balancer` | `lb_certificate_get` | `GET /lb/v1/zones/{zone}/certificates/{certificate_id}` | read | — | http_status |
| `load_balancer` | `lb_certificate_list` | `GET /lb/v1/zones/{zone}/lbs/{lb_id}/certificates` | read | page_number | http_status |
| `load_balancer` | `lb_certificate_update` | `PUT /lb/v1/zones/{zone}/certificates/{certificate_id}` | write | — | http_status |
| `load_balancer` | `lb_create` | `POST /lb/v1/zones/{zone}/lbs` | write | — | http_status |
| `load_balancer` | `lb_delete` | `DELETE /lb/v1/zones/{zone}/lbs/{lb_id}` | write | — | http_status |
| `load_balancer` | `lb_failover_group_list` | `GET /lb/v1/zones/{zone}/failover-groups` | read | page_number | http_status |
| `load_balancer` | `lb_frontend_acl_create` | `POST /lb/v1/zones/{zone}/frontends/{frontend_id}/acls` | write | — | http_status |
| `load_balancer` | `lb_frontend_acl_list` | `GET /lb/v1/zones/{zone}/frontends/{frontend_id}/acls` | read | page_number | http_status |
| `load_balancer` | `lb_frontend_acl_set` | `PUT /lb/v1/zones/{zone}/frontends/{frontend_id}/acls` | write | — | http_status |
| `load_balancer` | `lb_frontend_create` | `POST /lb/v1/zones/{zone}/lbs/{lb_id}/frontends` | write | — | http_status |
| `load_balancer` | `lb_frontend_delete` | `DELETE /lb/v1/zones/{zone}/frontends/{frontend_id}` | write | — | http_status |
| `load_balancer` | `lb_frontend_get` | `GET /lb/v1/zones/{zone}/frontends/{frontend_id}` | read | — | http_status |
| `load_balancer` | `lb_frontend_list` | `GET /lb/v1/zones/{zone}/lbs/{lb_id}/frontends` | read | page_number | http_status |
| `load_balancer` | `lb_frontend_update` | `PUT /lb/v1/zones/{zone}/frontends/{frontend_id}` | write | — | http_status |
| `load_balancer` | `lb_get` | `GET /lb/v1/zones/{zone}/lbs/{lb_id}` | read | — | http_status |
| `load_balancer` | `lb_ip_create` | `POST /lb/v1/zones/{zone}/ips` | write | — | http_status |
| `load_balancer` | `lb_ip_delete` | `DELETE /lb/v1/zones/{zone}/ips/{ip_id}` | write | — | http_status |
| `load_balancer` | `lb_ip_get` | `GET /lb/v1/zones/{zone}/ips/{ip_id}` | read | — | http_status |
| `load_balancer` | `lb_ip_list` | `GET /lb/v1/zones/{zone}/ips` | read | page_number | http_status |
| `load_balancer` | `lb_ip_update` | `PATCH /lb/v1/zones/{zone}/ips/{ip_id}` | write | — | http_status |
| `load_balancer` | `lb_ipam_ip_attach` | `POST /lb/v1/zones/{zone}/lbs/{lb_id}/attach-ipam-ip` | write | — | http_status |
| `load_balancer` | `lb_ipam_ip_move` | `POST /lb/v1/zones/{zone}/lbs/{lb_id}/move-regional-ipam-ip` | write | — | http_status |
| `load_balancer` | `lb_list` | `GET /lb/v1/zones/{zone}/lbs` | read | page_number | http_status |
| `load_balancer` | `lb_migrate` | `POST /lb/v1/zones/{zone}/lbs/{lb_id}/migrate` | write | — | http_status |
| `load_balancer` | `lb_private_network_attach` | `POST /lb/v1/zones/{zone}/lbs/{lb_id}/attach-private-network` | write | — | http_status |
| `load_balancer` | `lb_private_network_detach` | `POST /lb/v1/zones/{zone}/lbs/{lb_id}/detach-private-network` | write | — | http_status |
| `load_balancer` | `lb_private_network_list` | `GET /lb/v1/zones/{zone}/lbs/{lb_id}/private-networks` | read | page_number | http_status |
| `load_balancer` | `lb_route_create` | `POST /lb/v1/zones/{zone}/routes` | write | — | http_status |
| `load_balancer` | `lb_route_delete` | `DELETE /lb/v1/zones/{zone}/routes/{route_id}` | write | — | http_status |
| `load_balancer` | `lb_route_get` | `GET /lb/v1/zones/{zone}/routes/{route_id}` | read | — | http_status |
| `load_balancer` | `lb_route_list` | `GET /lb/v1/zones/{zone}/routes` | read | page_number | http_status |
| `load_balancer` | `lb_route_update` | `PUT /lb/v1/zones/{zone}/routes/{route_id}` | write | — | http_status |
| `load_balancer` | `lb_subscriber_create` | `POST /lb/v1/zones/{zone}/subscribers` | write | — | http_status |
| `load_balancer` | `lb_subscriber_delete` | `DELETE /lb/v1/zones/{zone}/lb/subscription/{subscriber_id}` | write | — | http_status |
| `load_balancer` | `lb_subscriber_get` | `GET /lb/v1/zones/{zone}/subscribers/{subscriber_id}` | read | — | http_status |
| `load_balancer` | `lb_subscriber_list` | `GET /lb/v1/zones/{zone}/subscribers` | read | page_number | http_status |
| `load_balancer` | `lb_subscriber_subscribe` | `POST /lb/v1/zones/{zone}/lb/{lb_id}/subscribe` | write | — | http_status |
| `load_balancer` | `lb_subscriber_unsubscribe` | `DELETE /lb/v1/zones/{zone}/lb/{lb_id}/unsubscribe` | write | — | http_status |
| `load_balancer` | `lb_subscriber_update` | `PUT /lb/v1/zones/{zone}/subscribers/{subscriber_id}` | write | — | http_status |
| `load_balancer` | `lb_type_list` | `GET /lb/v1/zones/{zone}/lb-types` | read | page_number | http_status |
| `load_balancer` | `lb_update` | `PUT /lb/v1/zones/{zone}/lbs/{lb_id}` | write | — | http_status |
| `marketplace` | `marketplace_category_get` | `GET /marketplace/v2/categories/{category_id}` | read | — | http_status |
| `marketplace` | `marketplace_category_list` | `GET /marketplace/v2/categories` | read | page_number | http_status |
| `marketplace` | `marketplace_image_get` | `GET /marketplace/v2/images/{image_id}` | read | — | http_status |
| `marketplace` | `marketplace_image_list` | `GET /marketplace/v2/images` | read | page_number | http_status |
| `marketplace` | `marketplace_local_image_get` | `GET /marketplace/v2/local-images/{local_image_id}` | read | — | http_status |
| `marketplace` | `marketplace_local_image_list` | `GET /marketplace/v2/local-images` | read | page_number | http_status |
| `marketplace` | `marketplace_version_get` | `GET /marketplace/v2/versions/{version_id}` | read | — | http_status |
| `marketplace` | `marketplace_version_list` | `GET /marketplace/v2/versions` | read | page_number | http_status |
| `public_gateway` | `vpc_gw_gateway_bastion_allowed_ip_add` | `POST /vpc-gw/v2/zones/{zone}/gateways/{gateway_id}/bastion-allowed-ips` | write | — | http_status |
| `public_gateway` | `vpc_gw_gateway_bastion_allowed_ip_delete` | `DELETE /vpc-gw/v2/zones/{zone}/gateways/{gateway_id}/bastion-allowed-ips/{ip_range}` | write | — | http_status |
| `public_gateway` | `vpc_gw_gateway_bastion_allowed_ip_set` | `PUT /vpc-gw/v2/zones/{zone}/gateways/{gateway_id}/bastion-allowed-ips` | write | — | http_status |
| `public_gateway` | `vpc_gw_gateway_create` | `POST /vpc-gw/v2/zones/{zone}/gateways` | write | — | http_status |
| `public_gateway` | `vpc_gw_gateway_delete` | `DELETE /vpc-gw/v2/zones/{zone}/gateways/{gateway_id}` | write | — | http_status |
| `public_gateway` | `vpc_gw_gateway_get` | `GET /vpc-gw/v2/zones/{zone}/gateways/{gateway_id}` | read | — | http_status |
| `public_gateway` | `vpc_gw_gateway_list` | `GET /vpc-gw/v2/zones/{zone}/gateways` | read | page_number | http_status |
| `public_gateway` | `vpc_gw_gateway_network_create` | `POST /vpc-gw/v2/zones/{zone}/gateway-networks` | write | — | http_status |
| `public_gateway` | `vpc_gw_gateway_network_delete` | `DELETE /vpc-gw/v2/zones/{zone}/gateway-networks/{gateway_network_id}` | write | — | http_status |
| `public_gateway` | `vpc_gw_gateway_network_get` | `GET /vpc-gw/v2/zones/{zone}/gateway-networks/{gateway_network_id}` | read | — | http_status |
| `public_gateway` | `vpc_gw_gateway_network_list` | `GET /vpc-gw/v2/zones/{zone}/gateway-networks` | read | page_number | http_status |
| `public_gateway` | `vpc_gw_gateway_network_update` | `PATCH /vpc-gw/v2/zones/{zone}/gateway-networks/{gateway_network_id}` | write | — | http_status |
| `public_gateway` | `vpc_gw_gateway_ssh_keys_refresh` | `POST /vpc-gw/v2/zones/{zone}/gateways/{gateway_id}/refresh-ssh-keys` | write | — | http_status |
| `public_gateway` | `vpc_gw_gateway_type_list` | `GET /vpc-gw/v2/zones/{zone}/gateway-types` | read | — | http_status |
| `public_gateway` | `vpc_gw_gateway_update` | `PATCH /vpc-gw/v2/zones/{zone}/gateways/{gateway_id}` | write | — | http_status |
| `public_gateway` | `vpc_gw_gateway_upgrade` | `POST /vpc-gw/v2/zones/{zone}/gateways/{gateway_id}/upgrade` | write | — | http_status |
| `public_gateway` | `vpc_gw_ip_create` | `POST /vpc-gw/v2/zones/{zone}/ips` | write | — | http_status |
| `public_gateway` | `vpc_gw_ip_delete` | `DELETE /vpc-gw/v2/zones/{zone}/ips/{ip_id}` | write | — | http_status |
| `public_gateway` | `vpc_gw_ip_get` | `GET /vpc-gw/v2/zones/{zone}/ips/{ip_id}` | read | — | http_status |
| `public_gateway` | `vpc_gw_ip_list` | `GET /vpc-gw/v2/zones/{zone}/ips` | read | page_number | http_status |
| `public_gateway` | `vpc_gw_ip_update` | `PATCH /vpc-gw/v2/zones/{zone}/ips/{ip_id}` | write | — | http_status |
| `public_gateway` | `vpc_gw_pat_rule_create` | `POST /vpc-gw/v2/zones/{zone}/pat-rules` | write | — | http_status |
| `public_gateway` | `vpc_gw_pat_rule_delete` | `DELETE /vpc-gw/v2/zones/{zone}/pat-rules/{pat_rule_id}` | write | — | http_status |
| `public_gateway` | `vpc_gw_pat_rule_get` | `GET /vpc-gw/v2/zones/{zone}/pat-rules/{pat_rule_id}` | read | — | http_status |
| `public_gateway` | `vpc_gw_pat_rule_list` | `GET /vpc-gw/v2/zones/{zone}/pat-rules` | read | page_number | http_status |
| `public_gateway` | `vpc_gw_pat_rule_set` | `PUT /vpc-gw/v2/zones/{zone}/pat-rules` | write | — | http_status |
| `public_gateway` | `vpc_gw_pat_rule_update` | `PATCH /vpc-gw/v2/zones/{zone}/pat-rules/{pat_rule_id}` | write | — | http_status |
| `registry` | `registry_image_delete` | `DELETE /registry/v1/regions/{region}/images/{image_id}` | write | — | http_status |
| `registry` | `registry_image_get` | `GET /registry/v1/regions/{region}/images/{image_id}` | read | — | http_status |
| `registry` | `registry_image_list` | `GET /registry/v1/regions/{region}/images` | read | page_number | http_status |
| `registry` | `registry_image_tag_list` | `GET /registry/v1/regions/{region}/images/{image_id}/tags` | read | page_number | http_status |
| `registry` | `registry_image_update` | `PATCH /registry/v1/regions/{region}/images/{image_id}` | write | — | http_status |
| `registry` | `registry_namespace_create` | `POST /registry/v1/regions/{region}/namespaces` | write | — | http_status |
| `registry` | `registry_namespace_delete` | `DELETE /registry/v1/regions/{region}/namespaces/{namespace_id}` | write | — | http_status |
| `registry` | `registry_namespace_get` | `GET /registry/v1/regions/{region}/namespaces/{namespace_id}` | read | — | http_status |
| `registry` | `registry_namespace_list` | `GET /registry/v1/regions/{region}/namespaces` | read | page_number | http_status |
| `registry` | `registry_namespace_update` | `PATCH /registry/v1/regions/{region}/namespaces/{namespace_id}` | write | — | http_status |
| `registry` | `registry_tag_delete` | `DELETE /registry/v1/regions/{region}/tags/{tag_id}` | write | — | http_status |
| `registry` | `registry_tag_get` | `GET /registry/v1/regions/{region}/tags/{tag_id}` | read | — | http_status |
| `transactional_email` | `transactional_email_blocklist_bulk_create` | `POST /transactional-email/v1alpha1/regions/{region}/blocklists` | write | — | http_status |
| `transactional_email` | `transactional_email_blocklist_delete` | `DELETE /transactional-email/v1alpha1/regions/{region}/blocklists/{blocklist_id}` | write | — | http_status |
| `transactional_email` | `transactional_email_blocklist_list` | `GET /transactional-email/v1alpha1/regions/{region}/blocklists` | read | page_number | http_status |
| `transactional_email` | `transactional_email_domain_check` | `POST /transactional-email/v1alpha1/regions/{region}/domains/{domain_id}/check` | write | — | http_status |
| `transactional_email` | `transactional_email_domain_create` | `POST /transactional-email/v1alpha1/regions/{region}/domains` | write | — | http_status |
| `transactional_email` | `transactional_email_domain_get` | `GET /transactional-email/v1alpha1/regions/{region}/domains/{domain_id}` | read | — | http_status |
| `transactional_email` | `transactional_email_domain_list` | `GET /transactional-email/v1alpha1/regions/{region}/domains` | read | page_number | http_status |
| `transactional_email` | `transactional_email_domain_revoke` | `POST /transactional-email/v1alpha1/regions/{region}/domains/{domain_id}/revoke` | write | — | http_status |
| `transactional_email` | `transactional_email_domain_update` | `PATCH /transactional-email/v1alpha1/regions/{region}/domains/{domain_id}` | write | — | http_status |
| `transactional_email` | `transactional_email_domain_verification_get` | `GET /transactional-email/v1alpha1/regions/{region}/domains/{domain_id}/verification` | read | — | http_status |
| `transactional_email` | `transactional_email_email_cancel` | `POST /transactional-email/v1alpha1/regions/{region}/emails/{email_id}/cancel` | write | — | http_status |
| `transactional_email` | `transactional_email_email_get` | `GET /transactional-email/v1alpha1/regions/{region}/emails/{email_id}` | read | — | http_status |
| `transactional_email` | `transactional_email_email_list` | `GET /transactional-email/v1alpha1/regions/{region}/emails` | read | page_number | http_status |
| `transactional_email` | `transactional_email_email_send` | `POST /transactional-email/v1alpha1/regions/{region}/emails` | write | — | http_status |
| `transactional_email` | `transactional_email_offer_list` | `GET /transactional-email/v1alpha1/regions/{region}/offers` | read | — | http_status |
| `transactional_email` | `transactional_email_offer_subscription_list` | `GET /transactional-email/v1alpha1/regions/{region}/offer-subscriptions` | read | page_number | http_status |
| `transactional_email` | `transactional_email_offer_subscription_update` | `PATCH /transactional-email/v1alpha1/regions/{region}/offer-subscriptions` | write | — | http_status |
| `transactional_email` | `transactional_email_pool_list` | `GET /transactional-email/v1alpha1/regions/{region}/pools` | read | page_number | http_status |
| `transactional_email` | `transactional_email_project_consumption_get` | `GET /transactional-email/v1alpha1/regions/{region}/project-consumption` | read | — | http_status |
| `transactional_email` | `transactional_email_project_setting_list` | `GET /transactional-email/v1alpha1/regions/{region}/project/{project_id}/settings` | read | — | http_status |
| `transactional_email` | `transactional_email_project_setting_update` | `PATCH /transactional-email/v1alpha1/regions/{region}/project/{project_id}/settings` | write | — | http_status |
| `transactional_email` | `transactional_email_statistic_get` | `GET /transactional-email/v1alpha1/regions/{region}/statistics` | read | — | http_status |
| `transactional_email` | `transactional_email_webhook_create` | `POST /transactional-email/v1alpha1/regions/{region}/webhooks` | write | — | http_status |
| `transactional_email` | `transactional_email_webhook_delete` | `DELETE /transactional-email/v1alpha1/regions/{region}/webhooks/{webhook_id}` | write | — | http_status |
| `transactional_email` | `transactional_email_webhook_event_list` | `GET /transactional-email/v1alpha1/regions/{region}/webhooks/{webhook_id}/events` | read | page_number | http_status |
| `transactional_email` | `transactional_email_webhook_get` | `GET /transactional-email/v1alpha1/regions/{region}/webhooks/{webhook_id}` | read | — | http_status |
| `transactional_email` | `transactional_email_webhook_list` | `GET /transactional-email/v1alpha1/regions/{region}/webhooks` | read | page_number | http_status |
| `transactional_email` | `transactional_email_webhook_update` | `PATCH /transactional-email/v1alpha1/regions/{region}/webhooks/{webhook_id}` | write | — | http_status |
| `vpc` | `vpc_acl_rule_list` | `GET /vpc/v2/regions/{region}/vpcs/{vpc_id}/acl-rules` | read | — | http_status |
| `vpc` | `vpc_acl_rule_set` | `PUT /vpc/v2/regions/{region}/vpcs/{vpc_id}/acl-rules` | write | — | http_status |
| `vpc` | `vpc_connector_create` | `POST /vpc/v2/regions/{region}/vpc-connectors` | write | — | http_status |
| `vpc` | `vpc_connector_delete` | `DELETE /vpc/v2/regions/{region}/vpc-connectors/{vpc_connector_id}` | write | — | http_status |
| `vpc` | `vpc_connector_get` | `GET /vpc/v2/regions/{region}/vpc-connectors/{vpc_connector_id}` | read | — | http_status |
| `vpc` | `vpc_connector_list` | `GET /vpc/v2/regions/{region}/vpc-connectors` | read | page_number | http_status |
| `vpc` | `vpc_connector_subnet_overlap_list` | `GET /vpc/v2/regions/{region}/vpc-connectors/{vpc_connector_id}/subnet-overlaps` | read | page_number | http_status |
| `vpc` | `vpc_connector_update` | `PATCH /vpc/v2/regions/{region}/vpc-connectors/{vpc_connector_id}` | write | — | http_status |
| `vpc` | `vpc_create` | `POST /vpc/v2/regions/{region}/vpcs` | write | — | http_status |
| `vpc` | `vpc_delete` | `DELETE /vpc/v2/regions/{region}/vpcs/{vpc_id}` | write | — | http_status |
| `vpc` | `vpc_get` | `GET /vpc/v2/regions/{region}/vpcs/{vpc_id}` | read | — | http_status |
| `vpc` | `vpc_ingress_rule_create` | `POST /vpc/v2/regions/{region}/ingress-rules` | write | — | http_status |
| `vpc` | `vpc_ingress_rule_delete` | `DELETE /vpc/v2/regions/{region}/ingress-rules/{rule_id}` | write | — | http_status |
| `vpc` | `vpc_ingress_rule_get` | `GET /vpc/v2/regions/{region}/ingress-rules/{rule_id}` | read | — | http_status |
| `vpc` | `vpc_ingress_rule_list` | `GET /vpc/v2/regions/{region}/ingress-rules` | read | page_number | http_status |
| `vpc` | `vpc_ingress_rule_update` | `PATCH /vpc/v2/regions/{region}/ingress-rules/{rule_id}` | write | — | http_status |
| `vpc` | `vpc_list` | `GET /vpc/v2/regions/{region}/vpcs` | read | page_number | http_status |
| `vpc` | `vpc_object_storage_private_access_disable` | `POST /vpc/v2/regions/{region}/object-storage-private-access/{vpc_id}/disable` | write | — | http_status |
| `vpc` | `vpc_object_storage_private_access_enable` | `POST /vpc/v2/regions/{region}/object-storage-private-access/{vpc_id}/enable` | write | — | http_status |
| `vpc` | `vpc_object_storage_private_access_private_network_add` | `POST /vpc/v2/regions/{region}/object-storage-private-access/{vpc_id}/private-networks` | write | — | http_status |
| `vpc` | `vpc_object_storage_private_access_private_network_remove` | `DELETE /vpc/v2/regions/{region}/object-storage-private-access/{vpc_id}/private-networks/{private_network_id}` | write | — | http_status |
| `vpc` | `vpc_object_storage_private_access_private_network_set` | `PUT /vpc/v2/regions/{region}/object-storage-private-access/{vpc_id}/private-networks` | write | — | http_status |
| `vpc` | `vpc_private_network_create` | `POST /vpc/v2/regions/{region}/private-networks` | write | — | http_status |
| `vpc` | `vpc_private_network_delete` | `DELETE /vpc/v2/regions/{region}/private-networks/{private_network_id}` | write | — | http_status |
| `vpc` | `vpc_private_network_dhcp_enable` | `POST /vpc/v2/regions/{region}/private-networks/{private_network_id}/enable-dhcp` | write | — | http_status |
| `vpc` | `vpc_private_network_get` | `GET /vpc/v2/regions/{region}/private-networks/{private_network_id}` | read | — | http_status |
| `vpc` | `vpc_private_network_list` | `GET /vpc/v2/regions/{region}/private-networks` | read | page_number | http_status |
| `vpc` | `vpc_private_network_update` | `PATCH /vpc/v2/regions/{region}/private-networks/{private_network_id}` | write | — | http_status |
| `vpc` | `vpc_route_create` | `POST /vpc/v2/regions/{region}/routes` | write | — | http_status |
| `vpc` | `vpc_route_delete` | `DELETE /vpc/v2/regions/{region}/routes/{route_id}` | write | — | http_status |
| `vpc` | `vpc_route_get` | `GET /vpc/v2/regions/{region}/routes/{route_id}` | read | — | http_status |
| `vpc` | `vpc_route_update` | `PATCH /vpc/v2/regions/{region}/routes/{route_id}` | write | — | http_status |
| `vpc` | `vpc_routing_enable` | `POST /vpc/v2/regions/{region}/vpcs/{vpc_id}/enable-routing` | write | — | http_status |
| `vpc` | `vpc_subnet_list` | `GET /vpc/v2/regions/{region}/subnets` | read | page_number | http_status |
| `vpc` | `vpc_update` | `PATCH /vpc/v2/regions/{region}/vpcs/{vpc_id}` | write | — | http_status |

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `DELETE /domain/v2beta1/dns-zones/{dns_zone}/tsig-key` | clé TSIG de la zone : secret géré dans la console de Scaleway, jamais par une opération | réglages |
| `DELETE /domain/v2beta1/ssl-certificates/{dns_zone}` | certificat TLS d'une zone et sa clé privée : gérés dans la console de Scaleway, jamais par une opération | réglages |
| `DELETE /iam/v1alpha1/api-keys/{access_key}` | clés d'API : identifiants gérés dans la console de Scaleway, jamais par une opération | réglages |
| `DELETE /iam/v1alpha1/jwts/{jti}` | jetons de session des utilisateurs (JWT) : identifiants gérés dans la console de Scaleway, jamais par une opération | réglages |
| `DELETE /iam/v1alpha1/saml-certificates/{certificate_id}` | fédération d'identité SAML de l'organisation : réglée dans la console de Scaleway, hors des opérations d'un connecteur | réglages |
| `DELETE /iam/v1alpha1/saml/{saml_id}` | fédération d'identité SAML de l'organisation : réglée dans la console de Scaleway, hors des opérations d'un connecteur | réglages |
| `DELETE /iam/v1alpha1/scim-tokens/{token_id}` | provisionnement SCIM destiné à un fournisseur d'identité (jetons SCIM) : hors des opérations d'un connecteur | réglages |
| `DELETE /iam/v1alpha1/scim/{scim_id}` | provisionnement SCIM destiné à un fournisseur d'identité (jetons SCIM) : hors des opérations d'un connecteur | réglages |
| `DELETE /iam/v1alpha1/users/{user_id}/mfa-otp` | second facteur d'un utilisateur : géré par l'utilisateur dans la console de Scaleway, jamais par une opération | réglages |
| `DELETE /rdb/v1/regions/{region}/backups/{database_backup_id}` | rend l'adresse de téléchargement signée de la sauvegarde (download_url) : un secret ne passe jamais par la sortie d'une opération | réglages |
| `GET /domain/v2beta1/dns-zones/{dns_zone}/tsig-key` | rend la clé TSIG de la zone (key) : un secret ne passe jamais par la sortie d'une opération | réglages |
| `GET /domain/v2beta1/ssl-certificates` | rend la clé privée des certificats TLS (private_key) : un secret ne passe jamais par la sortie d'une opération | réglages |
| `GET /domain/v2beta1/ssl-certificates/{dns_zone}` | rend la clé privée du certificat TLS (private_key) : un secret ne passe jamais par la sortie d'une opération | réglages |
| `GET /iam/v1alpha1/api-keys` | rend la clé secrète des clés d'API (secret_key) : un secret ne passe jamais par la sortie d'une opération | réglages |
| `GET /iam/v1alpha1/api-keys/{access_key}` | rend la clé secrète de la clé d'API (secret_key) : un secret ne passe jamais par la sortie d'une opération | réglages |
| `GET /iam/v1alpha1/jwts` | jetons de session des utilisateurs (JWT) : identifiants gérés dans la console de Scaleway, jamais par une opération | réglages |
| `GET /iam/v1alpha1/jwts/{jti}` | jetons de session des utilisateurs (JWT) : identifiants gérés dans la console de Scaleway, jamais par une opération | réglages |
| `GET /iam/v1alpha1/organizations/{organization_id}/saml` | fédération d'identité SAML de l'organisation : réglée dans la console de Scaleway, hors des opérations d'un connecteur | réglages |
| `GET /iam/v1alpha1/organizations/{organization_id}/scim` | provisionnement SCIM destiné à un fournisseur d'identité (jetons SCIM) : hors des opérations d'un connecteur | réglages |
| `GET /iam/v1alpha1/saml-certificates/{certificate_id}` | fédération d'identité SAML de l'organisation : réglée dans la console de Scaleway, hors des opérations d'un connecteur | réglages |
| `GET /iam/v1alpha1/saml/{saml_id}/certificates` | fédération d'identité SAML de l'organisation : réglée dans la console de Scaleway, hors des opérations d'un connecteur | réglages |
| `GET /iam/v1alpha1/scim-tokens/{scim_token_id}` | provisionnement SCIM destiné à un fournisseur d'identité (jetons SCIM) : hors des opérations d'un connecteur | réglages |
| `GET /iam/v1alpha1/scim/{scim_id}/tokens` | provisionnement SCIM destiné à un fournisseur d'identité (jetons SCIM) : hors des opérations d'un connecteur | réglages |
| `GET /iam/v1alpha1/users/{user_id}/connections` | liaison de comptes d'un utilisateur (jeton de liaison) : gérée dans la console de Scaleway, jamais par une opération | réglages |
| `GET /k8s/v1/regions/{region}/clusters/{cluster_id}/kubeconfig` | rend le fichier kubeconfig du cluster (jeton d'administration) : un secret ne passe jamais par la sortie d'une opération | réglages |
| `GET /k8s/v1/regions/{region}/pools/{pool_id}/user-data` | données utilisateur des nœuds (cloud-init, peuvent porter des secrets) : jamais par la sortie d'une opération | réglages |
| `GET /k8s/v1/regions/{region}/pools/{pool_id}/user-data/{key}` | données utilisateur des nœuds (cloud-init, peuvent porter des secrets) : jamais par la sortie d'une opération | réglages |
| `GET /lb/v1/zones/{zone}/lbs/{lb_id}/stats` | dépréciée par la spécification | automatique |
| `GET /rdb/v1/regions/{region}/backups` | rend l'adresse de téléchargement signée des sauvegardes exportées (download_url) : un secret ne passe jamais par la sortie d'une opération | réglages |
| `GET /rdb/v1/regions/{region}/backups/{database_backup_id}` | rend l'adresse de téléchargement signée de la sauvegarde (download_url) : un secret ne passe jamais par la sortie d'une opération | réglages |
| `GET /rdb/v1/regions/{region}/instances/{instance_id}/logs` | rend l'adresse de téléchargement signée des journaux (download_url) : un secret ne passe jamais par la sortie d'une opération | réglages |
| `GET /rdb/v1/regions/{region}/instances/{instance_id}/metrics` | dépréciée par la spécification | automatique |
| `GET /rdb/v1/regions/{region}/logs/{instance_log_id}` | rend l'adresse de téléchargement signée des journaux (download_url) : un secret ne passe jamais par la sortie d'une opération | réglages |
| `PATCH /iam/v1alpha1/api-keys/{access_key}` | rend la clé secrète de la clé d'API (secret_key) : un secret ne passe jamais par la sortie d'une opération | réglages |
| `PATCH /iam/v1alpha1/saml/{saml_id}` | fédération d'identité SAML de l'organisation : réglée dans la console de Scaleway, hors des opérations d'un connecteur | réglages |
| `PATCH /rdb/v1/regions/{region}/backups/{database_backup_id}` | rend l'adresse de téléchargement signée de la sauvegarde (download_url) : un secret ne passe jamais par la sortie d'une opération | réglages |
| `PATCH /rdb/v1/regions/{region}/instances/{instance_id}/users/{name}` | reçoit le mot de passe de l'utilisateur de la base (password) : un secret ne passe jamais par l'entrée d'une opération | réglages |
| `POST /billing/v2beta1/redeem-coupon` | reçoit un code de coupon (crédit porté au compte de facturation) : un code de valeur ne passe jamais par l'entrée d'une opération | réglages |
| `POST /domain/v2beta1/dns-zones/{dns_zone}/import-provider` | reçoit le jeton d'API d'un autre fournisseur (online_v1.token) : un secret ne passe jamais par l'entrée d'une opération | réglages |
| `POST /domain/v2beta1/dns-zones/{dns_zone}/raw` | reçoit la clé TSIG d'une source AXFR (axfr_source.tsig_key.key) : un secret ne passe jamais par l'entrée d'une opération | réglages |
| `POST /domain/v2beta1/ssl-certificates` | rend la clé privée du certificat TLS (private_key) : un secret ne passe jamais par la sortie d'une opération | réglages |
| `POST /iam/v1alpha1/api-keys` | rend la clé secrète de la clé d'API créée (secret_key) : un secret ne passe jamais par la sortie d'une opération | réglages |
| `POST /iam/v1alpha1/check-permissions` | opération sans résumé ni description dans la spécification : forme non documentée | réglages |
| `POST /iam/v1alpha1/organizations/{organization_id}/saml` | fédération d'identité SAML de l'organisation : réglée dans la console de Scaleway, hors des opérations d'un connecteur | réglages |
| `POST /iam/v1alpha1/organizations/{organization_id}/scim` | provisionnement SCIM destiné à un fournisseur d'identité (jetons SCIM) : hors des opérations d'un connecteur | réglages |
| `POST /iam/v1alpha1/saml/{saml_id}/certificates` | fédération d'identité SAML de l'organisation : réglée dans la console de Scaleway, hors des opérations d'un connecteur | réglages |
| `POST /iam/v1alpha1/scim/{scim_id}/tokens` | rend le jeton SCIM créé (bearer_token) : un secret ne passe jamais par la sortie d'une opération | réglages |
| `POST /iam/v1alpha1/users` | reçoit le mot de passe du membre créé (member.password) : un secret ne passe jamais par l'entrée d'une opération | réglages |
| `POST /iam/v1alpha1/users/{user_id}/initiate-connection` | rend le jeton de liaison de comptes (token) : un secret ne passe jamais par la sortie d'une opération | réglages |
| `POST /iam/v1alpha1/users/{user_id}/join-connection` | reçoit le jeton de liaison de comptes (token) : un secret ne passe jamais par l'entrée d'une opération | réglages |
| `POST /iam/v1alpha1/users/{user_id}/mfa-otp` | rend le secret du second facteur (secret) : un secret ne passe jamais par la sortie d'une opération | réglages |
| `POST /iam/v1alpha1/users/{user_id}/remove-connection` | liaison de comptes d'un utilisateur (jeton de liaison) : gérée dans la console de Scaleway, jamais par une opération | réglages |
| `POST /iam/v1alpha1/users/{user_id}/update-password` | reçoit le nouveau mot de passe de l'utilisateur (password) : un secret ne passe jamais par l'entrée d'une opération | réglages |
| `POST /iam/v1alpha1/users/{user_id}/validate-mfa-otp` | reçoit un code à usage unique et rend les codes de secours (recovery_codes) : un secret ne passe jamais par une opération | réglages |
| `POST /k8s/v1/regions/{region}/clusters/{cluster_id}/reset-admin-token` | renouvelle le jeton d'administration du cluster (invalide les kubeconfig remis) : identifiant géré dans la console de Scaleway, jamais par une opération | réglages |
| `POST /lb/v1/zones/{zone}/lbs/{lb_id}/certificates` | reçoit la chaîne et la clé privée d'un certificat importé (custom_certificate.certificate_chain) : un secret ne passe jamais par l'entrée d'une opération | réglages |
| `POST /rdb/v1/regions/{region}/backups` | rend l'adresse de téléchargement signée de la sauvegarde (download_url) : un secret ne passe jamais par la sortie d'une opération | réglages |
| `POST /rdb/v1/regions/{region}/backups/{database_backup_id}/export` | rend l'adresse de téléchargement signée de la sauvegarde (download_url) : un secret ne passe jamais par la sortie d'une opération | réglages |
| `POST /rdb/v1/regions/{region}/backups/{database_backup_id}/restore` | rend l'adresse de téléchargement signée de la sauvegarde (download_url) : un secret ne passe jamais par la sortie d'une opération | réglages |
| `POST /rdb/v1/regions/{region}/instances` | reçoit le mot de passe de l'utilisateur initial de la base (password) : un secret ne passe jamais par l'entrée d'une opération | réglages |
| `POST /rdb/v1/regions/{region}/instances/{instance_id}/prepare-logs` | rend l'adresse de téléchargement signée des journaux (download_url) : un secret ne passe jamais par la sortie d'une opération | réglages |
| `POST /rdb/v1/regions/{region}/instances/{instance_id}/users` | reçoit le mot de passe de l'utilisateur de la base (password) : un secret ne passe jamais par l'entrée d'une opération | réglages |

## Écarts depuis la génération précédente

Version `0.1.0` (spécification `v1, v1alpha1, v2, v2beta1`) : ajouts ou modifications compatibles.
* Modifiées : `block_snapshot_update`, `block_volume_create`, `block_volume_update`, `iam_application_update`, `iam_group_member_add`, `iam_group_member_remove`, `iam_group_update`, `iam_policy_create`, `iam_policy_update`, `iam_rule_set`, `iam_user_update`, `ipam_ip_update`, `k8s_cluster_create`, `k8s_cluster_update`, `k8s_pool_update`, `lb_frontend_create`, `lb_frontend_update`, `lb_ip_update`, `rdb_instance_update`, `vpc_connector_update`, `vpc_gw_gateway_update`, `vpc_gw_ip_update`, `vpc_ingress_rule_update`, `vpc_private_network_update`, `vpc_route_update`, `vpc_update`

## Points à relire

- [x] `auth` : moyens api_key_header : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai iam_ssh_key_list ; « qui suis-je » absent
- [x] `cases` : block_volume_update : entrées du cas fixées par les réglages (tags)
- [x] `excluded` : exclusions automatiques à confirmer (ou opérations à écrire à la main) : GET /lb/v1/zones/{zone}/lbs/{lb_id}/stats, GET /rdb/v1/regions/{region}/instances/{instance_id}/metrics
- [x] `i18n` : clés lyxal_i18n connect.scaleway.name, connect.scaleway.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : block_snapshot_update.tags[] : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; block_volume_create.body : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; block_volume_update.tags[] : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; dns_zone_record_update.changes[].add.records[] : objet de plus de 4 niveaux, taille sérialisée bornée ; dns_zone_record_update.changes[].set.records[] : objet de plus de 4 niveaux, taille sérialisée bornée ; iam_application_update.tags[] : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; iam_group_member_add.body : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; iam_group_member_remove.body : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; iam_group_update.tags[] : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; iam_policy_create.body : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; iam_policy_update.tags[] : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; iam_rule_set.rules[] : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; iam_user_update.phone_number : règle phone déduite du nom ; iam_user_update.tags[] : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; ipam_ip_update.tags[] : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; k8s_cluster_create.body : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; k8s_cluster_update.admission_plugins[] : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; k8s_cluster_update.apiserver_cert_sans[] : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; k8s_cluster_update.feature_gates[] : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; k8s_cluster_update.open_id_connect_config.groups_claim[] : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; k8s_cluster_update.open_id_connect_config.required_claim[] : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; k8s_cluster_update.tags[] : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; k8s_pool_update.tags[] : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; lb_frontend_create.certificate_ids[] : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; lb_frontend_update.certificate_ids[] : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; lb_ip_update.tags[] : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; rdb_instance_update.tags[] : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; transactional_email_email_send.html : longueur admise 1000000 (réglages [inputs.text_lengths]) ; transactional_email_email_send.text : longueur admise 200000 (réglages [inputs.text_lengths]) ; vpc_connector_update.tags[] : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; vpc_gw_gateway_update.tags[] : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; vpc_gw_ip_update.tags[] : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; vpc_ingress_rule_update.tags[] : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; vpc_private_network_update.tags[] : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; vpc_route_update.tags[] : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; vpc_update.tags[] : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values)
- [x] `license` : licence de la spécification : aucune licence déclarée par les descriptions (conditions d'utilisation de Scaleway seulement) : non recopiées dans le dépôt, lues pour les noms, chemins et schémas
- [x] `output` : vpc_acl_rule_list : réponse entière (default_policy à côté de rules)
- [x] `pagination` : 72 listes sans maximum connu de taille de page, terminées sur une page vide : billing_consumption_list, billing_discount_list, billing_invoice_discount_line_list, billing_invoice_line_list, billing_invoice_list, billing_tax_list, block_snapshot_list, block_volume_list, block_volume_type_list, dns_zone_list, dns_zone_record_list, dns_zone_version_list, dns_zone_version_record_list, iam_application_list, iam_group_list, iam_log_list, iam_permission_set_list, iam_policy_list, iam_quota_list, iam_rule_list, iam_ssh_key_list, iam_user_list, ipam_ip_list, k8s_cluster_acl_list, k8s_cluster_list, k8s_cluster_node_list, k8s_cluster_pool_list, k8s_cluster_type_list, lb_backend_list, lb_backend_stat_list, lb_certificate_list, lb_failover_group_list, lb_frontend_acl_list, lb_frontend_list, lb_ip_list, lb_list, lb_private_network_list, lb_route_list, lb_subscriber_list, lb_type_list, marketplace_category_list, marketplace_image_list, marketplace_local_image_list, marketplace_version_list, rdb_database_engine_list, rdb_instance_acl_list, rdb_instance_database_list, rdb_instance_list, rdb_instance_privilege_list, rdb_instance_user_list, rdb_node_type_list, rdb_snapshot_list, registry_image_list, registry_image_tag_list, registry_namespace_list, transactional_email_blocklist_list, transactional_email_domain_list, transactional_email_email_list, transactional_email_offer_subscription_list, transactional_email_pool_list, transactional_email_webhook_event_list, transactional_email_webhook_list, vpc_connector_list, vpc_connector_subnet_overlap_list, vpc_gw_gateway_list, vpc_gw_gateway_network_list, vpc_gw_ip_list, vpc_gw_pat_rule_list, vpc_ingress_rule_list, vpc_list, vpc_private_network_list, vpc_subnet_list ; dns_zone_nameserver_list : liste sans pagination reconnue (none) ; dns_zone_version_diff_get : liste sans pagination reconnue (none) ; iam_grace_period_list : liste sans pagination reconnue (none) ; k8s_cluster_available_type_list : liste sans pagination reconnue (none) ; k8s_cluster_available_version_list : liste sans pagination reconnue (none) ; k8s_version_list : liste sans pagination reconnue (none) ; rdb_instance_logs_detail_list : liste sans pagination reconnue (none) ; transactional_email_offer_list : liste sans pagination reconnue (none) ; vpc_gw_gateway_type_list : liste sans pagination reconnue (none)
- [x] `polling` : déclencheurs polling proposés (opération de liste à réponse propre { items, cursor }, CONNECTORS.md §15) : dns_zone_list (created_after, updated_after); iam_log_list (created_after); transactional_email_email_list (since)
- [x] `rate_limit` : débit non déclaré (documentation du service) et limites des réponses (4 Mio)
- [x] `secrets` : champs au nom secret acceptés avec leur raison ([secrets.exceptions]) : max_api_key_expiration_duration ; entrées au nom secret acceptées avec leur raison ([secrets.inputs]) : max_api_key_expiration_duration
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : block_snapshot_create, block_snapshot_delete, block_snapshot_export_to_object_storage, block_snapshot_import_from_object_storage, block_volume_create, block_volume_delete, block_volume_update, dns_zone_delete, dns_zone_nameserver_update, dns_zone_record_clear, dns_zone_record_update, dns_zone_version_restore, iam_application_delete, iam_group_delete, iam_group_members_set, iam_organization_login_methods_set, iam_organization_security_settings_update, iam_policy_delete, iam_policy_update, iam_rule_set, iam_ssh_key_delete, iam_user_delete, iam_user_lock, ipam_ip_book, ipam_ip_release, k8s_acl_delete, k8s_cluster_acl_set, k8s_cluster_create, k8s_cluster_delete, k8s_cluster_type_set, k8s_cluster_upgrade, k8s_node_delete, k8s_node_reboot, k8s_node_replace, k8s_pool_create, k8s_pool_delete, k8s_pool_update, k8s_pool_upgrade, lb_acl_delete, lb_backend_delete, lb_backend_server_remove, lb_backend_server_set, lb_certificate_delete, lb_create, lb_delete, lb_frontend_acl_set, lb_frontend_delete, lb_ip_create, lb_ip_delete, lb_migrate, lb_route_delete, lb_subscriber_delete, lb_subscriber_unsubscribe, rdb_endpoint_delete, rdb_endpoint_migrate, rdb_instance_acl_delete, rdb_instance_acl_set, rdb_instance_clone, rdb_instance_database_delete, rdb_instance_delete, rdb_instance_privilege_set, rdb_instance_restart, rdb_instance_setting_delete, rdb_instance_setting_set, rdb_instance_snapshot_create, rdb_instance_update, rdb_instance_upgrade, rdb_instance_user_delete, rdb_read_replica_create, rdb_read_replica_delete, rdb_read_replica_promote, rdb_read_replica_reset, rdb_snapshot_delete, rdb_snapshot_instance_create, registry_image_delete, registry_namespace_delete, registry_tag_delete, transactional_email_blocklist_delete, transactional_email_domain_revoke, transactional_email_email_send, transactional_email_offer_subscription_update, transactional_email_webhook_delete, vpc_acl_rule_set, vpc_connector_delete, vpc_delete, vpc_gw_gateway_bastion_allowed_ip_delete, vpc_gw_gateway_bastion_allowed_ip_set, vpc_gw_gateway_create, vpc_gw_gateway_delete, vpc_gw_gateway_network_delete, vpc_gw_gateway_upgrade, vpc_gw_ip_create, vpc_gw_ip_delete, vpc_gw_pat_rule_delete, vpc_gw_pat_rule_set, vpc_ingress_rule_delete, vpc_object_storage_private_access_private_network_remove, vpc_object_storage_private_access_private_network_set, vpc_private_network_delete, vpc_route_delete
