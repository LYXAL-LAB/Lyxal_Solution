# Couverture du connecteur `chorus_pro`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : AIFE - Chorus Pro - Factures, version `1.0.0` (Swagger 2.0 (converti))
* Empreinte de la spécification : `sha256:cd3b65592673fc39d22c3bff1db6739eb1ea39483224f3f3ed5672e253c7d616`
* Source : https://raw.githubusercontent.com/betagouv/api_gouv_swaggers/main/swaggers/api-chorus-pro.json (version 1.0.0, téléchargée le 2026-12-23, non recopiée)
* Licence de la spécification : aucune licence déclarée par la description ni par le dépôt : non recopiée dans le dépôt, lue pour les noms, chemins et schémas
* Version du connecteur : `0.1.1`
* Opérations : 22 générées, 0 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `invoices` | `invoice_complete` | `POST /v1/completer` | write | — | success_code |
| `invoices` | `invoice_download` | `POST /v1/telecharger/groupe` | write | — | success_code |
| `invoices` | `invoice_flow_deposit` | `POST /v1/deposer/flux` | write | — | success_code |
| `invoices` | `invoice_history_get` | `POST /v1/consulter/historique` | read | — | success_code |
| `invoices` | `invoice_pdf_deposit` | `POST /v1/deposer/pdf` | write | — | success_code |
| `invoices` | `invoice_received_process` | `POST /v1/traiter/recue` | write | — | success_code |
| `invoices` | `invoice_recipient_get` | `POST /v1/consulter/recipiendaire` | read | — | success_code |
| `invoices` | `invoice_recipient_pending_search` | `POST /v1/rechercher/atraiter/recipiendaire` | read | — | success_code |
| `invoices` | `invoice_recipient_search` | `POST /v1/rechercher/recipiendaire` | read | — | success_code |
| `invoices` | `invoice_recycle` | `POST /v1/recycler` | write | — | success_code |
| `invoices` | `invoice_submit` | `POST /v1/soumettre` | write | — | success_code |
| `invoices` | `invoice_supplier_get` | `POST /v1/consulter/fournisseur` | read | — | success_code |
| `invoices` | `invoice_supplier_pending_search` | `POST /v1/rechercher/atraiter/fournisseur` | read | — | success_code |
| `invoices` | `invoice_supplier_search` | `POST /v1/rechercher/fournisseur` | read | — | success_code |
| `invoices` | `invoice_validation_process` | `POST /v1/traiter/factureAValider` | write | — | success_code |
| `invoices` | `invoice_validator_correct` | `POST /v1/corriger/valideur/facture` | write | — | success_code |
| `invoices` | `invoice_validator_get` | `POST /v1/consulter/valideur` | read | — | success_code |
| `invoices` | `invoice_validator_pending_search` | `POST /v1/rechercher/aTraiter/valideur` | read | — | success_code |
| `invoices` | `invoice_validator_search` | `POST /v1/rechercher/valideur` | read | — | success_code |
| `invoices` | `invoice_validator_status_list` | `POST /v1/recuperer/statutsFactureVisibles/valideur` | read | — | success_code |
| `payment_requests` | `payment_request_rejection_process` | `POST /v1/traiterRejet` | write | — | success_code |
| `payment_requests` | `payment_request_search` | `POST /v1/rechercher/demandePaiement` | read | — | success_code |

## Opérations exclues

Aucune.

## Écarts depuis la génération précédente

Version `0.1.1` (spécification `1.0.0`) : ajouts ou modifications compatibles.
* Modifiées : `invoice_complete`, `invoice_download`, `invoice_flow_deposit`, `invoice_history_get`, `invoice_pdf_deposit`, `invoice_received_process`, `invoice_recipient_get`, `invoice_recipient_pending_search`, `invoice_recipient_search`, `invoice_recycle`, `invoice_submit`, `invoice_supplier_get`, `invoice_supplier_pending_search`, `invoice_supplier_search`, `invoice_validation_process`, `invoice_validator_correct`, `invoice_validator_get`, `invoice_validator_pending_search`, `invoice_validator_search`, `invoice_validator_status_list`, `payment_request_rejection_process`, `payment_request_search`

## Points à relire

- [x] `auth` : moyens oauth2_client_credentials : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai invoice_supplier_search ; « qui suis-je » absent
- [x] `cases` : invoice_flow_deposit : entrées du cas fixées par les réglages (avec_signature, fichier_flux, nom_fichier, syntaxe_flux) ; invoice_history_get : entrées du cas fixées par les réglages (id_facture) ; invoice_submit : entrées du cas fixées par les réglages (cadre_de_facturation, date_facture, destinataire, fournisseur, mode_depot, montant_total, numero_facture_saisi, references) ; invoice_supplier_get : entrées du cas fixées par les réglages (identifiant_facture_cpp) ; invoice_supplier_search : entrées du cas fixées par les réglages (numero_facture, recherche_facture_par_fournisseur, type_facture)
- [x] `effects` : POST /v1/consulter/fournisseur : effet read imposé par les réglages ; POST /v1/consulter/historique : effet read imposé par les réglages ; POST /v1/consulter/recipiendaire : effet read imposé par les réglages ; POST /v1/consulter/valideur : effet read imposé par les réglages ; POST /v1/rechercher/aTraiter/valideur : effet read imposé par les réglages ; POST /v1/rechercher/atraiter/fournisseur : effet read imposé par les réglages ; POST /v1/rechercher/atraiter/recipiendaire : effet read imposé par les réglages ; POST /v1/rechercher/demandePaiement : effet read imposé par les réglages ; POST /v1/rechercher/fournisseur : effet read imposé par les réglages ; POST /v1/rechercher/recipiendaire : effet read imposé par les réglages ; POST /v1/rechercher/valideur : effet read imposé par les réglages ; POST /v1/recuperer/statutsFactureVisibles/valideur : effet read imposé par les réglages
- [x] `i18n` : clés lyxal_i18n connect.chorus_pro.name, connect.chorus_pro.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : en-tête cpro-account non repris (réglages [inputs] headers_omitted) ; invoice_flow_deposit.fichier_flux : contenu de fichier en Base64, 4000000 caractères au plus (réglages [inputs] base64_content) ; invoice_pdf_deposit.fichier_facture : contenu de fichier en Base64, 4000000 caractères au plus (réglages [inputs] base64_content)
- [x] `license` : licence de la spécification : aucune licence déclarée par la description ni par le dépôt : non recopiée dans le dépôt, lue pour les noms, chemins et schémas
- [x] `output` : invoice_recipient_pending_search : réponse entière (codeRetour, libelle, parametresRetour à côté de listeFactures) ; invoice_recipient_search : réponse entière (codeRetour, libelle, nbResultatsParPage, pageCourante à côté de listeFactures) ; invoice_supplier_pending_search : réponse entière (codeRetour, libelle, parametresRetour à côté de listeFactures) ; invoice_supplier_search : réponse entière (codeRetour, libelle, parametresRetour à côté de listeFactures) ; invoice_validator_pending_search : réponse entière (codeRetour, libelle, parametresRetour à côté de listeFactures) ; invoice_validator_search : réponse entière (codeRetour, libelle, parametresRetour à côté de listeFactures) ; invoice_validator_status_list : réponse entière (codeRetour, libelle à côté de listeStatutFacture) ; payment_request_search : réponse entière (codeRetour, libelle à côté de listeDemandePaiement)
- [x] `rate_limit` : débit non déclaré (documentation du service) et limites des réponses (4 Mio)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : invoice_complete, invoice_download, invoice_flow_deposit, invoice_received_process, invoice_recycle, invoice_submit, invoice_validation_process, invoice_validator_correct, payment_request_rejection_process
