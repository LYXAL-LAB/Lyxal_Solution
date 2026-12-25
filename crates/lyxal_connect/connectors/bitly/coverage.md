# Couverture du connecteur `bitly`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : Bitly API, version `4.0.0` (OpenAPI 3.0.0)
* Empreinte de la spécification : `sha256:c9c9c31e29f3c0c953b57a74ce6c7f06352344263968b72c4207c903abc594c0`
* Source : https://dev.bitly.com/v4/v4.json (version 4.0.0, téléchargée le 2026-12-25 ; recopiée compressée, exemples d'identifiant et de secret remplacés)
* Licence de la spécification : Apache 2.0 (info.license de la description), recopiée avec le texte de la licence dans crates/lyxal_connect/specs/bitly/LICENSE
* Version du connecteur : `0.1.0`
* Opérations : 134 générées, 11 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `account` | `user_platform_limit_list` | `GET /user/platform_limits` | read | — | json_pointer |
| `account` | `user_update` | `PATCH /user` | write | — | json_pointer |
| `campaigns` | `campaign_create` | `POST /campaigns` | write | — | json_pointer |
| `campaigns` | `campaign_get` | `GET /campaigns/{campaign_guid}` | read | — | json_pointer |
| `campaigns` | `campaign_list` | `GET /campaigns` | read | — | json_pointer |
| `campaigns` | `campaign_update` | `PATCH /campaigns/{campaign_guid}` | write | — | json_pointer |
| `campaigns` | `channel_bitlink_add` | `POST /channels/{channel_guid}/bitlinks` | write | — | json_pointer |
| `campaigns` | `channel_create` | `POST /channels` | write | — | json_pointer |
| `campaigns` | `channel_get` | `GET /channels/{channel_guid}` | read | — | json_pointer |
| `campaigns` | `channel_list` | `GET /channels` | read | — | json_pointer |
| `campaigns` | `channel_update` | `PATCH /channels/{channel_guid}` | write | — | json_pointer |
| `custom_links` | `custom_bitlink_click_get` | `GET /custom_bitlinks/{custom_bitlink}/clicks` | read | — | json_pointer |
| `custom_links` | `custom_bitlink_create` | `POST /custom_bitlinks` | write | — | json_pointer |
| `custom_links` | `custom_bitlink_destination_get` | `GET /custom_bitlinks/{custom_bitlink}/clicks_by_destination` | read | — | json_pointer |
| `custom_links` | `custom_bitlink_get` | `GET /custom_bitlinks/{custom_bitlink}` | read | — | json_pointer |
| `custom_links` | `custom_bitlink_update` | `PATCH /custom_bitlinks/{custom_bitlink}` | write | — | json_pointer |
| `domains` | `bsd_list` | `GET /bsds` | read | — | json_pointer |
| `domains` | `custom_domain_create` | `POST /custom_domains` | write | — | json_pointer |
| `domains` | `custom_domain_dns_get` | `GET /custom_domains/{custom_domain}/dns` | read | — | json_pointer |
| `domains` | `custom_domain_get` | `GET /custom_domains/{custom_domain}` | read | — | json_pointer |
| `domains` | `custom_domain_list` | `GET /custom_domains` | read | — | json_pointer |
| `domains` | `custom_domain_update` | `PATCH /custom_domains/{custom_domain}` | write | — | json_pointer |
| `groups` | `group_agentic_traffic_get` | `GET /groups/{group_guid}/agentic_traffic/rollup` | read | — | json_pointer |
| `groups` | `group_city_get` | `GET /groups/{group_guid}/cities` | read | — | json_pointer |
| `groups` | `group_click_get` | `GET /groups/{group_guid}/clicks` | read | — | json_pointer |
| `groups` | `group_code_scan_city_get` | `GET /groups/{group_guid}/codes/scans/cities` | read | — | json_pointer |
| `groups` | `group_code_scan_country_get` | `GET /groups/{group_guid}/codes/scans/countries` | read | — | json_pointer |
| `groups` | `group_code_scan_over_time_get` | `GET /groups/{group_guid}/codes/scans/over_time` | read | — | json_pointer |
| `groups` | `group_code_scan_top_get` | `GET /groups/{group_guid}/codes/scans/top` | read | — | json_pointer |
| `groups` | `group_country_get` | `GET /groups/{group_guid}/countries` | read | — | json_pointer |
| `groups` | `group_device_get` | `GET /groups/{group_guid}/devices` | read | — | json_pointer |
| `groups` | `group_engagement_over_time_get` | `GET /groups/{group_guid}/engagements/over_time` | read | — | json_pointer |
| `groups` | `group_engagement_top_get` | `GET /groups/{group_guid}/engagements/top` | read | — | json_pointer |
| `groups` | `group_export` | `POST /groups/{group_guid}/exports` | read | — | json_pointer |
| `groups` | `group_feature_usage_get` | `GET /groups/{group_guid}/feature_usage` | read | — | json_pointer |
| `groups` | `group_get` | `GET /groups/{group_guid}` | read | — | json_pointer |
| `groups` | `group_historical_usage_get` | `GET /groups/{group_guid}/historical_usage` | read | — | json_pointer |
| `groups` | `group_link_click_city_get` | `GET /groups/{group_guid}/links/clicks/cities` | read | — | json_pointer |
| `groups` | `group_link_click_country_get` | `GET /groups/{group_guid}/links/clicks/countries` | read | — | json_pointer |
| `groups` | `group_link_click_device_get` | `GET /groups/{group_guid}/links/clicks/devices` | read | — | json_pointer |
| `groups` | `group_link_click_over_time_get` | `GET /groups/{group_guid}/links/clicks/over_time` | read | — | json_pointer |
| `groups` | `group_link_click_referrer_get` | `GET /groups/{group_guid}/links/clicks/referrers` | read | — | json_pointer |
| `groups` | `group_link_click_top_get` | `GET /groups/{group_guid}/links/clicks/top` | read | — | json_pointer |
| `groups` | `group_list` | `GET /groups` | read | — | json_pointer |
| `groups` | `group_preference_get` | `GET /groups/{group_guid}/preferences` | read | — | json_pointer |
| `groups` | `group_preference_update` | `PATCH /groups/{group_guid}/preferences` | write | — | json_pointer |
| `groups` | `group_referrer_get` | `GET /groups/{group_guid}/referrers` | read | — | json_pointer |
| `groups` | `group_referring_network_get` | `GET /groups/{group_guid}/referring_networks` | read | — | json_pointer |
| `groups` | `group_shorten_count_get` | `GET /groups/{group_guid}/shorten_counts` | read | — | json_pointer |
| `groups` | `group_tag_list` | `GET /groups/{group_guid}/tags` | read | — | json_pointer |
| `groups` | `group_update` | `PATCH /groups/{group_guid}` | write | — | json_pointer |
| `links` | `bitlink_agentic_traffic_get` | `GET /bitlinks/{bitlink}/agentic_traffic` | read | — | json_pointer |
| `links` | `bitlink_city_get` | `GET /bitlinks/{bitlink}/cities` | read | — | json_pointer |
| `links` | `bitlink_click_get` | `GET /bitlinks/{bitlink}/clicks` | read | — | json_pointer |
| `links` | `bitlink_click_summary_get` | `GET /bitlinks/{bitlink}/clicks/summary` | read | — | json_pointer |
| `links` | `bitlink_country_get` | `GET /bitlinks/{bitlink}/countries` | read | — | json_pointer |
| `links` | `bitlink_create` | `POST /bitlinks` | write | — | json_pointer |
| `links` | `bitlink_delete` | `DELETE /bitlinks/{bitlink}` | write | — | json_pointer |
| `links` | `bitlink_device_get` | `GET /bitlinks/{bitlink}/devices` | read | — | json_pointer |
| `links` | `bitlink_engagement_get` | `GET /bitlinks/{bitlink}/engagements` | read | — | json_pointer |
| `links` | `bitlink_engagement_summary_get` | `GET /bitlinks/{bitlink}/engagements/summary` | read | — | json_pointer |
| `links` | `bitlink_expand` | `POST /expand` | read | — | json_pointer |
| `links` | `bitlink_get` | `GET /bitlinks/{bitlink}` | read | — | json_pointer |
| `links` | `bitlink_referrer_by_domain_get` | `GET /bitlinks/{bitlink}/referrers_by_domains` | read | — | json_pointer |
| `links` | `bitlink_referrer_get` | `GET /bitlinks/{bitlink}/referrers` | read | — | json_pointer |
| `links` | `bitlink_referrer_name_get` | `GET /bitlinks/{bitlink}/referrer_name` | read | — | json_pointer |
| `links` | `bitlink_referring_domain_get` | `GET /bitlinks/{bitlink}/referring_domains` | read | — | json_pointer |
| `links` | `bitlink_update` | `PATCH /bitlinks/{bitlink}` | write | — | json_pointer |
| `links` | `group_bitlink_list` | `GET /groups/{group_guid}/bitlinks` | read | cursor_param | json_pointer |
| `links` | `group_bitlink_sorted_list` | `GET /groups/{group_guid}/bitlinks/{sort}` | read | — | json_pointer |
| `links` | `group_engagement_sorted_top_get` | `GET /groups/{group_guid}/engagements/sorted/top` | read | — | json_pointer |
| `links` | `link_shorten` | `POST /shorten` | write | — | json_pointer |
| `organizations` | `organization_bulk_upload_get` | `GET /organizations/{organization_guid}/bulk_uploads/{bulk_upload_id}` | read | — | json_pointer |
| `organizations` | `organization_bulk_upload_list` | `GET /organizations/{organization_guid}/bulk_uploads` | read | cursor_param | json_pointer |
| `organizations` | `organization_get` | `GET /organizations/{organization_guid}` | read | — | json_pointer |
| `organizations` | `organization_list` | `GET /organizations` | read | — | json_pointer |
| `organizations` | `organization_plan_limit_get` | `GET /organizations/{organization_guid}/plan_limits` | read | — | json_pointer |
| `organizations` | `organization_shorten_count_by_group_get` | `GET /organizations/{organization_guid}/shorten_counts_by_group` | read | — | json_pointer |
| `organizations` | `organization_shorten_count_get` | `GET /organizations/{organization_guid}/shorten_counts` | read | — | json_pointer |
| `qr_codes` | `group_qr_code_list` | `GET /groups/{group_guid}/qr-codes` | read | cursor_param | json_pointer |
| `qr_codes` | `qr_code_convert` | `PUT /qr-codes/{qrcode_id}/to-bitlink` | write | — | json_pointer |
| `qr_codes` | `qr_code_create` | `POST /qr-codes` | write | — | json_pointer |
| `qr_codes` | `qr_code_delete` | `DELETE /qr-codes/{qrcode_id}` | write | — | json_pointer |
| `qr_codes` | `qr_code_get` | `GET /qr-codes/{qrcode_id}` | read | — | json_pointer |
| `qr_codes` | `qr_code_redirect_update` | `PATCH /qr-codes/{qrcode_id}/redirect` | write | — | json_pointer |
| `qr_codes` | `qr_code_scan_browser_get` | `GET /qr-codes/{qrcode_id}/scans/browsers` | read | — | json_pointer |
| `qr_codes` | `qr_code_scan_city_get` | `GET /qr-codes/{qrcode_id}/scans/cities` | read | — | json_pointer |
| `qr_codes` | `qr_code_scan_country_get` | `GET /qr-codes/{qrcode_id}/scans/countries` | read | — | json_pointer |
| `qr_codes` | `qr_code_scan_device_os_get` | `GET /qr-codes/{qrcode_id}/scans/device_os` | read | — | json_pointer |
| `qr_codes` | `qr_code_scan_get` | `GET /qr-codes/{qrcode_id}/scans` | read | — | json_pointer |
| `qr_codes` | `qr_code_scan_summary_get` | `GET /qr-codes/{qrcode_id}/scans/summary` | read | — | json_pointer |
| `qr_codes` | `qr_code_static_draw` | `POST /qr-codes/static` | read | — | json_pointer |
| `qr_codes` | `qr_code_update` | `PATCH /qr-codes/{qrcode_id}` | write | — | json_pointer |
| `sites` | `aggregate_site_business_card_download_get` | `GET /aggregate/sites/digital_business_card_downloads/over_time` | read | — | json_pointer |
| `sites` | `aggregate_site_click_city_get` | `GET /aggregate/sites/clicks/cities` | read | — | json_pointer |
| `sites` | `aggregate_site_click_country_get` | `GET /aggregate/sites/clicks/countries` | read | — | json_pointer |
| `sites` | `aggregate_site_click_device_get` | `GET /aggregate/sites/clicks/devices` | read | — | json_pointer |
| `sites` | `aggregate_site_click_over_time_get` | `GET /aggregate/sites/clicks/over_time` | read | — | json_pointer |
| `sites` | `aggregate_site_click_top_get` | `GET /aggregate/sites/clicks/top` | read | — | json_pointer |
| `sites` | `aggregate_site_overview_get` | `GET /aggregate/sites/overview` | read | — | json_pointer |
| `sites` | `aggregate_site_view_city_get` | `GET /aggregate/sites/views/cities` | read | — | json_pointer |
| `sites` | `aggregate_site_view_country_get` | `GET /aggregate/sites/views/countries` | read | — | json_pointer |
| `sites` | `aggregate_site_view_device_get` | `GET /aggregate/sites/views/devices` | read | — | json_pointer |
| `sites` | `aggregate_site_view_over_time_get` | `GET /aggregate/sites/views/over_time` | read | — | json_pointer |
| `sites` | `aggregate_site_view_referrer_get` | `GET /aggregate/sites/views/referrers` | read | — | json_pointer |
| `sites` | `group_site_list` | `GET /groups/{group_guid}/sites` | read | cursor_param | json_pointer |
| `sites` | `site_appearance_update` | `PUT /sites/{site_id}/appearance` | write | — | json_pointer |
| `sites` | `site_block_create` | `POST /sites/{site_id}/blocks` | write | — | json_pointer |
| `sites` | `site_block_delete` | `DELETE /sites/{site_id}/blocks/{block_id}` | write | — | json_pointer |
| `sites` | `site_block_update` | `PATCH /sites/{site_id}/blocks/{block_id}` | write | — | json_pointer |
| `sites` | `site_city_get` | `GET /sites/{site_id}/cities` | read | — | json_pointer |
| `sites` | `site_clone` | `POST /sites/{site_id}/clone` | write | — | json_pointer |
| `sites` | `site_container_create` | `POST /sites/{site_id}/containers` | write | — | json_pointer |
| `sites` | `site_country_get` | `GET /sites/{site_id}/countries` | read | — | json_pointer |
| `sites` | `site_create` | `POST /sites` | write | — | json_pointer |
| `sites` | `site_delete` | `DELETE /sites/{site_id}` | write | — | json_pointer |
| `sites` | `site_device_get` | `GET /sites/{site_id}/devices` | read | — | json_pointer |
| `sites` | `site_draft_delete` | `DELETE /sites/{site_id}/draft` | write | — | json_pointer |
| `sites` | `site_get` | `GET /sites/{site_id}` | read | — | json_pointer |
| `sites` | `site_image_create` | `POST /sites/{site_id}/images` | write | — | json_pointer |
| `sites` | `site_link_performance_get` | `GET /sites/{site_id}/link_performance` | read | — | json_pointer |
| `sites` | `site_publish` | `POST /sites/{site_id}/publish` | write | — | json_pointer |
| `sites` | `site_redirect_delete` | `DELETE /sites/{site_id}/redirects/{domain}/{keyword}` | write | — | json_pointer |
| `sites` | `site_referrer_get` | `GET /sites/{site_id}/referrers` | read | — | json_pointer |
| `sites` | `site_template_apply` | `POST /sites/{site_id}/template` | write | — | json_pointer |
| `sites` | `site_template_list` | `GET /site_templates` | read | — | json_pointer |
| `sites` | `site_update` | `PATCH /sites/{site_id}` | write | — | json_pointer |
| `sites` | `site_view_get` | `GET /sites/{site_id}/views` | read | — | json_pointer |
| `sites` | `site_view_summary_get` | `GET /sites/{site_id}/views/summary` | read | — | json_pointer |
| `sites` | `site_youtube_button_check` | `POST /sites/{launchpad_id}/buttons/youtubeVideo/prevalidate` | read | — | json_pointer |
| `webhooks` | `organization_webhook_list` | `GET /organizations/{organization_guid}/webhooks` | read | — | json_pointer |
| `webhooks` | `webhook_delete` | `DELETE /webhooks/{webhook_guid}` | write | — | json_pointer |
| `webhooks` | `webhook_get` | `GET /webhooks/{webhook_guid}` | read | — | json_pointer |
| `webhooks` | `webhook_verify` | `POST /webhooks/{webhook_guid}/verify` | write | — | json_pointer |

Écrites à la main et gardées : `user_whoami`.

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `GET /apps/{client_id}` | fiche publique d'une application OAuth : sans usage pour un compte | réglages |
| `GET /domains` | achat d'un nom de domaine : hors du périmètre | réglages |
| `GET /domains/{domain}/agreements` | achat d'un nom de domaine : hors du périmètre | réglages |
| `GET /qr-codes/{qrcode_id}/image` | l'image d'un code « wifi » porte le mot de passe du réseau, sans que rien ne la distingue avant l'appel : POST /qr-codes/static dessine un code depuis une adresse | réglages |
| `GET /user` | écrite à la main (user_whoami) : seul l'identifiant et le nom de la personne sont rendus | réglages |
| `PATCH /groups/{group_guid}/bitlinks` | modification par lot : la réponse ne liste que les liens modifiés dans un 200, un lien écarté passerait pour un succès | réglages |
| `PATCH /groups/{group_guid}/qr-codes` | modification par lot : la réponse ne liste que les codes modifiés dans un 200, un code écarté passerait pour un succès | réglages |
| `PATCH /webhooks/{webhook_guid}` | reçoit l'adresse de rappel et un secret client OAuth | réglages |
| `POST /domains` | achat d'un nom de domaine : engage une dépense et un contrat | réglages |
| `POST /organizations/{organization_guid}/bulk_uploads` | rend une adresse de téléversement signée et ses en-têtes | réglages |
| `POST /webhooks` | reçoit l'adresse de rappel et un secret client OAuth : à créer dans Bitly | réglages |

## Écarts depuis la génération précédente

Première génération (version `0.1.0`, spécification `4.0.0`).

## Points à relire

- [x] `auth` : moyens bearer, oauth2_code : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai user_whoami ; « qui suis-je » user_whoami
- [x] `cases` : textes d'exemple remplacés par des textes fictifs ([cases.replace]) : 1
- [x] `effects` : POST /expand : effet read imposé par les réglages ; POST /groups/{group_guid}/exports : effet read imposé par les réglages ; POST /qr-codes/static : effet read imposé par les réglages ; POST /sites/{launchpad_id}/buttons/youtubeVideo/prevalidate : effet read imposé par les réglages
- [x] `i18n` : clés lyxal_i18n connect.bitly.name, connect.bitly.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : PATCH /channels/{channel_guid} : propriétés du corps non reprises (réglages [inputs.body_omitted]) : created, guid, modified ; PATCH /groups/{group_guid}/preferences : propriétés du corps non reprises (réglages [inputs.body_omitted]) : group_guid ; POST /channels : propriétés du corps non reprises (réglages [inputs.body_omitted]) : created, guid, modified ; site_block_create.content : anyOf : forme la plus large (taille sérialisée bornée) ; site_block_update.content : anyOf : forme la plus large (taille sérialisée bornée)
- [x] `license` : licence de la spécification : Apache 2.0 (info.license de la description), recopiée avec le texte de la licence dans crates/lyxal_connect/specs/bitly/LICENSE
- [x] `output` : aggregate_site_business_card_download_get : réponse entière (info, unit, unit_reference, units à côté de clicks) ; aggregate_site_click_city_get : réponse entière (facet, info, unit, unit_reference, units à côté de totals_for_time_period) ; aggregate_site_click_country_get : réponse entière (facet, info, unit, unit_reference, units à côté de totals_for_time_period) ; aggregate_site_click_device_get : réponse entière (facet, info, unit, unit_reference, units à côté de totals_for_time_period) ; aggregate_site_click_over_time_get : réponse entière (info, unit, unit_reference, units à côté de clicks) ; aggregate_site_view_city_get : réponse entière (facet, info, unit, unit_reference, units à côté de totals_for_time_period) ; aggregate_site_view_country_get : réponse entière (facet, info, unit, unit_reference, units à côté de totals_for_time_period) ; aggregate_site_view_device_get : réponse entière (facet, info, unit, unit_reference, units à côté de totals_for_time_period) ; aggregate_site_view_over_time_get : réponse entière (info, unit, unit_reference, units à côté de clicks) ; aggregate_site_view_referrer_get : réponse entière (facet, info, unit, unit_reference, units à côté de totals_for_time_period) ; bitlink_agentic_traffic_get : réponse entière (facet, unit, unit_reference, units à côté de metrics) ; bitlink_city_get : réponse entière (facet, other_metrics, unit, unit_reference, units à côté de metrics) ; bitlink_click_get : réponse entière (unit, unit_reference, units à côté de link_clicks) ; bitlink_country_get : réponse entière (facet, unit, unit_reference, units à côté de metrics) ; bitlink_device_get : réponse entière (facet, unit, unit_reference, units à côté de metrics) ; bitlink_engagement_get : réponse entière (unit, unit_reference, units à côté de engagements) ; bitlink_expand : réponse entière (created_at, id, link, long_url à côté de long_urls) ; bitlink_referrer_by_domain_get : réponse entière (facet, unit, unit_reference, units à côté de referrers_by_domain) ; bitlink_referrer_get : réponse entière (facet, unit, unit_reference, units à côté de metrics) ; bitlink_referrer_name_get : réponse entière (facet, unit, unit_reference, units à côté de metrics) ; bitlink_referring_domain_get : réponse entière (facet, unit, unit_reference, units à côté de metrics) ; custom_bitlink_click_get : réponse entière (unit, unit_reference, units à côté de link_clicks) ; custom_bitlink_destination_get : réponse entière (facet, unit, unit_reference, units à côté de metrics) ; custom_domain_dns_get : réponse entière (dns_provider, domain, records_valid, required_records, type à côté de records) ; group_city_get : réponse entière (facet, other_metrics, unit, unit_reference, units à côté de metrics) ; group_click_get : réponse entière (unit, unit_reference, units à côté de data) ; group_code_scan_city_get : réponse entière (facet, other_metrics, unit, unit_reference, units à côté de metrics) ; group_code_scan_country_get : réponse entière (facet, unit, unit_reference, units à côté de metrics) ; group_code_scan_over_time_get : réponse entière (unit, unit_reference, units à côté de data) ; group_country_get : réponse entière (facet, unit, unit_reference, units à côté de metrics) ; group_device_get : réponse entière (facet, unit, unit_reference, units à côté de metrics) ; group_engagement_over_time_get : réponse entière (unit, unit_reference, units à côté de data) ; group_export : réponse entière (column_count, data_uri, export_type, filename, media_type, row_count… à côté de columns) ; group_feature_usage_get : réponse entière (group_guid à côté de limit_usage) ; group_historical_usage_get : réponse entière (end_date, group_guid, start_date, unit à côté de historical_limit_usage) ; group_link_click_city_get : réponse entière (facet, other_metrics, unit, unit_reference, units à côté de metrics) ; group_link_click_country_get : réponse entière (facet, unit, unit_reference, units à côté de metrics) ; group_link_click_device_get : réponse entière (facet, unit, unit_reference, units à côté de metrics) ; group_link_click_over_time_get : réponse entière (unit, unit_reference, units à côté de data) ; group_link_click_referrer_get : réponse entière (facet, unit, unit_reference, units à côté de metrics) ; group_referrer_get : réponse entière (facet, unit, unit_reference, units à côté de metrics) ; group_referring_network_get : réponse entière (facet, unit, unit_reference, units à côté de metrics) ; group_shorten_count_get : réponse entière (facet, unit, unit_reference, units à côté de metrics) ; organization_plan_limit_get : réponse entière (organization_guid, references à côté de plan_limits) ; organization_shorten_count_by_group_get : réponse entière (facet, unit, unit_reference, units à côté de metrics) ; organization_shorten_count_get : réponse entière (facet, unit, unit_reference, units à côté de metrics) ; qr_code_scan_browser_get : réponse entière (facet, unit, unit_reference, units à côté de metrics) ; qr_code_scan_city_get : réponse entière (facet, other_metrics, unit, unit_reference, units à côté de metrics) ; qr_code_scan_country_get : réponse entière (facet, unit, unit_reference, units à côté de metrics) ; qr_code_scan_device_os_get : réponse entière (facet, unit, unit_reference, units à côté de metrics) ; qr_code_scan_get : réponse entière (unit, unit_reference, units à côté de scans) ; site_city_get : réponse entière (facet, other_metrics, unit, unit_reference, units à côté de site_views) ; site_country_get : réponse entière (facet, unit, unit_reference, units à côté de site_views) ; site_device_get : réponse entière (facet, unit, unit_reference, units à côté de site_views) ; site_link_performance_get : réponse entière (page, performance_end, performance_start, unit, unit_reference, units à côté de link_clicks) ; site_referrer_get : réponse entière (facet, unit, unit_reference, units à côté de site_views) ; site_view_get : réponse entière (facet, unit, unit_reference, units à côté de site_views)
- [x] `pagination` : bsd_list : liste sans pagination reconnue (none) ; campaign_list : liste sans pagination reconnue (none) ; channel_list : liste sans pagination reconnue (none) ; custom_domain_list : liste sans pagination reconnue (none) ; group_list : liste sans pagination reconnue (none) ; group_tag_list : liste sans pagination reconnue (none) ; organization_list : liste sans pagination reconnue (none) ; organization_webhook_list : liste sans pagination reconnue (none) ; user_platform_limit_list : liste sans pagination reconnue (none)
- [x] `polling` : déclencheurs polling proposés (opération de liste à réponse propre { items, cursor }, CONNECTORS.md §15) : group_bitlink_list (created_after); group_qr_code_list (created_after)
- [x] `rate_limit` : débit déclaré : {"level": "connection", "per_second": 2} (documentation du service) et limites des réponses (4 Mio)
- [x] `secrets` : champs secrets retirés des réponses (output.redact) : client_id (3), client_secret (3), emails (1), headers (2), oauth_url (3), report_url (2), serialized_content (7), upload_url (2), upload_url_expires_at (2), url (3)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : bitlink_delete, bitlink_update, custom_bitlink_update, custom_domain_create, custom_domain_update, qr_code_delete, qr_code_redirect_update, site_block_delete, site_delete, site_draft_delete, site_publish, site_redirect_delete, webhook_delete
