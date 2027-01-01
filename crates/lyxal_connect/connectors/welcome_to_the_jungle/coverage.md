# Couverture du connecteur `welcome_to_the_jungle`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : Welcome to the Jungle, version `1` (OpenAPI 3.0.3)
* Empreinte de la spécification : `sha256:deece6a9425b228a979c85d1a66bd907d601371c9f931ba8e55a47f6618d36ca`
* Source : https://developers.welcomekit.co/llms.txt (pages lues le 2026-12-30)
* Licence de la spécification : aucune : non recopiée dans le dépôt (empreinte dans coverage.md), lue pour les noms, chemins et champs
* Version du connecteur : `0.1.0`
* Opérations : 32 générées, 3 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `candidates` | `candidate_create` | `POST /candidates` | write | — | json_pointer |
| `candidates` | `candidate_get` | `GET /candidates/{reference}` | read | — | json_pointer |
| `candidates` | `candidate_list` | `GET /candidates` | read | page_number | json_pointer |
| `candidates` | `candidate_update` | `PUT /candidates/{reference}` | write | — | json_pointer |
| `candidates` | `comment_create` | `POST /comments` | write | — | json_pointer |
| `candidates` | `document_create` | `POST /documents` | write | — | json_pointer |
| `candidates` | `document_list` | `GET /documents` | read | page_number | json_pointer |
| `candidates` | `email_create` | `POST /emails` | write | — | json_pointer |
| `candidates` | `email_list` | `GET /emails` | read | page_number | json_pointer |
| `candidates` | `move_list` | `GET /moves` | read | page_number | json_pointer |
| `candidates` | `user_current_get` | `GET /users/current` | read | — | json_pointer |
| `company` | `image_list` | `GET /images` | read | page_number | json_pointer |
| `company` | `organization_get` | `GET /organizations/{reference}` | read | — | json_pointer |
| `company` | `sector_list` | `GET /sectors` | read | page_number | json_pointer |
| `company` | `tool_list` | `GET /tools` | read | page_number | json_pointer |
| `company` | `video_list` | `GET /videos` | read | page_number | json_pointer |
| `jobs` | `department_create` | `POST /departments` | write | — | json_pointer |
| `jobs` | `department_get` | `GET /departments/{id}` | read | — | json_pointer |
| `jobs` | `department_list` | `GET /departments` | read | page_number | json_pointer |
| `jobs` | `department_update` | `PUT /departments/{id}` | write | — | json_pointer |
| `jobs` | `job_create` | `POST /jobs` | write | — | json_pointer |
| `jobs` | `job_dependency_list` | `GET /jobs/dependencies` | read | — | json_pointer |
| `jobs` | `job_get` | `GET /jobs/{reference}` | read | — | json_pointer |
| `jobs` | `job_list` | `GET /jobs` | read | page_number | json_pointer |
| `jobs` | `job_status_update` | `PUT /jobs/{reference}/update_status` | write | — | json_pointer |
| `jobs` | `job_update` | `PUT /jobs/{reference}` | write | — | json_pointer |
| `jobs` | `language_list` | `GET /languages` | read | page_number | json_pointer |
| `jobs` | `office_create` | `POST /offices` | write | — | json_pointer |
| `jobs` | `office_get` | `GET /offices/{id}` | read | — | json_pointer |
| `jobs` | `office_list` | `GET /offices` | read | page_number | json_pointer |
| `jobs` | `office_update` | `PUT /offices/{id}` | write | — | json_pointer |
| `jobs` | `profession_list` | `GET /professions` | read | page_number | json_pointer |

Écrites à la main et gardées : `candidate_changes`.

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `GET /cms/articles/all` | réservée aux partenaires de Welcome to the Jungle (portées cms_*) | réglages |
| `GET /jobs/all` | réservée aux partenaires de Welcome to the Jungle (portée su_jobs_r) | réglages |
| `GET /organizations` | réservée aux partenaires de Welcome to the Jungle (portée su_organizations_r) | réglages |

## Écarts depuis la génération précédente

Version `0.1.1` (spécification `1`) : ajouts ou modifications compatibles.
* Modifiées : `candidate_create`, `candidate_get`, `candidate_list`, `candidate_update`, `document_create`, `document_list`, `email_create`, `user_current_get`

## Points à relire

- [x] `auth` : moyens bearer : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai user_current_get ; « qui suis-je » absent
- [x] `cases` : candidate_create : entrées du cas fixées par les réglages (job_stage_id) ; job_create : entrées du cas fixées par les réglages (salary_max, salary_min) ; job_update : entrées du cas fixées par les réglages (offices, salary_max, salary_min)
- [x] `i18n` : clés lyxal_i18n connect.welcome_to_the_jungle.name, connect.welcome_to_the_jungle.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `license` : licence de la spécification : aucune : non recopiée dans le dépôt (empreinte dans coverage.md), lue pour les noms, chemins et champs
- [x] `pagination` : 12 listes sans maximum connu de taille de page, terminées sur une page vide : candidate_list, department_list, document_list, email_list, image_list, job_list, move_list, office_list, profession_list, sector_list, tool_list, video_list
- [x] `rate_limit` : débit déclaré : {"level": "connection", "per_second": 2} (documentation du service) et limites des réponses (4 Mio)
- [x] `secrets` : champs secrets retirés des réponses (output.redact) : avatar_url (5), file_url (3), portfolio_url (4), resume_url (4)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : email_create, job_create, job_status_update, job_update
