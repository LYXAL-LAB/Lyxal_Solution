# Couverture du connecteur `freshdesk`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : Freshdesk API v2 (description minimale), version `v2` (OpenAPI 3.0.3)
* Empreinte de la spécification : `sha256:25fc6ae3b08834aac8314d94194bc11738a9c940196b68fe86076c1f9ce6e2ff`
* Source : https://developers.freshdesk.com/api/ (documentation publique lue le 2026-12-24 : description écrite d'après elle)
* Licence de la spécification : description écrite pour Lyxal d'après la documentation publique (faits seulement), sous la licence du crate
* Version du connecteur : `0.1.0`
* Opérations : 93 générées, 6 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `agents` | `agent_autocomplete` | `GET /api/v2/agents/autocomplete` | read | — | json_pointer |
| `agents` | `agent_delete` | `DELETE /api/v2/agents/{id}` | write | — | json_pointer |
| `agents` | `agent_get` | `GET /api/v2/agents/{id}` | read | — | json_pointer |
| `agents` | `agent_list` | `GET /api/v2/agents` | read | link_header | json_pointer |
| `agents` | `agent_update` | `PUT /api/v2/agents/{id}` | write | — | json_pointer |
| `agents` | `group_create` | `POST /api/v2/groups` | write | — | json_pointer |
| `agents` | `group_delete` | `DELETE /api/v2/groups/{id}` | write | — | json_pointer |
| `agents` | `group_get` | `GET /api/v2/groups/{id}` | read | — | json_pointer |
| `agents` | `group_list` | `GET /api/v2/groups` | read | link_header | json_pointer |
| `agents` | `group_update` | `PUT /api/v2/groups/{id}` | write | — | json_pointer |
| `agents` | `role_get` | `GET /api/v2/roles/{id}` | read | — | json_pointer |
| `agents` | `role_list` | `GET /api/v2/roles` | read | — | json_pointer |
| `companies` | `company_autocomplete` | `GET /api/v2/companies/autocomplete` | read | — | json_pointer |
| `companies` | `company_create` | `POST /api/v2/companies` | write | — | json_pointer |
| `companies` | `company_delete` | `DELETE /api/v2/companies/{id}` | write | — | json_pointer |
| `companies` | `company_field_list` | `GET /api/v2/company_fields` | read | — | json_pointer |
| `companies` | `company_get` | `GET /api/v2/companies/{id}` | read | — | json_pointer |
| `companies` | `company_list` | `GET /api/v2/companies` | read | link_header | json_pointer |
| `companies` | `company_search` | `GET /api/v2/search/companies` | read | page_number | json_pointer |
| `companies` | `company_update` | `PUT /api/v2/companies/{id}` | write | — | json_pointer |
| `contacts` | `contact_autocomplete` | `GET /api/v2/contacts/autocomplete` | read | — | json_pointer |
| `contacts` | `contact_create` | `POST /api/v2/contacts` | write | — | json_pointer |
| `contacts` | `contact_delete` | `DELETE /api/v2/contacts/{id}` | write | — | json_pointer |
| `contacts` | `contact_field_list` | `GET /api/v2/contact_fields` | read | — | json_pointer |
| `contacts` | `contact_get` | `GET /api/v2/contacts/{id}` | read | — | json_pointer |
| `contacts` | `contact_invite_send` | `PUT /api/v2/contacts/{id}/send_invite` | write | — | json_pointer |
| `contacts` | `contact_list` | `GET /api/v2/contacts` | read | link_header | json_pointer |
| `contacts` | `contact_merge` | `POST /api/v2/contacts/merge` | write | — | json_pointer |
| `contacts` | `contact_purge` | `DELETE /api/v2/contacts/{id}/hard_delete` | write | — | json_pointer |
| `contacts` | `contact_restore` | `PUT /api/v2/contacts/{id}/restore` | write | — | json_pointer |
| `contacts` | `contact_search` | `GET /api/v2/search/contacts` | read | page_number | json_pointer |
| `contacts` | `contact_update` | `PUT /api/v2/contacts/{id}` | write | — | json_pointer |
| `conversations` | `conversation_delete` | `DELETE /api/v2/conversations/{id}` | write | — | json_pointer |
| `conversations` | `conversation_list` | `GET /api/v2/tickets/{id}/conversations` | read | link_header | json_pointer |
| `conversations` | `conversation_update` | `PUT /api/v2/conversations/{id}` | write | — | json_pointer |
| `conversations` | `ticket_forward` | `POST /api/v2/tickets/{id}/forward` | write | — | json_pointer |
| `conversations` | `ticket_forward_reply` | `POST /api/v2/tickets/{id}/reply_to_forward` | write | — | json_pointer |
| `conversations` | `ticket_note_create` | `POST /api/v2/tickets/{ticket_id}/notes` | write | — | json_pointer |
| `conversations` | `ticket_reply_create` | `POST /api/v2/tickets/{id}/reply` | write | — | json_pointer |
| `settings` | `business_hour_get` | `GET /api/v2/business_hours/{id}` | read | — | json_pointer |
| `settings` | `business_hour_list` | `GET /api/v2/business_hours` | read | — | json_pointer |
| `settings` | `canned_response_create` | `POST /api/v2/canned_responses` | write | — | json_pointer |
| `settings` | `canned_response_folder_list` | `GET /api/v2/canned_response_folders` | read | — | json_pointer |
| `settings` | `canned_response_get` | `GET /api/v2/canned_responses/{id}` | read | — | json_pointer |
| `settings` | `canned_response_list` | `GET /api/v2/canned_response_folders/{id}/responses` | read | — | json_pointer |
| `settings` | `canned_response_update` | `PUT /api/v2/canned_responses/{id}` | write | — | json_pointer |
| `settings` | `email_config_get` | `GET /api/v2/email_configs/{id}` | read | — | json_pointer |
| `settings` | `email_config_list` | `GET /api/v2/email_configs` | read | link_header | json_pointer |
| `settings` | `job_get` | `GET /api/v2/jobs/{id}` | read | — | json_pointer |
| `settings` | `product_get` | `GET /api/v2/products/{id}` | read | — | json_pointer |
| `settings` | `product_list` | `GET /api/v2/products` | read | link_header | json_pointer |
| `settings` | `sla_policy_list` | `GET /api/v2/sla_policies` | read | — | json_pointer |
| `solutions` | `solution_article_create` | `POST /api/v2/solutions/folders/{id}/articles` | write | — | json_pointer |
| `solutions` | `solution_article_delete` | `DELETE /api/v2/solutions/articles/{id}` | write | — | json_pointer |
| `solutions` | `solution_article_get` | `GET /api/v2/solutions/articles/{id}` | read | — | json_pointer |
| `solutions` | `solution_article_list` | `GET /api/v2/solutions/folders/{id}/articles` | read | link_header | json_pointer |
| `solutions` | `solution_article_search` | `GET /api/v2/search/solutions` | read | — | json_pointer |
| `solutions` | `solution_article_update` | `PUT /api/v2/solutions/articles/{id}` | write | — | json_pointer |
| `solutions` | `solution_category_create` | `POST /api/v2/solutions/categories` | write | — | json_pointer |
| `solutions` | `solution_category_delete` | `DELETE /api/v2/solutions/categories/{id}` | write | — | json_pointer |
| `solutions` | `solution_category_get` | `GET /api/v2/solutions/categories/{id}` | read | — | json_pointer |
| `solutions` | `solution_category_list` | `GET /api/v2/solutions/categories` | read | link_header | json_pointer |
| `solutions` | `solution_category_update` | `PUT /api/v2/solutions/categories/{id}` | write | — | json_pointer |
| `solutions` | `solution_folder_create` | `POST /api/v2/solutions/categories/{id}/folders` | write | — | json_pointer |
| `solutions` | `solution_folder_delete` | `DELETE /api/v2/solutions/folders/{id}` | write | — | json_pointer |
| `solutions` | `solution_folder_get` | `GET /api/v2/solutions/folders/{id}` | read | — | json_pointer |
| `solutions` | `solution_folder_list` | `GET /api/v2/solutions/categories/{id}/folders` | read | link_header | json_pointer |
| `solutions` | `solution_folder_update` | `PUT /api/v2/solutions/folders/{id}` | write | — | json_pointer |
| `solutions` | `solution_subfolder_list` | `GET /api/v2/solutions/folders/{folder_id}/subfolders` | read | link_header | json_pointer |
| `tickets` | `outbound_email_create` | `POST /api/v2/tickets/outbound_email` | write | — | json_pointer |
| `tickets` | `ticket_create` | `POST /api/v2/tickets` | write | — | json_pointer |
| `tickets` | `ticket_delete` | `DELETE /api/v2/tickets/{id}` | write | — | json_pointer |
| `tickets` | `ticket_delete_many` | `POST /api/v2/tickets/bulk_delete` | write | — | json_pointer |
| `tickets` | `ticket_field_list` | `GET /api/v2/ticket_fields` | read | — | json_pointer |
| `tickets` | `ticket_get` | `GET /api/v2/tickets/{id}` | read | — | json_pointer |
| `tickets` | `ticket_list` | `GET /api/v2/tickets` | read | link_header | json_pointer |
| `tickets` | `ticket_merge` | `PUT /api/v2/tickets/merge` | write | — | json_pointer |
| `tickets` | `ticket_restore` | `PUT /api/v2/tickets/{id}/restore` | write | — | json_pointer |
| `tickets` | `ticket_search` | `GET /api/v2/search/tickets` | read | page_number | json_pointer |
| `tickets` | `ticket_unwatch` | `PUT /api/v2/tickets/{id}/unwatch` | write | — | json_pointer |
| `tickets` | `ticket_update` | `PUT /api/v2/tickets/{id}` | write | — | json_pointer |
| `tickets` | `ticket_watcher_add` | `POST /api/v2/tickets/{id}/watch` | write | — | json_pointer |
| `tickets` | `ticket_watcher_list` | `GET /api/v2/tickets/{id}/watchers` | read | — | json_pointer |
| `time` | `satisfaction_rating_list` | `GET /api/v2/surveys/satisfaction_ratings` | read | link_header | json_pointer |
| `time` | `survey_list` | `GET /api/v2/surveys` | read | — | json_pointer |
| `time` | `ticket_satisfaction_rating_create` | `POST /api/v2/tickets/{ticket_id}/satisfaction_ratings` | write | — | json_pointer |
| `time` | `ticket_satisfaction_rating_list` | `GET /api/v2/tickets/{ticket_id}/satisfaction_ratings` | read | link_header | json_pointer |
| `time` | `ticket_time_entry_list` | `GET /api/v2/tickets/{id}/time_entries` | read | link_header | json_pointer |
| `time` | `time_entry_create` | `POST /api/v2/tickets/{ticket_id}/time_entries` | write | — | json_pointer |
| `time` | `time_entry_delete` | `DELETE /api/v2/time_entries/{id}` | write | — | json_pointer |
| `time` | `time_entry_list` | `GET /api/v2/time_entries` | read | link_header | json_pointer |
| `time` | `time_entry_timer_toggle` | `PUT /api/v2/time_entries/{time_entry_id}/toggle_timer` | write | — | json_pointer |
| `time` | `time_entry_update` | `PUT /api/v2/time_entries/{id}` | write | — | json_pointer |

Écrites à la main et gardées : `user_whoami`.

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `GET /api/v2/account` | fiche de facturation et d'abonnement du compte | réglages |
| `GET /api/v2/agents/me` | écrite à la main (user_whoami) : seuls l'identifiant et l'adresse électronique sont rendus | réglages |
| `GET /api/v2/agents/{id}/api_keys` | clés d'API des comptes de service | réglages |
| `GET /api/v2/contacts/export/{id}` | rend l'adresse de téléchargement d'un export | réglages |
| `GET /api/v2/email/mailboxes` | réglages des boîtes de support : serveurs, identifiants et mots de passe | réglages |
| `POST /api/v2/contacts/export` | export de fichier, dont l'adresse de téléchargement est rendue sans autre contrôle | réglages |

## Écarts depuis la génération précédente

Première génération (version `0.1.0`, spécification `v2`).

## Points à relire

- [x] `auth` : moyens basic : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai user_whoami ; « qui suis-je » user_whoami
- [x] `i18n` : clés lyxal_i18n connect.freshdesk.name, connect.freshdesk.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : canned_response_create.content_html : longueur admise 1000000 (réglages [inputs.text_lengths]) ; canned_response_update.content_html : longueur admise 1000000 (réglages [inputs.text_lengths]) ; company_create.description : longueur admise 1000000 (réglages [inputs.text_lengths]) ; company_update.description : longueur admise 1000000 (réglages [inputs.text_lengths]) ; contact_create.description : longueur admise 1000000 (réglages [inputs.text_lengths]) ; contact_update.description : longueur admise 1000000 (réglages [inputs.text_lengths]) ; conversation_update.body : longueur admise 1000000 (réglages [inputs.text_lengths]) ; group_create.description : longueur admise 1000000 (réglages [inputs.text_lengths]) ; group_update.description : longueur admise 1000000 (réglages [inputs.text_lengths]) ; outbound_email_create.description : longueur admise 1000000 (réglages [inputs.text_lengths]) ; paramètre page non repris (réglages [inputs] query_omitted) ; solution_article_create.description : longueur admise 1000000 (réglages [inputs.text_lengths]) ; solution_article_update.description : longueur admise 1000000 (réglages [inputs.text_lengths]) ; solution_category_create.description : longueur admise 1000000 (réglages [inputs.text_lengths]) ; solution_category_update.description : longueur admise 1000000 (réglages [inputs.text_lengths]) ; solution_folder_create.description : longueur admise 1000000 (réglages [inputs.text_lengths]) ; solution_folder_update.description : longueur admise 1000000 (réglages [inputs.text_lengths]) ; ticket_create.description : longueur admise 1000000 (réglages [inputs.text_lengths]) ; ticket_forward.body : longueur admise 1000000 (réglages [inputs.text_lengths]) ; ticket_forward_reply.body : longueur admise 1000000 (réglages [inputs.text_lengths]) ; ticket_get.include : liste sans explode lue comme un texte à virgules ; ticket_list.include : liste sans explode lue comme un texte à virgules ; ticket_merge.note_in_primary.body : longueur admise 1000000 (réglages [inputs.text_lengths]) ; ticket_merge.note_in_secondary.body : longueur admise 1000000 (réglages [inputs.text_lengths]) ; ticket_note_create.body : longueur admise 1000000 (réglages [inputs.text_lengths]) ; ticket_reply_create.body : longueur admise 1000000 (réglages [inputs.text_lengths]) ; ticket_update.description : longueur admise 1000000 (réglages [inputs.text_lengths])
- [x] `license` : licence de la spécification : description écrite pour Lyxal d'après la documentation publique (faits seulement), sous la licence du crate
- [x] `rate_limit` : débit déclaré : {"level": "connection", "per_second": 1} (documentation du service) et limites des réponses (4 Mio)
- [x] `secrets` : champs secrets retirés des réponses (output.redact) : attachment_url (16), avatar_url (5), body (12), description (6), structured_body (12), structured_description (6)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : agent_delete, agent_update, company_delete, contact_create, contact_delete, contact_invite_send, contact_merge, contact_purge, contact_update, conversation_delete, conversation_update, group_create, group_delete, group_update, outbound_email_create, solution_article_create, solution_article_delete, solution_article_update, solution_category_delete, solution_folder_create, solution_folder_delete, solution_folder_update, ticket_create, ticket_delete, ticket_forward, ticket_forward_reply, ticket_merge, ticket_note_create, ticket_reply_create, ticket_update, time_entry_delete
