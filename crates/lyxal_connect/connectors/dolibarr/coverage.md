# Couverture du connecteur `dolibarr`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : Dolibarr REST (description minimale), version `24.0` (OpenAPI 3.0.3)
* Empreinte de la spécification : `sha256:dae1ff53a372c3453ce01a158bc4469f23f910ebd9d1b15b97114fd603d93824`
* Source : https://wiki.dolibarr.org/index.php/Module_Web_Services_API_REST_(developer) (documentation publique lue le 2026-12-26 : description écrite d'après elle)
* Licence de la spécification : description écrite pour Lyxal d'après la documentation publique (faits seulement), sous la licence du crate
* Version du connecteur : `0.1.0`
* Opérations : 70 générées, 0 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `documents` | `company_get` | `GET /api/index.php/setup/company` | read | — | http_status |
| `documents` | `country_list` | `GET /api/index.php/setup/dictionary/countries` | read | page_number | http_status |
| `documents` | `document_build` | `PUT /api/index.php/documents/builddoc` | write | — | http_status |
| `documents` | `document_get` | `GET /api/index.php/documents/download` | read | — | http_status |
| `documents` | `payment_term_list` | `GET /api/index.php/setup/dictionary/payment_terms` | read | page_number | http_status |
| `documents` | `payment_type_list` | `GET /api/index.php/setup/dictionary/payment_types` | read | page_number | http_status |
| `documents` | `status_get` | `GET /api/index.php/status` | read | — | http_status |
| `invoices` | `invoice_create` | `POST /api/index.php/invoices` | write | — | http_status |
| `invoices` | `invoice_delete` | `DELETE /api/index.php/invoices/{id}` | write | — | http_status |
| `invoices` | `invoice_from_order_create` | `POST /api/index.php/invoices/createfromorder/{orderid}` | write | — | http_status |
| `invoices` | `invoice_get` | `GET /api/index.php/invoices/{id}` | read | — | http_status |
| `invoices` | `invoice_line_add` | `POST /api/index.php/invoices/{id}/lines` | write | — | http_status |
| `invoices` | `invoice_paid_set` | `POST /api/index.php/invoices/{id}/settopaid` | write | — | http_status |
| `invoices` | `invoice_payment_create` | `POST /api/index.php/invoices/{id}/payments` | write | — | http_status |
| `invoices` | `invoice_payment_list` | `GET /api/index.php/invoices/{id}/payments` | read | — | http_status |
| `invoices` | `invoice_update` | `PUT /api/index.php/invoices/{id}` | write | — | http_status |
| `invoices` | `invoice_validate` | `POST /api/index.php/invoices/{id}/validate` | write | — | http_status |
| `invoices` | `supplier_invoice_create` | `POST /api/index.php/supplierinvoices` | write | — | http_status |
| `invoices` | `supplier_invoice_get` | `GET /api/index.php/supplierinvoices/{id}` | read | — | http_status |
| `invoices` | `supplier_invoice_line_add` | `POST /api/index.php/supplierinvoices/{id}/lines` | write | — | http_status |
| `invoices` | `supplier_invoice_payment_create` | `POST /api/index.php/supplierinvoices/{id}/payments` | write | — | http_status |
| `invoices` | `supplier_invoice_payment_list` | `GET /api/index.php/supplierinvoices/{id}/payments` | read | — | http_status |
| `invoices` | `supplier_invoice_validate` | `POST /api/index.php/supplierinvoices/{id}/validate` | write | — | http_status |
| `operations` | `agenda_event_create` | `POST /api/index.php/agendaevents` | write | — | http_status |
| `operations` | `agenda_event_get` | `GET /api/index.php/agendaevents/{id}` | read | — | http_status |
| `operations` | `intervention_create` | `POST /api/index.php/interventions` | write | — | http_status |
| `operations` | `intervention_get` | `GET /api/index.php/interventions/{id}` | read | — | http_status |
| `operations` | `intervention_line_add` | `POST /api/index.php/interventions/{id}/lines` | write | — | http_status |
| `operations` | `intervention_validate` | `POST /api/index.php/interventions/{id}/validate` | write | — | http_status |
| `operations` | `project_create` | `POST /api/index.php/projects` | write | — | http_status |
| `operations` | `project_get` | `GET /api/index.php/projects/{id}` | read | — | http_status |
| `operations` | `project_task_list` | `GET /api/index.php/projects/{id}/tasks` | read | — | http_status |
| `operations` | `project_update` | `PUT /api/index.php/projects/{id}` | write | — | http_status |
| `operations` | `task_create` | `POST /api/index.php/tasks` | write | — | http_status |
| `operations` | `task_get` | `GET /api/index.php/tasks/{id}` | read | — | http_status |
| `operations` | `task_time_spent_add` | `POST /api/index.php/tasks/{id}/addtimespent` | write | — | http_status |
| `operations` | `ticket_create` | `POST /api/index.php/tickets` | write | — | http_status |
| `operations` | `ticket_get` | `GET /api/index.php/tickets/{id}` | read | — | http_status |
| `operations` | `ticket_update` | `PUT /api/index.php/tickets/{id}` | write | — | http_status |
| `products` | `product_create` | `POST /api/index.php/products` | write | — | http_status |
| `products` | `product_delete` | `DELETE /api/index.php/products/{id}` | write | — | http_status |
| `products` | `product_get` | `GET /api/index.php/products/{id}` | read | — | http_status |
| `products` | `product_stock_get` | `GET /api/index.php/products/{id}/stock` | read | — | http_status |
| `products` | `product_update` | `PUT /api/index.php/products/{id}` | write | — | http_status |
| `products` | `stock_movement_create` | `POST /api/index.php/stockmovements` | write | — | http_status |
| `sales` | `order_close` | `POST /api/index.php/orders/{id}/close` | write | — | http_status |
| `sales` | `order_create` | `POST /api/index.php/orders` | write | — | http_status |
| `sales` | `order_delete` | `DELETE /api/index.php/orders/{id}` | write | — | http_status |
| `sales` | `order_from_proposal_create` | `POST /api/index.php/orders/createfromproposal/{proposalid}` | write | — | http_status |
| `sales` | `order_get` | `GET /api/index.php/orders/{id}` | read | — | http_status |
| `sales` | `order_line_add` | `POST /api/index.php/orders/{id}/lines` | write | — | http_status |
| `sales` | `order_reopen` | `POST /api/index.php/orders/{id}/reopen` | write | — | http_status |
| `sales` | `order_update` | `PUT /api/index.php/orders/{id}` | write | — | http_status |
| `sales` | `order_validate` | `POST /api/index.php/orders/{id}/validate` | write | — | http_status |
| `sales` | `proposal_close` | `POST /api/index.php/proposals/{id}/close` | write | — | http_status |
| `sales` | `proposal_create` | `POST /api/index.php/proposals` | write | — | http_status |
| `sales` | `proposal_delete` | `DELETE /api/index.php/proposals/{id}` | write | — | http_status |
| `sales` | `proposal_get` | `GET /api/index.php/proposals/{id}` | read | — | http_status |
| `sales` | `proposal_invoiced_set` | `POST /api/index.php/proposals/{id}/setinvoiced` | write | — | http_status |
| `sales` | `proposal_line_add` | `POST /api/index.php/proposals/{id}/line` | write | — | http_status |
| `sales` | `proposal_update` | `PUT /api/index.php/proposals/{id}` | write | — | http_status |
| `sales` | `proposal_validate` | `POST /api/index.php/proposals/{id}/validate` | write | — | http_status |
| `thirdparties` | `contact_create` | `POST /api/index.php/contacts` | write | — | http_status |
| `thirdparties` | `contact_delete` | `DELETE /api/index.php/contacts/{id}` | write | — | http_status |
| `thirdparties` | `contact_get` | `GET /api/index.php/contacts/{id}` | read | — | http_status |
| `thirdparties` | `contact_update` | `PUT /api/index.php/contacts/{id}` | write | — | http_status |
| `thirdparties` | `thirdparty_create` | `POST /api/index.php/thirdparties` | write | — | http_status |
| `thirdparties` | `thirdparty_delete` | `DELETE /api/index.php/thirdparties/{id}` | write | — | http_status |
| `thirdparties` | `thirdparty_get` | `GET /api/index.php/thirdparties/{id}` | read | — | http_status |
| `thirdparties` | `thirdparty_update` | `PUT /api/index.php/thirdparties/{id}` | write | — | http_status |

Écrites à la main et gardées : `record_list`.

## Opérations exclues

Aucune.

## Écarts depuis la génération précédente

Première génération (version `0.1.0`, spécification `24.0`).

## Points à relire

- [x] `auth` : moyens api_key_header : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai status_get ; « qui suis-je » absent
- [x] `cases` : order_create : entrées du cas fixées par les réglages (date, lines, socid)
- [x] `i18n` : clés lyxal_i18n connect.dolibarr.name, connect.dolibarr.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : contact_create.array_options : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; contact_update.array_options : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; country_list.limit : valeur par défaut 100 (réglages [inputs.defaults]) ; intervention_create.array_options : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; invoice_create.array_options : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; invoice_create.lines[].array_options : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; invoice_line_add.array_options : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; invoice_update.array_options : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; order_create.array_options : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; order_create.lines[].array_options : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; order_line_add.array_options : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; order_update.array_options : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; payment_term_list.limit : valeur par défaut 100 (réglages [inputs.defaults]) ; payment_type_list.limit : valeur par défaut 100 (réglages [inputs.defaults]) ; product_create.array_options : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; product_update.array_options : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; project_create.array_options : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; project_update.array_options : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; proposal_create.array_options : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; proposal_create.lines[].array_options : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; proposal_line_add.array_options : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; proposal_update.array_options : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; supplier_invoice_create.array_options : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; supplier_invoice_line_add.array_options : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; task_create.array_options : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; texte vide accepté dans les champs facultatifs des corps d'écriture (réglages [inputs] empty_strings) ; thirdparty_create.array_options : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; thirdparty_update.array_options : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; ticket_create.array_options : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects) ; ticket_update.array_options : objet à clés libres, taille sérialisée bornée (réglages [inputs] free_objects)
- [x] `license` : licence de la spécification : description écrite pour Lyxal d'après la documentation publique (faits seulement), sous la licence du crate
- [x] `rate_limit` : débit déclaré : {"level": "connection", "per_second": 5} (documentation du service) et limites des réponses (4 Mio)
- [x] `secrets` : champs secrets retirés des réponses (output.redact) : api_key (36), online_payment_url (10), pass (36), pass_crypted (36), pass_indatabase (36), pass_indatabase_crypted (36), token (36), track_id (2), webservices_key (36)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : contact_delete, invoice_delete, invoice_paid_set, invoice_payment_create, invoice_validate, order_delete, product_delete, product_update, proposal_close, proposal_delete, stock_movement_create, supplier_invoice_payment_create, supplier_invoice_validate, thirdparty_delete
