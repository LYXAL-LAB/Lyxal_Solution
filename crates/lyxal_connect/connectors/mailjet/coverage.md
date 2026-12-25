# Couverture du connecteur `mailjet`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : Mailjet API, version `1.0.0` (OpenAPI 3.1.0)
* Empreinte de la spécification : `sha256:64447d1a2314da4bb81c6a03b94d6c84cf0d7546e7568f00bf290a707c62d475`
* Source : https://dev.mailjet.com/_bundle/openapi/openapi-mailjet.yaml (« Mailjet API », version 1.0.0, téléchargée le 2026-12-23, non recopiée)
* Licence de la spécification : aucune licence déclarée par la description : non recopiée dans le dépôt, lue pour les noms, chemins et schémas
* Version du connecteur : `0.1.0`
* Opérations : 100 générées, 53 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `account` | `profile_get` | `GET /v3/REST/myprofile` | read | — | http_status |
| `account` | `profile_update` | `PUT /v3/REST/myprofile` | write | — | http_status |
| `account` | `user_get` | `GET /v3/REST/user` | read | — | http_status |
| `account` | `user_update` | `PUT /v3/REST/user` | write | — | http_status |
| `campaigns` | `campaign_draft_content_create` | `POST /v3/REST/campaigndraft/{draft_ID}/detailcontent` | write | — | http_status |
| `campaigns` | `campaign_draft_content_get` | `GET /v3/REST/campaigndraft/{draft_ID}/detailcontent` | read | — | http_status |
| `campaigns` | `campaign_draft_create` | `POST /v3/REST/campaigndraft` | write | — | http_status |
| `campaigns` | `campaign_draft_get` | `GET /v3/REST/campaigndraft/{draft_ID}` | read | — | http_status |
| `campaigns` | `campaign_draft_list` | `GET /v3/REST/campaigndraft` | read | offset_limit | http_status |
| `campaigns` | `campaign_draft_schedule_create` | `POST /v3/REST/campaigndraft/{draft_ID}/schedule` | write | — | http_status |
| `campaigns` | `campaign_draft_schedule_delete` | `DELETE /v3/REST/campaigndraft/{draft_ID}/schedule` | write | — | http_status |
| `campaigns` | `campaign_draft_schedule_get` | `GET /v3/REST/campaigndraft/{draft_ID}/schedule` | read | — | http_status |
| `campaigns` | `campaign_draft_schedule_update` | `PUT /v3/REST/campaigndraft/{draft_ID}/schedule` | write | — | http_status |
| `campaigns` | `campaign_draft_send` | `POST /v3/REST/campaigndraft/{draft_ID}/send` | write | — | http_status |
| `campaigns` | `campaign_draft_status_get` | `GET /v3/REST/campaigndraft/{draft_ID}/status` | read | — | http_status |
| `campaigns` | `campaign_draft_test` | `POST /v3/REST/campaigndraft/{draft_ID}/test` | write | — | http_status |
| `campaigns` | `campaign_draft_update` | `PUT /v3/REST/campaigndraft/{draft_ID}` | write | — | http_status |
| `campaigns` | `campaign_get` | `GET /v3/REST/campaign/{campaign_ID}` | read | — | http_status |
| `campaigns` | `campaign_list` | `GET /v3/REST/campaign` | read | offset_limit | http_status |
| `campaigns` | `campaign_update` | `PUT /v3/REST/campaign/{campaign_ID}` | write | — | http_status |
| `contacts` | `contact_bulk_manage` | `POST /v3/REST/contact/managemanycontacts` | write | — | http_status |
| `contacts` | `contact_bulk_manage_job_get` | `GET /v3/REST/contact/managemanycontacts/{job_ID}` | read | — | http_status |
| `contacts` | `contact_create` | `POST /v3/REST/contact` | write | — | http_status |
| `contacts` | `contact_data_delete` | `DELETE /v3/REST/contactdata/{contact_ID}` | write | — | http_status |
| `contacts` | `contact_data_get` | `GET /v3/REST/contactdata/{contact_ID}` | read | — | http_status |
| `contacts` | `contact_data_list` | `GET /v3/REST/contactdata` | read | offset_limit | http_status |
| `contacts` | `contact_data_update` | `PUT /v3/REST/contactdata/{contact_ID}` | write | — | http_status |
| `contacts` | `contact_gdpr_delete` | `DELETE /v4/contacts/{contact_ID}` | write | — | http_status |
| `contacts` | `contact_get` | `GET /v3/REST/contact/{contact_ID}` | read | — | http_status |
| `contacts` | `contact_list` | `GET /v3/REST/contact` | read | offset_limit | http_status |
| `contacts` | `contact_list_bulk_manage` | `POST /v3/REST/contactslist/{list_ID}/managemanycontacts` | write | — | http_status |
| `contacts` | `contact_list_bulk_manage_job_get` | `GET /v3/REST/contactslist/{list_ID}/managemanycontacts/{job_ID}` | read | — | http_status |
| `contacts` | `contact_list_contact_manage` | `POST /v3/REST/contactslist/{list_ID}/managecontact` | write | — | http_status |
| `contacts` | `contact_list_create` | `POST /v3/REST/contactslist` | write | — | http_status |
| `contacts` | `contact_list_delete` | `DELETE /v3/REST/contactslist/{list_ID}` | write | — | http_status |
| `contacts` | `contact_list_get` | `GET /v3/REST/contactslist/{list_ID}` | read | — | http_status |
| `contacts` | `contact_list_import` | `POST /v3/REST/contactslist/{list_ID}/importlist` | write | — | http_status |
| `contacts` | `contact_list_import_job_get` | `GET /v3/REST/contactslist/{list_ID}/importlist/{job_ID}` | read | — | http_status |
| `contacts` | `contact_list_list` | `GET /v3/REST/contactslist` | read | offset_limit | http_status |
| `contacts` | `contact_list_update` | `PUT /v3/REST/contactslist/{list_ID}` | write | — | http_status |
| `contacts` | `contact_membership_list` | `GET /v3/REST/contact/{contact_ID}/getcontactslists` | read | offset_limit | http_status |
| `contacts` | `contact_membership_manage` | `POST /v3/REST/contact/{contact_ID}/managecontactslists` | write | — | http_status |
| `contacts` | `contact_property_create` | `POST /v3/REST/contactmetadata` | write | — | http_status |
| `contacts` | `contact_property_delete` | `DELETE /v3/REST/contactmetadata/{contactmetadata_ID}` | write | — | http_status |
| `contacts` | `contact_property_get` | `GET /v3/REST/contactmetadata/{contactmetadata_ID}` | read | — | http_status |
| `contacts` | `contact_property_list` | `GET /v3/REST/contactmetadata` | read | offset_limit | http_status |
| `contacts` | `contact_property_update` | `PUT /v3/REST/contactmetadata/{contactmetadata_ID}` | write | — | http_status |
| `contacts` | `contact_update` | `PUT /v3/REST/contact/{contact_ID}` | write | — | http_status |
| `contacts` | `list_recipient_create` | `POST /v3/REST/listrecipient` | write | — | http_status |
| `contacts` | `list_recipient_delete` | `DELETE /v3/REST/listrecipient/{listrecipient_ID}` | write | — | http_status |
| `contacts` | `list_recipient_get` | `GET /v3/REST/listrecipient/{listrecipient_ID}` | read | — | http_status |
| `contacts` | `list_recipient_list` | `GET /v3/REST/listrecipient` | read | offset_limit | http_status |
| `contacts` | `list_recipient_update` | `PUT /v3/REST/listrecipient/{listrecipient_ID}` | write | — | http_status |
| `contacts` | `segment_create` | `POST /v3/REST/contactfilter` | write | — | http_status |
| `contacts` | `segment_delete` | `DELETE /v3/REST/contactfilter/{contactfilter_ID}` | write | — | http_status |
| `contacts` | `segment_get` | `GET /v3/REST/contactfilter/{contactfilter_ID}` | read | — | http_status |
| `contacts` | `segment_list` | `GET /v3/REST/contactfilter` | read | offset_limit | http_status |
| `contacts` | `segment_update` | `PUT /v3/REST/contactfilter/{contactfilter_ID}` | write | — | http_status |
| `messages` | `bounce_statistic_get` | `GET /v3/REST/bouncestatistics/{message_ID}` | read | — | http_status |
| `messages` | `bounce_statistic_list` | `GET /v3/REST/bouncestatistics` | read | offset_limit | http_status |
| `messages` | `click_statistic_list` | `GET /v3/REST/clickstatistics` | read | offset_limit | http_status |
| `messages` | `message_get` | `GET /v3/REST/message/{message_ID}` | read | — | http_status |
| `messages` | `message_history_get` | `GET /v3/REST/messagehistory/{message_ID}` | read | — | http_status |
| `messages` | `message_information_get` | `GET /v3/REST/messageinformation/{message_ID}` | read | — | http_status |
| `messages` | `message_information_list` | `GET /v3/REST/messageinformation` | read | offset_limit | http_status |
| `messages` | `message_list` | `GET /v3/REST/message` | read | offset_limit | http_status |
| `messages` | `open_information_get` | `GET /v3/REST/openinformation/{message_ID}` | read | — | http_status |
| `messages` | `open_information_list` | `GET /v3/REST/openinformation` | read | offset_limit | http_status |
| `send` | `email_send_v3` | `POST /v3/send` | write | — | http_status |
| `senders` | `dns_check` | `POST /v3/REST/dns/{dns_ID}/check` | write | — | http_status |
| `senders` | `meta_sender_create` | `POST /v3/REST/metasender` | write | — | http_status |
| `senders` | `meta_sender_get` | `GET /v3/REST/metasender/{metasender_ID}` | read | — | http_status |
| `senders` | `meta_sender_list` | `GET /v3/REST/metasender` | read | offset_limit | http_status |
| `senders` | `meta_sender_update` | `PUT /v3/REST/metasender/{metasender_ID}` | write | — | http_status |
| `senders` | `sender_create` | `POST /v3/REST/sender` | write | — | http_status |
| `senders` | `sender_delete` | `DELETE /v3/REST/sender/{sender_ID}` | write | — | http_status |
| `senders` | `sender_get` | `GET /v3/REST/sender/{sender_ID}` | read | — | http_status |
| `senders` | `sender_list` | `GET /v3/REST/sender` | read | offset_limit | http_status |
| `senders` | `sender_update` | `PUT /v3/REST/sender/{sender_ID}` | write | — | http_status |
| `senders` | `sender_validate` | `POST /v3/REST/sender/{sender_ID}/validate` | write | — | http_status |
| `statistics` | `campaign_overview_get` | `GET /v3/REST/campaignoverview/{ID}` | read | — | http_status |
| `statistics` | `campaign_overview_list` | `GET /v3/REST/campaignoverview` | read | offset_limit | http_status |
| `statistics` | `contact_statistic_get` | `GET /v3/REST/contactstatistics/{contact_ID}` | read | — | http_status |
| `statistics` | `contact_statistic_list` | `GET /v3/REST/contactstatistics` | read | offset_limit | http_status |
| `statistics` | `geo_statistic_list` | `GET /v3/REST/geostatistics` | read | offset_limit | http_status |
| `statistics` | `link_click_statistic_list` | `GET /v3/REST/statistics/link-click` | read | offset_limit | http_status |
| `statistics` | `list_recipient_statistic_get` | `GET /v3/REST/listrecipientstatistics/{listrecipient_ID}` | read | — | http_status |
| `statistics` | `list_recipient_statistic_list` | `GET /v3/REST/listrecipientstatistics` | read | offset_limit | http_status |
| `statistics` | `recipient_esp_statistic_list` | `GET /v3/REST/statistics/recipient-esp` | read | offset_limit | http_status |
| `statistics` | `stat_counter_list` | `GET /v3/REST/statcounters` | read | offset_limit | http_status |
| `statistics` | `top_link_clicked_list` | `GET /v3/REST/toplinkclicked` | read | offset_limit | http_status |
| `statistics` | `user_agent_statistic_list` | `GET /v3/REST/useragentstatistics` | read | offset_limit | http_status |
| `templates` | `template_content_create` | `POST /v3/REST/template/{template_ID}/detailcontent` | write | — | http_status |
| `templates` | `template_content_get` | `GET /v3/REST/template/{template_ID}/detailcontent` | read | — | http_status |
| `templates` | `template_content_update` | `PUT /v3/REST/template/{template_ID}/detailcontent` | write | — | http_status |
| `templates` | `template_create` | `POST /v3/REST/template` | write | — | http_status |
| `templates` | `template_delete` | `DELETE /v3/REST/template/{template_ID}` | write | — | http_status |
| `templates` | `template_get` | `GET /v3/REST/template/{template_ID}` | read | — | http_status |
| `templates` | `template_list` | `GET /v3/REST/template` | read | offset_limit | http_status |
| `templates` | `template_update` | `PUT /v3/REST/template/{template_ID}` | write | — | http_status |

Écrites à la main et gardées : `email_send`.

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `DELETE /v3/REST/eventcallbackurl/{url_ID}` | webhook : cycle de vie tenu en Rust à venir (ROADMAP), jamais par une opération seule | réglages |
| `DELETE /v3/REST/newsletter/{newsletter_ID}/detailcontent` | dépréciée par la spécification | automatique |
| `DELETE /v3/REST/newsletter/{newsletter_ID}/schedule` | dépréciée par la spécification | automatique |
| `DELETE /v3/REST/parseroute/{parseroute_ID}` | route de la Parse API : exclue avec ses lectures et ses écritures (adresse de rappel) | réglages |
| `GET /v3/REST/apikey` | rend les clés d'API et leurs clés secrètes (SecretKey) : jamais par la sortie d'une opération | réglages |
| `GET /v3/REST/apikey/{apikey_ID}` | rend une clé d'API et sa clé secrète (SecretKey) | réglages |
| `GET /v3/REST/apikeytotals` | dépréciée par la spécification | automatique |
| `GET /v3/REST/campaigngraphstatistics` | dépréciée par la spécification | automatique |
| `GET /v3/REST/campaigngraphstatistics/{campaign_ID}` | dépréciée par la spécification | automatique |
| `GET /v3/REST/campaignstatistics` | dépréciée par la spécification | automatique |
| `GET /v3/REST/campaignstatistics/{campaign_ID}` | dépréciée par la spécification | automatique |
| `GET /v3/REST/contactslist/{list_ID}/verify/{job_ID}` | rend l'adresse de téléchargement du résultat d'une vérification (ResponseURL) | réglages |
| `GET /v3/REST/contactslistsignup` | rend la clé de confirmation d'inscription d'un contact (SignupKey) | réglages |
| `GET /v3/REST/contactslistsignup/{signuprequest_ID}` | rend la clé de confirmation d'inscription d'un contact (SignupKey) | réglages |
| `GET /v3/REST/csvimport/{importjob_ID}` | import d'un fichier CSV téléversé par l'API DATA, que le connecteur ne crée pas | réglages |
| `GET /v3/REST/dns` | rend le jeton de propriété des domaines (OwnerShipToken) | réglages |
| `GET /v3/REST/dns/{dns_ID}` | rend le jeton de propriété d'un domaine (OwnerShipToken) | réglages |
| `GET /v3/REST/domainstatistics` | dépréciée par la spécification | automatique |
| `GET /v3/REST/eventcallbackurl` | adresses de rappel des webhooks, qui peuvent porter des identifiants (https://identifiant:mot-de-passe@…) : jamais par la sortie d'une opération | réglages |
| `GET /v3/REST/eventcallbackurl/{url_ID}` | adresse de rappel d'un webhook, qui peut porter des identifiants : jamais par la sortie d'une opération | réglages |
| `GET /v3/REST/graphstatistics` | dépréciée par la spécification | automatique |
| `GET /v3/REST/liststatistics` | dépréciée par la spécification | automatique |
| `GET /v3/REST/liststatistics/{list_ID}` | dépréciée par la spécification | automatique |
| `GET /v3/REST/messagestatistics` | dépréciée par la spécification | automatique |
| `GET /v3/REST/messagestatistics/{message_ID}` | dépréciée par la spécification | automatique |
| `GET /v3/REST/newsletter` | dépréciée par la spécification | automatique |
| `GET /v3/REST/newsletter/{newsletter_ID}` | dépréciée par la spécification | automatique |
| `GET /v3/REST/newsletter/{newsletter_ID}/detailcontent` | dépréciée par la spécification | automatique |
| `GET /v3/REST/newsletter/{newsletter_ID}/schedule` | dépréciée par la spécification | automatique |
| `GET /v3/REST/newsletter/{newsletter_ID}/status` | dépréciée par la spécification | automatique |
| `GET /v3/REST/openstatistics` | dépréciée par la spécification | automatique |
| `GET /v3/REST/parseroute` | adresses de rappel de la Parse API, qui peuvent porter des identifiants : jamais par la sortie d'une opération | réglages |
| `GET /v3/REST/parseroute/{parseroute_ID}` | adresse de rappel de la Parse API, qui peut porter des identifiants : jamais par la sortie d'une opération | réglages |
| `GET /v3/REST/senderstatistics` | dépréciée par la spécification | automatique |
| `GET /v3/REST/senderstatistics/{sender_ID}` | dépréciée par la spécification | automatique |
| `POST /v3.1/send` | écrite à la main (email_send) : réponse propre, un statut par message du lot (Messages[*].Status), acceptés et refusés mêlés dans un 2xx ou un 400 | réglages |
| `POST /v3/REST/apikey` | crée une clé d'API et rend sa clé secrète (SecretKey) | réglages |
| `POST /v3/REST/contactslist/{list_ID}/verify` | vérification facturée d'une liste, dont le résultat se lit par une adresse de téléchargement (ResponseURL) | réglages |
| `POST /v3/REST/csvimport` | importe un fichier CSV téléversé par l'API DATA (text/plain, hors d'un connecteur) | réglages |
| `POST /v3/REST/eventcallbackurl` | adresse de rappel d'un webhook, qui peut porter des identifiants, en entrée et en sortie : abonnement tenu en Rust à venir (ROADMAP) | réglages |
| `POST /v3/REST/newsletter` | dépréciée par la spécification | automatique |
| `POST /v3/REST/newsletter/{newsletter_ID}/detailcontent` | dépréciée par la spécification | automatique |
| `POST /v3/REST/newsletter/{newsletter_ID}/schedule` | dépréciée par la spécification | automatique |
| `POST /v3/REST/newsletter/{newsletter_ID}/send` | dépréciée par la spécification | automatique |
| `POST /v3/REST/newsletter/{newsletter_ID}/test` | dépréciée par la spécification | automatique |
| `POST /v3/REST/parseroute` | adresse de rappel de la Parse API, qui peut porter des identifiants, en entrée et en sortie | réglages |
| `PUT /v3/REST/apikey/{apikey_ID}` | rend une clé d'API et sa clé secrète (SecretKey) | réglages |
| `PUT /v3/REST/csvimport/{importjob_ID}` | import d'un fichier CSV téléversé par l'API DATA, que le connecteur ne crée pas | réglages |
| `PUT /v3/REST/eventcallbackurl/{url_ID}` | adresse de rappel d'un webhook, qui peut porter des identifiants, en entrée et en sortie : abonnement tenu en Rust à venir (ROADMAP) | réglages |
| `PUT /v3/REST/newsletter/{newsletter_ID}` | dépréciée par la spécification | automatique |
| `PUT /v3/REST/newsletter/{newsletter_ID}/detailcontent` | dépréciée par la spécification | automatique |
| `PUT /v3/REST/newsletter/{newsletter_ID}/schedule` | dépréciée par la spécification | automatique |
| `PUT /v3/REST/parseroute/{parseroute_ID}` | adresse de rappel de la Parse API, qui peut porter des identifiants, en entrée et en sortie | réglages |

## Écarts depuis la génération précédente

Version `0.1.1` (spécification `1.0.0`) : ajouts ou modifications compatibles.
* Modifiées : `contact_gdpr_delete`, `geo_statistic_list`

## Points à relire

- [x] `auth` : moyens basic : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai user_get ; « qui suis-je » absent
- [x] `cases` : textes d'exemple remplacés par des textes fictifs ([cases.replace]) : 10
- [x] `excluded` : exclusions automatiques à confirmer (ou opérations à écrire à la main) : DELETE /v3/REST/newsletter/{newsletter_ID}/detailcontent, DELETE /v3/REST/newsletter/{newsletter_ID}/schedule, GET /v3/REST/apikeytotals, GET /v3/REST/campaigngraphstatistics, GET /v3/REST/campaigngraphstatistics/{campaign_ID}, GET /v3/REST/campaignstatistics, GET /v3/REST/campaignstatistics/{campaign_ID}, GET /v3/REST/domainstatistics, GET /v3/REST/graphstatistics, GET /v3/REST/liststatistics, GET /v3/REST/liststatistics/{list_ID}, GET /v3/REST/messagestatistics, GET /v3/REST/messagestatistics/{message_ID}, GET /v3/REST/newsletter, GET /v3/REST/newsletter/{newsletter_ID}, GET /v3/REST/newsletter/{newsletter_ID}/detailcontent, GET /v3/REST/newsletter/{newsletter_ID}/schedule, GET /v3/REST/newsletter/{newsletter_ID}/status, GET /v3/REST/openstatistics, GET /v3/REST/senderstatistics, GET /v3/REST/senderstatistics/{sender_ID}, POST /v3/REST/newsletter, POST /v3/REST/newsletter/{newsletter_ID}/detailcontent, POST /v3/REST/newsletter/{newsletter_ID}/schedule, POST /v3/REST/newsletter/{newsletter_ID}/send, POST /v3/REST/newsletter/{newsletter_ID}/test, PUT /v3/REST/newsletter/{newsletter_ID}, PUT /v3/REST/newsletter/{newsletter_ID}/detailcontent, PUT /v3/REST/newsletter/{newsletter_ID}/schedule
- [x] `i18n` : clés lyxal_i18n connect.mailjet.name, connect.mailjet.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : campaign_draft_content_create.html_part : longueur admise 1000000 (réglages [inputs.text_lengths]) ; campaign_draft_content_create.mjml_content : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; campaign_draft_content_create.text_part : longueur admise 200000 (réglages [inputs.text_lengths]) ; contact_get.contact_id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; contact_update.contact_id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; email_send_v3.html_part : longueur admise 1000000 (réglages [inputs.text_lengths]) ; email_send_v3.text_part : longueur admise 200000 (réglages [inputs.text_lengths]) ; paramètre de requête Limit ajouté à 25 lectures de liste (réglages [inputs.list_query] : non déclaré par la description) ; paramètre de requête Offset ajouté à 25 lectures de liste (réglages [inputs.list_query] : non déclaré par la description) ; paramètre de requête Sort ajouté à 25 lectures de liste (réglages [inputs.list_query] : non déclaré par la description) ; profile_update.industry : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; template_content_create.headers.X-MJ-TemplateLanguage : plusieurs types : forme la plus large ; template_content_create.headers.X-MJ-TemplateLanguage : plusieurs types déclarés, types admis contrôlés (forme non contrôlée) ; template_content_create.html_part : longueur admise 1000000 (réglages [inputs.text_lengths]) ; template_content_create.mjml_content : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; template_content_create.text_part : longueur admise 200000 (réglages [inputs.text_lengths]) ; template_content_update.headers.X-MJ-TemplateLanguage : plusieurs types : forme la plus large ; template_content_update.headers.X-MJ-TemplateLanguage : plusieurs types déclarés, types admis contrôlés (forme non contrôlée) ; template_content_update.html_part : longueur admise 1000000 (réglages [inputs.text_lengths]) ; template_content_update.mjml_content : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; template_content_update.text_part : longueur admise 200000 (réglages [inputs.text_lengths])
- [x] `license` : licence de la spécification : aucune licence déclarée par la description : non recopiée dans le dépôt, lue pour les noms, chemins et schémas
- [x] `output` : 1 succès dont la description ne dit pas le contenu, rendus tels quels sauf une page HTML (output.format any) : contact_gdpr_delete
- [x] `pagination` : 1 listes sans maximum connu de taille de page, terminées sur une page vide : geo_statistic_list
- [x] `rate_limit` : débit non déclaré (documentation du service) et limites des réponses (4 Mio)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : campaign_draft_schedule_create, campaign_draft_schedule_delete, campaign_draft_schedule_update, campaign_draft_send, campaign_draft_test, contact_bulk_manage, contact_data_delete, contact_gdpr_delete, contact_list_bulk_manage, contact_list_contact_manage, contact_list_delete, contact_list_import, contact_membership_manage, contact_property_delete, email_send_v3, list_recipient_delete, segment_delete, sender_create, sender_delete, sender_validate, template_delete, user_update
