# Couverture du connecteur `colissimo`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : c, version `3.1` (OpenAPI 3.0.0)
* Empreinte de la spécification : `sha256:76155871e48bc3d35bb9cb18778fadc7b6752dc3e8ba18a54b9e556854db04be`
* Source : https://www.colissimo.fr/doc-colissimo/redoc-sls/fr (lue le 2026-12-31 ; identifiant et mot de passe de contrat, obsolètes, et champs réservés à La Poste retirés ; longueurs tirées des descriptions des champs)
* Licence de la spécification : aucune : description non recopiée
* Version du connecteur : `0.1.0`
* Opérations : 0 générées, 16 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |

Écrites à la main et gardées : `customs_document_create`, `handover_sheet_create`, `international_product_get`, `label_check`, `label_create`, `label_get`, `mailbox_pickup_date_list`, `mailbox_pickup_plan`, `service_check`.

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `POST /SlsInternalService/checkInfoPlanPickup` | service interne de La Poste | réglages |
| `POST /SlsInternalService/getAnnonceFromElk` | service interne de La Poste | réglages |
| `POST /SlsInternalService/getListMailBoxPickingDates` | service interne de La Poste | réglages |
| `POST /SlsInternalService/planPickup` | service interne de La Poste | réglages |
| `POST /SlsInternalService/rejeuDouaneCN23FromELK` | service interne de La Poste | réglages |
| `POST /SlsInternalService/rejeuPalertEPCCFMFromELK` | service interne de La Poste | réglages |
| `POST /SlsInternalService/rejeuPalertPCHMQTFromELK` | service interne de La Poste | réglages |
| `POST /checkGenerateLabel` | écrite à la main (label_check) : réponse propre : messages du service, fichiers en plusieurs parties | réglages |
| `POST /generateBordereauByParcelsNumbers` | écrite à la main (handover_sheet_create) : réponse propre : messages du service, fichiers en plusieurs parties | réglages |
| `POST /generateCN23` | écrite à la main (customs_document_create) : réponse propre : messages du service, fichiers en plusieurs parties | réglages |
| `POST /generateLabel` | écrite à la main (label_create) : réponse propre : messages du service, fichiers en plusieurs parties | réglages |
| `POST /generateToken` | rend un code sécurisé de retour, qui donne droit à un envoi : un secret ne passe jamais par une opération | réglages |
| `POST /getLabel` | écrite à la main (label_get) : réponse propre : messages du service, fichiers en plusieurs parties | réglages |
| `POST /getListMailBoxPickingDates` | écrite à la main (mailbox_pickup_date_list) : réponse propre : messages du service, fichiers en plusieurs parties | réglages |
| `POST /getProductInter` | écrite à la main (international_product_get) : réponse propre : messages du service, fichiers en plusieurs parties | réglages |
| `POST /planPickup` | écrite à la main (mailbox_pickup_plan) : réponse propre : messages du service, fichiers en plusieurs parties | réglages |

## Écarts depuis la génération précédente

Première génération (version `0.1.0`, spécification `3.1`).

## Points à relire

- [x] `auth` : moyens api_key_header : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai service_check ; « qui suis-je » absent
- [x] `i18n` : clés lyxal_i18n connect.colissimo.name, connect.colissimo.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `license` : licence de la spécification : aucune : description non recopiée
- [x] `rate_limit` : débit non déclaré (documentation du service) et limites des réponses (4 Mio)
