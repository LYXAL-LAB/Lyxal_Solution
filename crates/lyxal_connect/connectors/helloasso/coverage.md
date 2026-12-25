# Couverture du connecteur `helloasso`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : HelloAsso API, version `public` (OpenAPI 3.0.1)
* Empreinte de la spécification : `sha256:ff8a39256b013cd459474f3716e74b8f9be498c85846bc7250d009ddfe949e61`
* Source : https://api.helloasso.com/v5/swagger/public/swagger.json (version « public », téléchargée le 2026-12-22, non recopiée)
* Licence de la spécification : aucune licence déclarée par la description : non recopiée dans le dépôt, lue pour les noms, chemins et schémas
* Version du connecteur : `0.1.1`
* Opérations : 32 générées, 4 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `checkout` | `checkout_intent_create` | `POST /organizations/{organizationSlug}/checkout-intents` | write | — | http_status |
| `checkout` | `checkout_intent_get` | `GET /organizations/{organizationSlug}/checkout-intents/{checkoutIntentId}` | read | — | http_status |
| `directory` | `directory_form_search` | `POST /directory/forms` | read | cursor_param | http_status |
| `directory` | `directory_organization_search` | `POST /directory/organizations` | read | cursor_param | http_status |
| `forms` | `form_get` | `GET /organizations/{organizationSlug}/forms/{formType}/{formSlug}/public` | read | — | http_status |
| `forms` | `form_list` | `GET /organizations/{organizationSlug}/forms` | read | page_number | http_status |
| `forms` | `form_quick_create` | `POST /organizations/{organizationSlug}/forms/{formType}/action/quick-create` | write | — | http_status |
| `forms` | `form_state_update` | `PUT /organizations/{organizationSlug}/forms/{formType}/{formSlug}/state` | write | — | http_status |
| `forms` | `form_stats_get` | `GET /organizations/{organizationSlug}/forms/{formType}/{formSlug}/stats` | read | — | http_status |
| `forms` | `form_type_list` | `GET /organizations/{organizationSlug}/formTypes` | read | — | http_status |
| `orders` | `form_item_list` | `GET /organizations/{organizationSlug}/forms/{formType}/{formSlug}/items` | read | page_number | http_status |
| `orders` | `form_order_list` | `GET /organizations/{organizationSlug}/forms/{formType}/{formSlug}/orders` | read | page_number | http_status |
| `orders` | `item_get` | `GET /items/{itemId}` | read | — | http_status |
| `orders` | `item_list` | `GET /organizations/{organizationSlug}/items` | read | page_number | http_status |
| `orders` | `order_cancel` | `POST /orders/{orderId}/cancel` | write | — | http_status |
| `orders` | `order_get` | `GET /orders/{orderId}` | read | — | http_status |
| `orders` | `order_list` | `GET /organizations/{organizationSlug}/orders` | read | page_number | http_status |
| `organizations` | `organization_get` | `GET /organizations/{organizationSlug}` | read | — | http_status |
| `organizations` | `user_organization_list` | `GET /users/me/organizations` | read | — | http_status |
| `partners` | `partner_api_client_update` | `PUT /partners/me/api-clients` | write | — | http_status |
| `partners` | `partner_notification_delete` | `DELETE /partners/me/api-notifications` | write | — | http_status |
| `partners` | `partner_organization_list` | `GET /partners/me/organizations` | read | cursor_param | http_status |
| `partners` | `partner_organization_notification_delete` | `DELETE /partners/me/api-notifications/organizations/{organizationSlug}` | write | — | http_status |
| `payments` | `cash_out_export_get` | `GET /organizations/{organizationSlug}/cash-out/{cashOutId}/export` | read | — | http_status |
| `payments` | `form_payment_list` | `GET /organizations/{organizationSlug}/forms/{formType}/{formSlug}/payments` | read | page_number | http_status |
| `payments` | `payment_get` | `GET /payments/{paymentId}` | read | — | http_status |
| `payments` | `payment_list` | `GET /organizations/{organizationSlug}/payments` | read | page_number | http_status |
| `values` | `company_legal_status_list` | `GET /values/company-legal-status` | read | — | http_status |
| `values` | `form_activity_type_list` | `GET /values/form/{formType}/types` | read | — | http_status |
| `values` | `organization_category_list` | `GET /values/organization/categories` | read | — | http_status |
| `values` | `public_tag_list` | `GET /values/tags` | read | — | http_status |
| `values` | `tag_get` | `GET /tags/{tagName}` | read | — | http_status |

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `GET /partners/me` | la réponse porte les clés de signature des notifications du partenaire (signatureKey ; une opération ne rend jamais de secret) | réglages |
| `POST /payments/{paymentId}/refund` | remboursement protégé par une authentification forte : jetons de la personne (x-mfa-access-authorization, code reçu par SMS, mot de passe) à passer en en-tête, hors du connecteur ; le remboursement se fait dans l'espace d'administration de HelloAsso | réglages |
| `PUT /partners/me/api-notifications` | la réponse porte la clé de signature des notifications (signatureKey ; une opération ne rend jamais de secret) | réglages |
| `PUT /partners/me/api-notifications/organizations/{organizationSlug}` | la réponse porte la clé de signature des notifications (signatureKey ; une opération ne rend jamais de secret) | réglages |

## Écarts depuis la génération précédente

Version `0.1.2` (spécification `public`) : ajouts ou modifications compatibles.
* Modifiées : `form_item_list`, `form_list`, `form_order_list`, `form_payment_list`, `form_state_update`, `item_list`, `order_cancel`, `order_list`, `partner_api_client_update`, `partner_notification_delete`, `partner_organization_notification_delete`, `payment_list`

## Points à relire

- [x] `auth` : moyens oauth2_client_credentials, oauth2_code : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai organization_category_list ; « qui suis-je » absent
- [x] `cases` : form_item_list : exemple de réponse sans /data : liste vide ajoutée au cas ; item_list : exemple de réponse sans /data : liste vide ajoutée au cas
- [x] `effects` : POST /directory/forms : effet read imposé par les réglages ; POST /directory/organizations : effet read imposé par les réglages
- [x] `i18n` : clés lyxal_i18n connect.helloasso.name, connect.helloasso.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : form_item_list.continuation_token : non repris, contraire au curseur de la pagination ; form_list.continuation_token : non repris, contraire au curseur de la pagination ; form_order_list.continuation_token : non repris, contraire au curseur de la pagination ; form_payment_list.continuation_token : non repris, contraire au curseur de la pagination ; item_list.continuation_token : non repris, contraire au curseur de la pagination ; order_list.continuation_token : non repris, contraire au curseur de la pagination ; payment_list.continuation_token : non repris, contraire au curseur de la pagination
- [x] `license` : licence de la spécification : aucune licence déclarée par la description : non recopiée dans le dépôt, lue pour les noms, chemins et schémas
- [x] `output` : 5 succès dont la description ne dit pas le contenu, rendus tels quels sauf une page HTML (output.format any) : form_state_update, order_cancel, partner_api_client_update, partner_notification_delete, partner_organization_notification_delete
- [x] `pagination` : 7 listes sans maximum connu de taille de page, terminées sur une page vide : form_item_list, form_list, form_order_list, form_payment_list, item_list, order_list, payment_list
- [x] `rate_limit` : débit non déclaré (documentation du service) et limites des réponses (4 Mio)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : order_cancel, partner_notification_delete, partner_organization_notification_delete
