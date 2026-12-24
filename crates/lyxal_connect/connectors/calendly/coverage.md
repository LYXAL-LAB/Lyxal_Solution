# Couverture du connecteur `calendly`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : Calendly API, version `2.0.0` (OpenAPI 3.1.0)
* Empreinte de la spécification : `sha256:cfdbe601179595ae2981dd27908a92f05db0b0a4d0937dd410ca1edcbf6926d2`
* Source : https://developer.calendly.com/openapi/calendly-api.json (description OpenAPI 3.1 de l'API v2, lue le 2026-12-24)
* Licence de la spécification : aucune licence de la description : non recopiée, adresse et empreinte notées
* Version du connecteur : `0.1.0`
* Opérations : 83 générées, 5 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `availability` | `event_type_availability_schedule_list` | `GET /event_type_availability_schedules` | read | page_token | http_status |
| `availability` | `event_type_availability_schedule_update` | `PATCH /event_type_availability_schedules` | write | — | http_status |
| `availability` | `event_type_meeting_limit_get` | `GET /event_type_meeting_limits` | read | page_token | http_status |
| `availability` | `event_type_meeting_limit_update` | `PATCH /event_type_meeting_limits` | write | — | http_status |
| `availability` | `user_availability_schedule_create` | `POST /user_availability_schedules` | write | — | http_status |
| `availability` | `user_availability_schedule_get` | `GET /user_availability_schedules/{uuid}` | read | — | http_status |
| `availability` | `user_availability_schedule_list` | `GET /user_availability_schedules` | read | page_token | http_status |
| `availability` | `user_availability_schedule_update` | `PATCH /user_availability_schedules/{uuid}` | write | — | http_status |
| `availability` | `user_busy_time_list` | `GET /user_busy_times` | read | page_token | http_status |
| `availability` | `user_holiday_list` | `GET /user_holidays` | read | page_token | http_status |
| `availability` | `user_holiday_update` | `PATCH /user_holidays/{key}` | write | — | http_status |
| `availability` | `user_meeting_limit_get` | `GET /user_meeting_limits` | read | page_token | http_status |
| `availability` | `user_meeting_limit_update` | `PATCH /user_meeting_limits` | write | — | http_status |
| `contacts` | `contact_create` | `POST /contacts` | write | — | http_status |
| `contacts` | `contact_custom_field_create` | `POST /contacts/custom_field_definitions` | write | — | http_status |
| `contacts` | `contact_custom_field_get` | `GET /contacts/custom_field_definitions/{uuid}` | read | — | http_status |
| `contacts` | `contact_custom_field_list` | `GET /contacts/custom_field_definitions` | read | page_token | http_status |
| `contacts` | `contact_delete` | `DELETE /contacts/{uuid}` | write | — | http_status |
| `contacts` | `contact_get` | `GET /contacts/{uuid}` | read | — | http_status |
| `contacts` | `contact_group_create` | `POST /contact_lists` | write | — | http_status |
| `contacts` | `contact_group_get` | `GET /contact_lists/{uuid}` | read | — | http_status |
| `contacts` | `contact_group_list` | `GET /contact_lists` | read | page_token | http_status |
| `contacts` | `contact_group_update` | `PATCH /contact_lists/{uuid}` | write | — | http_status |
| `contacts` | `contact_list` | `GET /contacts` | read | page_token | http_status |
| `contacts` | `contact_update` | `PATCH /contacts/{uuid}` | write | — | http_status |
| `contacts` | `note_create` | `POST /notes` | write | — | http_status |
| `contacts` | `note_get` | `GET /notes/{uuid}` | read | — | http_status |
| `contacts` | `note_list` | `GET /notes` | read | page_token | http_status |
| `event_types` | `event_type_available_time_list` | `GET /event_type_available_times` | read | page_token | http_status |
| `event_types` | `event_type_create` | `POST /event_types` | write | — | http_status |
| `event_types` | `event_type_get` | `GET /event_types/{uuid}` | read | — | http_status |
| `event_types` | `event_type_host_list` | `GET /event_type_memberships` | read | page_token | http_status |
| `event_types` | `event_type_list` | `GET /event_types` | read | page_token | http_status |
| `event_types` | `event_type_notification_setting_get` | `GET /event_type_notification_settings` | read | page_token | http_status |
| `event_types` | `event_type_notification_setting_update` | `PATCH /event_type_notification_settings` | write | — | http_status |
| `event_types` | `event_type_update` | `PATCH /event_types/{uuid}` | write | — | http_status |
| `event_types` | `one_off_event_type_create` | `POST /one_off_event_types` | write | — | http_status |
| `links` | `scheduling_link_create` | `POST /scheduling_links` | write | — | http_status |
| `links` | `share_create` | `POST /shares` | write | — | http_status |
| `links` | `share_delete` | `DELETE /shares/{uuid}` | write | — | http_status |
| `links` | `share_list` | `GET /shares` | read | page_token | http_status |
| `links` | `share_update` | `PATCH /shares/{uuid}` | write | — | http_status |
| `meeting_recaps` | `meeting_recap_delete` | `DELETE /meeting_recaps/{uuid}` | write | — | http_status |
| `meeting_recaps` | `meeting_recap_get` | `GET /meeting_recaps/{uuid}` | read | — | http_status |
| `meeting_recaps` | `meeting_recap_list` | `GET /meeting_recaps` | read | page_token | http_status |
| `meeting_recaps` | `meeting_recap_transcript_get` | `GET /meeting_recaps/{uuid}/transcript` | read | — | http_status |
| `meeting_recaps` | `meeting_recap_update` | `PATCH /meeting_recaps/{uuid}` | write | — | http_status |
| `organizations` | `activity_log_entry_list` | `GET /activity_log_entries` | read | page_token | http_status |
| `organizations` | `group_get` | `GET /groups/{uuid}` | read | — | http_status |
| `organizations` | `group_list` | `GET /groups` | read | page_token | http_status |
| `organizations` | `group_relationship_get` | `GET /group_relationships/{uuid}` | read | — | http_status |
| `organizations` | `group_relationship_list` | `GET /group_relationships` | read | page_token | http_status |
| `organizations` | `invitee_data_delete` | `POST /data_compliance/deletion/invitees` | write | — | http_status |
| `organizations` | `organization_get` | `GET /organizations/{uuid}` | read | — | http_status |
| `organizations` | `organization_invitation_create` | `POST /organizations/{uuid}/invitations` | write | — | http_status |
| `organizations` | `organization_invitation_delete` | `DELETE /organizations/{org_uuid}/invitations/{uuid}` | write | — | http_status |
| `organizations` | `organization_invitation_get` | `GET /organizations/{org_uuid}/invitations/{uuid}` | read | — | http_status |
| `organizations` | `organization_invitation_list` | `GET /organizations/{uuid}/invitations` | read | page_token | http_status |
| `organizations` | `organization_membership_delete` | `DELETE /organization_memberships/{uuid}` | write | — | http_status |
| `organizations` | `organization_membership_get` | `GET /organization_memberships/{uuid}` | read | — | http_status |
| `organizations` | `organization_membership_list` | `GET /organization_memberships` | read | page_token | http_status |
| `organizations` | `outgoing_communication_list` | `GET /outgoing_communications` | read | page_token | http_status |
| `organizations` | `scheduled_event_data_delete` | `POST /data_compliance/deletion/events` | write | — | http_status |
| `organizations` | `team_get` | `GET /teams/{team_uuid}` | read | — | http_status |
| `organizations` | `team_list` | `GET /teams` | read | page_token | http_status |
| `routing_forms` | `routing_form_get` | `GET /routing_forms/{uuid}` | read | — | http_status |
| `routing_forms` | `routing_form_list` | `GET /routing_forms` | read | page_token | http_status |
| `routing_forms` | `routing_form_submission_get` | `GET /routing_form_submissions/{uuid}` | read | — | http_status |
| `routing_forms` | `routing_form_submission_list` | `GET /routing_form_submissions` | read | page_token | http_status |
| `scheduled_events` | `invitee_create` | `POST /invitees` | write | — | http_status |
| `scheduled_events` | `invitee_no_show_create` | `POST /invitee_no_shows` | write | — | http_status |
| `scheduled_events` | `invitee_no_show_delete` | `DELETE /invitee_no_shows/{uuid}` | write | — | http_status |
| `scheduled_events` | `invitee_no_show_get` | `GET /invitee_no_shows/{uuid}` | read | — | http_status |
| `scheduled_events` | `scheduled_event_cancel` | `POST /scheduled_events/{uuid}/cancellation` | write | — | http_status |
| `scheduled_events` | `scheduled_event_get` | `GET /scheduled_events/{uuid}` | read | — | http_status |
| `scheduled_events` | `scheduled_event_invitee_get` | `GET /scheduled_events/{event_uuid}/invitees/{invitee_uuid}` | read | — | http_status |
| `scheduled_events` | `scheduled_event_invitee_list` | `GET /scheduled_events/{uuid}/invitees` | read | page_token | http_status |
| `scheduled_events` | `scheduled_event_list` | `GET /scheduled_events` | read | page_token | http_status |
| `users` | `location_list` | `GET /locations` | read | page_token | http_status |
| `users` | `user_get` | `GET /users/{uuid}` | read | — | http_status |
| `webhooks` | `webhook_subscription_delete` | `DELETE /webhook_subscriptions/{webhook_uuid}` | write | — | http_status |
| `webhooks` | `webhook_subscription_get` | `GET /webhook_subscriptions/{webhook_uuid}` | read | — | http_status |
| `webhooks` | `webhook_subscription_list` | `GET /webhook_subscriptions` | read | page_token | http_status |

Écrites à la main et gardées : `user_whoami`.

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `GET /sample_webhook_data` | exemple fictif d'une remise de webhook, liens d'annulation et de report compris : sans usage hors du développement | réglages |
| `GET /users/me` | écrite à la main (user_whoami) : seuls l'adresse d'API et le nom de la personne sont rendus | réglages |
| `POST /contact_lists/{uuid}/memberships` | résultat rendu contact par contact (invalid, failed) dans un 200 : un refus passerait pour un succès | réglages |
| `POST /contact_lists/{uuid}/memberships/removal` | résultat rendu contact par contact (invalid, failed) dans un 200 : un refus passerait pour un succès | réglages |
| `POST /webhook_subscriptions` | reçoit la clé de signature et l'adresse de rappel : l'abonnement se crée par l'API de Calendly, hors de Lyxal | réglages |

## Écarts depuis la génération précédente

Première génération (version `0.1.0`, spécification `2.0.0`).

## Points à relire

- [x] `auth` : moyens bearer, oauth2_code : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai user_whoami ; « qui suis-je » user_whoami
- [x] `cases` : contact_update : entrées du cas fixées par les réglages (name, timezone) ; event_type_meeting_limit_update : entrées du cas fixées par les réglages (daily_limit, weekly_limit) ; event_type_notification_setting_update : entrées du cas fixées par les réglages (cancellation_policy, confirmation_type) ; event_type_update : entrées du cas fixées par les réglages (active, name) ; invitee_no_show_create : entrées du cas fixées par les réglages (invitee) ; meeting_recap_update : entrées du cas fixées par les réglages (action_items_md, summary_md) ; scheduled_event_cancel : entrées du cas fixées par les réglages (reason) ; share_update : entrées du cas fixées par les réglages (contact, name) ; user_availability_schedule_create : entrées du cas fixées par les réglages (name, rules, timezone) ; user_availability_schedule_update : entrées du cas fixées par les réglages (name, timezone) ; user_holiday_update : entrées du cas fixées par les réglages (enabled) ; user_meeting_limit_update : entrées du cas fixées par les réglages (daily_limit, weekly_limit)
- [x] `i18n` : clés lyxal_i18n connect.calendly.name, connect.calendly.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : POST /contact_lists : propriétés du corps non reprises (réglages [inputs.body_omitted]) : contacts ; contact_create.phone_numbers[].phone_number : règle phone déduite du nom ; contact_custom_field_create.currency : règle currency_code déduite du nom ; contact_list.phone_number : règle phone déduite du nom ; contact_update.phone_numbers[].phone_number : règle phone déduite du nom ; event_type_availability_schedule_update.availability_rule.rules[].intervals[] : objet de plus de 4 niveaux, taille sérialisée bornée ; event_type_create.locations[].phone_number : règle phone déduite du nom ; event_type_update.locations[].phone_number : règle phone déduite du nom ; invitee_create.location : oneOf : forme la plus large (taille sérialisée bornée) ; one_off_event_type_create.date_setting : oneOf : forme la plus large (taille sérialisée bornée) ; one_off_event_type_create.location : oneOf : forme la plus large (taille sérialisée bornée) ; paramètre de requête page_token ajouté à 12 lectures de liste (réglages [inputs.list_query] : non déclaré par la description) ; share_create.availability_rule.rules[].intervals[] : objet de plus de 4 niveaux, taille sérialisée bornée ; share_create.location_configurations[].phone_number : règle phone déduite du nom ; share_update.availability_rule.rules[].intervals[] : objet de plus de 4 niveaux, taille sérialisée bornée ; share_update.location_configurations[].phone_number : règle phone déduite du nom
- [x] `license` : licence de la spécification : aucune licence de la description : non recopiée, adresse et empreinte notées
- [x] `rate_limit` : débit déclaré : {"level": "connection", "per_second": 1} (documentation du service) et limites des réponses (4 Mio)
- [x] `secrets` : champs secrets retirés des réponses (output.redact) : /collection/*/location/data (2), /resource/location/data (3), body (1), booking_url (2), callback_url (2), cancel_url (3), join_url (5), password (5), reschedule_url (3)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : contact_delete, invitee_data_delete, invitee_no_show_delete, meeting_recap_delete, organization_invitation_create, organization_invitation_delete, organization_membership_delete, scheduled_event_cancel, scheduled_event_data_delete, share_delete, webhook_subscription_delete
