# Couverture du connecteur `weezevent`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : 3 descriptions OpenAPI, version `1, 1.0.0, v2` (OpenAPI en 3 fichiers)
* Empreinte de la spécification : `sha256:2ea97951956fc5dd806a9e21bc6f40ac899eadd05128fe92925b99bc80d2b50f`
* Source : https://docapi.weezevent.com/ (weezticket.json, weezaccess.json et weezpay.json, téléchargées le 2026-12-23, recopiées sans modification)
* Licence de la spécification : Apache 2.0 (info.license de chaque description), recopiées avec le texte de la licence dans crates/lyxal_connect/specs/weezevent/LICENSE
* Version du connecteur : `0.1.0`
* Opérations : 121 générées, 8 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `access` | `access_attendee_get` | `GET /access/organizations/{organization_id}/attendees/{attendee_id}` | read | — | http_status |
| `access` | `access_attendee_list` | `GET /access/organizations/{organization_id}/attendees` | read | — | http_status |
| `access` | `access_scan_create` | `POST /access/organizations/{organization_id}/checkpoints/{checkpoint_id}/scans` | write | — | http_status |
| `access` | `access_scan_list` | `GET /access/organizations/{organization_id}/scans` | read | — | http_status |
| `pay_catalog` | `pay_payment_method_option_create` | `POST /pay/v2/organizations/{organization_id}/payment-method-options` | write | — | http_status |
| `pay_catalog` | `pay_payment_method_option_delete` | `DELETE /pay/v2/organizations/{organization_id}/payment-method-options/{payment_method_option_id}` | write | — | http_status |
| `pay_catalog` | `pay_payment_method_option_get` | `GET /pay/v2/organizations/{organization_id}/payment-method-options/{payment_method_option_id}` | read | — | http_status |
| `pay_catalog` | `pay_payment_method_option_list` | `GET /pay/v2/organizations/{organization_id}/payment-method-options` | read | — | http_status |
| `pay_catalog` | `pay_payment_method_option_replace` | `PUT /pay/v2/organizations/{organization_id}/payment-method-options/{payment_method_option_id}` | write | — | http_status |
| `pay_catalog` | `pay_payment_method_option_update` | `PATCH /pay/v2/organizations/{organization_id}/payment-method-options/{payment_method_option_id}` | write | — | http_status |
| `pay_catalog` | `pay_price_create` | `POST /pay/v2/organizations/{organization_id}/prices` | write | — | http_status |
| `pay_catalog` | `pay_price_delete` | `DELETE /pay/v2/organizations/{organization_id}/prices/{price_id}` | write | — | http_status |
| `pay_catalog` | `pay_price_get` | `GET /pay/v2/organizations/{organization_id}/prices/{price_id}` | read | — | http_status |
| `pay_catalog` | `pay_price_list` | `GET /pay/v2/organizations/{organization_id}/prices` | read | — | http_status |
| `pay_catalog` | `pay_price_replace` | `PUT /pay/v2/organizations/{organization_id}/prices/{price_id}` | write | — | http_status |
| `pay_catalog` | `pay_price_update` | `PATCH /pay/v2/organizations/{organization_id}/prices/{price_id}` | write | — | http_status |
| `pay_catalog` | `pay_product_category_create` | `POST /pay/v2/organizations/{organization_id}/product-categories` | write | — | http_status |
| `pay_catalog` | `pay_product_category_delete` | `DELETE /pay/v2/organizations/{organization_id}/product-categories/{product_category_id}` | write | — | http_status |
| `pay_catalog` | `pay_product_category_get` | `GET /pay/v2/organizations/{organization_id}/product-categories/{product_category_id}` | read | — | http_status |
| `pay_catalog` | `pay_product_category_list` | `GET /pay/v2/organizations/{organization_id}/product-categories` | read | — | http_status |
| `pay_catalog` | `pay_product_category_replace` | `PUT /pay/v2/organizations/{organization_id}/product-categories/{product_category_id}` | write | — | http_status |
| `pay_catalog` | `pay_product_category_update` | `PATCH /pay/v2/organizations/{organization_id}/product-categories/{product_category_id}` | write | — | http_status |
| `pay_catalog` | `pay_product_component_create` | `POST /pay/v2/organizations/{organization_id}/products/{product_id}/components` | write | — | http_status |
| `pay_catalog` | `pay_product_component_delete` | `DELETE /pay/v2/organizations/{organization_id}/products/{product_id}/components/{component_id}` | write | — | http_status |
| `pay_catalog` | `pay_product_component_get` | `GET /pay/v2/organizations/{organization_id}/products/{product_id}/components/{component_id}` | read | — | http_status |
| `pay_catalog` | `pay_product_component_list` | `GET /pay/v2/organizations/{organization_id}/products/{product_id}/components` | read | — | http_status |
| `pay_catalog` | `pay_product_component_replace` | `PUT /pay/v2/organizations/{organization_id}/products/{product_id}/components/{component_id}` | write | — | http_status |
| `pay_catalog` | `pay_product_component_update` | `PATCH /pay/v2/organizations/{organization_id}/products/{product_id}/components/{component_id}` | write | — | http_status |
| `pay_catalog` | `pay_product_create` | `POST /pay/v2/organizations/{organization_id}/products` | write | — | http_status |
| `pay_catalog` | `pay_product_delete` | `DELETE /pay/v2/organizations/{organization_id}/products/{product_id}` | write | — | http_status |
| `pay_catalog` | `pay_product_get` | `GET /pay/v2/organizations/{organization_id}/products/{product_id}` | read | — | http_status |
| `pay_catalog` | `pay_product_list` | `GET /pay/v2/organizations/{organization_id}/products` | read | link_header | http_status |
| `pay_catalog` | `pay_product_menu_step_create` | `POST /pay/v2/organizations/{organization_id}/products/{product_id}/menu-steps` | write | — | http_status |
| `pay_catalog` | `pay_product_menu_step_delete` | `DELETE /pay/v2/organizations/{organization_id}/products/{product_id}/menu-steps/{menu_step_id}` | write | — | http_status |
| `pay_catalog` | `pay_product_menu_step_get` | `GET /pay/v2/organizations/{organization_id}/products/{product_id}/menu-steps/{menu_step_id}` | read | — | http_status |
| `pay_catalog` | `pay_product_menu_step_list` | `GET /pay/v2/organizations/{organization_id}/products/{product_id}/menu-steps` | read | — | http_status |
| `pay_catalog` | `pay_product_menu_step_replace` | `PUT /pay/v2/organizations/{organization_id}/products/{product_id}/menu-steps/{menu_step_id}` | write | — | http_status |
| `pay_catalog` | `pay_product_menu_step_update` | `PATCH /pay/v2/organizations/{organization_id}/products/{product_id}/menu-steps/{menu_step_id}` | write | — | http_status |
| `pay_catalog` | `pay_product_replace` | `PUT /pay/v2/organizations/{organization_id}/products/{product_id}` | write | — | http_status |
| `pay_catalog` | `pay_product_update` | `PATCH /pay/v2/organizations/{organization_id}/products/{product_id}` | write | — | http_status |
| `pay_catalog` | `pay_product_variant_create` | `POST /pay/v2/organizations/{organization_id}/products/{product_id}/variants` | write | — | http_status |
| `pay_catalog` | `pay_product_variant_delete` | `DELETE /pay/v2/organizations/{organization_id}/products/{product_id}/variants/{variant_id}` | write | — | http_status |
| `pay_catalog` | `pay_product_variant_get` | `GET /pay/v2/organizations/{organization_id}/products/{product_id}/variants/{variant_id}` | read | — | http_status |
| `pay_catalog` | `pay_product_variant_list` | `GET /pay/v2/organizations/{organization_id}/products/{product_id}/variants` | read | — | http_status |
| `pay_catalog` | `pay_product_variant_replace` | `PUT /pay/v2/organizations/{organization_id}/products/{product_id}/variants/{variant_id}` | write | — | http_status |
| `pay_catalog` | `pay_product_variant_update` | `PATCH /pay/v2/organizations/{organization_id}/products/{product_id}/variants/{variant_id}` | write | — | http_status |
| `pay_events` | `pay_event_currency_create` | `POST /pay/v2/organizations/{organization_id}/events/{event_id}/currencies` | write | — | http_status |
| `pay_events` | `pay_event_currency_delete` | `DELETE /pay/v2/organizations/{organization_id}/events/{event_id}/currencies/{currency_id}` | write | — | http_status |
| `pay_events` | `pay_event_currency_get` | `GET /pay/v2/organizations/{organization_id}/events/{event_id}/currencies/{currency_id}` | read | — | http_status |
| `pay_events` | `pay_event_currency_group_create` | `POST /pay/v2/organizations/{organization_id}/events/{event_id}/currency-groups` | write | — | http_status |
| `pay_events` | `pay_event_currency_group_get` | `GET /pay/v2/organizations/{organization_id}/events/{event_id}/currency-groups/{currency_group_id}` | read | — | http_status |
| `pay_events` | `pay_event_currency_group_list` | `GET /pay/v2/organizations/{organization_id}/events/{event_id}/currency-groups` | read | link_header | http_status |
| `pay_events` | `pay_event_currency_group_replace` | `PUT /pay/v2/organizations/{organization_id}/events/{event_id}/currency-groups/{currency_group_id}` | write | — | http_status |
| `pay_events` | `pay_event_currency_group_update` | `PATCH /pay/v2/organizations/{organization_id}/events/{event_id}/currency-groups/{currency_group_id}` | write | — | http_status |
| `pay_events` | `pay_event_currency_list` | `GET /pay/v2/organizations/{organization_id}/events/{event_id}/currencies` | read | link_header | http_status |
| `pay_events` | `pay_event_currency_replace` | `PUT /pay/v2/organizations/{organization_id}/events/{event_id}/currencies/{currency_id}` | write | — | http_status |
| `pay_events` | `pay_event_currency_update` | `PATCH /pay/v2/organizations/{organization_id}/events/{event_id}/currencies/{currency_id}` | write | — | http_status |
| `pay_events` | `pay_event_fundation_get` | `GET /pay/v2/organizations/{organization_id}/events/{event_id}/fundations/{fundation_id}` | read | — | http_status |
| `pay_events` | `pay_event_fundation_list` | `GET /pay/v2/organizations/{organization_id}/events/{event_id}/fundations` | read | link_header | http_status |
| `pay_events` | `pay_event_get` | `GET /pay/v2/organizations/{organization_id}/events/{event_id}` | read | — | http_status |
| `pay_events` | `pay_event_list` | `GET /pay/v2/organizations/{organization_id}/events` | read | link_header | http_status |
| `pay_events` | `pay_event_location_create` | `POST /pay/v2/organizations/{organization_id}/events/{event_id}/locations` | write | — | http_status |
| `pay_events` | `pay_event_location_delete` | `DELETE /pay/v2/organizations/{organization_id}/events/{event_id}/locations/{location_id}` | write | — | http_status |
| `pay_events` | `pay_event_location_get` | `GET /pay/v2/organizations/{organization_id}/events/{event_id}/locations/{location_id}` | read | — | http_status |
| `pay_events` | `pay_event_location_list` | `GET /pay/v2/organizations/{organization_id}/events/{event_id}/locations` | read | link_header | http_status |
| `pay_events` | `pay_event_location_replace` | `PUT /pay/v2/organizations/{organization_id}/events/{event_id}/locations/{location_id}` | write | — | http_status |
| `pay_events` | `pay_event_location_update` | `PATCH /pay/v2/organizations/{organization_id}/events/{event_id}/locations/{location_id}` | write | — | http_status |
| `pay_events` | `pay_event_pairing_create` | `POST /pay/v2/organizations/{organization_id}/events/{event_id}/pairings` | write | — | http_status |
| `pay_events` | `pay_event_product_action_create` | `POST /pay/v2/organizations/{organization_id}/events/{event_id}/new-products/actions` | write | — | http_status |
| `pay_events` | `pay_event_product_delete` | `DELETE /pay/v2/organizations/{organization_id}/events/{event_id}/new-products/{product_id}` | write | — | http_status |
| `pay_events` | `pay_event_product_get` | `GET /pay/v2/organizations/{organization_id}/events/{event_id}/new-products/{product_id}` | read | — | http_status |
| `pay_events` | `pay_event_product_menu_step_get` | `GET /pay/v2/organizations/{organization_id}/events/{event_id}/products/{product_id}/menu-steps/{menu_step_id}` | read | — | http_status |
| `pay_events` | `pay_event_product_menu_step_list` | `GET /pay/v2/organizations/{organization_id}/events/{event_id}/products/{product_id}/menu-steps` | read | — | http_status |
| `pay_events` | `pay_event_product_menu_step_replace` | `PUT /pay/v2/organizations/{organization_id}/events/{event_id}/products/{product_id}/menu-steps/{menu_step_id}` | write | — | http_status |
| `pay_events` | `pay_event_product_menu_step_update` | `PATCH /pay/v2/organizations/{organization_id}/events/{event_id}/products/{product_id}/menu-steps/{menu_step_id}` | write | — | http_status |
| `pay_events` | `pay_event_product_replace` | `PUT /pay/v2/organizations/{organization_id}/events/{event_id}/new-products/{product_id}` | write | — | http_status |
| `pay_events` | `pay_event_product_update` | `PATCH /pay/v2/organizations/{organization_id}/events/{event_id}/new-products/{product_id}` | write | — | http_status |
| `pay_events` | `pay_event_product_variant_get` | `GET /pay/v2/organizations/{organization_id}/events/{event_id}/products/{product_id}/variants/{variant_id}` | read | — | http_status |
| `pay_events` | `pay_event_product_variant_list` | `GET /pay/v2/organizations/{organization_id}/events/{event_id}/products/{product_id}/variants` | read | — | http_status |
| `pay_events` | `pay_event_product_variant_replace` | `PUT /pay/v2/organizations/{organization_id}/events/{event_id}/products/{product_id}/variants/{variant_id}` | write | — | http_status |
| `pay_events` | `pay_event_product_variant_update` | `PATCH /pay/v2/organizations/{organization_id}/events/{event_id}/products/{product_id}/variants/{variant_id}` | write | — | http_status |
| `pay_transactions` | `pay_transaction_action_create` | `POST /pay/v2/organizations/{organization_id}/transactions/actions` | write | — | http_status |
| `pay_transactions` | `pay_transaction_get` | `GET /pay/v2/organizations/{organization_id}/transactions/{transaction_id}` | read | — | http_status |
| `pay_transactions` | `pay_transaction_list` | `GET /pay/v2/organizations/{organization_id}/transactions` | read | link_header | http_status |
| `pay_transactions` | `pay_transfer_create` | `POST /pay/v2/organizations/{organization_id}/transfers` | write | — | http_status |
| `pay_transactions` | `pay_transfer_get` | `GET /pay/v2/organizations/{organization_id}/transfers/{transfer_id}` | read | — | http_status |
| `pay_transactions` | `pay_transfer_list` | `GET /pay/v2/organizations/{organization_id}/transfers` | read | link_header | http_status |
| `pay_wallets` | `pay_top_up_create` | `POST /pay/v2/organizations/{organization_id}/top-ups` | write | — | http_status |
| `pay_wallets` | `pay_top_up_get` | `GET /pay/v2/organizations/{organization_id}/top-ups/{top_up_id}` | read | — | http_status |
| `pay_wallets` | `pay_top_up_list` | `GET /pay/v2/organizations/{organization_id}/top-ups` | read | link_header | http_status |
| `pay_wallets` | `pay_wallet_action_create` | `POST /pay/v2/organizations/{organization_id}/wallets/actions` | write | — | http_status |
| `pay_wallets` | `pay_wallet_create` | `POST /pay/v2/organizations/{organization_id}/wallets` | write | — | http_status |
| `pay_wallets` | `pay_wallet_get` | `GET /pay/v2/organizations/{organization_id}/wallets/{wallet_id}` | read | — | http_status |
| `pay_wallets` | `pay_wallet_group_action_create` | `POST /pay/v2/organizations/{organization_id}/wallet-groups/actions` | write | — | http_status |
| `pay_wallets` | `pay_wallet_group_create` | `POST /pay/v2/organizations/{organization_id}/wallet-groups` | write | — | http_status |
| `pay_wallets` | `pay_wallet_group_delete` | `DELETE /pay/v2/organizations/{organization_id}/wallet-groups/{wallet_group_id}` | write | — | http_status |
| `pay_wallets` | `pay_wallet_group_get` | `GET /pay/v2/organizations/{organization_id}/wallet-groups/{wallet_group_id}` | read | — | http_status |
| `pay_wallets` | `pay_wallet_group_list` | `GET /pay/v2/organizations/{organization_id}/wallet-groups` | read | link_header | http_status |
| `pay_wallets` | `pay_wallet_group_replace` | `PUT /pay/v2/organizations/{organization_id}/wallet-groups/{wallet_group_id}` | write | — | http_status |
| `pay_wallets` | `pay_wallet_group_update` | `PATCH /pay/v2/organizations/{organization_id}/wallet-groups/{wallet_group_id}` | write | — | http_status |
| `pay_wallets` | `pay_wallet_list` | `GET /pay/v2/organizations/{organization_id}/wallets` | read | link_header | http_status |
| `pay_wallets` | `pay_wallet_update` | `PATCH /pay/v2/organizations/{organization_id}/wallets/{wallet_id}` | write | — | http_status |
| `ticket` | `ticket_async_task_list` | `GET /ticket/async-tasks/actions` | read | — | http_status |
| `ticket` | `ticket_discount_code_list` | `GET /ticket/organizations/{organization_id}/discount-codes` | read | offset_limit | http_status |
| `ticket` | `ticket_event_attendee_get` | `GET /ticket/organizations/{organization_id}/events/{eventId}/attendees/{attendee_id}` | read | — | http_status |
| `ticket` | `ticket_event_attendee_list` | `GET /ticket/organizations/{organization_id}/events/{eventId}/attendees` | read | — | http_status |
| `ticket` | `ticket_event_create` | `POST /ticket/organizations/{organization_id}/events` | write | — | http_status |
| `ticket` | `ticket_event_discount_code_action_create` | `POST /ticket/organizations/{organization_id}/events/{eventId}/discount-codes/actions` | write | — | http_status |
| `ticket` | `ticket_event_discount_code_delete` | `DELETE /ticket/organizations/{organization_id}/events/{eventId}/discount-codes/{discount_code_id}` | write | — | http_status |
| `ticket` | `ticket_event_discount_code_get` | `GET /ticket/organizations/{organization_id}/events/{eventId}/discount-codes/{discount_code_id}` | read | — | http_status |
| `ticket` | `ticket_event_discount_code_list` | `GET /ticket/organizations/{organization_id}/events/{eventId}/discount-codes` | read | offset_limit | http_status |
| `ticket` | `ticket_event_get` | `GET /ticket/organizations/{organization_id}/events/{eventId}` | read | — | http_status |
| `ticket` | `ticket_event_list` | `GET /ticket/organizations/{organization_id}/events` | read | — | http_status |
| `ticket` | `ticket_event_order_get` | `GET /ticket/organizations/{organization_id}/events/{eventId}/orders/{order_id}` | read | — | http_status |
| `ticket` | `ticket_event_order_invoice_get` | `GET /ticket/organizations/{organization_id}/events/{eventId}/orders/{order_id}/invoice` | read | — | http_status |
| `ticket` | `ticket_event_order_list` | `GET /ticket/organizations/{organization_id}/events/{eventId}/orders` | read | — | http_status |
| `ticket` | `ticket_event_rate_create` | `POST /ticket/organizations/{organization_id}/events/{eventId}/rates` | write | — | http_status |
| `ticket` | `ticket_event_rate_list` | `GET /ticket/organizations/{organization_id}/events/{eventId}/rates` | read | — | http_status |
| `ticket` | `ticket_event_resale_swap` | `POST /ticket/organizations/{organization_id}/events/{eventId}/resale/swap` | write | — | http_status |
| `ticket` | `ticket_event_resale_validate` | `GET /ticket/organizations/{organization_id}/events/{eventId}/resale/validate` | read | — | http_status |
| `ticket` | `ticket_event_swap_history_list` | `GET /ticket/organizations/{organization_id}/events/{eventId}/swap_history` | read | — | http_status |

Écrites à la main et gardées : `service_check`.

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `GET /pay/v2/organizations/{organization_id}/users` | la réponse décrite rend le mot de passe de chaque utilisateur : un secret ne passe jamais par une opération déclarée | réglages |
| `GET /pay/v2/organizations/{organization_id}/users/{user_id}` | la réponse décrite rend le mot de passe de l'utilisateur : un secret ne passe jamais par une opération déclarée | réglages |
| `GET /ticket/organizations/{organization_id}/events/{eventId}/barcode/{barcode}` | rend le secret TOTP du billet (totp_secret) : un secret ne passe jamais par une opération déclarée | réglages |
| `PATCH /pay/v2/organizations/{organization_id}/users/{user_id}` | la réponse décrite rend le mot de passe de l'utilisateur : un secret ne passe jamais par une opération déclarée | réglages |
| `POST /pay/v2/organizations/{organization_id}/users` | reçoit le mot de passe d'un utilisateur en entrée et le rend : un secret ne passe jamais par une opération déclarée | réglages |
| `POST /pay/v2/realms/accounts/protocol/openid-connect/token` | point de jeton OAuth 2.0 (serveur accounts.weezevent.com) : appelé par le moyen d'authentification, jamais par une opération | réglages |
| `POST /realms/accounts/protocol/openid-connect/token` | point de jeton OAuth 2.0 (serveur accounts.weezevent.com) : appelé par le moyen d'authentification, jamais par une opération | réglages |
| `POST /ticket/realms/accounts/protocol/openid-connect/token` | point de jeton OAuth 2.0 (serveur accounts.weezevent.com) : appelé par le moyen d'authentification, jamais par une opération | réglages |

## Écarts depuis la génération précédente

Version `0.1.1` (spécification `1, 1.0.0, v2`) : ajouts ou modifications compatibles.
* Modifiées : `pay_event_currency_group_list`, `pay_event_currency_list`, `pay_payment_method_option_list`, `pay_price_list`, `pay_product_category_list`, `pay_product_list`, `pay_transaction_list`, `pay_wallet_group_list`, `pay_wallet_list`

## Points à relire

- [x] `auth` : moyens oauth2_client_credentials : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai service_check ; « qui suis-je » absent
- [x] `cases` : access_scan_list : exemple du paramètre barcode contraire à son schéma, écarté ; access_scan_list : exemple du paramètre ordering contraire à son schéma, écarté ; access_scan_list : exemple du paramètre paired_barcode contraire à son schéma, écarté ; pay_price_list : exemple du paramètre merchant_id__in contraire à son schéma, écarté ; pay_product_list : exemple du paramètre merchant_id__in contraire à son schéma, écarté ; pay_transaction_list : exemple du paramètre device_id contraire à son schéma, écarté ; pay_transaction_list : exemple du paramètre device_id__in contraire à son schéma, écarté ; pay_transaction_list : exemple du paramètre is_linked_to_chip contraire à son schéma, écarté ; pay_transaction_list : exemple du paramètre is_linked_to_order contraire à son schéma, écarté ; pay_transaction_list : exemple du paramètre merchant_id__in contraire à son schéma, écarté ; pay_transaction_list : exemple du paramètre origin__in contraire à son schéma, écarté ; pay_transaction_list : exemple du paramètre payment_amount__gte contraire à son schéma, écarté ; pay_transaction_list : exemple du paramètre payment_amount__lte contraire à son schéma, écarté ; pay_wallet_group_list : exemple du paramètre exclude_event_id contraire à son schéma, écarté ; pay_wallet_list : exemple du paramètre ordering contraire à son schéma, écarté ; textes d'exemple remplacés par des textes fictifs ([cases.replace]) : 9 ; ticket_event_create : entrées du cas fixées par les réglages (description, subtitle, surtitle, website)
- [x] `core` : règle manquante du Core (signalée au CTO, non ajoutée) : uuid en texte (la règle uuid du Core n'accepte qu'un UUID natif) : remplacé par regex
- [x] `i18n` : clés lyxal_i18n connect.weezevent.name, connect.weezevent.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : access_scan_create.body : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; pay_event_currency_create.available_periods : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; pay_event_currency_group_list.id__in : liste sans explode lue comme un texte à virgules ; pay_event_currency_list.group_id__in : liste sans explode lue comme un texte à virgules ; pay_event_currency_replace.available_periods : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; pay_event_currency_update.available_periods : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; pay_event_location_create.body : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; pay_event_location_replace.body : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; pay_event_location_update.body : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; pay_event_product_action_create.config : oneOf : forme la plus large (taille sérialisée bornée) ; pay_event_product_action_create.config : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; pay_event_product_action_create.resource_query_filter : plusieurs types : forme la plus large ; pay_event_product_action_create.resource_query_filter : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; pay_event_product_replace.max_quantity_per_wallet : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; pay_event_product_update.max_quantity_per_wallet : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; pay_payment_method_option_list.event_ids__in : liste sans explode lue comme un texte à virgules ; pay_payment_method_option_list.id__in : liste sans explode lue comme un texte à virgules ; pay_payment_method_option_list.name__in : liste sans explode lue comme un texte à virgules ; pay_price_create.rows[].restrict_to_currency_ids : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; pay_price_list.event_id__in : liste sans explode lue comme un texte à virgules ; pay_price_replace.rows[].restrict_to_currency_ids : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; pay_price_update.rows[].restrict_to_currency_ids : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; pay_product_category_list.event_ids__in : liste sans explode lue comme un texte à virgules ; pay_product_category_list.id__in : liste sans explode lue comme un texte à virgules ; pay_product_category_list.name__in : liste sans explode lue comme un texte à virgules ; pay_product_list.category__in : liste sans explode lue comme un texte à virgules ; pay_product_menu_step_create.max_choices : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; pay_product_menu_step_replace.max_choices : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; pay_product_menu_step_update.max_choices : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; pay_top_up_create.body : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; pay_transaction_action_create.body : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; pay_transaction_list.event_id__in : liste sans explode lue comme un texte à virgules ; pay_transaction_list.location_id__in : liste sans explode lue comme un texte à virgules ; pay_transaction_list.operator_wallet_id : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; pay_transaction_list.status__in : liste sans explode lue comme un texte à virgules ; pay_transaction_list.wallet_id__in : liste sans explode lue comme un texte à virgules ; pay_transaction_list.widget_uuid__in : liste sans explode lue comme un texte à virgules ; pay_wallet_group_create.rights[].location_ids : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; pay_wallet_group_list.event_id__in : liste sans explode lue comme un texte à virgules ; pay_wallet_group_replace.rights[].location_ids : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; pay_wallet_group_update.rights[].location_ids : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; pay_wallet_list.id__in : liste sans explode lue comme un texte à virgules ; ticket_event_create.currency : règle currency_code déduite du nom ; ticket_event_discount_code_action_create.body : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values) ; ticket_event_rate_list.expand[] : valeur sans type déclaré, tout type JSON admis (réglages [inputs] untyped_values)
- [x] `license` : licence de la spécification : Apache 2.0 (info.license de chaque description), recopiées avec le texte de la licence dans crates/lyxal_connect/specs/weezevent/LICENSE
- [x] `output` : pay_payment_method_option_list : réponse entière (background_color, currency_id, has_cash_helper, icon, id, name… à côté de event_ids) ; pay_price_list : réponse entière (event_id, id, merchant_id, mode à côté de rows) ; pay_product_category_list : réponse entière (id, merchant_id, name à côté de event_ids)
- [x] `pagination` : 2 listes sans maximum connu de taille de page, terminées sur une page vide : ticket_discount_code_list, ticket_event_discount_code_list ; ticket_async_task_list : liste sans pagination reconnue (none)
- [x] `rate_limit` : débit non déclaré (documentation du service) et limites des réponses (4 Mio)
- [x] `secrets` : champs secrets retirés des réponses (output.redact) : default_widget_access_code (3)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : access_scan_create, pay_event_currency_create, pay_event_currency_delete, pay_event_currency_group_create, pay_event_currency_group_replace, pay_event_currency_group_update, pay_event_currency_replace, pay_event_currency_update, pay_event_location_create, pay_event_location_delete, pay_event_location_replace, pay_event_location_update, pay_event_pairing_create, pay_event_product_action_create, pay_event_product_delete, pay_event_product_menu_step_replace, pay_event_product_menu_step_update, pay_event_product_replace, pay_event_product_update, pay_event_product_variant_replace, pay_event_product_variant_update, pay_payment_method_option_create, pay_payment_method_option_delete, pay_payment_method_option_replace, pay_payment_method_option_update, pay_price_create, pay_price_delete, pay_price_replace, pay_price_update, pay_product_category_create, pay_product_category_delete, pay_product_category_replace, pay_product_category_update, pay_product_component_create, pay_product_component_delete, pay_product_component_replace, pay_product_component_update, pay_product_create, pay_product_delete, pay_product_menu_step_create, pay_product_menu_step_delete, pay_product_menu_step_replace, pay_product_menu_step_update, pay_product_replace, pay_product_update, pay_product_variant_create, pay_product_variant_delete, pay_product_variant_replace, pay_product_variant_update, pay_top_up_create, pay_transaction_action_create, pay_transfer_create, pay_wallet_action_create, pay_wallet_create, pay_wallet_group_action_create, pay_wallet_group_create, pay_wallet_group_delete, pay_wallet_group_replace, pay_wallet_group_update, pay_wallet_update, ticket_event_discount_code_action_create, ticket_event_discount_code_delete, ticket_event_resale_swap
