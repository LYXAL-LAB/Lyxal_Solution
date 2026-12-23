# Couverture du connecteur `payfit`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : Partner API, version `1.0` (OpenAPI 3.0.0)
* Empreinte de la spécification : `sha256:06aad5ee7c6d04c8183d644ac40446104891229fdc53fa1f842d6168afc83648`
* Source : https://developers.payfit.io/openapi/partner-api.json (téléchargée le 2026-12-21, non recopiée)
* Licence de la spécification : aucune licence déclarée par la description : non recopiée dans le dépôt, lue pour les noms, chemins et schémas
* Version du connecteur : `0.1.1`
* Opérations : 29 générées, 3 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `absences` | `absence_cancel` | `DELETE /companies/{companyId}/absences/{absenceId}` | write | — | http_status |
| `absences` | `absence_create` | `POST /companies/{companyId}/absences` | write | — | http_status |
| `absences` | `absence_list` | `GET /companies/{companyId}/absences` | read | page_token | http_status |
| `collaborators` | `collaborator_create` | `POST /companies/{companyId}/collaborators` | write | — | http_status |
| `collaborators` | `collaborator_get` | `GET /companies/{companyId}/collaborators/{collaboratorId}` | read | — | http_status |
| `collaborators` | `collaborator_list` | `GET /companies/{companyId}/collaborators` | read | page_token | http_status |
| `collaborators` | `meal_voucher_list` | `GET /companies/{companyId}/collaborators/meal-vouchers` | read | page_token | http_status |
| `collaborators` | `payslip_get` | `GET /companies/{companyId}/collaborators/{collaboratorId}/contracts/{contractId}/payslips/{payslipId}` | read | — | http_status |
| `collaborators` | `payslip_list` | `GET /companies/{companyId}/collaborators/{collaboratorId}/payslips` | read | — | http_status |
| `collaborators` | `upcoming_net_pay_get` | `GET /companies/{companyId}/collaborators/{collaboratorId}/upcoming-net-pay` | read | — | http_status |
| `company` | `accounting_get` | `GET /companies/{companyId}/accounting` | read | — | http_status |
| `company` | `accounting_v2_get` | `GET /companies/{companyId}/accounting-v2` | read | — | http_status |
| `company` | `auto_enrolment_document_list` | `GET /companies/{companyId}/auto-enrolment-documents` | read | — | http_status |
| `company` | `company_fr_get` | `GET /companies-fr/{companyId}` | read | — | http_status |
| `company` | `company_get` | `GET /companies/{companyId}` | read | — | http_status |
| `company` | `document_get` | `GET /companies/{companyId}/documents/{documentId}` | read | — | http_status |
| `company` | `health_insurance_contract_list` | `GET /companies/{companyId}/health-insurance-contracts` | read | — | http_status |
| `company` | `income_tax_document_list` | `GET /companies/{companyId}/income-taxes-documents` | read | — | http_status |
| `company` | `payment_file_get` | `GET /companies/{companyId}/payment-files` | read | — | http_status |
| `company` | `payroll_status_get` | `GET /companies/{companyId}/payroll-status` | read | — | http_status |
| `company` | `provident_fund_contract_list` | `GET /companies/{companyId}/provident-fund-contracts` | read | — | http_status |
| `contracts` | `contract_create` | `POST /companies/{companyId}/collaborators/{collaboratorId}/contracts` | write | — | http_status |
| `contracts` | `contract_fr_get` | `GET /companies/{companyId}/contracts-fr/{contractId}` | read | — | http_status |
| `contracts` | `contract_fr_list` | `GET /companies/{companyId}/contracts-fr` | read | page_token | http_status |
| `contracts` | `contract_get` | `GET /companies/{companyId}/contracts/{contractId}` | read | — | http_status |
| `contracts` | `contract_health_insurance_update` | `PUT /companies/{companyId}/contracts-fr/{contractId}/health-insurance` | write | — | http_status |
| `contracts` | `contract_list` | `GET /companies/{companyId}/contracts` | read | page_token | http_status |
| `contracts` | `contract_provident_fund_update` | `PUT /companies/{companyId}/contracts-fr/{contractId}/provident-fund` | write | — | http_status |
| `contracts` | `contract_time_list` | `GET /companies/{companyId}/contracts/time` | read | page_token | http_status |

Écrites à la main et gardées : `company_whoami`.

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `POST /companies-fr/{companyId}/health-insurance-setup-sheets` | corps multipart/form-data : fonction propre ou encodeur à écrire à la main | automatique |
| `POST /companies/{companyId}/billing-declarations` | réservée aux partenaires PayFit (OAuth 2.0 partenaire non offert) | réglages |
| `POST /companies/{companyId}/contracts-fr/{contractId}/regularization` | réservée aux partenaires PayFit (OAuth 2.0 partenaire non offert) | réglages |

## Écarts depuis la génération précédente

Première génération (version `0.1.0`, spécification `1.0`).

## Points à relire

- [x] `auth` : moyens bearer : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai company_whoami ; « qui suis-je » company_whoami
- [x] `cases` : accounting_get : entrées du cas fixées par les réglages (date) ; accounting_v2_get : entrées du cas fixées par les réglages (date) ; auto_enrolment_document_list : exemple de réponse sans /documents : liste vide ajoutée au cas ; contract_time_list : entrées du cas fixées par les réglages (date) ; income_tax_document_list : exemple de réponse sans /documents : liste vide ajoutée au cas ; meal_voucher_list : entrées du cas fixées par les réglages (date) ; payment_file_get : entrées du cas fixées par les réglages (date) ; payroll_status_get : entrées du cas fixées par les réglages (date) ; textes d'exemple remplacés par des textes fictifs ([cases.replace]) : 5
- [x] `core` : règle manquante du Core (signalée au CTO, non ajoutée) : uuid en texte (la règle uuid du Core n'accepte qu'un UUID natif) : remplacé par regex
- [x] `errors` : absence_cancel : aucune forme d'erreur reconnue (http_status) ; absence_create : aucune forme d'erreur reconnue (http_status) ; absence_list : aucune forme d'erreur reconnue (http_status) ; accounting_get : aucune forme d'erreur reconnue (http_status) ; accounting_v2_get : aucune forme d'erreur reconnue (http_status) ; auto_enrolment_document_list : aucune forme d'erreur reconnue (http_status) ; collaborator_create : aucune forme d'erreur reconnue (http_status) ; collaborator_get : aucune forme d'erreur reconnue (http_status) ; collaborator_list : aucune forme d'erreur reconnue (http_status) ; company_fr_get : aucune forme d'erreur reconnue (http_status) ; company_get : aucune forme d'erreur reconnue (http_status) ; contract_create : aucune forme d'erreur reconnue (http_status) ; contract_fr_get : aucune forme d'erreur reconnue (http_status) ; contract_fr_list : aucune forme d'erreur reconnue (http_status) ; contract_get : aucune forme d'erreur reconnue (http_status) ; contract_health_insurance_update : aucune forme d'erreur reconnue (http_status) ; contract_list : aucune forme d'erreur reconnue (http_status) ; contract_provident_fund_update : aucune forme d'erreur reconnue (http_status) ; contract_time_list : aucune forme d'erreur reconnue (http_status) ; document_get : aucune forme d'erreur reconnue (http_status) ; health_insurance_contract_list : aucune forme d'erreur reconnue (http_status) ; income_tax_document_list : aucune forme d'erreur reconnue (http_status) ; meal_voucher_list : aucune forme d'erreur reconnue (http_status) ; payment_file_get : aucune forme d'erreur reconnue (http_status) ; payroll_status_get : aucune forme d'erreur reconnue (http_status) ; payslip_get : aucune forme d'erreur reconnue (http_status) ; payslip_list : aucune forme d'erreur reconnue (http_status) ; provident_fund_contract_list : aucune forme d'erreur reconnue (http_status) ; upcoming_net_pay_get : aucune forme d'erreur reconnue (http_status)
- [x] `excluded` : exclusions automatiques à confirmer (ou opérations à écrire à la main) : POST /companies-fr/{companyId}/health-insurance-setup-sheets
- [x] `i18n` : clés lyxal_i18n connect.payfit.name, connect.payfit.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `license` : licence de la spécification : aucune licence déclarée par la description : non recopiée dans le dépôt, lue pour les noms, chemins et schémas
- [x] `output` : GET /companies/{companyId}/accounting : réponse binaire, rendue { size, content_type, content_base64 } ; GET /companies/{companyId}/collaborators/{collaboratorId}/contracts/{contractId}/payslips/{payslipId} : réponse binaire, rendue { size, content_type, content_base64 } ; GET /companies/{companyId}/documents/{documentId} : réponse binaire, rendue { size, content_type, content_base64 } ; GET /companies/{companyId}/payment-files : réponse binaire, rendue { size, content_type, content_base64 }
- [x] `pagination` : auto_enrolment_document_list : liste sans pagination reconnue (none) ; health_insurance_contract_list : liste sans pagination reconnue (none) ; income_tax_document_list : liste sans pagination reconnue (none) ; payslip_list : liste sans pagination reconnue (none) ; provident_fund_contract_list : liste sans pagination reconnue (none)
- [x] `rate_limit` : débit déclaré : {"level": "connection", "per_second": 20} (documentation du service) et limites des réponses (4 Mio)
- [x] `scopes` : GET /companies/{companyId}/documents/{documentId} : 2 exigences alternatives, portées communes seules exigées
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : absence_cancel
