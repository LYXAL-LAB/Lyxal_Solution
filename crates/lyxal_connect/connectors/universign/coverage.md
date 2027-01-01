# Couverture du connecteur `universign`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : Universign, version `1` (OpenAPI 3.0.3)
* Empreinte de la spécification : `sha256:61a5aaff991bf76f46148736b4d8b5b45104eb9e25366b269b006397e66eae09`
* Source : https://apps.universign.com/docs/api (référence publique lue le 2027-01-01 ; description écrite par Lyxal)
* Licence de la spécification : aucune : non recopiée dans le dépôt (empreinte dans coverage.md)
* Version du connecteur : `0.1.0`
* Opérations : 37 générées, 33 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `archives` | `archive_document_download` | `GET /v1/archives/{transaction_id}/documents/{document_id}/download` | read | — | json_pointer |
| `archives` | `archive_evidence_download` | `GET /v1/archives/{transaction_id}/requester-attestation` | read | — | json_pointer |
| `archives` | `archive_get` | `GET /v1/archives/{transaction_id}` | read | — | json_pointer |
| `archives` | `archive_list` | `GET /v1/archives` | read | cursor_param | json_pointer |
| `documents` | `document_add` | `POST /v1/transactions/{transaction_id}/documents` | write | — | json_pointer |
| `documents` | `document_delete` | `DELETE /v1/transactions/{transaction_id}/documents/{document_id}` | write | — | json_pointer |
| `documents` | `document_update` | `POST /v1/transactions/{transaction_id}/documents/{document_id}` | write | — | json_pointer |
| `documents` | `field_create` | `POST /v1/transactions/{transaction_id}/documents/{document_id}/fields` | write | — | json_pointer |
| `documents` | `field_delete` | `DELETE /v1/transactions/{transaction_id}/documents/{document_id}/fields/{field_id}` | write | — | json_pointer |
| `documents` | `field_update` | `POST /v1/transactions/{transaction_id}/documents/{document_id}/fields/{field_id}` | write | — | json_pointer |
| `documents` | `initials_fields_create` | `POST /v1/transactions/{transaction_id}/documents/{document_id}/initials-fields` | write | — | json_pointer |
| `participants` | `participant_editor_set` | `POST /v1/transactions/{transaction_id}/editions` | write | — | json_pointer |
| `participants` | `participant_message_list` | `GET /v1/transactions/{transaction_id}/participants/messages` | read | — | json_pointer |
| `participants` | `participant_message_mark_read` | `POST /v1/transactions/{transaction_id}/participants/messages/{message_id}` | write | — | json_pointer |
| `participants` | `participant_message_send` | `POST /v1/transactions/{transaction_id}/participants/messages` | write | — | json_pointer |
| `participants` | `participant_remind` | `POST /v1/transactions/{transaction_id}/participants/remind` | write | — | json_pointer |
| `participants` | `participant_reviewer_set` | `POST /v1/transactions/{transaction_id}/reviews` | write | — | json_pointer |
| `participants` | `participant_sequence_set` | `POST /v1/transactions/{transaction_id}/sequencing` | write | — | json_pointer |
| `participants` | `participant_set` | `POST /v1/transactions/{transaction_id}/participants` | write | — | json_pointer |
| `participants` | `participant_signer_set` | `POST /v1/transactions/{transaction_id}/signatures` | write | — | json_pointer |
| `templates` | `template_get` | `GET /v1/templates/{template_id}` | read | — | json_pointer |
| `templates` | `template_list` | `GET /v1/templates` | read | cursor_param | json_pointer |
| `transactions` | `transaction_cancel` | `POST /v1/transactions/{transaction_id}/cancel` | write | — | json_pointer |
| `transactions` | `transaction_create` | `POST /v1/transactions` | write | — | json_pointer |
| `transactions` | `transaction_create_full` | `POST /v1/transactions/full` | write | — | json_pointer |
| `transactions` | `transaction_document_download` | `GET /v1/transactions/{transaction_id}/archive/documents/{document_id}/download` | read | — | json_pointer |
| `transactions` | `transaction_evidence_download` | `GET /v1/transactions/{transaction_id}/requester-attestation` | read | — | json_pointer |
| `transactions` | `transaction_get` | `GET /v1/transactions/{transaction_id}` | read | — | json_pointer |
| `transactions` | `transaction_list` | `GET /v1/transactions` | read | cursor_param | json_pointer |
| `transactions` | `transaction_pause` | `POST /v1/transactions/{transaction_id}/pause` | write | — | json_pointer |
| `transactions` | `transaction_start` | `POST /v1/transactions/{transaction_id}/start` | write | — | json_pointer |
| `transactions` | `transaction_update` | `POST /v1/transactions/{transaction_id}` | write | — | json_pointer |
| `workspace` | `consumption_get` | `GET /v1/consumptions/summary` | read | — | json_pointer |
| `workspace` | `issuing_entity_get` | `GET /v1/issuing-entities/{id}` | read | — | json_pointer |
| `workspace` | `issuing_entity_list` | `GET /v1/issuing-entities` | read | cursor_param | json_pointer |
| `workspace` | `vault_get` | `GET /v1/vaults/{vault_id}` | read | — | json_pointer |
| `workspace` | `vault_list` | `GET /v1/vaults` | read | — | json_pointer |

Écrites à la main et gardées : `file_upload`, `transaction_changes`, `transaction_create_from_template`.

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `DELETE /v1/vaults/{vault_id}` | coffre d'archivage, à configurer dans Universign | réglages |
| `GET /v1/archives/{transaction_id}/captured-documents/{cdoc_id}/download` | pièce d'identité ou justificatif remis par un participant | réglages |
| `GET /v1/certificates/match` | recherche du certificat d'une personne par son identité | réglages |
| `GET /v1/events/report` | ancien chemin du relevé de consommation (consumption_get) | réglages |
| `GET /v1/sealers/{sealer_id}` | certificat d'un cachet, sans usage ici | réglages |
| `GET /v1/transactions/{transaction_id}/captured-documents/{cdoc_id}/download` | pièce d'identité ou justificatif remis par un participant | réglages |
| `POST /v1/api-keys` | rend une clé d'API | réglages |
| `POST /v1/archives/{transaction_id}/documents/{document_id}/revoke_download` | coupe l'accès des signataires à leurs documents : à décider dans Universign | réglages |
| `POST /v1/files` | écrite à la main (file_upload) : envoi d'un fichier en multipart/form-data | réglages |
| `POST /v1/id-validations` | vérification d'une pièce d'identité | réglages |
| `POST /v1/issuing-entities` | entité au nom de laquelle les demandes partent : à régler dans Universign | réglages |
| `POST /v1/issuing-entities/{id}` | entité au nom de laquelle les demandes partent : à régler dans Universign | réglages |
| `POST /v1/issuing-entities/{id}/activate` | entité au nom de laquelle les demandes partent : à régler dans Universign | réglages |
| `POST /v1/issuing-entities/{id}/deactivate` | entité au nom de laquelle les demandes partent : à régler dans Universign | réglages |
| `POST /v1/issuing-entities/{id}/retire` | entité au nom de laquelle les demandes partent : à régler dans Universign | réglages |
| `POST /v1/master-accounts/{msa_id}/workspaces` | création d'un espace de travail et de ses clés | réglages |
| `POST /v1/registrations` | enregistrement d'une identité pour un certificat | réglages |
| `POST /v1/sealers/{sealer_id}/sign-hash` | signe une empreinte avec le certificat de l'entreprise | réglages |
| `POST /v1/sealers/{sealer_id}/xades` | signe un fichier XML avec le certificat de l'entreprise | réglages |
| `POST /v1/seals` | appose un cachet au nom de l'entreprise, sans transaction | réglages |
| `POST /v1/timestamp/pades` | horodatage facturé d'un fichier, hors d'une transaction | réglages |
| `POST /v1/timestamp/rfc3161` | horodatage en ASN.1, hors d'une transaction | réglages |
| `POST /v1/transactions/template` | écrite à la main (transaction_create_from_template) : noms de champs composés, participants[id].email | réglages |
| `POST /v1/transactions/{transaction_id}/captures/{document_type}` | demande une pièce d'identité ou un justificatif à une personne : à régler dans Universign | réglages |
| `POST /v1/transactions/{transaction_id}/documents/{document_id}/revoke-download` | coupe l'accès des signataires à leurs documents : à décider dans Universign | réglages |
| `POST /v1/transactions/{transaction_id}/sealers/{seal_id}/authorize` | autorise un cachet qualifié avec le code PIN du certificat | réglages |
| `POST /v1/transactions/{transaction_id}/seals/{seal_id}` | appose un cachet au nom de l'entreprise | réglages |
| `POST /v1/vaults` | coffre d'archivage, à configurer dans Universign | réglages |
| `POST /v1/vaults/{vault_id}` | coffre d'archivage, à configurer dans Universign | réglages |
| `POST /v1/vaults/{vault_id}/config/namirial` | demande le mot de passe du coffre | réglages |
| `POST /v1/vaults/{vault_id}/deploy` | coffre d'archivage, à configurer dans Universign | réglages |
| `POST /v1/vaults/{vault_id}/undeploy` | coffre d'archivage, à configurer dans Universign | réglages |
| `POST /v1/webhook-endpoints` | webhooks signés en PS256, que le module ne sait pas vérifier | réglages |

## Écarts depuis la génération précédente

Première génération (version `0.1.0`, spécification `1`).

## Points à relire

- [x] `auth` : moyens bearer : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai transaction_list ; « qui suis-je » absent
- [x] `i18n` : clés lyxal_i18n connect.universign.name, connect.universign.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : participant_set.phone_number_type : règle phone déduite du nom ; transaction_create_full.documents[].content : contenu de fichier en Base64, 4000000 caractères au plus (réglages [inputs] base64_content) ; transaction_create_full.documents[].fields[].options : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; transaction_create_full.documents[].metadata : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; transaction_create_full.metadata : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; transaction_create_full.participants[].phone_number_type : règle phone déduite du nom
- [x] `license` : licence de la spécification : aucune : non recopiée dans le dépôt (empreinte dans coverage.md)
- [x] `output` : archive_document_download : réponse binaire, rendue { size, content_type, content_base64 } ; archive_evidence_download : réponse binaire, rendue { size, content_type, content_base64 } ; transaction_document_download : réponse binaire, rendue { size, content_type, content_base64 } ; transaction_evidence_download : réponse binaire, rendue { size, content_type, content_base64 }
- [x] `pagination` : vault_list : liste sans pagination reconnue (none)
- [x] `rate_limit` : débit déclaré : {"level": "connection", "per_second": 2} (documentation du service) et limites des réponses (4 Mio)
- [x] `secrets` : champs secrets retirés des réponses (output.redact) : url (20)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : document_delete, field_delete, participant_message_send, participant_remind, transaction_cancel, transaction_create_full, transaction_pause, transaction_start
