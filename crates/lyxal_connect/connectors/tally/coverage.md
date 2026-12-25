# Couverture du connecteur `tally`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : OpenAPI, version `1.0.0` (OpenAPI 3.0.1)
* Empreinte de la spécification : `sha256:0e3598e784ff8c72c8c8cd8d848b5edfba05d44a12aabea5cdb2cf12b390ad4b`
* Source : non notée
* Licence de la spécification : la description nomme « MIT » sans en joindre le texte ni le titulaire : non recopiée dans le dépôt, lue pour les noms, chemins et schémas
* Version du connecteur : `0.1.0`
* Opérations : 28 générées, 10 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `analytics` | `form_dimensions_get` | `GET /forms/{formId}/analytics/dimensions` | read | — | http_status |
| `analytics` | `form_drop_off_get` | `GET /forms/{formId}/analytics/drop-off` | read | — | http_status |
| `analytics` | `form_metrics_get` | `GET /forms/{formId}/analytics/metrics` | read | — | http_status |
| `analytics` | `form_submission_counts_get` | `GET /forms/{formId}/analytics/submissions` | read | — | http_status |
| `analytics` | `form_visit_counts_get` | `GET /forms/{formId}/analytics/visits` | read | — | http_status |
| `forms` | `form_block_list` | `GET /forms/{formId}/blocks` | read | — | http_status |
| `forms` | `form_block_update` | `PATCH /forms/{formId}/blocks` | write | — | http_status |
| `forms` | `form_create` | `POST /forms` | write | — | http_status |
| `forms` | `form_delete` | `DELETE /forms/{formId}` | write | — | http_status |
| `forms` | `form_get` | `GET /forms/{formId}` | read | — | http_status |
| `forms` | `form_list` | `GET /forms` | read | page_number | http_status |
| `forms` | `form_question_list` | `GET /forms/{formId}/questions` | read | — | http_status |
| `forms` | `form_question_update` | `PATCH /forms/{formId}/questions/{questionId}` | write | — | http_status |
| `forms` | `form_update` | `PATCH /forms/{formId}` | write | — | http_status |
| `submissions` | `form_submission_delete` | `DELETE /forms/{formId}/submissions/{submissionId}` | write | — | http_status |
| `submissions` | `form_submission_get` | `GET /forms/{formId}/submissions/{submissionId}` | read | — | http_status |
| `submissions` | `form_submission_list` | `GET /forms/{formId}/submissions` | read | page_number | http_status |
| `webhooks` | `webhook_delete` | `DELETE /webhooks/{webhookId}` | write | — | http_status |
| `webhooks` | `webhook_list` | `GET /webhooks` | read | page_number | http_status |
| `workspaces` | `workspace_create` | `POST /workspaces` | write | — | http_status |
| `workspaces` | `workspace_delete` | `DELETE /workspaces/{workspaceId}` | write | — | http_status |
| `workspaces` | `workspace_folder_create` | `POST /workspaces/{workspaceId}/folders` | write | — | http_status |
| `workspaces` | `workspace_folder_delete` | `DELETE /workspaces/{workspaceId}/folders/{id}` | write | — | http_status |
| `workspaces` | `workspace_folder_list` | `GET /workspaces/{workspaceId}/folders` | read | — | http_status |
| `workspaces` | `workspace_folder_update` | `PATCH /workspaces/{workspaceId}/folders/{id}` | write | — | http_status |
| `workspaces` | `workspace_get` | `GET /workspaces/{workspaceId}` | read | — | http_status |
| `workspaces` | `workspace_list` | `GET /workspaces` | read | page_number | http_status |
| `workspaces` | `workspace_update` | `PATCH /workspaces/{workspaceId}` | write | — | http_status |

Écrites à la main et gardées : `user_whoami`.

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `DELETE /organizations/{organizationId}/invites/{inviteId}` | personnes et invitations de l'organisation : administration, dans Tally | réglages |
| `DELETE /organizations/{organizationId}/users/{userId}` | personnes et invitations de l'organisation : administration, dans Tally | réglages |
| `GET /organizations/{organizationId}/invites` | personnes et invitations de l'organisation : administration, dans Tally | réglages |
| `GET /organizations/{organizationId}/users` | personnes et invitations de l'organisation : administration, dans Tally | réglages |
| `GET /users/me` | écrite à la main (user_whoami) : seuls l'identifiant et le nom de la personne sont rendus | réglages |
| `GET /webhooks/{webhookId}/events` | rend l'adresse de rappel et les remises entières (réponses au formulaire, adresses des fichiers) | réglages |
| `PATCH /webhooks/{webhookId}` | reçoit l'adresse de rappel, le secret de signature et les en-têtes du webhook | réglages |
| `POST /organizations/{organizationId}/invites` | personnes et invitations de l'organisation : administration, dans Tally | réglages |
| `POST /webhooks` | reçoit l'adresse de rappel, le secret de signature et les en-têtes du webhook : à créer dans Tally, puis à saisir au point d'arrivée | réglages |
| `POST /webhooks/{webhookId}/events/{eventId}` | rejoue une remise lue par la liste des remises, exclue | réglages |

## Écarts depuis la génération précédente

Première génération (version `0.1.0`, spécification `1.0.0`).

## Points à relire

- [x] `auth` : moyens bearer : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai user_whoami ; « qui suis-je » user_whoami
- [x] `core` : règle manquante du Core (signalée au CTO, non ajoutée) : uuid en texte (la règle uuid du Core n'accepte qu'un UUID natif) : remplacé par regex
- [x] `i18n` : clés lyxal_i18n connect.tally.name, connect.tally.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : PATCH /forms/{formId} : propriétés du corps non reprises (réglages [inputs.body_omitted]) : settings/password ; PATCH /forms/{formId}/blocks : propriétés du corps non reprises (réglages [inputs.body_omitted]) : settings/password ; POST /forms : propriétés du corps non reprises (réglages [inputs.body_omitted]) : settings/password ; form_block_update.settings.redirectOnCompletion.mentions[].field : objet de plus de 4 niveaux, taille sérialisée bornée ; form_block_update.settings.respondentEmailBody.mentions[].field : objet de plus de 4 niveaux, taille sérialisée bornée ; form_block_update.settings.respondentEmailFromName.mentions[].field : objet de plus de 4 niveaux, taille sérialisée bornée ; form_block_update.settings.respondentEmailReplyTo.mentions[].field : objet de plus de 4 niveaux, taille sérialisée bornée ; form_block_update.settings.respondentEmailSubject.mentions[].field : objet de plus de 4 niveaux, taille sérialisée bornée ; form_block_update.settings.respondentEmailTo.mentions[].field : objet de plus de 4 niveaux, taille sérialisée bornée ; form_block_update.settings.selfEmailBody.mentions[].field : objet de plus de 4 niveaux, taille sérialisée bornée ; form_block_update.settings.selfEmailFromName.mentions[].field : objet de plus de 4 niveaux, taille sérialisée bornée ; form_block_update.settings.selfEmailReplyTo.mentions[].field : objet de plus de 4 niveaux, taille sérialisée bornée ; form_block_update.settings.selfEmailSubject.mentions[].field : objet de plus de 4 niveaux, taille sérialisée bornée ; form_block_update.settings.selfEmailTo.mentions[].field : objet de plus de 4 niveaux, taille sérialisée bornée ; form_block_update.settings.uniqueSubmissionKey.mentions[].field : objet de plus de 4 niveaux, taille sérialisée bornée ; form_create.settings.redirectOnCompletion.mentions[].field : objet de plus de 4 niveaux, taille sérialisée bornée ; form_create.settings.respondentEmailBody.mentions[].field : objet de plus de 4 niveaux, taille sérialisée bornée ; form_create.settings.respondentEmailFromName.mentions[].field : objet de plus de 4 niveaux, taille sérialisée bornée ; form_create.settings.respondentEmailReplyTo.mentions[].field : objet de plus de 4 niveaux, taille sérialisée bornée ; form_create.settings.respondentEmailSubject.mentions[].field : objet de plus de 4 niveaux, taille sérialisée bornée ; form_create.settings.respondentEmailTo.mentions[].field : objet de plus de 4 niveaux, taille sérialisée bornée ; form_create.settings.selfEmailBody.mentions[].field : objet de plus de 4 niveaux, taille sérialisée bornée ; form_create.settings.selfEmailFromName.mentions[].field : objet de plus de 4 niveaux, taille sérialisée bornée ; form_create.settings.selfEmailReplyTo.mentions[].field : objet de plus de 4 niveaux, taille sérialisée bornée ; form_create.settings.selfEmailSubject.mentions[].field : objet de plus de 4 niveaux, taille sérialisée bornée ; form_create.settings.selfEmailTo.mentions[].field : objet de plus de 4 niveaux, taille sérialisée bornée ; form_create.settings.uniqueSubmissionKey.mentions[].field : objet de plus de 4 niveaux, taille sérialisée bornée ; form_update.settings.redirectOnCompletion.mentions[].field : objet de plus de 4 niveaux, taille sérialisée bornée ; form_update.settings.respondentEmailBody.mentions[].field : objet de plus de 4 niveaux, taille sérialisée bornée ; form_update.settings.respondentEmailFromName.mentions[].field : objet de plus de 4 niveaux, taille sérialisée bornée ; form_update.settings.respondentEmailReplyTo.mentions[].field : objet de plus de 4 niveaux, taille sérialisée bornée ; form_update.settings.respondentEmailSubject.mentions[].field : objet de plus de 4 niveaux, taille sérialisée bornée ; form_update.settings.respondentEmailTo.mentions[].field : objet de plus de 4 niveaux, taille sérialisée bornée ; form_update.settings.selfEmailBody.mentions[].field : objet de plus de 4 niveaux, taille sérialisée bornée ; form_update.settings.selfEmailFromName.mentions[].field : objet de plus de 4 niveaux, taille sérialisée bornée ; form_update.settings.selfEmailReplyTo.mentions[].field : objet de plus de 4 niveaux, taille sérialisée bornée ; form_update.settings.selfEmailSubject.mentions[].field : objet de plus de 4 niveaux, taille sérialisée bornée ; form_update.settings.selfEmailTo.mentions[].field : objet de plus de 4 niveaux, taille sérialisée bornée ; form_update.settings.uniqueSubmissionKey.mentions[].field : objet de plus de 4 niveaux, taille sérialisée bornée
- [x] `license` : licence de la spécification : la description nomme « MIT » sans en joindre le texte ni le titulaire : non recopiée dans le dépôt, lue pour les noms, chemins et schémas
- [x] `output` : form_block_list : réponse entière (id, name à côté de blocks) ; form_drop_off_get : réponse entière (dataAvailableSince, hasConditionalLogic, shouldShowDataCutoffNotice, stats à côté de data) ; form_question_list : réponse entière (hasResponses à côté de questions)
- [x] `rate_limit` : débit déclaré : {"level": "connection", "per_second": 1} (documentation du service) et limites des réponses (4 Mio)
- [x] `secrets` : champs secrets retirés des réponses (output.redact) : /**/answer/*/url (2), formattedAnswer (2), httpHeaders (1), password (1), pdfUrl (2), previewUrl (2), signingSecret (1), url (1)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : form_block_update, form_create, form_delete, form_submission_delete, form_update, webhook_delete, workspace_delete, workspace_folder_delete
