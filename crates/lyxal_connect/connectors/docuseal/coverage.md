# Couverture du connecteur `docuseal`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : DocuSeal API, version `1.0.0` (OpenAPI 3.1.0)
* Empreinte de la spécification : `sha256:ec9e4e72bb503a98700d08ded6df874eb782264941529bdd5703eecd3eb45c9e`
* Source : https://console.docuseal.com/openapi.yml (lue le 2027-01-01)
* Licence de la spécification : aucune : non recopiée dans le dépôt (empreinte dans coverage.md)
* Version du connecteur : `0.1.0`
* Opérations : 20 générées, 3 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `submissions` | `submission_archive` | `DELETE /submissions/{id}` | write | — | http_status |
| `submissions` | `submission_create` | `POST /submissions` | write | — | http_status |
| `submissions` | `submission_create_from_docx` | `POST /submissions/docx` | write | — | http_status |
| `submissions` | `submission_create_from_emails` | `POST /submissions/emails` | write | — | http_status |
| `submissions` | `submission_create_from_html` | `POST /submissions/html` | write | — | http_status |
| `submissions` | `submission_create_from_pdf` | `POST /submissions/pdf` | write | — | http_status |
| `submissions` | `submission_get` | `GET /submissions/{id}` | read | — | http_status |
| `submissions` | `submission_list` | `GET /submissions` | read | cursor_param | http_status |
| `submissions` | `submission_update` | `PUT /submissions/{id}` | write | — | http_status |
| `submitters` | `submitter_update` | `PUT /submitters/{id}` | write | — | http_status |
| `templates` | `template_archive` | `DELETE /templates/{id}` | write | — | http_status |
| `templates` | `template_clone` | `POST /templates/{id}/clone` | write | — | http_status |
| `templates` | `template_create_from_docx` | `POST /templates/docx` | write | — | http_status |
| `templates` | `template_create_from_html` | `POST /templates/html` | write | — | http_status |
| `templates` | `template_create_from_pdf` | `POST /templates/pdf` | write | — | http_status |
| `templates` | `template_documents_update` | `PUT /templates/{id}/documents` | write | — | http_status |
| `templates` | `template_get` | `GET /templates/{id}` | read | — | http_status |
| `templates` | `template_list` | `GET /templates` | read | cursor_param | http_status |
| `templates` | `template_merge` | `POST /templates/merge` | write | — | http_status |
| `templates` | `template_update` | `PUT /templates/{id}` | write | — | http_status |

Écrites à la main et gardées : `submitter_changes`, `submitter_get`, `submitter_list`.

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `GET /submissions/{id}/documents` | ne rend que des adresses de téléchargement signées : documents signés à prendre dans DocuSeal | réglages |
| `GET /submitters` | écrite à la main (submitter_list) : réponses sans image de signature ni fichier joint, aucun lien de signature | réglages |
| `GET /submitters/{id}` | écrite à la main (submitter_get) : réponses sans image de signature ni fichier joint, aucun lien de signature | réglages |

## Écarts depuis la génération précédente

Première génération (version `0.1.0`, spécification `1.0.0`).

## Points à relire

- [x] `auth` : moyens api_key_header : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai template_list ; « qui suis-je » absent
- [x] `cases` : textes d'exemple remplacés par des textes fictifs ([cases.replace]) : 2
- [x] `i18n` : clés lyxal_i18n connect.docuseal.name, connect.docuseal.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : POST /submissions : propriétés du corps non reprises (réglages [inputs.body_omitted]) : submitters/completed ; POST /submissions/docx : propriétés du corps non reprises (réglages [inputs.body_omitted]) : submitters/completed ; POST /submissions/html : propriétés du corps non reprises (réglages [inputs.body_omitted]) : submitters/completed ; POST /submissions/pdf : propriétés du corps non reprises (réglages [inputs.body_omitted]) : submitters/completed ; POST /templates/docx : propriétés du corps non reprises (réglages [inputs.body_omitted]) : shared_link ; POST /templates/html : propriétés du corps non reprises (réglages [inputs.body_omitted]) : shared_link ; POST /templates/merge : propriétés du corps non reprises (réglages [inputs.body_omitted]) : shared_link ; POST /templates/pdf : propriétés du corps non reprises (réglages [inputs.body_omitted]) : shared_link ; PUT /submitters/{id} : propriétés du corps non reprises (réglages [inputs.body_omitted]) : completed ; paramètre slug non repris (réglages [inputs] query_omitted) ; submission_create.submitters[].fields[].default_value : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; submission_create.submitters[].fields[].preferences : objet de plus de 4 niveaux, taille sérialisée bornée ; submission_create.submitters[].fields[].validation : objet de plus de 4 niveaux, taille sérialisée bornée ; submission_create.submitters[].metadata : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; submission_create.submitters[].phone : règle phone déduite du nom ; submission_create.submitters[].values : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; submission_create.variables : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; submission_create_from_docx.documents[].file : contenu de fichier en Base64, 4000000 caractères au plus (réglages [inputs] base64_content) ; submission_create_from_docx.submitters[].fields[].default_value : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; submission_create_from_docx.submitters[].fields[].preferences : objet de plus de 4 niveaux, taille sérialisée bornée ; submission_create_from_docx.submitters[].fields[].validation : objet de plus de 4 niveaux, taille sérialisée bornée ; submission_create_from_docx.submitters[].metadata : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; submission_create_from_docx.submitters[].phone : règle phone déduite du nom ; submission_create_from_docx.submitters[].values : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; submission_create_from_docx.variables : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; submission_create_from_html.documents[].html : longueur admise 1000000 (réglages [inputs.text_lengths]) ; submission_create_from_html.documents[].html_footer : longueur admise 100000 (réglages [inputs.text_lengths]) ; submission_create_from_html.documents[].html_header : longueur admise 100000 (réglages [inputs.text_lengths]) ; submission_create_from_html.submitters[].fields[].default_value : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; submission_create_from_html.submitters[].fields[].preferences : objet de plus de 4 niveaux, taille sérialisée bornée ; submission_create_from_html.submitters[].fields[].validation : objet de plus de 4 niveaux, taille sérialisée bornée ; submission_create_from_html.submitters[].metadata : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; submission_create_from_html.submitters[].phone : règle phone déduite du nom ; submission_create_from_html.submitters[].values : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; submission_create_from_pdf.documents[].fields[].areas[] : objet de plus de 4 niveaux, taille sérialisée bornée ; submission_create_from_pdf.documents[].file : contenu de fichier en Base64, 4000000 caractères au plus (réglages [inputs] base64_content) ; submission_create_from_pdf.submitters[].fields[].default_value : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; submission_create_from_pdf.submitters[].fields[].preferences : objet de plus de 4 niveaux, taille sérialisée bornée ; submission_create_from_pdf.submitters[].fields[].validation : objet de plus de 4 niveaux, taille sérialisée bornée ; submission_create_from_pdf.submitters[].metadata : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; submission_create_from_pdf.submitters[].phone : règle phone déduite du nom ; submission_create_from_pdf.submitters[].values : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; submission_list.before : non repris, contraire au curseur de la pagination ; submitter_update.fields[].default_value : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; submitter_update.fields[].preferences.mask : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; submitter_update.metadata : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; submitter_update.phone : règle phone déduite du nom ; submitter_update.values : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; template_create_from_docx.documents[].fields[].areas[] : objet de plus de 4 niveaux, taille sérialisée bornée ; template_create_from_docx.documents[].fields[].preferences : objet de plus de 4 niveaux, taille sérialisée bornée ; template_create_from_docx.documents[].fields[].validation : objet de plus de 4 niveaux, taille sérialisée bornée ; template_create_from_docx.documents[].file : contenu de fichier en Base64, 4000000 caractères au plus (réglages [inputs] base64_content) ; template_create_from_html.documents[].html : longueur admise 1000000 (réglages [inputs.text_lengths]) ; template_create_from_html.html : longueur admise 1000000 (réglages [inputs.text_lengths]) ; template_create_from_html.html_footer : longueur admise 100000 (réglages [inputs.text_lengths]) ; template_create_from_html.html_header : longueur admise 100000 (réglages [inputs.text_lengths]) ; template_create_from_pdf.documents[].fields[].areas[] : objet de plus de 4 niveaux, taille sérialisée bornée ; template_create_from_pdf.documents[].fields[].preferences : objet de plus de 4 niveaux, taille sérialisée bornée ; template_create_from_pdf.documents[].fields[].validation : objet de plus de 4 niveaux, taille sérialisée bornée ; template_create_from_pdf.documents[].file : contenu de fichier en Base64, 4000000 caractères au plus (réglages [inputs] base64_content) ; template_documents_update.documents[].file : contenu de fichier en Base64, 4000000 caractères au plus (réglages [inputs] base64_content) ; template_documents_update.documents[].html : longueur admise 1000000 (réglages [inputs.text_lengths]) ; template_list.before : non repris, contraire au curseur de la pagination
- [x] `license` : licence de la spécification : aucune : non recopiée dans le dépôt (empreinte dans coverage.md)
- [x] `rate_limit` : débit déclaré : {"level": "connection", "per_second": 2} (documentation du service) et limites des réponses (4 Mio)
- [x] `secrets` : champs secrets retirés des réponses (output.redact) : audit_log_url (3), combined_document_url (3), embed_src (6), preview_image_url (8), slug (17), url (11), values (8)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : submission_archive, submission_create, submission_create_from_docx, submission_create_from_emails, submission_create_from_html, submission_create_from_pdf, submission_update, submitter_update, template_archive
- [x] `webhooks` : webhooks lus (vérification, poignée de main et cycle de vie à écrire à la main, CONNECTORS.md §14) : formCompletedWebhook, formDeclinedWebhook, formStartedWebhook, formViewedWebhook, submissionArchivedWebhook, submissionCompletedWebhook, submissionCreatedWebhook, submissionExpiredWebhook, templateArchivedWebhook, templateCreatedWebhook, templateUpdatedWebhook
