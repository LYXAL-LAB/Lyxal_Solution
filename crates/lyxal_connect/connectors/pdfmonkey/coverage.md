# Couverture du connecteur `pdfmonkey`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : PDFMonkey, version `1` (OpenAPI 3.0.3)
* Empreinte de la spécification : `sha256:2e15d97330763c4b856c97ade7acc190418b208d850c97c649123c950444a6a9`
* Source : https://pdfmonkey.io/docs/api (référence publique lue le 2027-01-01 ; description écrite par Lyxal)
* Licence de la spécification : aucune : non recopiée dans le dépôt (empreinte dans coverage.md)
* Version du connecteur : `0.1.0`
* Opérations : 22 générées, 0 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `documents` | `document_create` | `POST /documents` | write | — | http_status |
| `documents` | `document_delete` | `DELETE /documents/{id}` | write | — | http_status |
| `documents` | `document_get` | `GET /documents/{id}` | read | — | http_status |
| `documents` | `document_list` | `GET /document_cards` | read | page_token | http_status |
| `documents` | `document_status_get` | `GET /document_cards/{id}` | read | — | http_status |
| `documents` | `document_update` | `PUT /documents/{id}` | write | — | http_status |
| `snippets` | `snippet_create` | `POST /snippets` | write | — | http_status |
| `snippets` | `snippet_delete` | `DELETE /snippets/{id}` | write | — | http_status |
| `snippets` | `snippet_folder_create` | `POST /snippet_folders` | write | — | http_status |
| `snippets` | `snippet_folder_delete` | `DELETE /snippet_folders/{id}` | write | — | http_status |
| `snippets` | `snippet_folder_get` | `GET /snippet_folders/{id}` | read | — | http_status |
| `snippets` | `snippet_folder_list` | `GET /snippet_folders` | read | page_token | http_status |
| `snippets` | `snippet_folder_update` | `PUT /snippet_folders/{id}` | write | — | http_status |
| `snippets` | `snippet_get` | `GET /snippets/{id}` | read | — | http_status |
| `snippets` | `snippet_list` | `GET /snippets` | read | page_token | http_status |
| `snippets` | `snippet_update` | `PUT /snippets/{id}` | write | — | http_status |
| `templates` | `engine_list` | `GET /engines` | read | page_token | http_status |
| `templates` | `template_create` | `POST /document_templates` | write | — | http_status |
| `templates` | `template_delete` | `DELETE /document_templates/{id}` | write | — | http_status |
| `templates` | `template_get` | `GET /document_templates/{id}` | read | — | http_status |
| `templates` | `template_list` | `GET /document_template_cards` | read | page_token | http_status |
| `templates` | `template_update` | `PUT /document_templates/{id}` | write | — | http_status |

Écrites à la main et gardées : `account_whoami`, `document_changes`.

## Opérations exclues

Aucune.

## Écarts depuis la génération précédente

Première génération (version `0.1.0`, spécification `1`).

## Points à relire

- [x] `auth` : moyens bearer : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai account_whoami ; « qui suis-je » account_whoami
- [x] `core` : règle manquante du Core (signalée au CTO, non ajoutée) : uuid en texte (la règle uuid du Core n'accepte qu'un UUID natif) : remplacé par regex
- [x] `i18n` : clés lyxal_i18n connect.pdfmonkey.name, connect.pdfmonkey.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : document_create.document.payload : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; document_update.document.payload : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects)
- [x] `license` : licence de la spécification : aucune : non recopiée dans le dépôt (empreinte dans coverage.md)
- [x] `polling` : déclencheurs polling proposés (opération de liste à réponse propre { items, cursor }, CONNECTORS.md §15) : document_list (q[updated_since])
- [x] `rate_limit` : débit déclaré : {"level": "connection", "per_second": 2} (documentation du service) et limites des réponses (4 Mio)
- [x] `secrets` : champs secrets retirés des réponses (output.redact) : /document/meta (3), /document_card/meta (1), /document_cards/*/meta (1), auth_token (4), download_url (5), preview_url (8), public_share_link (5)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : document_delete, snippet_delete, snippet_folder_delete, template_delete
