# Couverture du connecteur `typeform`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : Typeform API, version `3.26.20` (OpenAPI 3.0.1)
* Empreinte de la spécification : `sha256:9f153be487e0b728667cc8a80a1efda320be91f38c5872e1ff36a8e0ca1c451d`
* Source : non notée
* Licence de la spécification : aucune licence déclarée par la description : non recopiée dans le dépôt, lue pour les noms, chemins et schémas
* Version du connecteur : `0.1.0`
* Opérations : 37 générées, 12 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `forms` | `form_create` | `POST /forms` | write | — | json_pointer |
| `forms` | `form_delete` | `DELETE /forms/{form_id}` | write | — | json_pointer |
| `forms` | `form_get` | `GET /forms/{form_id}` | read | — | json_pointer |
| `forms` | `form_list` | `GET /forms` | read | page_number | json_pointer |
| `forms` | `form_message_get` | `GET /forms/{form_id}/messages` | read | — | json_pointer |
| `forms` | `form_message_set` | `PUT /forms/{form_id}/messages` | write | — | json_pointer |
| `forms` | `form_replace` | `PUT /forms/{form_id}` | write | — | json_pointer |
| `forms` | `form_update` | `PATCH /forms/{form_id}` | write | — | json_pointer |
| `images` | `image_create` | `POST /images` | write | — | json_pointer |
| `images` | `image_delete` | `DELETE /images/{image_id}` | write | — | json_pointer |
| `images` | `image_get` | `GET /images/{image_id}` | read | — | json_pointer |
| `images` | `image_list` | `GET /images` | read | — | json_pointer |
| `responses` | `response_delete` | `DELETE /forms/{form_id}/responses` | write | — | json_pointer |
| `responses` | `response_list` | `GET /forms/{form_id}/responses` | read | cursor_param | json_pointer |
| `responses` | `response_search` | `POST /forms/{form_id}/responses/search` | read | — | json_pointer |
| `themes` | `theme_create` | `POST /themes` | write | — | json_pointer |
| `themes` | `theme_delete` | `DELETE /themes/{theme_id}` | write | — | json_pointer |
| `themes` | `theme_get` | `GET /themes/{theme_id}` | read | — | json_pointer |
| `themes` | `theme_list` | `GET /themes` | read | page_number | json_pointer |
| `themes` | `theme_replace` | `PUT /themes/{theme_id}` | write | — | json_pointer |
| `themes` | `theme_update` | `PATCH /themes/{theme_id}` | write | — | json_pointer |
| `translations` | `translation_auto_create` | `POST /forms/{form_id}/translations/{language}/auto` | write | — | json_pointer |
| `translations` | `translation_delete` | `DELETE /forms/{form_id}/translations/{language}` | write | — | json_pointer |
| `translations` | `translation_get` | `GET /forms/{form_id}/translations/{language}` | read | — | json_pointer |
| `translations` | `translation_set` | `PUT /forms/{form_id}/translations/{language}` | write | — | json_pointer |
| `translations` | `translation_source_get` | `GET /forms/{form_id}/translations/main` | read | — | json_pointer |
| `translations` | `translation_status_get` | `GET /forms/{form_id}/translations/status` | read | — | json_pointer |
| `webhooks` | `webhook_delete` | `DELETE /forms/{form_id}/webhooks/{tag}` | write | — | json_pointer |
| `webhooks` | `webhook_get` | `GET /forms/{form_id}/webhooks/{tag}` | read | — | json_pointer |
| `webhooks` | `webhook_list` | `GET /forms/{form_id}/webhooks` | read | — | json_pointer |
| `workspaces` | `account_workspace_create` | `POST /accounts/{account_id}/workspaces` | write | — | json_pointer |
| `workspaces` | `account_workspace_list` | `GET /accounts/{account_id}/workspaces` | read | page_number | json_pointer |
| `workspaces` | `workspace_create` | `POST /workspaces` | write | — | json_pointer |
| `workspaces` | `workspace_delete` | `DELETE /workspaces/{workspace_id}` | write | — | json_pointer |
| `workspaces` | `workspace_get` | `GET /workspaces/{workspace_id}` | read | — | json_pointer |
| `workspaces` | `workspace_list` | `GET /workspaces` | read | page_number | json_pointer |
| `workspaces` | `workspace_update` | `PATCH /workspaces/{workspace_id}` | write | — | json_pointer |

Écrites à la main et gardées : `account_whoami`.

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `GET /forms/{form_id}/responses/files` | archive binaire de tous les fichiers envoyés par les répondants (téléchargement par Rust à venir) | réglages |
| `GET /forms/{form_id}/responses/{response_id}/fields/{field_id}/files/{filename}` | fichier binaire envoyé par un répondant (téléchargement par Rust à venir) | réglages |
| `GET /images/{image_id}/background/{size}` | contenu binaire de l'image (adresse src de la fiche) | réglages |
| `GET /images/{image_id}/choice/{size}` | contenu binaire de l'image (adresse src de la fiche) | réglages |
| `GET /images/{image_id}/image/{size}` | contenu binaire de l'image (adresse src de la fiche) | réglages |
| `GET /media/audios/{id}/master` | rend une adresse de téléchargement signée (enregistrement d'un répondant) | réglages |
| `GET /media/videos/{id}/master` | rend une adresse de téléchargement signée (enregistrement d'un répondant) | réglages |
| `POST /media/audios/{id}/master` | rend une adresse de téléchargement signée (enregistrement d'un répondant) | réglages |
| `POST /media/videos` | rend une adresse de téléversement signée | réglages |
| `POST /media/videos/list` | rend des jetons de lecture et des adresses signées (vidéos des répondants) | réglages |
| `POST /media/videos/{id}/master` | rend une adresse de téléchargement signée (enregistrement d'un répondant) | réglages |
| `PUT /forms/{form_id}/webhooks/{tag}` | reçoit et rend le secret de signature du webhook | réglages |

## Écarts depuis la génération précédente

Version `0.1.1` (spécification `3.26.20`) : ajouts ou modifications compatibles.
* Modifiées : `form_create`, `form_replace`, `image_create`, `image_get`, `response_delete`

## Points à relire

- [x] `auth` : moyens bearer, oauth2_code : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai account_whoami ; « qui suis-je » account_whoami
- [x] `cases` : form_create : entrées du cas fixées par les réglages (fields, settings, title, variables) ; form_replace : entrées du cas fixées par les réglages (fields, settings, title, variables) ; response_list : entrées du cas fixées par les réglages (answered_fields, fields, page_size, response_type) ; textes d'exemple remplacés par des textes fictifs ([cases.replace]) : 4
- [x] `effects` : POST /forms/{form_id}/responses/search : effet read imposé par les réglages
- [x] `i18n` : clés lyxal_i18n connect.typeform.name, connect.typeform.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : DELETE /forms/{form_id} : paramètre de chemin form_id sans schéma, lu comme un texte ; DELETE /forms/{form_id}/responses : paramètre de chemin form_id sans schéma, lu comme un texte ; DELETE /forms/{form_id}/webhooks/{tag} : paramètre de chemin form_id sans schéma, lu comme un texte ; GET /forms/{form_id} : paramètre de chemin form_id sans schéma, lu comme un texte ; GET /forms/{form_id}/messages : paramètre de chemin form_id sans schéma, lu comme un texte ; GET /forms/{form_id}/responses : paramètre de chemin form_id sans schéma, lu comme un texte ; GET /forms/{form_id}/webhooks : paramètre de chemin form_id sans schéma, lu comme un texte ; GET /forms/{form_id}/webhooks/{tag} : paramètre de chemin form_id sans schéma, lu comme un texte ; PATCH /forms/{form_id} : paramètre de chemin form_id sans schéma, lu comme un texte ; POST /forms/{form_id}/responses/search : paramètre de chemin form_id sans schéma, lu comme un texte ; PUT /forms/{form_id} : paramètre de chemin form_id sans schéma, lu comme un texte ; PUT /forms/{form_id}/messages : paramètre de chemin form_id sans schéma, lu comme un texte ; account_workspace_list.page_size : valeur par défaut 200 (réglages [inputs.defaults]) ; form_create.fields[].layout.attachment.properties : objet de plus de 4 niveaux, taille sérialisée bornée ; form_create.fields[].layout.viewport_overrides.large : objet de plus de 4 niveaux, taille sérialisée bornée ; form_create.fields[].layout.viewport_overrides.small : objet de plus de 4 niveaux, taille sérialisée bornée ; form_create.fields[].media[].properties : objet de plus de 4 niveaux, taille sérialisée bornée ; form_create.fields[].properties.availability.friday[] : objet de plus de 4 niveaux, taille sérialisée bornée ; form_create.fields[].properties.availability.monday[] : objet de plus de 4 niveaux, taille sérialisée bornée ; form_create.fields[].properties.availability.saturday[] : objet de plus de 4 niveaux, taille sérialisée bornée ; form_create.fields[].properties.availability.sunday[] : objet de plus de 4 niveaux, taille sérialisée bornée ; form_create.fields[].properties.availability.thursday[] : objet de plus de 4 niveaux, taille sérialisée bornée ; form_create.fields[].properties.availability.tuesday[] : objet de plus de 4 niveaux, taille sérialisée bornée ; form_create.fields[].properties.availability.wednesday[] : objet de plus de 4 niveaux, taille sérialisée bornée ; form_create.fields[].properties.choices[] : objet de plus de 4 niveaux, taille sérialisée bornée ; form_create.fields[].properties.default_country_code : règle country_code_iso2 déduite du nom ; form_create.fields[].properties.event.duration : objet de plus de 4 niveaux, taille sérialisée bornée ; form_create.logic[].actions[].condition : objet de plus de 4 niveaux, taille sérialisée bornée ; form_create.logic[].actions[].details : objet de plus de 4 niveaux, taille sérialisée bornée ; form_create.thankyou_screens[].layout.attachment.properties : objet de plus de 4 niveaux, taille sérialisée bornée ; form_create.thankyou_screens[].layout.viewport_overrides.large : objet de plus de 4 niveaux, taille sérialisée bornée ; form_create.thankyou_screens[].layout.viewport_overrides.small : objet de plus de 4 niveaux, taille sérialisée bornée ; form_create.variables : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; form_create.welcome_screens[].layout.attachment.properties : objet de plus de 4 niveaux, taille sérialisée bornée ; form_create.welcome_screens[].layout.viewport_overrides.large : objet de plus de 4 niveaux, taille sérialisée bornée ; form_create.welcome_screens[].layout.viewport_overrides.small : objet de plus de 4 niveaux, taille sérialisée bornée ; form_list.page_size : valeur par défaut 200 (réglages [inputs.defaults]) ; form_replace.fields[].layout.attachment.properties : objet de plus de 4 niveaux, taille sérialisée bornée ; form_replace.fields[].layout.viewport_overrides.large : objet de plus de 4 niveaux, taille sérialisée bornée ; form_replace.fields[].layout.viewport_overrides.small : objet de plus de 4 niveaux, taille sérialisée bornée ; form_replace.fields[].media[].properties : objet de plus de 4 niveaux, taille sérialisée bornée ; form_replace.fields[].properties.availability.friday[] : objet de plus de 4 niveaux, taille sérialisée bornée ; form_replace.fields[].properties.availability.monday[] : objet de plus de 4 niveaux, taille sérialisée bornée ; form_replace.fields[].properties.availability.saturday[] : objet de plus de 4 niveaux, taille sérialisée bornée ; form_replace.fields[].properties.availability.sunday[] : objet de plus de 4 niveaux, taille sérialisée bornée ; form_replace.fields[].properties.availability.thursday[] : objet de plus de 4 niveaux, taille sérialisée bornée ; form_replace.fields[].properties.availability.tuesday[] : objet de plus de 4 niveaux, taille sérialisée bornée ; form_replace.fields[].properties.availability.wednesday[] : objet de plus de 4 niveaux, taille sérialisée bornée ; form_replace.fields[].properties.choices[] : objet de plus de 4 niveaux, taille sérialisée bornée ; form_replace.fields[].properties.default_country_code : règle country_code_iso2 déduite du nom ; form_replace.fields[].properties.event.duration : objet de plus de 4 niveaux, taille sérialisée bornée ; form_replace.logic[].actions[].condition : objet de plus de 4 niveaux, taille sérialisée bornée ; form_replace.logic[].actions[].details : objet de plus de 4 niveaux, taille sérialisée bornée ; form_replace.thankyou_screens[].layout.attachment.properties : objet de plus de 4 niveaux, taille sérialisée bornée ; form_replace.thankyou_screens[].layout.viewport_overrides.large : objet de plus de 4 niveaux, taille sérialisée bornée ; form_replace.thankyou_screens[].layout.viewport_overrides.small : objet de plus de 4 niveaux, taille sérialisée bornée ; form_replace.variables : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; form_replace.welcome_screens[].layout.attachment.properties : objet de plus de 4 niveaux, taille sérialisée bornée ; form_replace.welcome_screens[].layout.viewport_overrides.large : objet de plus de 4 niveaux, taille sérialisée bornée ; form_replace.welcome_screens[].layout.viewport_overrides.small : objet de plus de 4 niveaux, taille sérialisée bornée ; form_update.body[].value : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; image_create.image : contenu de fichier en Base64, 4000000 caractères au plus (réglages [inputs] base64_content) ; paramètre after non repris (réglages [inputs] query_omitted) ; paramètre completed non repris (réglages [inputs] query_omitted) ; paramètre sort non repris (réglages [inputs] query_omitted) ; response_list.answered_fields : liste sans explode lue comme un texte à virgules ; response_list.fields : liste sans explode lue comme un texte à virgules ; response_list.response_type : liste sans explode lue comme un texte à virgules ; response_search.filter_group.filters[].value : oneOf : forme la plus large (taille sérialisée bornée) ; theme_list.page_size : valeur par défaut 200 (réglages [inputs.defaults]) ; translation_set.fields[].layout.attachment.properties : objet de plus de 4 niveaux, taille sérialisée bornée ; translation_set.fields[].properties.choices[] : objet de plus de 4 niveaux, taille sérialisée bornée ; translation_set.thankyou_screens[].layout.attachment.properties : objet de plus de 4 niveaux, taille sérialisée bornée ; translation_set.welcome_screens[].layout.attachment.properties : objet de plus de 4 niveaux, taille sérialisée bornée ; workspace_list.page_size : valeur par défaut 200 (réglages [inputs.defaults]) ; workspace_update.body[].value : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée)
- [x] `license` : licence de la spécification : aucune licence déclarée par la description : non recopiée dans le dépôt, lue pour les noms, chemins et schémas
- [x] `output` : 5 succès dont la description ne dit pas le contenu, rendus tels quels sauf une page HTML (output.format any) : form_create, form_replace, image_create, image_get, response_delete
- [x] `pagination` : translation_status_get : liste sans pagination reconnue (none) ; webhook_list : liste sans pagination reconnue (none)
- [x] `polling` : déclencheurs polling proposés (opération de liste à réponse propre { items, cursor }, CONNECTORS.md §15) : response_list (since)
- [x] `rate_limit` : débit déclaré : {"level": "connection", "per_second": 2} (documentation du service) et limites des réponses (4 Mio)
- [x] `secrets` : champs au nom secret acceptés avec leur raison ([secrets.exceptions]) : token ; champs secrets retirés des réponses (output.redact) : audio_url (2), file_url (2), file_urls (2), secret (2), url (2), video_url (2)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : form_delete, image_delete, response_delete, theme_delete, translation_delete, webhook_delete, workspace_delete, workspace_update
