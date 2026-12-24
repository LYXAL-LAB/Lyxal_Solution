# Couverture du connecteur `jotform`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : Jotform API console • 54 operations excluding account login and logout, version `1.0.0` (OpenAPI 3.0.3)
* Empreinte de la spécification : `sha256:0efc459dc493d0d7670f82ab36f140790b1ab935505ab6efd15bea8161cbc230`
* Source : non notée
* Licence de la spécification : aucune licence déclarée par la description : non recopiée dans le dépôt, lue pour les noms, chemins et schémas
* Version du connecteur : `0.1.0`
* Opérations : 32 générées, 22 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `account` | `plan_get` | `GET /system/plan/{planName}` | read | — | success_code |
| `account` | `subuser_list` | `GET /user/subusers` | read | — | success_code |
| `account` | `user_history_list` | `GET /user/history` | read | — | success_code |
| `account` | `user_usage_get` | `GET /user/usage` | read | — | success_code |
| `forms` | `form_clone` | `POST /form/{formID}/clone` | write | — | success_code |
| `forms` | `form_create` | `PUT /user/forms` | write | — | success_code |
| `forms` | `form_delete` | `DELETE /form/{formID}` | write | — | success_code |
| `forms` | `form_file_list` | `GET /form/{formID}/files` | read | — | success_code |
| `forms` | `form_get` | `GET /form/{formID}` | read | — | success_code |
| `forms` | `form_list` | `GET /user/forms` | read | offset_limit | success_code |
| `forms` | `form_property_get` | `GET /form/{formID}/properties/{key}` | read | — | success_code |
| `forms` | `form_property_list` | `GET /form/{formID}/properties` | read | — | success_code |
| `forms` | `form_property_update` | `PUT /form/{formID}/properties` | write | — | success_code |
| `labels` | `label_create` | `POST /label` | write | — | success_code |
| `labels` | `label_delete` | `DELETE /label/{labelID}` | write | — | success_code |
| `labels` | `label_get` | `GET /label/{labelID}` | read | — | success_code |
| `labels` | `label_list` | `GET /user/labels` | read | — | success_code |
| `labels` | `label_resource_add` | `PUT /label/{labelID}/add-resources` | write | — | success_code |
| `labels` | `label_resource_list` | `GET /label/{labelID}/resources` | read | — | success_code |
| `labels` | `label_resource_remove` | `PUT /label/{labelID}/remove-resources` | write | — | success_code |
| `labels` | `label_update` | `PUT /label/{labelID}` | write | — | success_code |
| `questions` | `question_add` | `PUT /form/{formID}/questions` | write | — | success_code |
| `questions` | `question_delete` | `DELETE /form/{formID}/question/{qid}` | write | — | success_code |
| `questions` | `question_get` | `GET /form/{formID}/question/{qid}` | read | — | success_code |
| `questions` | `question_list` | `GET /form/{formID}/questions` | read | — | success_code |
| `reports` | `form_report_list` | `GET /form/{formID}/reports` | read | — | success_code |
| `reports` | `report_create` | `POST /form/{formID}/reports` | write | — | success_code |
| `reports` | `report_delete` | `DELETE /report/{reportID}` | write | — | success_code |
| `reports` | `report_get` | `GET /report/{reportID}` | read | — | success_code |
| `reports` | `report_list` | `GET /user/reports` | read | — | success_code |
| `submissions` | `submission_create` | `PUT /form/{formID}/submissions` | write | — | success_code |
| `submissions` | `submission_delete` | `DELETE /submission/{submissionID}` | write | — | success_code |

Écrites à la main et gardées : `form_submission_list`, `question_update`, `submission_get`, `submission_list`, `submission_update`, `user_whoami`.

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `DELETE /folder/{folderID}` | dossiers dépréciés au profit des étiquettes | réglages |
| `DELETE /form/{formID}/webhooks/{whid}` | demande un numéro que seule la liste des adresses de rappel donne | réglages |
| `GET /folder/{folderID}` | dossiers dépréciés au profit des étiquettes | réglages |
| `GET /form/{formID}/submissions` | écrite à la main (form_submission_list) : fichiers et signatures des répondants retirés | réglages |
| `GET /form/{formID}/webhooks` | rend les adresses de rappel, seule protection d'un webhook non signé | réglages |
| `GET /submission/{submissionID}` | écrite à la main (submission_get) : fichiers et signatures des répondants retirés | réglages |
| `GET /user` | écrite à la main (user_whoami) : seul le nom d'utilisateur est rendu | réglages |
| `GET /user/folders` | dossiers dépréciés au profit des étiquettes | réglages |
| `GET /user/settings` | réglages du compte entier : question et réponse de sécurité, adresses de rappel | réglages |
| `GET /user/submissions` | écrite à la main (submission_list) : fichiers et signatures des répondants retirés | réglages |
| `POST /folder` | dossiers dépréciés au profit des étiquettes | réglages |
| `POST /form` | variante en formulaire de form_create | réglages |
| `POST /form/{formID}/properties` | variante en formulaire de form_property_update | réglages |
| `POST /form/{formID}/question/{qid}` | écrite à la main (question_update) : formulaire à clés libres | réglages |
| `POST /form/{formID}/questions` | variante en formulaire de question_add | réglages |
| `POST /form/{formID}/submissions` | variante en formulaire de submission_create | réglages |
| `POST /form/{formID}/webhooks` | rend les adresses de rappel, seule protection d'un webhook non signé | réglages |
| `POST /submission/{submissionID}` | écrite à la main (submission_update) : formulaire à clés libres | réglages |
| `POST /user/forms` | variante en formulaire de form_create | réglages |
| `POST /user/settings` | rend les réglages du compte (question et réponse de sécurité, adresses de rappel) | réglages |
| `PUT /folder/{folderID}` | dossiers dépréciés au profit des étiquettes | réglages |
| `PUT /form` | doublon de form_create | réglages |

## Écarts depuis la génération précédente

Première génération (version `0.1.0`, spécification `1.0.0`).

## Points à relire

- [x] `auth` : moyens api_key_header : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai user_whoami ; « qui suis-je » user_whoami
- [x] `i18n` : clés lyxal_i18n connect.jotform.name, connect.jotform.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : form_create.properties : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; form_create.questions : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; form_list.limit : valeur par défaut 100 (réglages [inputs.defaults]) ; form_property_update.properties : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; label_resource_add.resources : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; label_resource_remove.resources : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; label_update.color : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; label_update.name : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; question_add.questions : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values)
- [x] `license` : licence de la spécification : aucune licence déclarée par la description : non recopiée dans le dépôt, lue pour les noms, chemins et schémas
- [x] `pagination` : form_file_list : liste sans pagination reconnue (none) ; form_get : liste sans pagination reconnue (none) ; form_property_get : liste sans pagination reconnue (none) ; form_property_list : liste sans pagination reconnue (none) ; form_report_list : liste sans pagination reconnue (none) ; label_get : liste sans pagination reconnue (none) ; label_list : liste sans pagination reconnue (none) ; label_resource_list : liste sans pagination reconnue (none) ; plan_get : liste sans pagination reconnue (none) ; question_get : liste sans pagination reconnue (none) ; question_list : liste sans pagination reconnue (none) ; report_get : liste sans pagination reconnue (none) ; report_list : liste sans pagination reconnue (none) ; subuser_list : liste sans pagination reconnue (none) ; user_history_list : liste sans pagination reconnue (none) ; user_usage_get : liste sans pagination reconnue (none)
- [x] `rate_limit` : débit déclaré : {"level": "connection", "per_second": 5} (documentation du service) et limites des réponses (4 Mio)
- [x] `secrets` : champs secrets retirés des réponses (output.redact) : accessToken (6), apiKey (6), password (6), secret (6), secretKey (6), token (6), transactionKey (6), url (1)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : form_delete, label_delete, question_delete, report_delete, submission_delete
