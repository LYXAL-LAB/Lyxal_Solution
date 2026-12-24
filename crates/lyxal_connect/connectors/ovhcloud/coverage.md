# Couverture du connecteur `ovhcloud`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : 3 descriptions OpenAPI, version `1.0` (OpenAPI en 3 fichiers)
* Empreinte de la spécification : `sha256:440c02e005b9cac0e6fd452eb77de8a953c8d37f0f25e8530bf7075d1c5440cc`
* Source : https://eu.api.ovh.com/v1/ (descriptions OpenAPI 3.0 des API domain, vps et me, téléchargées le 2026-12-23, non recopiées)
* Licence de la spécification : aucune licence déclarée par les descriptions : non recopiées dans le dépôt, lues pour les noms, chemins et schémas
* Version du connecteur : `0.1.0`
* Opérations : 164 générées, 427 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `account` | `me_get` | `GET /me` | read | — | http_status |
| `dns` | `zone_capabilities_get` | `GET /domain/zone/{zoneName}/capabilities` | read | — | http_status |
| `dns` | `zone_contact_change` | `POST /domain/zone/{zoneName}/changeContact` | write | — | http_status |
| `dns` | `zone_dnssec_disable` | `DELETE /domain/zone/{zoneName}/dnssec` | write | — | http_status |
| `dns` | `zone_dnssec_enable` | `POST /domain/zone/{zoneName}/dnssec` | write | — | http_status |
| `dns` | `zone_dnssec_get` | `GET /domain/zone/{zoneName}/dnssec` | read | — | http_status |
| `dns` | `zone_dynhost_login_delete` | `DELETE /domain/zone/{zoneName}/dynHost/login/{login}` | write | — | http_status |
| `dns` | `zone_dynhost_login_get` | `GET /domain/zone/{zoneName}/dynHost/login/{login}` | read | — | http_status |
| `dns` | `zone_dynhost_login_list` | `GET /domain/zone/{zoneName}/dynHost/login` | read | — | http_status |
| `dns` | `zone_dynhost_login_update` | `PUT /domain/zone/{zoneName}/dynHost/login/{login}` | write | — | http_status |
| `dns` | `zone_dynhost_record_create` | `POST /domain/zone/{zoneName}/dynHost/record` | write | — | http_status |
| `dns` | `zone_dynhost_record_delete` | `DELETE /domain/zone/{zoneName}/dynHost/record/{id}` | write | — | http_status |
| `dns` | `zone_dynhost_record_get` | `GET /domain/zone/{zoneName}/dynHost/record/{id}` | read | — | http_status |
| `dns` | `zone_dynhost_record_list` | `GET /domain/zone/{zoneName}/dynHost/record` | read | — | http_status |
| `dns` | `zone_dynhost_record_update` | `PUT /domain/zone/{zoneName}/dynHost/record/{id}` | write | — | http_status |
| `dns` | `zone_export` | `GET /domain/zone/{zoneName}/export` | read | — | http_status |
| `dns` | `zone_get` | `GET /domain/zone/{zoneName}` | read | — | http_status |
| `dns` | `zone_history_get` | `GET /domain/zone/{zoneName}/history/{creationDate}` | read | — | http_status |
| `dns` | `zone_history_list` | `GET /domain/zone/{zoneName}/history` | read | — | http_status |
| `dns` | `zone_history_restore` | `POST /domain/zone/{zoneName}/history/{creationDate}/restore` | write | — | http_status |
| `dns` | `zone_import` | `POST /domain/zone/{zoneName}/import` | write | — | http_status |
| `dns` | `zone_list` | `GET /domain/zone` | read | — | http_status |
| `dns` | `zone_option_get` | `GET /domain/zone/{zoneName}/option/{name}` | read | — | http_status |
| `dns` | `zone_option_list` | `GET /domain/zone/{zoneName}/option` | read | — | http_status |
| `dns` | `zone_option_service_info_get` | `GET /domain/zone/{zoneName}/option/{name}/serviceInfos` | read | — | http_status |
| `dns` | `zone_option_service_info_update` | `PUT /domain/zone/{zoneName}/option/{name}/serviceInfos` | write | — | http_status |
| `dns` | `zone_record_create` | `POST /domain/zone/{zoneName}/record` | write | — | http_status |
| `dns` | `zone_record_delete` | `DELETE /domain/zone/{zoneName}/record/{id}` | write | — | http_status |
| `dns` | `zone_record_get` | `GET /domain/zone/{zoneName}/record/{id}` | read | — | http_status |
| `dns` | `zone_record_list` | `GET /domain/zone/{zoneName}/record` | read | — | http_status |
| `dns` | `zone_record_update` | `PUT /domain/zone/{zoneName}/record/{id}` | write | — | http_status |
| `dns` | `zone_redirection_create` | `POST /domain/zone/{zoneName}/redirection` | write | — | http_status |
| `dns` | `zone_redirection_delete` | `DELETE /domain/zone/{zoneName}/redirection/{id}` | write | — | http_status |
| `dns` | `zone_redirection_get` | `GET /domain/zone/{zoneName}/redirection/{id}` | read | — | http_status |
| `dns` | `zone_redirection_list` | `GET /domain/zone/{zoneName}/redirection` | read | — | http_status |
| `dns` | `zone_redirection_update` | `PUT /domain/zone/{zoneName}/redirection/{id}` | write | — | http_status |
| `dns` | `zone_refresh` | `POST /domain/zone/{zoneName}/refresh` | write | — | http_status |
| `dns` | `zone_reset` | `POST /domain/zone/{zoneName}/reset` | write | — | http_status |
| `dns` | `zone_service_info_get` | `GET /domain/zone/{zoneName}/serviceInfos` | read | — | http_status |
| `dns` | `zone_service_info_update` | `PUT /domain/zone/{zoneName}/serviceInfos` | write | — | http_status |
| `dns` | `zone_soa_get` | `GET /domain/zone/{zoneName}/soa` | read | — | http_status |
| `dns` | `zone_soa_update` | `PUT /domain/zone/{zoneName}/soa` | write | — | http_status |
| `dns` | `zone_status_get` | `GET /domain/zone/{zoneName}/status` | read | — | http_status |
| `dns` | `zone_task_accelerate` | `POST /domain/zone/{zoneName}/task/{id}/accelerate` | write | — | http_status |
| `dns` | `zone_task_cancel` | `POST /domain/zone/{zoneName}/task/{id}/cancel` | write | — | http_status |
| `dns` | `zone_task_get` | `GET /domain/zone/{zoneName}/task/{id}` | read | — | http_status |
| `dns` | `zone_task_list` | `GET /domain/zone/{zoneName}/task` | read | — | http_status |
| `dns` | `zone_task_relaunch` | `POST /domain/zone/{zoneName}/task/{id}/relaunch` | write | — | http_status |
| `dns` | `zone_terminate` | `POST /domain/zone/{zoneName}/terminate` | write | — | http_status |
| `domains` | `domain_claim_notice_get` | `GET /domain/data/claimNotice` | read | — | http_status |
| `domains` | `domain_configuration_rule_get` | `GET /domain/configurationRule` | read | — | http_status |
| `domains` | `domain_contact_change` | `POST /domain/{serviceName}/changeContact` | write | — | http_status |
| `domains` | `domain_contact_create` | `POST /domain/contact` | write | — | http_status |
| `domains` | `domain_contact_get` | `GET /domain/contact/{contactId}` | read | — | http_status |
| `domains` | `domain_contact_list` | `GET /domain/contact` | read | — | http_status |
| `domains` | `domain_contact_update` | `PUT /domain/contact/{contactId}` | write | — | http_status |
| `domains` | `domain_ds_record_get` | `GET /domain/{serviceName}/dsRecord/{id}` | read | — | http_status |
| `domains` | `domain_ds_record_list` | `GET /domain/{serviceName}/dsRecord` | read | — | http_status |
| `domains` | `domain_ds_record_set` | `POST /domain/{serviceName}/dsRecord` | write | — | http_status |
| `domains` | `domain_extension_get` | `GET /domain/extensions/{name}` | read | — | http_status |
| `domains` | `domain_extension_list` | `GET /domain/extensions` | read | — | http_status |
| `domains` | `domain_extension_list_by_category` | `GET /domain/extensions/byCategory` | read | — | http_status |
| `domains` | `domain_extension_list_highlighted` | `GET /domain/extensions/highlighted` | read | — | http_status |
| `domains` | `domain_extension_pricing_list` | `GET /domain/extensions/pricingAttributes` | read | — | http_status |
| `domains` | `domain_extension_registry_configuration_get` | `GET /domain/extensions/{name}/registryConfigurations` | read | — | http_status |
| `domains` | `domain_get` | `GET /domain/{serviceName}` | read | — | http_status |
| `domains` | `domain_glue_record_create` | `POST /domain/{serviceName}/glueRecord` | write | — | http_status |
| `domains` | `domain_glue_record_delete` | `DELETE /domain/{serviceName}/glueRecord/{host}` | write | — | http_status |
| `domains` | `domain_glue_record_get` | `GET /domain/{serviceName}/glueRecord/{host}` | read | — | http_status |
| `domains` | `domain_glue_record_list` | `GET /domain/{serviceName}/glueRecord` | read | — | http_status |
| `domains` | `domain_glue_record_update` | `POST /domain/{serviceName}/glueRecord/{host}/update` | write | — | http_status |
| `domains` | `domain_list` | `GET /domain` | read | — | http_status |
| `domains` | `domain_name_server_add` | `POST /domain/{serviceName}/nameServer` | write | — | http_status |
| `domains` | `domain_name_server_delete` | `DELETE /domain/{serviceName}/nameServer/{id}` | write | — | http_status |
| `domains` | `domain_name_server_get` | `GET /domain/{serviceName}/nameServer/{id}` | read | — | http_status |
| `domains` | `domain_name_server_list` | `GET /domain/{serviceName}/nameServer` | read | — | http_status |
| `domains` | `domain_name_server_set` | `POST /domain/{serviceName}/nameServers/update` | write | — | http_status |
| `domains` | `domain_name_server_status_get` | `GET /domain/{serviceName}/nameServer/{id}/status` | read | — | http_status |
| `domains` | `domain_obfuscated_emails_get` | `GET /domain/{serviceName}/configurations/obfuscatedEmails` | read | — | http_status |
| `domains` | `domain_obfuscated_emails_refresh` | `POST /domain/{serviceName}/configurations/obfuscatedEmails/refresh` | write | — | http_status |
| `domains` | `domain_obfuscated_emails_rule_get` | `GET /domain/{serviceName}/rules/emailsObfuscation` | read | — | http_status |
| `domains` | `domain_obfuscated_emails_update` | `PUT /domain/{serviceName}/configurations/obfuscatedEmails` | write | — | http_status |
| `domains` | `domain_optin_get` | `GET /domain/{serviceName}/configurations/optin` | read | — | http_status |
| `domains` | `domain_optin_rule_get` | `GET /domain/{serviceName}/rules/optin` | read | — | http_status |
| `domains` | `domain_optin_update` | `PUT /domain/{serviceName}/configurations/optin` | write | — | http_status |
| `domains` | `domain_option_delete` | `DELETE /domain/{serviceName}/option/{option}` | write | — | http_status |
| `domains` | `domain_option_detail_list` | `GET /domain/{serviceName}/options` | read | — | http_status |
| `domains` | `domain_option_get` | `GET /domain/{serviceName}/option/{option}` | read | — | http_status |
| `domains` | `domain_option_list` | `GET /domain/{serviceName}/option` | read | — | http_status |
| `domains` | `domain_service_info_get` | `GET /domain/{serviceName}/serviceInfos` | read | — | http_status |
| `domains` | `domain_service_info_update` | `PUT /domain/{serviceName}/serviceInfos` | write | — | http_status |
| `domains` | `domain_smd_delete` | `DELETE /domain/data/smd/{smdId}` | write | — | http_status |
| `domains` | `domain_smd_list` | `GET /domain/data/smd` | read | — | http_status |
| `domains` | `domain_task_accelerate` | `POST /domain/{serviceName}/task/{id}/accelerate` | write | — | http_status |
| `domains` | `domain_task_cancel` | `POST /domain/{serviceName}/task/{id}/cancel` | write | — | http_status |
| `domains` | `domain_task_get` | `GET /domain/{serviceName}/task/{id}` | read | — | http_status |
| `domains` | `domain_task_list` | `GET /domain/{serviceName}/task` | read | — | http_status |
| `domains` | `domain_task_relaunch` | `POST /domain/{serviceName}/task/{id}/relaunch` | write | — | http_status |
| `domains` | `domain_uk_outgoing_transfer` | `POST /domain/{serviceName}/ukOutgoingTransfer` | write | — | http_status |
| `domains` | `domain_uk_registrar_list` | `GET /domain/{serviceName}/ukRegistrars` | read | — | http_status |
| `domains` | `domain_update` | `PUT /domain/{serviceName}` | write | — | http_status |
| `vps` | `vps_automated_backup_attached_list` | `GET /vps/{serviceName}/automatedBackup/attachedBackup` | read | — | http_status |
| `vps` | `vps_automated_backup_detach` | `POST /vps/{serviceName}/automatedBackup/detachBackup` | write | — | http_status |
| `vps` | `vps_automated_backup_get` | `GET /vps/{serviceName}/automatedBackup` | read | — | http_status |
| `vps` | `vps_automated_backup_reschedule` | `POST /vps/{serviceName}/automatedBackup/reschedule` | write | — | http_status |
| `vps` | `vps_automated_backup_restore` | `POST /vps/{serviceName}/automatedBackup/restore` | write | — | http_status |
| `vps` | `vps_automated_backup_restore_point_list` | `GET /vps/{serviceName}/automatedBackup/restorePoints` | read | — | http_status |
| `vps` | `vps_available_upgrade_list` | `GET /vps/{serviceName}/availableUpgrade` | read | — | http_status |
| `vps` | `vps_backup_ftp_access_create` | `POST /vps/{serviceName}/backupftp/access` | write | — | http_status |
| `vps` | `vps_backup_ftp_access_delete` | `DELETE /vps/{serviceName}/backupftp/access/{ipBlock}` | write | — | http_status |
| `vps` | `vps_backup_ftp_access_get` | `GET /vps/{serviceName}/backupftp/access/{ipBlock}` | read | — | http_status |
| `vps` | `vps_backup_ftp_access_list` | `GET /vps/{serviceName}/backupftp/access` | read | — | http_status |
| `vps` | `vps_backup_ftp_access_update` | `PUT /vps/{serviceName}/backupftp/access/{ipBlock}` | write | — | http_status |
| `vps` | `vps_backup_ftp_authorizable_block_list` | `GET /vps/{serviceName}/backupftp/authorizableBlocks` | read | — | http_status |
| `vps` | `vps_backup_ftp_get` | `GET /vps/{serviceName}/backupftp` | read | — | http_status |
| `vps` | `vps_contact_change` | `POST /vps/{serviceName}/changeContact` | write | — | http_status |
| `vps` | `vps_datacenter_get` | `GET /vps/{serviceName}/datacenter` | read | — | http_status |
| `vps` | `vps_datacenter_list` | `GET /vps/datacenter` | read | — | http_status |
| `vps` | `vps_disk_get` | `GET /vps/{serviceName}/disks/{id}` | read | — | http_status |
| `vps` | `vps_disk_list` | `GET /vps/{serviceName}/disks` | read | — | http_status |
| `vps` | `vps_disk_monitoring_get` | `GET /vps/{serviceName}/disks/{id}/monitoring` | read | — | http_status |
| `vps` | `vps_disk_update` | `PUT /vps/{serviceName}/disks/{id}` | write | — | http_status |
| `vps` | `vps_disk_use_get` | `GET /vps/{serviceName}/disks/{id}/use` | read | — | http_status |
| `vps` | `vps_get` | `GET /vps/{serviceName}` | read | — | http_status |
| `vps` | `vps_image_available_get` | `GET /vps/{serviceName}/images/available/{id}` | read | — | http_status |
| `vps` | `vps_image_available_list` | `GET /vps/{serviceName}/images/available` | read | — | http_status |
| `vps` | `vps_image_current_get` | `GET /vps/{serviceName}/images/current` | read | — | http_status |
| `vps` | `vps_ip_country_list` | `GET /vps/{serviceName}/ipCountryAvailable` | read | — | http_status |
| `vps` | `vps_ip_get` | `GET /vps/{serviceName}/ips/{ipAddress}` | read | — | http_status |
| `vps` | `vps_ip_list` | `GET /vps/{serviceName}/ips` | read | — | http_status |
| `vps` | `vps_ip_release` | `DELETE /vps/{serviceName}/ips/{ipAddress}` | write | — | http_status |
| `vps` | `vps_ip_update` | `PUT /vps/{serviceName}/ips/{ipAddress}` | write | — | http_status |
| `vps` | `vps_list` | `GET /vps` | read | — | http_status |
| `vps` | `vps_migration_cancel` | `DELETE /vps/{serviceName}/migration2020` | write | — | http_status |
| `vps` | `vps_migration_get` | `GET /vps/{serviceName}/migration2020` | read | — | http_status |
| `vps` | `vps_migration_request` | `POST /vps/{serviceName}/migration2020` | write | — | http_status |
| `vps` | `vps_migration_update` | `PUT /vps/{serviceName}/migration2020` | write | — | http_status |
| `vps` | `vps_option_get` | `GET /vps/{serviceName}/option/{option}` | read | — | http_status |
| `vps` | `vps_option_list` | `GET /vps/{serviceName}/option` | read | — | http_status |
| `vps` | `vps_order_datacenter_list` | `GET /vps/order/rule/datacenter` | read | — | http_status |
| `vps` | `vps_order_datacenter_list_all` | `GET /vps/order/rule/datacenter/aggregated` | read | — | http_status |
| `vps` | `vps_order_os_choice_list` | `GET /vps/order/rule/osChoices` | read | — | http_status |
| `vps` | `vps_reboot` | `POST /vps/{serviceName}/reboot` | write | — | http_status |
| `vps` | `vps_rebuild` | `POST /vps/{serviceName}/rebuild` | write | — | http_status |
| `vps` | `vps_secondary_dns_domain_add` | `POST /vps/{serviceName}/secondaryDnsDomains` | write | — | http_status |
| `vps` | `vps_secondary_dns_domain_get` | `GET /vps/{serviceName}/secondaryDnsDomains/{domain}` | read | — | http_status |
| `vps` | `vps_secondary_dns_domain_list` | `GET /vps/{serviceName}/secondaryDnsDomains` | read | — | http_status |
| `vps` | `vps_secondary_dns_domain_remove` | `DELETE /vps/{serviceName}/secondaryDnsDomains/{domain}` | write | — | http_status |
| `vps` | `vps_secondary_dns_domain_server_get` | `GET /vps/{serviceName}/secondaryDnsDomains/{domain}/dnsServer` | read | — | http_status |
| `vps` | `vps_secondary_dns_name_server_get` | `GET /vps/{serviceName}/secondaryDnsNameServerAvailable` | read | — | http_status |
| `vps` | `vps_service_info_get` | `GET /vps/{serviceName}/serviceInfos` | read | — | http_status |
| `vps` | `vps_service_info_update` | `PUT /vps/{serviceName}/serviceInfos` | write | — | http_status |
| `vps` | `vps_snapshot_abort` | `POST /vps/{serviceName}/abortSnapshot` | write | — | http_status |
| `vps` | `vps_snapshot_create` | `POST /vps/{serviceName}/createSnapshot` | write | — | http_status |
| `vps` | `vps_snapshot_delete` | `DELETE /vps/{serviceName}/snapshot` | write | — | http_status |
| `vps` | `vps_snapshot_get` | `GET /vps/{serviceName}/snapshot` | read | — | http_status |
| `vps` | `vps_snapshot_revert` | `POST /vps/{serviceName}/snapshot/revert` | write | — | http_status |
| `vps` | `vps_snapshot_update` | `PUT /vps/{serviceName}/snapshot` | write | — | http_status |
| `vps` | `vps_start` | `POST /vps/{serviceName}/start` | write | — | http_status |
| `vps` | `vps_stop` | `POST /vps/{serviceName}/stop` | write | — | http_status |
| `vps` | `vps_task_get` | `GET /vps/{serviceName}/tasks/{id}` | read | — | http_status |
| `vps` | `vps_task_list` | `GET /vps/{serviceName}/tasks` | read | — | http_status |
| `vps` | `vps_terminate` | `POST /vps/{serviceName}/terminate` | write | — | http_status |
| `vps` | `vps_update` | `PUT /vps/{serviceName}` | write | — | http_status |

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `DELETE /vps/{serviceName}/option/{option}` | dépréciée par la spécification | automatique |
| `DELETE /vps/{serviceName}/veeam/restoredBackup` | dépréciée par la spécification | automatique |
| `GET /domain/data/extension` | dépréciée par la spécification | automatique |
| `GET /domain/data/smd/{smdId}` | rend le fichier SMD (jeton signé d'une marque déposée) | réglages |
| `GET /domain/{serviceName}/authInfo` | rend le code d'autorisation de transfert du nom de domaine | réglages |
| `GET /vps/{serviceName}/distribution` | dépréciée par la spécification | automatique |
| `GET /vps/{serviceName}/distribution/software` | dépréciée par la spécification | automatique |
| `GET /vps/{serviceName}/distribution/software/{softwareId}` | dépréciée par la spécification | automatique |
| `GET /vps/{serviceName}/migration2018` | dépréciée par la spécification | automatique |
| `GET /vps/{serviceName}/models` | dépréciée par la spécification | automatique |
| `GET /vps/{serviceName}/snapshot/download` | rend l'adresse de téléchargement signée de l'instantané | réglages |
| `GET /vps/{serviceName}/status` | dépréciée par la spécification | automatique |
| `GET /vps/{serviceName}/templates` | dépréciée par la spécification | automatique |
| `GET /vps/{serviceName}/templates/{id}` | dépréciée par la spécification | automatique |
| `GET /vps/{serviceName}/templates/{id}/software` | dépréciée par la spécification | automatique |
| `GET /vps/{serviceName}/templates/{id}/software/{softwareId}` | dépréciée par la spécification | automatique |
| `GET /vps/{serviceName}/veeam` | dépréciée par la spécification | automatique |
| `GET /vps/{serviceName}/veeam/restorePoints` | dépréciée par la spécification | automatique |
| `GET /vps/{serviceName}/veeam/restorePoints/{id}` | dépréciée par la spécification | automatique |
| `GET /vps/{serviceName}/veeam/restoredBackup` | dépréciée par la spécification | automatique |
| `POST /domain/configurationRule/check` | reçoit le code d'autorisation de transfert du nom de domaine (authInfo) | réglages |
| `POST /domain/data/smd` | reçoit le fichier SMD (jeton signé d'une marque déposée) | réglages |
| `POST /domain/order/create` | achat d'un nom de domaine (commande facturée) | réglages |
| `POST /domain/zone/{zoneName}/confirmTermination` | reçoit le jeton de résiliation envoyé au titulaire | réglages |
| `POST /domain/zone/{zoneName}/dynHost/login` | reçoit le mot de passe de l'identifiant DynHost | réglages |
| `POST /domain/zone/{zoneName}/dynHost/login/{login}/changePassword` | reçoit le mot de passe de l'identifiant DynHost | réglages |
| `POST /vps/{serviceName}/backupftp/password` | change le mot de passe du FTP de sauvegarde, envoyé au titulaire : hors d'un connecteur | réglages |
| `POST /vps/{serviceName}/confirmTermination` | reçoit le jeton de résiliation envoyé au titulaire | réglages |
| `POST /vps/{serviceName}/getConsoleUrl` | rend l'adresse d'accès à la console du serveur (accès direct) | réglages |
| `POST /vps/{serviceName}/migration2018` | dépréciée par la spécification | automatique |
| `POST /vps/{serviceName}/openConsoleAccess` | dépréciée par la spécification | automatique |
| `POST /vps/{serviceName}/reinstall` | dépréciée par la spécification | automatique |
| `POST /vps/{serviceName}/setPassword` | dépréciée par la spécification | automatique |
| `POST /vps/{serviceName}/veeam/restorePoints/{id}/restore` | dépréciée par la spécification | automatique |
| `PUT /domain/data/smd/{smdId}` | reçoit le fichier SMD (jeton signé d'une marque déposée) | réglages |

Hors du périmètre retenu (`[scope]` des réglages), par raison :

| Raison | Opérations |
| :--- | ---: |
| API me (compte, facturation, identités, clés d'API, clés SSH) : hors du périmètre retenu au lot C7 quater, GET /me seul gardé pour l'essai de la connexion (ROADMAP) | 392 |

## Écarts depuis la génération précédente

Première génération (version `0.1.0`, spécification `1.0`).

## Points à relire

- [x] `auth` : moyens oauth2_client_credentials : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai me_get ; « qui suis-je » absent
- [x] `core` : règle manquante du Core (signalée au CTO, non ajoutée) : uuid en texte (la règle uuid du Core n'accepte qu'un UUID natif) : remplacé par regex
- [x] `excluded` : exclusions automatiques à confirmer (ou opérations à écrire à la main) : DELETE /vps/{serviceName}/option/{option}, DELETE /vps/{serviceName}/veeam/restoredBackup, GET /domain/data/extension, GET /vps/{serviceName}/distribution, GET /vps/{serviceName}/distribution/software, GET /vps/{serviceName}/distribution/software/{softwareId}, GET /vps/{serviceName}/migration2018, GET /vps/{serviceName}/models, GET /vps/{serviceName}/status, GET /vps/{serviceName}/templates, GET /vps/{serviceName}/templates/{id}, GET /vps/{serviceName}/templates/{id}/software, GET /vps/{serviceName}/templates/{id}/software/{softwareId}, GET /vps/{serviceName}/veeam, GET /vps/{serviceName}/veeam/restorePoints, GET /vps/{serviceName}/veeam/restorePoints/{id}, GET /vps/{serviceName}/veeam/restoredBackup, POST /vps/{serviceName}/migration2018, POST /vps/{serviceName}/openConsoleAccess, POST /vps/{serviceName}/reinstall, POST /vps/{serviceName}/setPassword, POST /vps/{serviceName}/veeam/restorePoints/{id}/restore
- [x] `i18n` : clés lyxal_i18n connect.ovhcloud.name, connect.ovhcloud.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : domain_list : paramètre objet iamTags (deepObject) non repris ; vps_list : paramètre objet iamTags (deepObject) non repris ; zone_list : paramètre objet iamTags (deepObject) non repris
- [x] `license` : licence de la spécification : aucune licence déclarée par les descriptions : non recopiées dans le dépôt, lues pour les noms, chemins et schémas
- [x] `output` : domain_claim_notice_get : réponse entière (endingDate, id, label, startingDate, type à côté de claims) ; domain_extension_registry_configuration_get : réponse entière (dns, domain, lifecycle à côté de orderMessages) ; domain_service_info_get : réponse entière (canDeleteAtExpiration, contactAdmin, contactBilling, contactTech, creation, domain… à côté de possibleRenewPeriod) ; vps_disk_monitoring_get : réponse entière (unit à côté de values) ; vps_migration_get : réponse entière (currentPlan, date, position, status, targetPlan à côté de availablePlans) ; vps_service_info_get : réponse entière (canDeleteAtExpiration, contactAdmin, contactBilling, contactTech, creation, domain… à côté de possibleRenewPeriod) ; zone_option_service_info_get : réponse entière (canDeleteAtExpiration, contactAdmin, contactBilling, contactTech, creation, domain… à côté de possibleRenewPeriod) ; zone_service_info_get : réponse entière (canDeleteAtExpiration, contactAdmin, contactBilling, contactTech, creation, domain… à côté de possibleRenewPeriod)
- [x] `pagination` : vps_order_datacenter_list : liste sans pagination reconnue (none) ; vps_order_datacenter_list_all : liste sans pagination reconnue (none) ; vps_order_os_choice_list : liste sans pagination reconnue (none)
- [x] `rate_limit` : débit non déclaré (documentation du service) et limites des réponses (4 Mio)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : domain_contact_change, domain_ds_record_set, domain_glue_record_delete, domain_glue_record_update, domain_name_server_add, domain_name_server_delete, domain_name_server_set, domain_optin_update, domain_option_delete, domain_service_info_update, domain_smd_delete, domain_task_cancel, domain_uk_outgoing_transfer, domain_update, vps_automated_backup_detach, vps_automated_backup_restore, vps_backup_ftp_access_create, vps_backup_ftp_access_delete, vps_backup_ftp_access_update, vps_contact_change, vps_ip_release, vps_ip_update, vps_migration_cancel, vps_migration_request, vps_migration_update, vps_reboot, vps_rebuild, vps_secondary_dns_domain_remove, vps_service_info_update, vps_snapshot_abort, vps_snapshot_delete, vps_snapshot_revert, vps_stop, vps_terminate, zone_contact_change, zone_dnssec_disable, zone_dynhost_login_delete, zone_dynhost_record_delete, zone_dynhost_record_update, zone_history_restore, zone_import, zone_option_service_info_update, zone_record_delete, zone_record_update, zone_redirection_delete, zone_redirection_update, zone_refresh, zone_reset, zone_service_info_update, zone_soa_update, zone_task_cancel, zone_terminate
