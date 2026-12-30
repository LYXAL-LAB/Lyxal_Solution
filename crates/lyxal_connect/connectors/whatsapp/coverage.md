# Couverture du connecteur `whatsapp`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : Meta Graph API - Application Connected Client Businesses, version `v23.0` (OpenAPI 3.1.0)
* Empreinte de la spécification : `sha256:7589ffccfd7e53fa833e8c93fdc9693b926d55bb96565979f5c5379c25195374`
* Source : https://github.com/facebook/openapi (business-messaging-api_v23.0.yaml, lue le 2026-12-06, convertie en JSON, exemples de jetons remplacés, motif E.164 corrigé)
* Licence de la spécification : MIT (Copyright (c) Meta Platforms, Inc. and affiliates, licence du dépôt facebook/openapi recopiée dans specs/whatsapp/LICENSE ; info.license de la description nomme les « Meta Platform Terms », conditions d'usage de l'API) ; exemples de jetons EAA… (une occurrence) et eyJ… (13 occurrences) remplacés par « jeton-exemple » ; motif E.164 échappé deux fois (8 occurrences) corrigé
* Version du connecteur : `0.1.0`
* Opérations : 76 générées, 37 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `block_users` | `blocked_user_add` | `POST /{Version}/{Phone-Number-ID}/block_users` | write | — | meta |
| `block_users` | `blocked_user_list` | `GET /{Version}/{Phone-Number-ID}/block_users` | read | cursor_param | meta |
| `block_users` | `blocked_user_remove` | `DELETE /{Version}/{Phone-Number-ID}/block_users` | write | — | meta |
| `business_accounts` | `account_number_get` | `GET /{Version}/{WhatsApp-Account-Number-ID}` | read | — | meta |
| `business_accounts` | `business_account_activity_list` | `GET /{Version}/{WABA-ID}/activities` | read | cursor_param | meta |
| `business_accounts` | `business_account_assigned_user_list` | `GET /{Version}/{WhatsApp-Business-Account-ID}/assigned_users` | read | cursor_param | meta |
| `business_accounts` | `business_account_assigned_user_remove` | `DELETE /{Version}/{WhatsApp-Business-Account-ID}/assigned_users` | write | — | meta |
| `business_accounts` | `business_account_get` | `GET /{Version}/{WABA-ID}` | read | — | meta |
| `business_accounts` | `business_account_schedule_create` | `POST /{Version}/{WABA-ID}/schedules` | write | — | meta |
| `business_accounts` | `business_account_schedule_list` | `GET /{Version}/{WABA-ID}/schedules` | read | cursor_param | meta |
| `business_accounts` | `business_account_subscribed_app_add` | `POST /{Version}/{WABA-ID}/subscribed_apps` | write | — | meta |
| `business_accounts` | `business_account_subscribed_app_list` | `GET /{Version}/{WABA-ID}/subscribed_apps` | read | cursor_param | meta |
| `business_accounts` | `business_account_subscribed_app_remove` | `DELETE /{Version}/{WABA-ID}/subscribed_apps` | write | — | meta |
| `business_accounts` | `business_account_update` | `POST /{Version}/{WABA-ID}` | write | — | meta |
| `business_accounts` | `business_bot_get` | `GET /{Version}/{WABA-Bot-ID}` | read | — | meta |
| `business_accounts` | `user_assigned_business_account_list` | `GET /{Version}/{User-ID}/assigned_whatsapp_business_accounts` | read | cursor_param | meta |
| `business_portfolio` | `business_portfolio_business_account_list` | `GET /{Version}/{Business-ID}/owned_whatsapp_business_accounts` | read | cursor_param | meta |
| `business_portfolio` | `business_portfolio_credit_line_list` | `GET /{Version}/{Business-ID}/extendedcredits` | read | cursor_param | meta |
| `business_portfolio` | `business_portfolio_get` | `GET /{Version}/{Business-ID}` | read | — | meta |
| `business_portfolio` | `business_portfolio_phone_number_add` | `POST /{Version}/{Business-ID}/add_phone_numbers` | write | — | meta |
| `business_profiles` | `business_profile_get` | `GET /{Version}/{Phone-Number-ID}/whatsapp_business_profile` | read | — | meta |
| `business_profiles` | `business_profile_get_by_id` | `GET /{Version}/{WhatsApp-Business-Profile-ID}` | read | — | meta |
| `business_profiles` | `business_profile_update` | `POST /{Version}/{Phone-Number-ID}/whatsapp_business_profile` | write | — | meta |
| `business_profiles` | `business_profile_update_by_id` | `POST /{Version}/{WhatsApp-Business-Profile-ID}` | write | — | meta |
| `calls` | `call_manage` | `POST /{Version}/{Phone-Number-ID}/calls` | write | — | meta |
| `calls` | `call_permission_get` | `GET /{Version}/{Phone-Number-ID}/call_permissions` | read | — | meta |
| `flows` | `business_encryption_key_get` | `GET /{Version}/{Phone-Number-ID}/whatsapp_business_encryption` | read | — | meta |
| `flows` | `flow_delete` | `DELETE /{Version}/{Flow-ID}` | write | — | meta |
| `flows` | `flow_deprecate` | `POST /{Version}/{Flow-ID}/deprecate` | write | — | meta |
| `flows` | `flow_get` | `GET /{Version}/{Flow-ID}` | read | — | meta |
| `flows` | `flow_list` | `GET /{Version}/{WABA-ID}/flows` | read | cursor_param | meta |
| `flows` | `flow_publish` | `POST /{Version}/{Flow-ID}/publish` | write | — | meta |
| `groups` | `group_create` | `POST /{Version}/{Phone-Number-ID}/groups` | write | — | meta |
| `groups` | `group_delete` | `DELETE /{Version}/{group_id}` | write | — | meta |
| `groups` | `group_get` | `GET /{Version}/{group_id}` | read | — | meta |
| `groups` | `group_invite_link_create` | `POST /{Version}/{group_id}/invite_link` | write | — | meta |
| `groups` | `group_invite_link_delete` | `DELETE /{Version}/{group_id}/invite_link` | write | — | meta |
| `groups` | `group_join_request_approve` | `POST /{Version}/{group_id}/join_requests` | write | — | meta |
| `groups` | `group_join_request_list` | `GET /{Version}/{group_id}/join_requests` | read | cursor_param | meta |
| `groups` | `group_join_request_reject` | `DELETE /{Version}/{group_id}/join_requests` | write | — | meta |
| `groups` | `group_list` | `GET /{Version}/{Phone-Number-ID}/groups` | read | cursor_param | meta |
| `groups` | `group_participant_add` | `POST /{Version}/{group_id}/participants` | write | — | meta |
| `groups` | `group_participant_remove` | `DELETE /{Version}/{group_id}/participants` | write | — | meta |
| `groups` | `group_update` | `POST /{Version}/{group_id}` | write | — | meta |
| `media` | `media_delete` | `DELETE /{Version}/{Media-ID}` | write | — | meta |
| `media` | `media_get` | `GET /{Version}/{Media-ID}` | read | — | meta |
| `message_history` | `message_history_event_list` | `GET /{Version}/{Message-History-ID}/events` | read | cursor_param | meta |
| `message_history` | `message_history_list` | `GET /{Version}/{Phone-Number-ID}/message_history` | read | cursor_param | meta |
| `messages` | `encrypted_message_send` | `POST /{Version}/{Phone-Number-ID}/messages_encrypted` | write | — | meta |
| `messages` | `marketing_message_send` | `POST /{Version}/{Phone-Number-ID}/marketing_messages` | write | — | meta |
| `messages` | `message_send` | `POST /{Version}/{Phone-Number-ID}/messages` | write | — | meta |
| `phone_numbers` | `commerce_settings_get` | `GET /{Version}/{Phone-Number-ID}/whatsapp_commerce_settings` | read | — | meta |
| `phone_numbers` | `commerce_settings_update` | `POST /{Version}/{Phone-Number-ID}/whatsapp_commerce_settings` | write | — | meta |
| `phone_numbers` | `phone_number_code_request` | `POST /{Version}/{Phone-Number-ID}/request_code` | write | — | meta |
| `phone_numbers` | `phone_number_code_verify` | `POST /{Version}/{Phone-Number-ID}/verify_code` | write | — | meta |
| `phone_numbers` | `phone_number_compliance_get` | `GET /{Version}/{Phone-Number-ID}/business_compliance_info` | read | — | meta |
| `phone_numbers` | `phone_number_compliance_update` | `POST /{Version}/{Phone-Number-ID}/business_compliance_info` | write | — | meta |
| `phone_numbers` | `phone_number_conversational_automation_set` | `POST /{Version}/{Phone-Number-ID}/conversational_automation` | write | — | meta |
| `phone_numbers` | `phone_number_create` | `POST /{Version}/{WABA-ID}/phone_numbers` | write | — | meta |
| `phone_numbers` | `phone_number_deregister` | `POST /{Version}/{Phone-Number-ID}/deregister` | write | — | meta |
| `phone_numbers` | `phone_number_get` | `GET /{Version}/{Phone-Number-ID}` | read | — | meta |
| `phone_numbers` | `phone_number_list` | `GET /{Version}/{WABA-ID}/phone_numbers` | read | cursor_param | meta |
| `phone_numbers` | `phone_number_official_business_account_get` | `GET /{Version}/{Phone-Number-ID}/official_business_account` | read | — | meta |
| `phone_numbers` | `phone_number_official_business_account_request` | `POST /{Version}/{Phone-Number-ID}/official_business_account` | write | — | meta |
| `phone_numbers` | `phone_number_settings_get` | `GET /{Version}/{Phone-Number-ID}/settings` | read | — | meta |
| `phone_numbers` | `phone_number_settings_update` | `POST /{Version}/{Phone-Number-ID}/settings` | write | — | meta |
| `phone_numbers` | `phone_number_update` | `POST /{Version}/{Phone-Number-ID}` | write | — | meta |
| `qr_codes` | `qr_code_delete` | `DELETE /{Version}/{Phone-Number-ID}/message_qrdls/{QR-Code-ID}` | write | — | meta |
| `qr_codes` | `qr_code_get` | `GET /{Version}/{Phone-Number-ID}/message_qrdls/{QR-Code-ID}` | read | — | meta |
| `qr_codes` | `qr_code_list` | `GET /{Version}/{Phone-Number-ID}/message_qrdls` | read | cursor_param | meta |
| `qr_codes` | `qr_code_upsert` | `POST /{Version}/{Phone-Number-ID}/message_qrdls` | write | — | meta |
| `templates` | `template_create` | `POST /{Version}/{WABA-ID}/message_templates` | write | — | meta |
| `templates` | `template_delete_by_name` | `DELETE /{Version}/{WABA-ID}/message_templates` | write | — | meta |
| `templates` | `template_get` | `GET /{Version}/{TEMPLATE_ID}` | read | — | meta |
| `templates` | `template_list` | `GET /{Version}/{WABA-ID}/message_templates` | read | cursor_param | meta |
| `templates` | `template_update` | `POST /{Version}/{TEMPLATE_ID}` | write | — | meta |

Écrites à la main et gardées : `business_account_assigned_user_add`, `business_encryption_key_set`, `flow_asset_update`, `flow_create`, `flow_migrate`, `flow_update`, `me_whoami`, `media_upload`.

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `DELETE /{Version}/{Pre-Verified-Phone-Number-ID}` | numéros pré-vérifiés : réservés aux fournisseurs de solutions (inscription intégrée, §15 point 9) | réglages |
| `GET /{Version}/{Application-ID}/connected_client_businesses` | jeton de l'application (identifiant et secret de l'application Meta), jamais par une connexion | réglages |
| `GET /{Version}/{Application-ID}/whatsapp_business_solutions` | solutions multi-partenaires : réservées aux fournisseurs de solutions, jeton de l'application (plan §7.8) | réglages |
| `GET /{Version}/{Business-ID}/client_whatsapp_business_accounts` | comptes des clients d'un fournisseur de solutions (inscription intégrée, §15 point 9) : réservé aux fournisseurs de solutions | réglages |
| `GET /{Version}/{Business-ID}/preverified_numbers` | numéros pré-vérifiés : réservés aux fournisseurs de solutions (inscription intégrée, §15 point 9) | réglages |
| `GET /{Version}/{Flow-ID}/assets` | ne rend que l'adresse signée du contenu d'un flux : un secret ne passe jamais par une opération déclarée (téléchargement par Rust à venir) | réglages |
| `GET /{Version}/{Media-URL}` | adresse complète et temporaire d'un média sur un autre hôte (lookaside.fbsbx.com), rendue par media_get : lyxal_outbound n'appelle que les hôtes déclarés ; téléchargement reporté (flux vers lyxal_storage, §15 point 11) | réglages |
| `GET /{Version}/{Migration-Intent-ID}` | migration d'une solution multi-partenaires : réservée aux fournisseurs de solutions (plan §7.8) | réglages |
| `GET /{Version}/{OBO-Mobility-Intent-ID}` | mobilité « au nom de » entre partenaires : réservée aux fournisseurs de solutions | réglages |
| `GET /{Version}/{Pre-Verified-Phone-Number-ID}` | numéros pré-vérifiés : réservés aux fournisseurs de solutions (inscription intégrée, §15 point 9) | réglages |
| `GET /{Version}/{Pre-Verified-Phone-Number-ID}/partners` | numéros pré-vérifiés : réservés aux fournisseurs de solutions (inscription intégrée, §15 point 9) | réglages |
| `GET /{Version}/{Solution-ID}` | solutions multi-partenaires : réservées aux fournisseurs de solutions (plan §7.8) | réglages |
| `GET /{Version}/{Solution-ID}/access_token` | rend un jeton d'accès en clair : un secret ne passe jamais par la sortie d'une opération (lyxal_secrets) | réglages |
| `GET /{Version}/{WABA-ID}/in_progress_onbehalf_request` | demandes « au nom de » entre partenaires : réservées aux fournisseurs de solutions | réglages |
| `GET /{Version}/{WABA-ID}/solutions` | solutions multi-partenaires : réservées aux fournisseurs de solutions (plan §7.8) | réglages |
| `POST /whatsapp/webhooks` | adresse de réception des webhooks chez l'abonné (côté Lyxal : déclencheur messages), pas une opération de l'API | réglages |
| `POST /{Version}/{Application-ID}/whatsapp_business_solution` | solutions multi-partenaires : réservées aux fournisseurs de solutions, jeton de l'application (plan §7.8) | réglages |
| `POST /{Version}/{Business-ID}/onboard_partners_to_mm_lite` | intégration de partenaires à MM Lite : réservée aux fournisseurs de solutions | réglages |
| `POST /{Version}/{Business-ID}/share_preverified_numbers` | numéros pré-vérifiés : réservés aux fournisseurs de solutions (inscription intégrée, §15 point 9) | réglages |
| `POST /{Version}/{Flow-ID}` | écrite à la main (flow_update) : champs texte en multipart/form-data (encodeur multipart_form_data) | réglages |
| `POST /{Version}/{Flow-ID}/assets` | écrite à la main (flow_asset_update) : fichier flow.json envoyé en multipart/form-data par l'encodeur multipart_form_data | réglages |
| `POST /{Version}/{Phone-Number-ID}/media` | écrite à la main (media_upload) : fichier envoyé en multipart/form-data par l'encodeur multipart_form_data (corps de 4 Mio au plus) | réglages |
| `POST /{Version}/{Phone-Number-ID}/register` | demande le code de vérification en deux étapes du numéro et le mot de passe d'une sauvegarde : un secret ne passe jamais par une opération | réglages |
| `POST /{Version}/{Phone-Number-ID}/whatsapp_business_encryption` | écrite à la main (business_encryption_key_set) : clé publique PEM en champ texte multipart/form-data (encodeur multipart_form_data) | réglages |
| `POST /{Version}/{Pre-Verified-Phone-Number-ID}/request_code` | numéros pré-vérifiés : réservés aux fournisseurs de solutions (inscription intégrée, §15 point 9) | réglages |
| `POST /{Version}/{Pre-Verified-Phone-Number-ID}/verify_code` | numéros pré-vérifiés : réservés aux fournisseurs de solutions (inscription intégrée, §15 point 9) | réglages |
| `POST /{Version}/{Solution-ID}/accept` | solutions multi-partenaires : réservées aux fournisseurs de solutions (plan §7.8) | réglages |
| `POST /{Version}/{Solution-ID}/accept_deactivation_request` | solutions multi-partenaires : réservées aux fournisseurs de solutions (plan §7.8) | réglages |
| `POST /{Version}/{Solution-ID}/reject` | solutions multi-partenaires : réservées aux fournisseurs de solutions (plan §7.8) | réglages |
| `POST /{Version}/{Solution-ID}/reject_deactivation_request` | solutions multi-partenaires : réservées aux fournisseurs de solutions (plan §7.8) | réglages |
| `POST /{Version}/{Solution-ID}/send_deactivation_request` | solutions multi-partenaires : réservées aux fournisseurs de solutions (plan §7.8) | réglages |
| `POST /{Version}/{WABA-ID}/flows` | écrite à la main (flow_create) : champs texte en multipart/form-data (encodeur multipart_form_data), catégories en texte JSON contrôlé par lyxal_core | réglages |
| `POST /{Version}/{WABA-ID}/migrate_flows` | écrite à la main (flow_migrate) : champs texte en multipart/form-data (encodeur multipart_form_data) | réglages |
| `POST /{Version}/{WABA-ID}/obo_mobility_intent` | mobilité « au nom de » entre partenaires : réservée aux fournisseurs de solutions | réglages |
| `POST /{Version}/{WABA-ID}/set_obo_mobility_intent` | mobilité « au nom de » entre partenaires : réservée aux fournisseurs de solutions | réglages |
| `POST /{Version}/{WABA-ID}/set_solution_migration_intent` | migration d'une solution multi-partenaires : réservée aux fournisseurs de solutions (plan §7.8) | réglages |
| `POST /{Version}/{WhatsApp-Business-Account-ID}/assigned_users` | écrite à la main (business_account_assigned_user_add) : liste des tâches dans un formulaire, que le corps déclaré en formulaire ne porte pas (champs en texte seulement) ; envoyée en corps JSON, accepté par la Graph API | réglages |

## Écarts depuis la génération précédente

Version `0.1.0` (spécification `v23.0`) : ajouts ou modifications compatibles.
* Modifiées : `business_account_subscribed_app_add`

## Points à relire

- [x] `auth` : moyens bearer : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai me_whoami ; « qui suis-je » me_whoami
- [x] `cases` : marketing_message_send : entrées du cas fixées par les réglages (template) ; phone_number_code_request : entrées du cas fixées par les réglages (phone_number_id) ; phone_number_official_business_account_request : entrées du cas fixées par les réglages (business_website_url, primary_country_of_operation) ; qr_code_delete : entrées du cas fixées par les réglages (qr_code_id) ; qr_code_get : entrées du cas fixées par les réglages (qr_code_id) ; qr_code_list : entrées du cas fixées par les réglages (code) ; template_create : entrées du cas fixées par les réglages (components)
- [x] `i18n` : clés lyxal_i18n connect.whatsapp.name, connect.whatsapp.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : POST /{Version}/{Phone-Number-ID} : propriétés du corps non reprises (réglages [inputs.body_omitted]) : pin, webhook_configuration, whatsapp_business_api_data/pin ; POST /{Version}/{WABA-ID}/subscribed_apps : propriétés du corps non reprises (réglages [inputs.body_omitted]) : override_callback_uri, verify_token ; account_number_get : en-tête Authorization non repris (réservé ou nom refusé) ; blocked_user_add : en-tête Authorization non repris (réservé ou nom refusé) ; blocked_user_add : en-tête Content-Type non repris (réservé ou nom refusé) ; blocked_user_list : en-tête Authorization non repris (réservé ou nom refusé) ; blocked_user_list : en-tête Content-Type non repris (réservé ou nom refusé) ; blocked_user_remove : en-tête Authorization non repris (réservé ou nom refusé) ; blocked_user_remove : en-tête Content-Type non repris (réservé ou nom refusé) ; business_account_activity_list : en-tête Authorization non repris (réservé ou nom refusé) ; business_account_assigned_user_list : en-tête Authorization non repris (réservé ou nom refusé) ; business_account_assigned_user_remove : en-tête Authorization non repris (réservé ou nom refusé) ; business_account_get : en-tête Authorization non repris (réservé ou nom refusé) ; business_account_schedule_create : en-tête Authorization non repris (réservé ou nom refusé) ; business_account_schedule_list : en-tête Authorization non repris (réservé ou nom refusé) ; business_account_subscribed_app_add : en-tête Authorization non repris (réservé ou nom refusé) ; business_account_subscribed_app_list : en-tête Authorization non repris (réservé ou nom refusé) ; business_account_subscribed_app_remove : en-tête Authorization non repris (réservé ou nom refusé) ; business_account_update : en-tête Authorization non repris (réservé ou nom refusé) ; business_bot_get : en-tête Authorization non repris (réservé ou nom refusé) ; business_encryption_key_get : en-tête Authorization non repris (réservé ou nom refusé) ; business_portfolio_business_account_list : en-tête Authorization non repris (réservé ou nom refusé) ; business_portfolio_business_account_list.business_type : liste sans explode lue comme un texte à virgules ; business_portfolio_credit_line_list : en-tête Authorization non repris (réservé ou nom refusé) ; business_portfolio_get : en-tête Authorization non repris (réservé ou nom refusé) ; business_portfolio_phone_number_add : en-tête Authorization non repris (réservé ou nom refusé) ; business_portfolio_phone_number_add.phone_number : règle phone déduite du nom ; business_profile_get : en-tête Authorization non repris (réservé ou nom refusé) ; business_profile_get : en-tête Content-Type non repris (réservé ou nom refusé) ; business_profile_get_by_id : en-tête Authorization non repris (réservé ou nom refusé) ; business_profile_update : en-tête Authorization non repris (réservé ou nom refusé) ; business_profile_update : en-tête Content-Type non repris (réservé ou nom refusé) ; business_profile_update_by_id : en-tête Authorization non repris (réservé ou nom refusé) ; call_manage : en-tête Authorization non repris (réservé ou nom refusé) ; call_manage : en-tête Content-Type non repris (réservé ou nom refusé) ; call_permission_get : en-tête Authorization non repris (réservé ou nom refusé) ; call_permission_get : en-tête Content-Type non repris (réservé ou nom refusé) ; commerce_settings_get : en-tête Authorization non repris (réservé ou nom refusé) ; commerce_settings_update : en-tête Authorization non repris (réservé ou nom refusé) ; encrypted_message_send : en-tête Authorization non repris (réservé ou nom refusé) ; encrypted_message_send : en-tête Content-Type non repris (réservé ou nom refusé) ; flow_delete : en-tête Authorization non repris (réservé ou nom refusé) ; flow_deprecate : en-tête Authorization non repris (réservé ou nom refusé) ; flow_get : en-tête Authorization non repris (réservé ou nom refusé) ; flow_list : en-tête Authorization non repris (réservé ou nom refusé) ; flow_publish : en-tête Authorization non repris (réservé ou nom refusé) ; group_create : en-tête Authorization non repris (réservé ou nom refusé) ; group_create : en-tête Content-Type non repris (réservé ou nom refusé) ; group_delete : en-tête Authorization non repris (réservé ou nom refusé) ; group_delete : en-tête Content-Type non repris (réservé ou nom refusé) ; group_get : en-tête Authorization non repris (réservé ou nom refusé) ; group_invite_link_create : en-tête Authorization non repris (réservé ou nom refusé) ; group_invite_link_create : en-tête Content-Type non repris (réservé ou nom refusé) ; group_invite_link_delete : en-tête Authorization non repris (réservé ou nom refusé) ; group_invite_link_delete : en-tête Content-Type non repris (réservé ou nom refusé) ; group_join_request_approve : en-tête Authorization non repris (réservé ou nom refusé) ; group_join_request_approve : en-tête Content-Type non repris (réservé ou nom refusé) ; group_join_request_list : en-tête Authorization non repris (réservé ou nom refusé) ; group_join_request_reject : en-tête Authorization non repris (réservé ou nom refusé) ; group_join_request_reject : en-tête Content-Type non repris (réservé ou nom refusé) ; group_list : en-tête Authorization non repris (réservé ou nom refusé) ; group_list : en-tête Content-Type non repris (réservé ou nom refusé) ; group_participant_add : en-tête Authorization non repris (réservé ou nom refusé) ; group_participant_add : en-tête Content-Type non repris (réservé ou nom refusé) ; group_participant_remove : en-tête Authorization non repris (réservé ou nom refusé) ; group_participant_remove : en-tête Content-Type non repris (réservé ou nom refusé) ; group_update : en-tête Authorization non repris (réservé ou nom refusé) ; group_update : en-tête Content-Type non repris (réservé ou nom refusé) ; marketing_message_send : en-tête Authorization non repris (réservé ou nom refusé) ; marketing_message_send : en-tête Content-Type non repris (réservé ou nom refusé) ; media_delete : en-tête Authorization non repris (réservé ou nom refusé) ; media_delete : en-tête Content-Type non repris (réservé ou nom refusé) ; media_get : en-tête Authorization non repris (réservé ou nom refusé) ; message_history_event_list : en-tête Authorization non repris (réservé ou nom refusé) ; message_history_list : en-tête Authorization non repris (réservé ou nom refusé) ; message_send : en-tête Authorization non repris (réservé ou nom refusé) ; message_send : en-tête Content-Type non repris (réservé ou nom refusé) ; paramètre before non repris (réglages [inputs] query_omitted) ; paramètre last non repris (réglages [inputs] query_omitted) ; phone_number_code_request : en-tête Authorization non repris (réservé ou nom refusé) ; phone_number_code_request : en-tête Content-Type non repris (réservé ou nom refusé) ; phone_number_code_verify : en-tête Authorization non repris (réservé ou nom refusé) ; phone_number_code_verify : en-tête Content-Type non repris (réservé ou nom refusé) ; phone_number_compliance_get : en-tête Authorization non repris (réservé ou nom refusé) ; phone_number_compliance_update : en-tête Authorization non repris (réservé ou nom refusé) ; phone_number_conversational_automation_set : en-tête Authorization non repris (réservé ou nom refusé) ; phone_number_create : en-tête Authorization non repris (réservé ou nom refusé) ; phone_number_deregister : en-tête Authorization non repris (réservé ou nom refusé) ; phone_number_get : en-tête Authorization non repris (réservé ou nom refusé) ; phone_number_list : en-tête Authorization non repris (réservé ou nom refusé) ; phone_number_official_business_account_get : en-tête Authorization non repris (réservé ou nom refusé) ; phone_number_official_business_account_request : en-tête Authorization non repris (réservé ou nom refusé) ; phone_number_settings_get : en-tête Authorization non repris (réservé ou nom refusé) ; phone_number_settings_get : en-tête Content-Type non repris (réservé ou nom refusé) ; phone_number_settings_update : en-tête Authorization non repris (réservé ou nom refusé) ; phone_number_settings_update : en-tête Content-Type non repris (réservé ou nom refusé) ; phone_number_update : en-tête Authorization non repris (réservé ou nom refusé) ; qr_code_delete : en-tête Authorization non repris (réservé ou nom refusé) ; qr_code_get : en-tête Authorization non repris (réservé ou nom refusé) ; qr_code_list : en-tête Authorization non repris (réservé ou nom refusé) ; qr_code_upsert : en-tête Authorization non repris (réservé ou nom refusé) ; qr_code_upsert : en-tête Content-Type non repris (réservé ou nom refusé) ; template_create : en-tête Authorization non repris (réservé ou nom refusé) ; template_delete_by_name : en-tête Authorization non repris (réservé ou nom refusé) ; template_get : en-tête Authorization non repris (réservé ou nom refusé) ; template_list : en-tête Authorization non repris (réservé ou nom refusé) ; template_update : en-tête Authorization non repris (réservé ou nom refusé) ; user_assigned_business_account_list : en-tête Authorization non repris (réservé ou nom refusé)
- [x] `license` : licence de la spécification : MIT (Copyright (c) Meta Platforms, Inc. and affiliates, licence du dépôt facebook/openapi recopiée dans specs/whatsapp/LICENSE ; info.license de la description nomme les « Meta Platform Terms », conditions d'usage de l'API) ; exemples de jetons EAA… (une occurrence) et eyJ… (13 occurrences) remplacés par « jeton-exemple » ; motif E.164 échappé deux fois (8 occurrences) corrigé
- [x] `output` : 3 succès dont la description ne dit pas le contenu, rendus tels quels sauf une page HTML (output.format any) : group_participant_add, group_participant_remove, group_update ; call_permission_get : réponse entière (messaging_product, permission à côté de actions)
- [x] `pagination` : business_encryption_key_get : liste sans pagination reconnue (none) ; business_profile_get : liste sans pagination reconnue (none) ; commerce_settings_get : liste sans pagination reconnue (none) ; phone_number_compliance_get : liste sans pagination reconnue (none)
- [x] `polling` : déclencheurs polling proposés (opération de liste à réponse propre { items, cursor }, CONNECTORS.md §15) : business_account_activity_list (since)
- [x] `rate_limit` : débit déclaré : {"burst": 80, "level": "connection", "per_second": 20} (documentation du service) et limites des réponses (4 Mio)
- [x] `secrets` : champs secrets retirés des réponses (output.redact) : /paging/next (16), /paging/previous (16), cloud_encryption_key (1), password (1), preview_url (1)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : blocked_user_remove, business_account_assigned_user_remove, business_account_subscribed_app_remove, flow_delete, group_delete, group_invite_link_delete, group_join_request_reject, group_participant_remove, media_delete, qr_code_delete, template_delete_by_name
