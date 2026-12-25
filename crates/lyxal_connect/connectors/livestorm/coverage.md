# Couverture du connecteur `livestorm`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : 41 descriptions OpenAPI, version `1` (OpenAPI en 41 fichiers)
* Empreinte de la spécification : `sha256:e139ade62fe9206a518f4165a9895819e200d761376555f962fc540dec85ae58`
* Source : https://developers.livestorm.co/reference (blocs OpenAPI des pages de la référence, extraits le 2026-12-24 ; non recopiés)
* Licence de la spécification : aucune licence déclarée par la référence : non recopiée dans le dépôt, lue pour les noms, chemins et schémas
* Version du connecteur : `0.1.0`
* Opérations : 40 générées, 1 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `account` | `me_get` | `GET /me` | read | — | http_status |
| `account` | `organization_get` | `GET /organization` | read | — | http_status |
| `account` | `ping_get` | `GET /ping` | read | — | http_status |
| `events` | `event_create` | `POST /events` | write | — | http_status |
| `events` | `event_delete` | `DELETE /events/{id}` | write | — | http_status |
| `events` | `event_get` | `GET /events/{id}` | read | — | http_status |
| `events` | `event_list` | `GET /events` | read | cursor_param | http_status |
| `events` | `event_person_get` | `GET /events/{event_id}/people/{id}` | read | — | http_status |
| `events` | `event_person_list` | `GET /events/{id}/people` | read | cursor_param | http_status |
| `events` | `event_replace` | `PUT /events/{id}` | write | — | http_status |
| `events` | `event_session_create` | `POST /events/{id}/sessions` | write | — | http_status |
| `events` | `event_session_list` | `GET /events/{id}/sessions` | read | cursor_param | http_status |
| `events` | `event_tag_add` | `POST /events/{id}/tags` | write | — | http_status |
| `events` | `event_tag_remove` | `DELETE /events/{id}/tags` | write | — | http_status |
| `events` | `event_update` | `PATCH /events/{id}` | write | — | http_status |
| `jobs` | `job_get` | `GET /jobs/{id}` | read | — | http_status |
| `jobs` | `job_task_list` | `GET /jobs/{id}/tasks` | read | cursor_param | http_status |
| `people` | `people_attribute_list` | `GET /people_attributes` | read | cursor_param | http_status |
| `people` | `person_get` | `GET /people/{id}` | read | — | http_status |
| `people` | `person_list` | `GET /people` | read | cursor_param | http_status |
| `sessions` | `session_chat_message_list` | `GET /sessions/{id}/chat_messages` | read | cursor_param | http_status |
| `sessions` | `session_delete` | `DELETE /sessions/{id}` | write | — | http_status |
| `sessions` | `session_get` | `GET /sessions/{id}` | read | — | http_status |
| `sessions` | `session_list` | `GET /sessions` | read | cursor_param | http_status |
| `sessions` | `session_person_add` | `POST /sessions/{id}/people` | write | — | http_status |
| `sessions` | `session_person_bulk_add` | `POST /sessions/{id}/people/bulk` | write | — | http_status |
| `sessions` | `session_person_get` | `GET /sessions/{period_id}/people/{id}` | read | — | http_status |
| `sessions` | `session_person_list` | `GET /sessions/{period_id}/people` | read | cursor_param | http_status |
| `sessions` | `session_person_remove` | `DELETE /sessions/{id}/people/{people_id}` | write | — | http_status |
| `sessions` | `session_person_remove_by_email` | `DELETE /sessions/{id}/people` | write | — | http_status |
| `sessions` | `session_person_update` | `PATCH /sessions/{period_id}/people/{id}` | write | — | http_status |
| `sessions` | `session_question_list` | `GET /sessions/{id}/questions` | read | cursor_param | http_status |
| `sessions` | `session_recording_list` | `GET /sessions/{id}/recordings` | read | cursor_param | http_status |
| `sessions` | `session_replace` | `PUT /sessions/{id}` | write | — | http_status |
| `sessions` | `session_update` | `PATCH /sessions/{id}` | write | — | http_status |
| `team` | `user_create` | `POST /users` | write | — | http_status |
| `team` | `user_delete` | `DELETE /users/{id}` | write | — | http_status |
| `team` | `user_list` | `GET /users` | read | cursor_param | http_status |
| `webhooks` | `webhook_delete` | `DELETE /webhooks/{id}` | write | — | http_status |
| `webhooks` | `webhook_list` | `GET /webhooks` | read | cursor_param | http_status |

Écrites à la main et gardées : `organization_whoami`.

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `POST /webhooks` | reçoit une adresse de rappel (url), qui peut porter des identifiants ; aucune signature documentée des appels reçus | réglages |

## Écarts depuis la génération précédente

Version `0.1.1` (spécification `1`) : ajouts ou modifications compatibles.
* Modifiées : `ping_get`

## Points à relire

- [x] `auth` : moyens bearer, oauth2_code : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai organization_whoami ; « qui suis-je » organization_whoami
- [x] `cases` : session_person_add : entrées du cas fixées par les réglages (utm_campaign) ; textes d'exemple remplacés par des textes fictifs ([cases.replace]) : 13
- [x] `i18n` : clés lyxal_i18n connect.livestorm.name, connect.livestorm.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : DELETE /events/{id}/tags : attributes facultatif dans la description, attributs obligatoires gardés (écriture sans objet sinon) : title ; POST /events/{id}/tags : attributes facultatif dans la description, attributs obligatoires gardés (écriture sans objet sinon) : title ; event_get.include : liste sans explode lue comme un texte à virgules ; event_list.include : liste sans explode lue comme un texte à virgules ; event_list.page[number] : texte de la spécification lu comme un entier (réglages [inputs] integers) ; event_list.page[size] : texte de la spécification lu comme un entier (réglages [inputs] integers) ; event_person_list.page[number] : texte de la spécification lu comme un entier (réglages [inputs] integers) ; event_person_list.page[size] : texte de la spécification lu comme un entier (réglages [inputs] integers) ; event_session_list.include : liste sans explode lue comme un texte à virgules ; event_session_list.page[number] : texte de la spécification lu comme un entier (réglages [inputs] integers) ; event_session_list.page[size] : texte de la spécification lu comme un entier (réglages [inputs] integers) ; paramètre de requête page[number] ajouté à 1 lectures de liste (réglages [inputs.list_query] : non déclaré par la description) ; paramètre de requête page[size] ajouté à 1 lectures de liste (réglages [inputs.list_query] : non déclaré par la description) ; paramètre url_expires_in non repris (réglages [inputs] query_omitted) ; people_attribute_list.page[number] : texte de la spécification lu comme un entier (réglages [inputs] integers) ; people_attribute_list.page[size] : texte de la spécification lu comme un entier (réglages [inputs] integers) ; person_list.page[number] : texte de la spécification lu comme un entier (réglages [inputs] integers) ; person_list.page[size] : texte de la spécification lu comme un entier (réglages [inputs] integers) ; session_chat_message_list.include : liste sans explode lue comme un texte à virgules ; session_chat_message_list.page[number] : texte de la spécification lu comme un entier (réglages [inputs] integers) ; session_chat_message_list.page[size] : texte de la spécification lu comme un entier (réglages [inputs] integers) ; session_get.include : liste sans explode lue comme un texte à virgules ; session_list.page[number] : texte de la spécification lu comme un entier (réglages [inputs] integers) ; session_list.page[size] : texte de la spécification lu comme un entier (réglages [inputs] integers) ; session_person_list.include : liste sans explode lue comme un texte à virgules ; session_person_list.page[number] : texte de la spécification lu comme un entier (réglages [inputs] integers) ; session_person_list.page[size] : texte de la spécification lu comme un entier (réglages [inputs] integers) ; session_person_update.fields[].value : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; session_question_list.include : liste sans explode lue comme un texte à virgules ; session_question_list.page[number] : texte de la spécification lu comme un entier (réglages [inputs] integers) ; session_question_list.page[size] : texte de la spécification lu comme un entier (réglages [inputs] integers) ; session_recording_list.page[number] : texte de la spécification lu comme un entier (réglages [inputs] integers) ; session_recording_list.page[size] : texte de la spécification lu comme un entier (réglages [inputs] integers) ; user_list.page[number] : texte de la spécification lu comme un entier (réglages [inputs] integers) ; user_list.page[size] : texte de la spécification lu comme un entier (réglages [inputs] integers) ; webhook_list.page[number] : texte de la spécification lu comme un entier (réglages [inputs] integers) ; webhook_list.page[size] : texte de la spécification lu comme un entier (réglages [inputs] integers)
- [x] `license` : licence de la spécification : aucune licence déclarée par la référence : non recopiée dans le dépôt, lue pour les noms, chemins et schémas
- [x] `output` : 1 succès dont la description ne dit pas le contenu, rendus tels quels sauf une page HTML (output.format any) : ping_get
- [x] `polling` : déclencheurs polling proposés (opération de liste à réponse propre { items, cursor }, CONNECTORS.md §15) : session_list (filter[created_since], filter[updated_since])
- [x] `rate_limit` : débit déclaré : {"level": "connection", "per_second": 5} (documentation du service) et limites des réponses (4 Mio)
- [x] `secrets` : champs secrets retirés des réponses (output.redact) : /included/*/attributes/url (1), connection_link (31), password_key (31), url (2)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : event_create, event_delete, event_replace, event_tag_remove, event_update, session_delete, session_person_add, session_person_bulk_add, session_person_remove, session_person_remove_by_email, session_person_update, user_create, user_delete, webhook_delete
