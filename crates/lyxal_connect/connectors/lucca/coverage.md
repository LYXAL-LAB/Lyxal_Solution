# Couverture du connecteur `lucca`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : Lucca API reference, version `2024-11-01` (OpenAPI 3.1.0)
* Empreinte de la spécification : `sha256:22ca8d6bfc5fd339b892ff36b5da3ec668f4fc546c8484b661af64b79b5857de`
* Source : https://developers.luccasoftware.com/openapi-specs/lucca-api@2024-11-01.json (version 2024-11-01, lue le 2026-12-21, exemple de secret de signature remplacé)
* Licence de la spécification : Apache 2.0 (déclarée par la description), recopiée avec le texte de la licence dans crates/lyxal_connect/specs/lucca/LICENSE ; modifiée : exemple de secret de signature d'un point d'arrivée remplacé par jeton-exemple
* Version du connecteur : `0.1.0`
* Opérations : 75 générées, 3 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `employee_attributes` | `employee_attribute_create` | `POST /lucca-api/employee-attributes` | write | — | http_status |
| `employee_attributes` | `employee_attribute_definition_create` | `POST /lucca-api/employee-attribute-definitions` | write | — | http_status |
| `employee_attributes` | `employee_attribute_definition_delete` | `DELETE /lucca-api/employee-attribute-definitions/{id}` | write | — | http_status |
| `employee_attributes` | `employee_attribute_definition_get` | `GET /lucca-api/employee-attribute-definitions/{id}` | read | — | http_status |
| `employee_attributes` | `employee_attribute_definition_list` | `GET /lucca-api/employee-attribute-definitions` | read | page_token | http_status |
| `employee_attributes` | `employee_attribute_definition_replace` | `PUT /lucca-api/employee-attribute-definitions/{id}` | write | — | http_status |
| `employee_attributes` | `employee_attribute_definition_update` | `PATCH /lucca-api/employee-attribute-definitions/{id}` | write | — | http_status |
| `employee_attributes` | `employee_attribute_delete` | `DELETE /lucca-api/employee-attributes/{id}` | write | — | http_status |
| `employee_attributes` | `employee_attribute_get` | `GET /lucca-api/employee-attributes/{id}` | read | — | http_status |
| `employee_attributes` | `employee_attribute_list` | `GET /lucca-api/employee-attributes` | read | page_token | http_status |
| `employee_attributes` | `employee_attribute_update` | `PATCH /lucca-api/employee-attributes/{id}` | write | — | http_status |
| `employees` | `employee_create` | `POST /lucca-api/employees` | write | — | http_status |
| `employees` | `employee_get` | `GET /lucca-api/employees/{id}` | read | — | http_status |
| `employees` | `employee_list` | `GET /lucca-api/employees` | read | page_token | http_status |
| `employees` | `employee_personal_record_get` | `GET /lucca-api/employee-personal-records/{id}` | read | — | http_status |
| `employees` | `employee_personal_record_list` | `GET /lucca-api/employee-personal-records` | read | page_token | http_status |
| `employees` | `employee_personal_record_update` | `PATCH /lucca-api/employee-personal-records/{id}` | write | — | http_status |
| `employees` | `employee_update` | `PATCH /lucca-api/employees/{id}` | write | — | http_status |
| `employments` | `employment_create` | `POST /lucca-api/employments` | write | — | http_status |
| `employments` | `employment_delete` | `DELETE /lucca-api/employments/{id}` | write | — | http_status |
| `employments` | `employment_get` | `GET /lucca-api/employments/{id}` | read | — | http_status |
| `employments` | `employment_list` | `GET /lucca-api/employments` | read | page_token | http_status |
| `employments` | `employment_template_get` | `GET /lucca-api/employment-templates/{id}` | read | — | http_status |
| `employments` | `employment_template_list` | `GET /lucca-api/employment-templates` | read | page_token | http_status |
| `employments` | `employment_update` | `PATCH /lucca-api/employments/{id}` | write | — | http_status |
| `employments` | `job_position_create` | `POST /lucca-api/job-positions` | write | — | http_status |
| `employments` | `job_position_delete` | `DELETE /lucca-api/job-positions/{id}` | write | — | http_status |
| `employments` | `job_position_get` | `GET /lucca-api/job-positions/{id}` | read | — | http_status |
| `employments` | `job_position_list` | `GET /lucca-api/job-positions` | read | page_token | http_status |
| `employments` | `job_position_update` | `PATCH /lucca-api/job-positions/{id}` | write | — | http_status |
| `employments` | `probationary_period_create` | `POST /lucca-api/probationary-periods` | write | — | http_status |
| `employments` | `probationary_period_delete` | `DELETE /lucca-api/probationary-periods/{id}` | write | — | http_status |
| `employments` | `probationary_period_get` | `GET /lucca-api/probationary-periods/{id}` | read | — | http_status |
| `employments` | `probationary_period_list` | `GET /lucca-api/probationary-periods` | read | page_token | http_status |
| `employments` | `probationary_period_update` | `PATCH /lucca-api/probationary-periods/{id}` | write | — | http_status |
| `files` | `file_get` | `GET /lucca-api/files/{id}` | read | — | http_status |
| `organization` | `business_establishment_get` | `GET /lucca-api/business-establishments/{id}` | read | — | http_status |
| `organization` | `business_establishment_list` | `GET /lucca-api/business-establishments` | read | page_token | http_status |
| `organization` | `department_create` | `POST /lucca-api/departments` | write | — | http_status |
| `organization` | `department_get` | `GET /lucca-api/departments/{id}` | read | — | http_status |
| `organization` | `department_list` | `GET /lucca-api/departments` | read | page_token | http_status |
| `organization` | `department_update` | `PATCH /lucca-api/departments/{id}` | write | — | http_status |
| `organization` | `legal_entity_get` | `GET /lucca-api/legal-entities/{id}` | read | — | http_status |
| `organization` | `legal_entity_list` | `GET /lucca-api/legal-entities` | read | page_token | http_status |
| `referentials` | `job_qualification_get` | `GET /lucca-api/job-qualifications/{id}` | read | — | http_status |
| `referentials` | `job_qualification_list` | `GET /lucca-api/job-qualifications` | read | page_token | http_status |
| `referentials` | `occupation_category_get` | `GET /lucca-api/occupation-categories/{id}` | read | — | http_status |
| `referentials` | `occupation_category_list` | `GET /lucca-api/occupation-categories` | read | page_token | http_status |
| `referentials` | `profession_get` | `GET /lucca-api/professions/{id}` | read | — | http_status |
| `referentials` | `profession_list` | `GET /lucca-api/professions` | read | page_token | http_status |
| `referentials` | `working_time_arrangement_get` | `GET /lucca-api/working-time-arrangements/{id}` | read | — | http_status |
| `referentials` | `working_time_arrangement_list` | `GET /lucca-api/working-time-arrangements` | read | next_url | http_status |
| `taxonomies` | `taxonomy_create` | `POST /lucca-api/taxonomies` | write | — | http_status |
| `taxonomies` | `taxonomy_delete` | `DELETE /lucca-api/taxonomies/{id}` | write | — | http_status |
| `taxonomies` | `taxonomy_get` | `GET /lucca-api/taxonomies/{id}` | read | — | http_status |
| `taxonomies` | `taxonomy_label_create` | `POST /lucca-api/taxonomy-labels` | write | — | http_status |
| `taxonomies` | `taxonomy_label_delete` | `DELETE /lucca-api/taxonomy-labels/{id}` | write | — | http_status |
| `taxonomies` | `taxonomy_label_get` | `GET /lucca-api/taxonomy-labels/{id}` | read | — | http_status |
| `taxonomies` | `taxonomy_label_list` | `GET /lucca-api/taxonomy-labels` | read | page_token | http_status |
| `taxonomies` | `taxonomy_label_replace` | `PUT /lucca-api/taxonomy-labels/{id}` | write | — | http_status |
| `taxonomies` | `taxonomy_label_update` | `PATCH /lucca-api/taxonomy-labels/{id}` | write | — | http_status |
| `taxonomies` | `taxonomy_list` | `GET /lucca-api/taxonomies` | read | page_token | http_status |
| `taxonomies` | `taxonomy_replace` | `PUT /lucca-api/taxonomies/{id}` | write | — | http_status |
| `taxonomies` | `taxonomy_update` | `PATCH /lucca-api/taxonomies/{id}` | write | — | http_status |
| `webhooks` | `event_get` | `GET /lucca-api/events/{id}` | read | — | http_status |
| `webhooks` | `event_list` | `GET /lucca-api/events` | read | next_url | http_status |
| `webhooks` | `webhook_delivery_attempt_get` | `GET /lucca-api/webhook-delivery-attempts/{id}` | read | — | http_status |
| `webhooks` | `webhook_delivery_attempt_list` | `GET /lucca-api/webhook-delivery-attempts` | read | next_url | http_status |
| `webhooks` | `webhook_delivery_create` | `POST /lucca-api/webhook-deliveries` | write | — | http_status |
| `webhooks` | `webhook_delivery_get` | `GET /lucca-api/webhook-deliveries/{id}` | read | — | http_status |
| `webhooks` | `webhook_delivery_list` | `GET /lucca-api/webhook-deliveries` | read | next_url | http_status |
| `webhooks` | `webhook_endpoint_delete` | `DELETE /lucca-api/webhook-endpoints/{id}` | write | — | http_status |
| `webhooks` | `webhook_endpoint_get` | `GET /lucca-api/webhook-endpoints/{id}` | read | — | http_status |
| `webhooks` | `webhook_endpoint_list` | `GET /lucca-api/webhook-endpoints` | read | next_url | http_status |
| `webhooks` | `webhook_endpoint_update` | `PATCH /lucca-api/webhook-endpoints/{id}` | write | — | http_status |

Écrites à la main et gardées : `account_whoami`.

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `GET /lucca-api/portraits/{id}` | dépréciée par la spécification | automatique |
| `POST /lucca-api/files` | corps multipart/form-data : fonction propre ou encodeur à écrire à la main | automatique |
| `POST /lucca-api/webhook-endpoints` | rend le secret de signature du point d'arrivée (secret) : jamais par la sortie d'une opération ; abonnement tenu en Rust à venir (ROADMAP) | réglages |

## Écarts depuis la génération précédente

Première génération (version `0.1.0`, spécification `2024-11-01`).

## Points à relire

- [x] `auth` : moyens oauth2_client_credentials : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai account_whoami ; « qui suis-je » account_whoami
- [x] `cases` : employee_attribute_definition_create : entrées du cas fixées par les réglages (id) ; textes d'exemple remplacés par des textes fictifs ([cases.replace]) : 6
- [x] `core` : règle manquante du Core (signalée au CTO, non ajoutée) : uuid en texte (la règle uuid du Core n'accepte qu'un UUID natif) : remplacé par regex
- [x] `errors` : business_establishment_get : aucune forme d'erreur reconnue (http_status) ; business_establishment_list : aucune forme d'erreur reconnue (http_status) ; department_create : aucune forme d'erreur reconnue (http_status) ; department_get : aucune forme d'erreur reconnue (http_status) ; department_list : aucune forme d'erreur reconnue (http_status) ; department_update : aucune forme d'erreur reconnue (http_status) ; employee_attribute_create : aucune forme d'erreur reconnue (http_status) ; employee_attribute_definition_create : aucune forme d'erreur reconnue (http_status) ; employee_attribute_definition_delete : aucune forme d'erreur reconnue (http_status) ; employee_attribute_definition_get : aucune forme d'erreur reconnue (http_status) ; employee_attribute_definition_list : aucune forme d'erreur reconnue (http_status) ; employee_attribute_definition_replace : aucune forme d'erreur reconnue (http_status) ; employee_attribute_definition_update : aucune forme d'erreur reconnue (http_status) ; employee_attribute_delete : aucune forme d'erreur reconnue (http_status) ; employee_attribute_get : aucune forme d'erreur reconnue (http_status) ; employee_attribute_list : aucune forme d'erreur reconnue (http_status) ; employee_attribute_update : aucune forme d'erreur reconnue (http_status) ; employee_create : aucune forme d'erreur reconnue (http_status) ; employee_get : aucune forme d'erreur reconnue (http_status) ; employee_list : aucune forme d'erreur reconnue (http_status) ; employee_personal_record_get : aucune forme d'erreur reconnue (http_status) ; employee_personal_record_list : aucune forme d'erreur reconnue (http_status) ; employee_personal_record_update : aucune forme d'erreur reconnue (http_status) ; employee_update : aucune forme d'erreur reconnue (http_status) ; employment_create : aucune forme d'erreur reconnue (http_status) ; employment_delete : aucune forme d'erreur reconnue (http_status) ; employment_get : aucune forme d'erreur reconnue (http_status) ; employment_list : aucune forme d'erreur reconnue (http_status) ; employment_template_get : aucune forme d'erreur reconnue (http_status) ; employment_template_list : aucune forme d'erreur reconnue (http_status) ; employment_update : aucune forme d'erreur reconnue (http_status) ; event_get : aucune forme d'erreur reconnue (http_status) ; event_list : aucune forme d'erreur reconnue (http_status) ; file_get : aucune forme d'erreur reconnue (http_status) ; job_position_create : aucune forme d'erreur reconnue (http_status) ; job_position_delete : aucune forme d'erreur reconnue (http_status) ; job_position_get : aucune forme d'erreur reconnue (http_status) ; job_position_list : aucune forme d'erreur reconnue (http_status) ; job_position_update : aucune forme d'erreur reconnue (http_status) ; job_qualification_get : aucune forme d'erreur reconnue (http_status) ; job_qualification_list : aucune forme d'erreur reconnue (http_status) ; legal_entity_get : aucune forme d'erreur reconnue (http_status) ; legal_entity_list : aucune forme d'erreur reconnue (http_status) ; occupation_category_get : aucune forme d'erreur reconnue (http_status) ; occupation_category_list : aucune forme d'erreur reconnue (http_status) ; probationary_period_create : aucune forme d'erreur reconnue (http_status) ; probationary_period_delete : aucune forme d'erreur reconnue (http_status) ; probationary_period_get : aucune forme d'erreur reconnue (http_status) ; probationary_period_list : aucune forme d'erreur reconnue (http_status) ; probationary_period_update : aucune forme d'erreur reconnue (http_status) ; profession_get : aucune forme d'erreur reconnue (http_status) ; profession_list : aucune forme d'erreur reconnue (http_status) ; taxonomy_create : aucune forme d'erreur reconnue (http_status) ; taxonomy_delete : aucune forme d'erreur reconnue (http_status) ; taxonomy_get : aucune forme d'erreur reconnue (http_status) ; taxonomy_label_create : aucune forme d'erreur reconnue (http_status) ; taxonomy_label_delete : aucune forme d'erreur reconnue (http_status) ; taxonomy_label_get : aucune forme d'erreur reconnue (http_status) ; taxonomy_label_list : aucune forme d'erreur reconnue (http_status) ; taxonomy_label_replace : aucune forme d'erreur reconnue (http_status) ; taxonomy_label_update : aucune forme d'erreur reconnue (http_status) ; taxonomy_list : aucune forme d'erreur reconnue (http_status) ; taxonomy_replace : aucune forme d'erreur reconnue (http_status) ; taxonomy_update : aucune forme d'erreur reconnue (http_status) ; webhook_delivery_attempt_get : aucune forme d'erreur reconnue (http_status) ; webhook_delivery_attempt_list : aucune forme d'erreur reconnue (http_status) ; webhook_delivery_create : aucune forme d'erreur reconnue (http_status) ; webhook_delivery_get : aucune forme d'erreur reconnue (http_status) ; webhook_delivery_list : aucune forme d'erreur reconnue (http_status) ; webhook_endpoint_delete : aucune forme d'erreur reconnue (http_status) ; webhook_endpoint_get : aucune forme d'erreur reconnue (http_status) ; webhook_endpoint_list : aucune forme d'erreur reconnue (http_status) ; webhook_endpoint_update : aucune forme d'erreur reconnue (http_status) ; working_time_arrangement_get : aucune forme d'erreur reconnue (http_status) ; working_time_arrangement_list : aucune forme d'erreur reconnue (http_status)
- [x] `excluded` : exclusions automatiques à confirmer (ou opérations à écrire à la main) : GET /lucca-api/portraits/{id}, POST /lucca-api/files
- [x] `i18n` : clés lyxal_i18n connect.lucca.name, connect.lucca.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : employee_attribute_create.value : plusieurs types : forme la plus large ; employee_attribute_create.value : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; employee_attribute_update.value : plusieurs types : forme la plus large ; employee_attribute_update.value : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; employee_create.portrait : objet dont toutes les propriétés sont en lecture seule, taille sérialisée bornée ; employee_list.applicable_employment_ends_on : oneOf : première forme retenue ; employee_update.portrait : objet dont toutes les propriétés sont en lecture seule, taille sérialisée bornée ; employment_list.end_date : oneOf : première forme retenue ; en-tête Accept-Encoding non repris (réglages [inputs] headers_omitted) ; event_list : en-tête Accept non repris (réservé ou nom refusé) ; file_get : en-tête Accept non repris (réservé ou nom refusé) ; job_position_list.ends_on : oneOf : première forme retenue
- [x] `license` : licence de la spécification : Apache 2.0 (déclarée par la description), recopiée avec le texte de la licence dans crates/lyxal_connect/specs/lucca/LICENSE ; modifiée : exemple de secret de signature d'un point d'arrivée remplacé par jeton-exemple
- [x] `rate_limit` : débit déclaré : {"level": "connection", "per_second": 10} (documentation du service) et limites des réponses (4 Mio)
- [x] `scopes` : DELETE /lucca-api/taxonomies/{id} : 2 exigences alternatives, portées communes seules exigées ; GET /lucca-api/business-establishments : 2 exigences alternatives, portées communes seules exigées ; GET /lucca-api/business-establishments/{id} : 2 exigences alternatives, portées communes seules exigées ; GET /lucca-api/departments : 2 exigences alternatives, portées communes seules exigées ; GET /lucca-api/departments/{id} : 2 exigences alternatives, portées communes seules exigées ; GET /lucca-api/employee-attribute-definitions : 2 exigences alternatives, portées communes seules exigées ; GET /lucca-api/employee-attribute-definitions/{id} : 2 exigences alternatives, portées communes seules exigées ; GET /lucca-api/employee-attributes : 2 exigences alternatives, portées communes seules exigées ; GET /lucca-api/employee-attributes/{id} : 2 exigences alternatives, portées communes seules exigées ; GET /lucca-api/employee-personal-records : 2 exigences alternatives, portées communes seules exigées ; GET /lucca-api/employee-personal-records/{id} : 2 exigences alternatives, portées communes seules exigées ; GET /lucca-api/employees : 2 exigences alternatives, portées communes seules exigées ; GET /lucca-api/employees/{id} : 2 exigences alternatives, portées communes seules exigées ; GET /lucca-api/employment-templates : 2 exigences alternatives, portées communes seules exigées ; GET /lucca-api/employment-templates/{id} : 2 exigences alternatives, portées communes seules exigées ; GET /lucca-api/employments : 2 exigences alternatives, portées communes seules exigées ; GET /lucca-api/employments/{id} : 2 exigences alternatives, portées communes seules exigées ; GET /lucca-api/files/{id} : 2 exigences alternatives, portées communes seules exigées ; GET /lucca-api/job-positions : 2 exigences alternatives, portées communes seules exigées ; GET /lucca-api/job-positions/{id} : 2 exigences alternatives, portées communes seules exigées ; GET /lucca-api/job-qualifications : 2 exigences alternatives, portées communes seules exigées ; GET /lucca-api/job-qualifications/{id} : 2 exigences alternatives, portées communes seules exigées ; GET /lucca-api/legal-entities : 2 exigences alternatives, portées communes seules exigées ; GET /lucca-api/legal-entities/{id} : 2 exigences alternatives, portées communes seules exigées ; GET /lucca-api/occupation-categories : 2 exigences alternatives, portées communes seules exigées ; GET /lucca-api/occupation-categories/{id} : 2 exigences alternatives, portées communes seules exigées ; GET /lucca-api/probationary-periods : 2 exigences alternatives, portées communes seules exigées ; GET /lucca-api/probationary-periods/{id} : 2 exigences alternatives, portées communes seules exigées ; GET /lucca-api/professions : 2 exigences alternatives, portées communes seules exigées ; GET /lucca-api/professions/{id} : 2 exigences alternatives, portées communes seules exigées ; GET /lucca-api/taxonomies : 4 exigences alternatives, portées communes seules exigées ; GET /lucca-api/taxonomies/{id} : 4 exigences alternatives, portées communes seules exigées ; GET /lucca-api/taxonomy-labels : 2 exigences alternatives, portées communes seules exigées ; GET /lucca-api/taxonomy-labels/{id} : 2 exigences alternatives, portées communes seules exigées ; GET /lucca-api/webhook-deliveries : 2 exigences alternatives, portées communes seules exigées ; GET /lucca-api/webhook-deliveries/{id} : 2 exigences alternatives, portées communes seules exigées ; GET /lucca-api/webhook-delivery-attempts : 2 exigences alternatives, portées communes seules exigées ; GET /lucca-api/webhook-delivery-attempts/{id} : 2 exigences alternatives, portées communes seules exigées ; GET /lucca-api/webhook-endpoints : 2 exigences alternatives, portées communes seules exigées ; GET /lucca-api/webhook-endpoints/{id} : 2 exigences alternatives, portées communes seules exigées ; PATCH /lucca-api/taxonomies/{id} : 2 exigences alternatives, portées communes seules exigées ; POST /lucca-api/taxonomies : 2 exigences alternatives, portées communes seules exigées ; PUT /lucca-api/taxonomies/{id} : 2 exigences alternatives, portées communes seules exigées ; moyen oauth2_client_credentials : 23 portées offertes à l'autorisation (offered_scopes), exigées par aucune opération
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : employee_attribute_definition_delete, employee_attribute_delete, employment_delete, job_position_delete, probationary_period_delete, taxonomy_delete, taxonomy_label_delete, webhook_endpoint_delete
