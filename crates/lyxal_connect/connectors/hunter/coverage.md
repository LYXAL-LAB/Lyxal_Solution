# Couverture du connecteur `hunter`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : Hunter API v2 (description minimale), version `v2` (OpenAPI 3.0.3)
* Empreinte de la spécification : `sha256:b520d49e2488cfb27cd80bad28ed32474cb409046266b9732735f7d6e837cef9`
* Source : https://hunter.io/api-documentation/v2 (documentation publique lue le 2026-12-25 : description écrite d'après elle)
* Licence de la spécification : description écrite pour Lyxal d'après la documentation publique (faits seulement), sous la licence du crate
* Version du connecteur : `0.1.0`
* Opérations : 88 générées, 26 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `account` | `account_get` | `GET /account` | read | — | json_pointer |
| `account` | `team_member_list` | `GET /team/members` | read | offset_limit | json_pointer |
| `companies` | `companies_list_company_add` | `POST /company-lists/{company_list_id}/companies` | write | — | json_pointer |
| `companies` | `companies_list_company_list` | `GET /company-lists/{company_list_id}/companies` | read | offset_limit | json_pointer |
| `companies` | `companies_list_company_remove` | `DELETE /company-lists/{company_list_id}/companies/{id}` | write | — | json_pointer |
| `companies` | `companies_list_create` | `POST /company-lists` | write | — | json_pointer |
| `companies` | `companies_list_delete` | `DELETE /company-lists/{id}` | write | — | json_pointer |
| `companies` | `companies_list_get` | `GET /company-lists/{id}` | read | — | json_pointer |
| `companies` | `companies_list_list` | `GET /company-lists` | read | offset_limit | json_pointer |
| `companies` | `companies_list_update` | `PUT /company-lists/{id}` | write | — | json_pointer |
| `companies` | `company_create` | `POST /companies` | write | — | json_pointer |
| `companies` | `company_delete` | `DELETE /companies/{id}` | write | — | json_pointer |
| `companies` | `company_get` | `GET /companies/{id}` | read | — | json_pointer |
| `companies` | `company_list` | `GET /companies` | read | offset_limit | json_pointer |
| `companies` | `company_tag_assign` | `POST /companies/{company_id}/tags` | write | — | json_pointer |
| `companies` | `company_tag_create` | `POST /company-tags` | write | — | json_pointer |
| `companies` | `company_tag_delete` | `DELETE /company-tags/{id}` | write | — | json_pointer |
| `companies` | `company_tag_get` | `GET /company-tags/{id}` | read | — | json_pointer |
| `companies` | `company_tag_list` | `GET /company-tags` | read | offset_limit | json_pointer |
| `companies` | `company_tag_unassign` | `DELETE /companies/{company_id}/tags/{tag_id}` | write | — | json_pointer |
| `companies` | `company_tag_update` | `PUT /company-tags/{id}` | write | — | json_pointer |
| `enrichment` | `company_enrich` | `GET /companies/find` | read | — | json_pointer |
| `enrichment` | `person_company_enrich` | `GET /combined/find` | read | — | json_pointer |
| `enrichment` | `person_enrich` | `GET /people/find` | read | — | json_pointer |
| `leads` | `custom_attribute_create` | `POST /leads_custom_attributes` | write | — | json_pointer |
| `leads` | `custom_attribute_delete` | `DELETE /leads_custom_attributes/{id}` | write | — | json_pointer |
| `leads` | `custom_attribute_list` | `GET /leads_custom_attributes` | read | — | json_pointer |
| `leads` | `custom_attribute_update` | `PUT /leads_custom_attributes/{id}` | write | — | json_pointer |
| `leads` | `lead_create` | `POST /leads` | write | — | json_pointer |
| `leads` | `lead_delete` | `DELETE /leads/{id}` | write | — | json_pointer |
| `leads` | `lead_enrich` | `POST /leads/{id}/enrich` | write | — | json_pointer |
| `leads` | `lead_get` | `GET /leads/{id}` | read | — | json_pointer |
| `leads` | `lead_list` | `GET /leads` | read | offset_limit | json_pointer |
| `leads` | `lead_lookup` | `GET /leads/exist` | read | — | json_pointer |
| `leads` | `lead_save` | `PUT /leads` | write | — | json_pointer |
| `leads` | `lead_tag_add` | `POST /leads/{id}/tags` | write | — | json_pointer |
| `leads` | `lead_tag_create` | `POST /tags` | write | — | json_pointer |
| `leads` | `lead_tag_delete` | `DELETE /tags/{id}` | write | — | json_pointer |
| `leads` | `lead_tag_get` | `GET /tags/{id}` | read | — | json_pointer |
| `leads` | `lead_tag_list` | `GET /tags` | read | offset_limit | json_pointer |
| `leads` | `lead_tag_remove` | `DELETE /leads/{id}/tags/{tag_id}` | write | — | json_pointer |
| `leads` | `lead_tag_update` | `PUT /tags/{id}` | write | — | json_pointer |
| `leads` | `lead_update` | `PUT /leads/{id}` | write | — | json_pointer |
| `lists` | `leads_list_create` | `POST /leads_lists` | write | — | json_pointer |
| `lists` | `leads_list_delete` | `DELETE /leads_lists/{id}` | write | — | json_pointer |
| `lists` | `leads_list_folder_create` | `POST /leads_lists/folders` | write | — | json_pointer |
| `lists` | `leads_list_folder_delete` | `DELETE /leads_lists/folders/{id}` | write | — | json_pointer |
| `lists` | `leads_list_folder_list` | `GET /leads_lists/folders` | read | offset_limit | json_pointer |
| `lists` | `leads_list_folder_update` | `PUT /leads_lists/folders/{id}` | write | — | json_pointer |
| `lists` | `leads_list_get` | `GET /leads_lists/{id}` | read | — | json_pointer |
| `lists` | `leads_list_list` | `GET /leads_lists` | read | offset_limit | json_pointer |
| `lists` | `leads_list_update` | `PUT /leads_lists/{id}` | write | — | json_pointer |
| `messages` | `email_account_get` | `GET /email-accounts/{id}` | read | — | json_pointer |
| `messages` | `email_account_health_get` | `GET /email-accounts/{id}/health-report` | read | — | json_pointer |
| `messages` | `email_account_list` | `GET /email-accounts` | read | offset_limit | json_pointer |
| `messages` | `email_account_sequence_list` | `GET /email-accounts/{id}/sequences` | read | offset_limit | json_pointer |
| `messages` | `email_account_usage_get` | `GET /email-accounts/{id}/usage` | read | — | json_pointer |
| `messages` | `message_list` | `GET /messages` | read | offset_limit | json_pointer |
| `messages` | `message_send` | `POST /messages` | write | — | json_pointer |
| `search` | `company_search` | `POST /discover` | read | — | json_pointer |
| `search` | `domain_count_get` | `GET /domain-count` | read | — | json_pointer |
| `search` | `domain_email_list` | `GET /domain-search` | read | offset_limit | json_pointer |
| `search` | `domain_suggest` | `GET /domains-suggestion` | read | — | json_pointer |
| `search` | `email_count_get` | `GET /email-count` | read | — | json_pointer |
| `search` | `email_find` | `GET /email-finder` | read | — | json_pointer |
| `search` | `email_insight_get` | `GET /email-insight` | read | — | json_pointer |
| `sequences` | `sequence_archive` | `POST /sequences/{id}/archive` | write | — | json_pointer |
| `sequences` | `sequence_create` | `POST /sequences` | write | — | json_pointer |
| `sequences` | `sequence_delete` | `DELETE /sequences/{id}` | write | — | json_pointer |
| `sequences` | `sequence_get` | `GET /sequences/{id}` | read | — | json_pointer |
| `sequences` | `sequence_list` | `GET /sequences` | read | offset_limit | json_pointer |
| `sequences` | `sequence_pause` | `POST /sequences/{id}/pause` | write | — | json_pointer |
| `sequences` | `sequence_recipient_add` | `POST /campaigns/{id}/recipients` | write | — | success_code |
| `sequences` | `sequence_recipient_list` | `GET /campaigns/{id}/recipients` | read | offset_limit | json_pointer |
| `sequences` | `sequence_resume` | `DELETE /sequences/{id}/pause` | write | — | json_pointer |
| `sequences` | `sequence_start` | `POST /sequences/{id}/start` | write | — | json_pointer |
| `sequences` | `sequence_stats_get` | `GET /sequences/{id}/stats` | read | — | json_pointer |
| `sequences` | `sequence_step_create` | `POST /sequences/{sequence_id}/follow-ups` | write | — | json_pointer |
| `sequences` | `sequence_step_delete` | `DELETE /sequences/{sequence_id}/follow-ups/{id}` | write | — | json_pointer |
| `sequences` | `sequence_step_get` | `GET /sequences/{sequence_id}/follow-ups/{id}` | read | — | json_pointer |
| `sequences` | `sequence_step_list` | `GET /sequences/{sequence_id}/follow-ups` | read | offset_limit | json_pointer |
| `sequences` | `sequence_step_update` | `PUT /sequences/{sequence_id}/follow-ups/{id}` | write | — | json_pointer |
| `sequences` | `sequence_update` | `PUT /sequences/{id}` | write | — | json_pointer |
| `sequences` | `template_create` | `POST /message-templates` | write | — | json_pointer |
| `sequences` | `template_delete` | `DELETE /message-templates/{id}` | write | — | json_pointer |
| `sequences` | `template_get` | `GET /message-templates/{id}` | read | — | json_pointer |
| `sequences` | `template_list` | `GET /message-templates` | read | offset_limit | json_pointer |
| `sequences` | `template_update` | `PUT /message-templates/{id}` | write | — | json_pointer |

Écrites à la main et gardées : `email_verify`, `user_whoami`.

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `DELETE /api-keys/{id}` | clés d'API de l'équipe | réglages |
| `DELETE /campaigns/{id}/recipients` | résultat par destinataire rendu dans une réponse 2xx | réglages |
| `DELETE /webhooks` | webhooks sans signature documentée, donc non repris | réglages |
| `GET /account-stats` | profil de la personne de la clé, déjà lu par account_get | réglages |
| `GET /api-keys` | clés d'API de l'équipe | réglages |
| `GET /connected-apps` | intégrations de l'équipe : administration, dans Hunter | réglages |
| `GET /email-verifier` | écrite à la main (email_verify) : une vérification en cours (202) ou en échec (222) n'est pas un résultat | réglages |
| `GET /leads/bulk/exist` | résultat par adresse rendu dans une réponse 2xx ; lead_lookup lit une adresse | réglages |
| `GET /usage/history` | journal des appels de l'équipe : adresse IP et navigateur des personnes, valeurs cherchées | réglages |
| `GET /webhooks` | rend les adresses de rappel, où Hunter conseille de mettre un jeton | réglages |
| `GET /webhooks/{id}` | rend l'adresse de rappel, où Hunter conseille de mettre un jeton | réglages |
| `POST /api-keys` | rend une clé d'API | réglages |
| `POST /companies/bulk/copy` | traitement différé, rendu sans moyen d'en lire l'issue | réglages |
| `POST /companies/bulk/delete` | suppression en nombre, au résultat partiel rendu dans une réponse 2xx | réglages |
| `POST /companies/bulk/move` | traitement différé, rendu sans moyen d'en lire l'issue | réglages |
| `POST /companies/bulk/tag` | traitement différé, rendu sans moyen d'en lire l'issue | réglages |
| `POST /leads/bulk/delete` | suppression en nombre, au résultat partiel rendu dans une réponse 2xx | réglages |
| `POST /leads/bulk/move` | traitement différé, rendu sans moyen d'en lire l'issue | réglages |
| `POST /multi-domain-search` | ne sert qu'à préparer multi-domain-search/reveal, exclue | réglages |
| `POST /multi-domain-search/reveal` | résultat par adresse, décompté, rendu dans une réponse 2xx | réglages |
| `POST /sequences/{id}/test` | envois d'essai différés, rendus sans moyen d'en lire l'issue | réglages |
| `POST /webhooks` | reçoit l'adresse de rappel ; webhooks sans signature documentée, donc non reçus | réglages |
| `PUT /api-keys/{id}` | clés d'API de l'équipe | réglages |
| `PUT /email-accounts/{id}` | réglages des boîtes d'envoi : administration, dans Hunter | réglages |
| `PUT /leads/bulk` | résultat par prospect rendu dans une réponse 2xx | réglages |
| `PUT /webhooks/{id}` | reçoit l'adresse de rappel ; webhooks sans signature documentée, donc non reçus | réglages |

## Écarts depuis la génération précédente

Première génération (version `0.1.0`, spécification `v2`).

## Points à relire

- [x] `auth` : moyens api_key_header : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai user_whoami ; « qui suis-je » user_whoami
- [x] `effects` : POST /discover : effet read imposé par les réglages
- [x] `i18n` : clés lyxal_i18n connect.hunter.name, connect.hunter.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : companies_list_create.filters : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; companies_list_update.filters : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; lead_create.country_code : règle country_code_iso2 déduite du nom ; lead_create.custom_attributes : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; lead_list.country_code : règle country_code_iso2 déduite du nom ; lead_save.country_code : règle country_code_iso2 déduite du nom ; lead_save.custom_attributes : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; lead_update.country_code : règle country_code_iso2 déduite du nom ; lead_update.custom_attributes : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; leads_list_create.filters : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; leads_list_update.filters : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; message_send.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; sequence_list.limit : valeur par défaut 20 (réglages [inputs.defaults]) ; sequence_recipient_list.limit : valeur par défaut 20 (réglages [inputs.defaults]) ; sequence_step_create.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; sequence_step_list.limit : valeur par défaut 20 (réglages [inputs.defaults]) ; sequence_step_update.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; template_create.body : longueur admise 200000 (réglages [inputs.text_lengths]) ; template_update.body : longueur admise 200000 (réglages [inputs.text_lengths])
- [x] `license` : licence de la spécification : description écrite pour Lyxal d'après la documentation publique (faits seulement), sous la licence du crate
- [x] `rate_limit` : débit déclaré : {"level": "connection", "per_second": 5} (documentation du service) et limites des réponses (4 Mio)
- [x] `secrets` : champs secrets retirés des réponses (output.redact) : email (1)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : companies_list_company_remove, companies_list_delete, company_delete, company_tag_delete, company_tag_unassign, custom_attribute_delete, lead_delete, lead_enrich, lead_tag_delete, lead_tag_remove, leads_list_delete, leads_list_folder_delete, message_send, sequence_delete, sequence_recipient_add, sequence_resume, sequence_start, sequence_step_delete, template_delete
