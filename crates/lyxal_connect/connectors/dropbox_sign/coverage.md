# Couverture du connecteur `dropbox_sign`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : Dropbox Sign API, version `3.0.0` (OpenAPI 3.0.3)
* Empreinte de la spécification : `sha256:f3236b8a00662a5f8257ba467731c12d0b13d123b4253c3c60a7ab4de55c80f6`
* Source : https://raw.githubusercontent.com/hellosign/hellosign-openapi/main/openapi.yaml (version 3.0.0, lue le 2027-01-01)
* Licence de la spécification : aucune recopie dans le dépôt (empreinte dans coverage.md)
* Version du connecteur : `0.1.0`
* Opérations : 44 générées, 39 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `account` | `account_get` | `GET /account` | read | — | json_pointer |
| `account` | `account_settings_get` | `GET /account/settings` | read | — | json_pointer |
| `account` | `account_update` | `PUT /account` | write | — | json_pointer |
| `account` | `account_verify` | `POST /account/verify` | read | — | json_pointer |
| `account` | `report_create` | `POST /report/create` | write | — | json_pointer |
| `faxes` | `fax_delete` | `DELETE /fax/{fax_id}` | write | — | json_pointer |
| `faxes` | `fax_files_download` | `GET /fax/files/{fax_id}` | read | — | json_pointer |
| `faxes` | `fax_get` | `GET /fax/{fax_id}` | read | — | json_pointer |
| `faxes` | `fax_line_get` | `GET /fax_line` | read | — | json_pointer |
| `faxes` | `fax_line_list` | `GET /fax_line/list` | read | page_number | json_pointer |
| `faxes` | `fax_list` | `GET /fax/list` | read | page_number | json_pointer |
| `faxes` | `fax_send` | `POST /fax/send` | write | — | json_pointer |
| `signature_requests` | `bulk_send_job_get` | `GET /bulk_send_job/{bulk_send_job_id}` | read | page_number | json_pointer |
| `signature_requests` | `bulk_send_job_list` | `GET /bulk_send_job/list` | read | page_number | json_pointer |
| `signature_requests` | `signature_request_access_remove` | `POST /signature_request/remove/{signature_request_id}` | write | — | json_pointer |
| `signature_requests` | `signature_request_bulk_send` | `POST /signature_request/bulk_send_with_template` | write | — | json_pointer |
| `signature_requests` | `signature_request_cancel` | `POST /signature_request/cancel/{signature_request_id}` | write | — | json_pointer |
| `signature_requests` | `signature_request_edit` | `PUT /signature_request/edit/{signature_request_id}` | write | — | json_pointer |
| `signature_requests` | `signature_request_edit_with_template` | `PUT /signature_request/edit_with_template/{signature_request_id}` | write | — | json_pointer |
| `signature_requests` | `signature_request_files_download` | `GET /signature_request/files/{signature_request_id}` | read | — | json_pointer |
| `signature_requests` | `signature_request_get` | `GET /signature_request/{signature_request_id}` | read | — | json_pointer |
| `signature_requests` | `signature_request_hold_release` | `POST /signature_request/release_hold/{signature_request_id}` | write | — | json_pointer |
| `signature_requests` | `signature_request_list` | `GET /signature_request/list` | read | page_number | json_pointer |
| `signature_requests` | `signature_request_remind` | `POST /signature_request/remind/{signature_request_id}` | write | — | json_pointer |
| `signature_requests` | `signature_request_send` | `POST /signature_request/send` | write | — | json_pointer |
| `signature_requests` | `signature_request_send_with_template` | `POST /signature_request/send_with_template` | write | — | json_pointer |
| `signature_requests` | `signature_request_update` | `POST /signature_request/update/{signature_request_id}` | write | — | json_pointer |
| `team` | `sub_team_list` | `GET /team/sub_teams/{team_id}` | read | page_number | json_pointer |
| `team` | `team_get` | `GET /team` | read | — | json_pointer |
| `team` | `team_info_get` | `GET /team/info` | read | — | json_pointer |
| `team` | `team_invite_list` | `GET /team/invites` | read | — | json_pointer |
| `team` | `team_member_add` | `PUT /team/add_member` | write | — | json_pointer |
| `team` | `team_member_list` | `GET /team/members/{team_id}` | read | page_number | json_pointer |
| `team` | `team_member_remove` | `POST /team/remove_member` | write | — | json_pointer |
| `team` | `team_settings_get` | `GET /team/settings` | read | — | json_pointer |
| `team` | `team_update` | `PUT /team` | write | — | json_pointer |
| `templates` | `template_create` | `POST /template/create` | write | — | json_pointer |
| `templates` | `template_delete` | `POST /template/delete/{template_id}` | write | — | json_pointer |
| `templates` | `template_files_download` | `GET /template/files/{template_id}` | read | — | json_pointer |
| `templates` | `template_files_update` | `POST /template/update_files/{template_id}` | write | — | json_pointer |
| `templates` | `template_get` | `GET /template/{template_id}` | read | — | json_pointer |
| `templates` | `template_list` | `GET /template/list` | read | page_number | json_pointer |
| `templates` | `template_user_add` | `POST /template/add_user/{template_id}` | write | — | json_pointer |
| `templates` | `template_user_remove` | `POST /template/remove_user/{template_id}` | write | — | json_pointer |

Écrites à la main et gardées : `account_whoami`, `signature_request_send_file`.

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `DELETE /api_app/{client_id}` | applications OAuth et leurs secrets | réglages |
| `DELETE /api_key/{api_key_id}` | clés d'API | réglages |
| `DELETE /fax_line` | achat, résiliation ou partage d'une ligne de fax : à faire dans Dropbox Sign | réglages |
| `DELETE /team/destroy` | création ou suppression de l'équipe entière : à faire dans Dropbox Sign | réglages |
| `GET /api_app/list` | applications OAuth et leurs secrets | réglages |
| `GET /api_app/{client_id}` | applications OAuth et leurs secrets | réglages |
| `GET /api_key` | clés d'API | réglages |
| `GET /api_key/{api_key_id}` | clés d'API | réglages |
| `GET /embedded/sign_url/{signature_id}` | rend une adresse de signature ou d'édition | réglages |
| `GET /fax_line/area_codes` | achat, résiliation ou partage d'une ligne de fax : à faire dans Dropbox Sign | réglages |
| `GET /signature_request/files_as_data_uri/{signature_request_id}` | même fichier que le téléchargement, en Base64 | réglages |
| `GET /signature_request/files_as_file_url/{signature_request_id}` | rend une adresse de téléchargement ouverte (signature_request_files_download rend le fichier) | réglages |
| `GET /template/files_as_data_uri/{template_id}` | même fichier que le téléchargement, en Base64 | réglages |
| `GET /template/files_as_file_url/{template_id}` | rend une adresse de téléchargement ouverte (template_files_download rend le fichier) | réglages |
| `POST /account/create` | création d'un compte, qui rend ses jetons | réglages |
| `POST /account/settings` | réglages qui s'imposent à toutes les demandes : à tenir dans Dropbox Sign | réglages |
| `POST /api_app` | applications OAuth et leurs secrets | réglages |
| `POST /api_key` | clés d'API | réglages |
| `POST /document/detect_fields` | envoi d'un document seul pour y chercher des champs, sans demande de signature | réglages |
| `POST /embedded/edit_url/{template_id}` | rend une adresse de signature ou d'édition | réglages |
| `POST /fax_line/create` | achat, résiliation ou partage d'une ligne de fax : à faire dans Dropbox Sign | réglages |
| `POST /oauth/token` | jetons OAuth 2.0 | réglages |
| `POST /oauth/token?refresh` | jetons OAuth 2.0 | réglages |
| `POST /signature_request/bulk_create_embedded_with_template` | signature embarquée dans une page : rien n'est envoyé aux signataires, une adresse de signature doit leur être remise | réglages |
| `POST /signature_request/create_embedded` | signature embarquée dans une page : rien n'est envoyé aux signataires, une adresse de signature doit leur être remise | réglages |
| `POST /signature_request/create_embedded_with_template` | signature embarquée dans une page : rien n'est envoyé aux signataires, une adresse de signature doit leur être remise | réglages |
| `POST /team/create` | création ou suppression de l'équipe entière : à faire dans Dropbox Sign | réglages |
| `POST /team/settings` | réglages qui s'imposent à toutes les demandes : à tenir dans Dropbox Sign | réglages |
| `POST /template/create_embedded_draft` | brouillon rendu par une adresse d'édition ouverte | réglages |
| `POST /unclaimed_draft/create` | brouillon rendu par une adresse d'édition ouverte | réglages |
| `POST /unclaimed_draft/create_embedded` | brouillon rendu par une adresse d'édition ouverte | réglages |
| `POST /unclaimed_draft/create_embedded_with_template` | brouillon rendu par une adresse d'édition ouverte | réglages |
| `POST /unclaimed_draft/edit_and_resend/{signature_request_id}` | brouillon rendu par une adresse d'édition ouverte | réglages |
| `PUT /api_app/{client_id}` | applications OAuth et leurs secrets | réglages |
| `PUT /api_key/{api_key_id}` | clés d'API | réglages |
| `PUT /fax_line/add_user` | achat, résiliation ou partage d'une ligne de fax : à faire dans Dropbox Sign | réglages |
| `PUT /fax_line/remove_user` | achat, résiliation ou partage d'une ligne de fax : à faire dans Dropbox Sign | réglages |
| `PUT /signature_request/edit_embedded/{signature_request_id}` | signature embarquée dans une page : rien n'est envoyé aux signataires, une adresse de signature doit leur être remise | réglages |
| `PUT /signature_request/edit_embedded_with_template/{signature_request_id}` | signature embarquée dans une page : rien n'est envoyé aux signataires, une adresse de signature doit leur être remise | réglages |

## Écarts depuis la génération précédente

Première génération (version `0.1.0`, spécification `3.0.0`).

## Points à relire

- [x] `auth` : moyens basic : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai account_whoami ; « qui suis-je » absent
- [x] `effects` : POST /account/verify : effet read imposé par les réglages
- [x] `i18n` : clés lyxal_i18n connect.dropbox_sign.name, connect.dropbox_sign.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : POST /signature_request/bulk_send_with_template : propriétés du corps non reprises (réglages [inputs.body_omitted]) : client_id, signer_list/signers/pin ; POST /signature_request/send : propriétés du corps non reprises (réglages [inputs.body_omitted]) : client_id, grouped_signers/signers/pin, signers/pin ; POST /signature_request/send_with_template : propriétés du corps non reprises (réglages [inputs.body_omitted]) : client_id, signers/pin ; PUT /signature_request/edit/{signature_request_id} : propriétés du corps non reprises (réglages [inputs.body_omitted]) : client_id, grouped_signers/signers/pin, signers/pin ; PUT /signature_request/edit_with_template/{signature_request_id} : propriétés du corps non reprises (réglages [inputs.body_omitted]) : client_id, signers/pin ; bulk_send_job_get.page_size : valeur par défaut 100 (réglages [inputs.defaults]) ; bulk_send_job_list.page_size : valeur par défaut 100 (réglages [inputs.defaults]) ; fax_line_list.page_size : valeur par défaut 100 (réglages [inputs.defaults]) ; fax_list.page_size : valeur par défaut 100 (réglages [inputs.defaults]) ; signature_request_bulk_send.metadata : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; signature_request_bulk_send.signer_list[].metadata : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; signature_request_bulk_send.signer_list[].signers[].sms_phone_number : règle phone déduite du nom ; signature_request_edit.grouped_signers[].signers[].sms_phone_number : règle phone déduite du nom ; signature_request_edit.metadata : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; signature_request_edit.signers[].sms_phone_number : règle phone déduite du nom ; signature_request_edit_with_template.metadata : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; signature_request_edit_with_template.signers[].sms_phone_number : règle phone déduite du nom ; signature_request_list.page_size : valeur par défaut 100 (réglages [inputs.defaults]) ; signature_request_send.grouped_signers[].signers[].sms_phone_number : règle phone déduite du nom ; signature_request_send.metadata : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; signature_request_send.signers[].sms_phone_number : règle phone déduite du nom ; signature_request_send_with_template.metadata : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; signature_request_send_with_template.signers[].sms_phone_number : règle phone déduite du nom ; sub_team_list.page_size : valeur par défaut 100 (réglages [inputs.defaults]) ; team_member_list.page_size : valeur par défaut 100 (réglages [inputs.defaults]) ; template_create.metadata : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; template_list.page_size : valeur par défaut 100 (réglages [inputs.defaults])
- [x] `license` : licence de la spécification : aucune recopie dans le dépôt (empreinte dans coverage.md)
- [x] `output` : account_get : réponse entière (account à côté de warnings) ; account_settings_get : réponse entière (account_id, settings à côté de warnings) ; account_verify : réponse entière (account à côté de warnings) ; fax_files_download : réponse binaire, rendue { size, content_type, content_base64 } ; signature_request_files_download : réponse binaire, rendue { size, content_type, content_base64 } ; team_get : réponse entière (team à côté de warnings) ; team_info_get : réponse entière (team à côté de warnings) ; team_settings_get : réponse entière (settings, team_id à côté de warnings) ; template_files_download : réponse binaire, rendue { size, content_type, content_base64 }
- [x] `rate_limit` : débit déclaré : {"level": "connection", "per_second": 1, "wait": {"header": "x-ratelimit-reset", "unit": "unix_seconds"}} (documentation du service) et limites des réponses (4 Mio)
- [x] `secrets` : champs secrets retirés des réponses (output.redact) : details_url (10), signing_url (10)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : fax_delete, fax_send, signature_request_access_remove, signature_request_bulk_send, signature_request_cancel, signature_request_edit, signature_request_edit_with_template, signature_request_hold_release, signature_request_remind, signature_request_send, signature_request_send_with_template, signature_request_update, team_member_add, team_member_remove, template_files_update
