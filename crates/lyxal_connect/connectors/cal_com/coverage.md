# Couverture du connecteur `cal_com`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : Cal.com API v2, version `1.0.0` (OpenAPI 3.0.0)
* Empreinte de la spécification : `sha256:42df64bf7ea6ba26b459665e9df6a9b814b8a6e5bbee6b11760ee90f25dcf52f`
* Source : non notée
* Licence de la spécification : dépôt de Cal.com sous AGPL-3.0, aucune licence propre à la description : non recopiée dans le dépôt (sha256 42df64bf7ea6ba26b459665e9df6a9b814b8a6e5bbee6b11760ee90f25dcf52f, relevée en décembre 2026), lue pour les noms, chemins et schémas
* Version du connecteur : `0.1.0`
* Opérations : 105 générées, 386 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `account` | `timezone_list` | `GET /v2/timezones` | read | — | success_code |
| `account` | `user_booking_limit_clear` | `DELETE /v2/me/booking-limits` | write | — | success_code |
| `account` | `user_booking_limit_get` | `GET /v2/me/booking-limits` | read | — | success_code |
| `account` | `user_booking_limit_update` | `PATCH /v2/me/booking-limits` | write | — | success_code |
| `account` | `user_update` | `PATCH /v2/me` | write | — | success_code |
| `attendees` | `booking_attendee_add` | `POST /v2/bookings/{bookingUid}/attendees` | write | — | success_code |
| `attendees` | `booking_attendee_get` | `GET /v2/bookings/{bookingUid}/attendees/{attendeeId}` | read | — | success_code |
| `attendees` | `booking_attendee_list` | `GET /v2/bookings/{bookingUid}/attendees` | read | — | success_code |
| `attendees` | `booking_guest_add` | `POST /v2/bookings/{bookingUid}/guests` | write | — | success_code |
| `bookings` | `booking_absence_mark` | `POST /v2/bookings/{bookingUid}/mark-absent` | write | — | success_code |
| `bookings` | `booking_cancel` | `POST /v2/bookings/{bookingUid}/cancel` | write | — | success_code |
| `bookings` | `booking_confirm` | `POST /v2/bookings/{bookingUid}/confirm` | write | — | success_code |
| `bookings` | `booking_create` | `POST /v2/bookings` | write | — | success_code |
| `bookings` | `booking_decline` | `POST /v2/bookings/{bookingUid}/decline` | write | — | success_code |
| `bookings` | `booking_get` | `GET /v2/bookings/{bookingUid}` | read | — | success_code |
| `bookings` | `booking_host_option_list` | `GET /v2/bookings/{bookingUid}/reassignment-options` | read | cursor_param | success_code |
| `bookings` | `booking_list` | `GET /v2/bookings` | read | cursor_param | success_code |
| `bookings` | `booking_location_update` | `PATCH /v2/bookings/{bookingUid}/location` | write | — | success_code |
| `bookings` | `booking_reassign` | `POST /v2/bookings/{bookingUid}/reassign` | write | — | success_code |
| `bookings` | `booking_reschedule` | `POST /v2/bookings/{bookingUid}/reschedule` | write | — | success_code |
| `bookings` | `booking_reschedule_request` | `POST /v2/bookings/{bookingUid}/request-reschedule` | write | — | success_code |
| `bookings` | `booking_seat_get` | `GET /v2/bookings/by-seat/{seatUid}` | read | — | success_code |
| `calendars` | `calendar_check` | `GET /v2/calendars/{calendar}/check` | read | — | success_code |
| `calendars` | `calendar_list` | `GET /v2/calendars` | read | — | success_code |
| `conferencing` | `conferencing_app_list` | `GET /v2/conferencing` | read | — | success_code |
| `conferencing` | `conferencing_default_get` | `GET /v2/conferencing/default` | read | — | success_code |
| `conferencing` | `conferencing_default_set` | `POST /v2/conferencing/{app}/default` | write | — | success_code |
| `contacts` | `contact_create` | `POST /v2/contacts` | write | — | success_code |
| `contacts` | `contact_delete` | `DELETE /v2/contacts/{id}` | write | — | success_code |
| `contacts` | `contact_list` | `GET /v2/contacts` | read | cursor_param | success_code |
| `contacts` | `contact_meeting_list` | `GET /v2/contacts/{id}/history` | read | cursor_param | success_code |
| `contacts` | `contact_note_get` | `GET /v2/contacts/{id}/note` | read | — | success_code |
| `contacts` | `contact_recent_list` | `GET /v2/contacts/recently-met` | read | cursor_param | success_code |
| `contacts` | `contact_suggestion_dismiss` | `POST /v2/contacts/suggestions/dismissals` | write | — | success_code |
| `contacts` | `contact_suggestion_list` | `GET /v2/contacts/suggestions` | read | cursor_param | success_code |
| `contacts` | `contact_tag_add` | `POST /v2/contacts/{id}/tags` | write | — | success_code |
| `contacts` | `contact_tag_create` | `POST /v2/contacts/tags` | write | — | success_code |
| `contacts` | `contact_tag_list` | `GET /v2/contacts/tags` | read | cursor_param | success_code |
| `contacts` | `contact_tag_remove` | `DELETE /v2/contacts/{id}/tags/{tagId}` | write | — | success_code |
| `contacts` | `contact_update` | `PATCH /v2/contacts/{id}` | write | — | success_code |
| `event_types` | `event_type_create` | `POST /v2/event-types` | write | — | success_code |
| `event_types` | `event_type_delete` | `DELETE /v2/event-types/{eventTypeId}` | write | — | success_code |
| `event_types` | `event_type_field_add` | `POST /v2/event-types/{eventTypeId}/booking-fields` | write | — | success_code |
| `event_types` | `event_type_field_delete` | `DELETE /v2/event-types/{eventTypeId}/booking-fields/{slug}` | write | — | success_code |
| `event_types` | `event_type_field_list` | `GET /v2/event-types/{eventTypeId}/booking-fields` | read | — | success_code |
| `event_types` | `event_type_field_replace` | `PUT /v2/event-types/{eventTypeId}/booking-fields` | write | — | success_code |
| `event_types` | `event_type_field_update` | `PATCH /v2/event-types/{eventTypeId}/booking-fields` | write | — | success_code |
| `event_types` | `event_type_get` | `GET /v2/event-types/{eventTypeId}` | read | — | success_code |
| `event_types` | `event_type_history_list` | `GET /v2/event-types/{eventTypeId}/history` | read | cursor_param | success_code |
| `event_types` | `event_type_invite_get` | `GET /v2/event-types/{eventTypeId}/calendar-invites` | read | — | success_code |
| `event_types` | `event_type_invite_update` | `PATCH /v2/event-types/{eventTypeId}/calendar-invites` | write | — | success_code |
| `event_types` | `event_type_list` | `GET /v2/event-types` | read | — | success_code |
| `event_types` | `event_type_scheduling_get` | `GET /v2/event-types/{eventTypeId}/scheduling-config` | read | — | success_code |
| `event_types` | `event_type_update` | `PATCH /v2/event-types/{eventTypeId}` | write | — | success_code |
| `out_of_office` | `absence_create` | `POST /v2/me/ooo` | write | — | success_code |
| `out_of_office` | `absence_delete` | `DELETE /v2/me/ooo/{oooId}` | write | — | success_code |
| `out_of_office` | `absence_list` | `GET /v2/me/ooo` | read | offset_limit | success_code |
| `out_of_office` | `absence_update` | `PATCH /v2/me/ooo/{oooId}` | write | — | success_code |
| `routing_forms` | `routing_form_slot_list` | `POST /v2/routing-forms/{routingFormId}/calculate-slots` | read | — | success_code |
| `schedules` | `schedule_create` | `POST /v2/schedules` | write | — | success_code |
| `schedules` | `schedule_default_get` | `GET /v2/schedules/default` | read | — | success_code |
| `schedules` | `schedule_delete` | `DELETE /v2/schedules/{scheduleId}` | write | — | success_code |
| `schedules` | `schedule_get` | `GET /v2/schedules/{scheduleId}` | read | — | success_code |
| `schedules` | `schedule_list` | `GET /v2/schedules` | read | — | success_code |
| `schedules` | `schedule_update` | `PATCH /v2/schedules/{scheduleId}` | write | — | success_code |
| `slots` | `slot_list` | `GET /v2/slots` | read | — | success_code |
| `slots` | `slot_reservation_create` | `POST /v2/slots/reservations` | write | — | success_code |
| `slots` | `slot_reservation_delete` | `DELETE /v2/slots/reservations/{uid}` | write | — | success_code |
| `slots` | `slot_reservation_get` | `GET /v2/slots/reservations/{uid}` | read | — | success_code |
| `slots` | `slot_reservation_update` | `PATCH /v2/slots/reservations/{uid}` | write | — | success_code |
| `team_event_types` | `team_event_type_create` | `POST /v2/teams/{teamId}/event-types` | write | — | success_code |
| `team_event_types` | `team_event_type_delete` | `DELETE /v2/teams/{teamId}/event-types/{eventTypeId}` | write | — | success_code |
| `team_event_types` | `team_event_type_field_add` | `POST /v2/teams/{teamId}/event-types/{eventTypeId}/booking-fields` | write | — | success_code |
| `team_event_types` | `team_event_type_field_delete` | `DELETE /v2/teams/{teamId}/event-types/{eventTypeId}/booking-fields/{slug}` | write | — | success_code |
| `team_event_types` | `team_event_type_field_list` | `GET /v2/teams/{teamId}/event-types/{eventTypeId}/booking-fields` | read | — | success_code |
| `team_event_types` | `team_event_type_field_replace` | `PUT /v2/teams/{teamId}/event-types/{eventTypeId}/booking-fields` | write | — | success_code |
| `team_event_types` | `team_event_type_field_update` | `PATCH /v2/teams/{teamId}/event-types/{eventTypeId}/booking-fields` | write | — | success_code |
| `team_event_types` | `team_event_type_get` | `GET /v2/teams/{teamId}/event-types/{eventTypeId}` | read | — | success_code |
| `team_event_types` | `team_event_type_invite_get` | `GET /v2/teams/{teamId}/event-types/{eventTypeId}/calendar-invites` | read | — | success_code |
| `team_event_types` | `team_event_type_invite_update` | `PATCH /v2/teams/{teamId}/event-types/{eventTypeId}/calendar-invites` | write | — | success_code |
| `team_event_types` | `team_event_type_list` | `GET /v2/teams/{teamId}/event-types` | read | — | success_code |
| `team_event_types` | `team_event_type_update` | `PATCH /v2/teams/{teamId}/event-types/{eventTypeId}` | write | — | success_code |
| `teams` | `team_absence_create` | `POST /v2/teams/{teamId}/users/{userId}/ooo` | write | — | success_code |
| `teams` | `team_absence_list` | `GET /v2/teams/{teamId}/users/{userId}/ooo` | read | offset_limit | success_code |
| `teams` | `team_absence_update` | `PATCH /v2/teams/{teamId}/users/{userId}/ooo/{oooId}` | write | — | success_code |
| `teams` | `team_booking_list` | `GET /v2/teams/{teamId}/bookings` | read | offset_limit | success_code |
| `teams` | `team_delete` | `DELETE /v2/teams/{teamId}` | write | — | success_code |
| `teams` | `team_get` | `GET /v2/teams/{teamId}` | read | — | success_code |
| `teams` | `team_list` | `GET /v2/teams` | read | — | success_code |
| `teams` | `team_member_add` | `POST /v2/teams/{teamId}/memberships` | write | — | success_code |
| `teams` | `team_member_get` | `GET /v2/teams/{teamId}/memberships/{membershipId}` | read | — | success_code |
| `teams` | `team_member_list` | `GET /v2/teams/{teamId}/memberships` | read | offset_limit | success_code |
| `teams` | `team_member_remove` | `DELETE /v2/teams/{teamId}/memberships/{membershipId}` | write | — | success_code |
| `teams` | `team_member_update` | `PATCH /v2/teams/{teamId}/memberships/{membershipId}` | write | — | success_code |
| `teams` | `team_schedule_list` | `GET /v2/teams/{teamId}/schedules` | read | offset_limit | success_code |
| `teams` | `team_update` | `PATCH /v2/teams/{teamId}` | write | — | success_code |
| `webhooks` | `event_type_webhook_delete` | `DELETE /v2/event-types/{eventTypeId}/webhooks/{webhookId}` | write | — | success_code |
| `webhooks` | `event_type_webhook_get` | `GET /v2/event-types/{eventTypeId}/webhooks/{webhookId}` | read | — | success_code |
| `webhooks` | `event_type_webhook_list` | `GET /v2/event-types/{eventTypeId}/webhooks` | read | offset_limit | success_code |
| `webhooks` | `team_event_type_webhook_delete` | `DELETE /v2/teams/{teamId}/event-types/{eventTypeId}/webhooks/{webhookId}` | write | — | success_code |
| `webhooks` | `team_event_type_webhook_get` | `GET /v2/teams/{teamId}/event-types/{eventTypeId}/webhooks/{webhookId}` | read | — | success_code |
| `webhooks` | `team_event_type_webhook_list` | `GET /v2/teams/{teamId}/event-types/{eventTypeId}/webhooks` | read | offset_limit | success_code |
| `webhooks` | `webhook_delete` | `DELETE /v2/webhooks/{webhookId}` | write | — | success_code |
| `webhooks` | `webhook_get` | `GET /v2/webhooks/{webhookId}` | read | — | success_code |
| `webhooks` | `webhook_list` | `GET /v2/webhooks` | read | offset_limit | success_code |

Écrites à la main et gardées : `user_whoami`.

## Opérations exclues

Hors du périmètre retenu (`[scope]` des réglages), par raison :

| Raison | Opérations |
| :--- | ---: |
| administration d'une organisation (offre Entreprise) : hors du périmètre de ce lot | 180 |
| évènements publics et leurs inscrits, fonction récente : hors du périmètre de ce lot | 41 |
| usage propre à l'interface de Cal.com (vues, statistiques, crédits, annuaire, retours) : hors du périmètre de ce lot | 36 |
| clients OAuth et utilisateurs gérés de l'ancienne plateforme : rendent des secrets et des jetons | 18 |
| évènements publics, réserves de limites et adresses vérifiées d'une équipe : hors du périmètre de ce lot | 18 |
| automatisations de Cal.com, leurs adresses vérifiées et leurs codes : hors du périmètre de ce lot | 14 |
| abonnements de l'application mobile, jetons à usage unique | 10 |
| raccordement d'un agenda : identifiants, adresse d'un flux privé ou parcours OAuth de Cal.com, à faire dans Cal.com | 6 |
| créneaux d'un hôte choisi, avec la réservation au nom d'un hôte, reportée | 5 |
| rend un jeton de réunion, une adresse signée de téléchargement ou un lien de réunion | 5 |
| création qui reçoit et rend le secret de signature du webhook (à faire dans Cal.com), ou suppression de tous les webhooks à la fois | 4 |
| désigne un agenda par son identifiant externe, qui peut être l'adresse privée d'un flux | 4 |
| lien privé d'un type de rendez-vous : le lien est l'accès | 4 |
| raccordement d'une application de visioconférence, à faire dans Cal.com | 4 |
| réservation au nom d'un hôte choisi ou au-delà de ses contraintes : réservée aux administrateurs, reportée | 4 |
| change l'adresse de rappel, les en-têtes ou le secret de signature d'un webhook | 3 |
| code de vérification envoyé à une personne ou reçu d'elle : code d'accès | 3 |
| raccordement d'un compte de paiement, à faire dans Cal.com | 3 |
| journal des livraisons d'un webhook : son usage est dans l'interface de Cal.com | 2 |
| journal interne d'une réservation, réservé aux administrateurs | 2 |
| lien d'accès d'un type de rendez-vous | 2 |
| parcours OAuth tenu par lyxal_connect, jamais une opération | 2 |
| rend le lien, le code et le mot de passe d'une réunion | 2 |
| résultat par place rendu dans un 200 : une place ignorée passerait pour un succès | 2 |
| état du parcours d'accueil de l'interface de Cal.com | 2 |
| création qui reçoit et rend le secret de signature du webhook : à faire dans Cal.com | 1 |
| doublon : `booking_reassign` choisit l'hôte par `user_uuid` | 1 |
| journal d'erreurs des intégrations de Cal.com avec un CRM | 1 |
| rend l'identifiant externe de l'agenda et de l'événement d'une réservation | 1 |
| rend le lien et le jeton d'invitation d'une équipe | 1 |
| rend une clé d'API | 1 |
| reçoit la clé d'API d'un service d'appels | 1 |
| réponses au formulaire dans un corps que la description ne dit pas | 1 |
| suppression d'une absence d'un membre : la description ne déclare pas l'identifiant du membre du chemin | 1 |
| écrite à la main (user_whoami) : l'adresse électronique n'est pas rendue | 1 |

## Écarts depuis la génération précédente

Première génération (version `0.1.0`, spécification `1.0.0`).

## Points à relire

- [x] `auth` : moyens bearer, oauth2_code : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai user_whoami ; « qui suis-je » user_whoami
- [x] `cases` : absence_list : exemple du paramètre sortEnd contraire à son schéma, écarté ; absence_list : exemple du paramètre sortStart contraire à son schéma, écarté ; booking_list : exemple du paramètre sortCreated contraire à son schéma, écarté ; booking_list : exemple du paramètre sortEnd contraire à son schéma, écarté ; booking_list : exemple du paramètre sortStart contraire à son schéma, écarté ; booking_list : exemple du paramètre sortUpdatedAt contraire à son schéma, écarté ; routing_form_slot_list : exemple du paramètre duration contraire à son schéma, écarté ; slot_list : exemple du paramètre duration contraire à son schéma, écarté ; slot_list : exemple du paramètre eventTypeId contraire à son schéma, écarté ; team_absence_list : exemple du paramètre sortEnd contraire à son schéma, écarté ; team_absence_list : exemple du paramètre sortStart contraire à son schéma, écarté ; team_booking_list : exemple du paramètre sortCreated contraire à son schéma, écarté ; team_booking_list : exemple du paramètre sortEnd contraire à son schéma, écarté ; team_booking_list : exemple du paramètre sortStart contraire à son schéma, écarté ; team_booking_list : exemple du paramètre sortUpdatedAt contraire à son schéma, écarté ; team_booking_list : exemple du paramètre status contraire à son schéma, écarté ; team_member_list : exemple du paramètre emails contraire à son schéma, écarté ; textes d'exemple remplacés par des textes fictifs ([cases.replace]) : 8
- [x] `core` : règle manquante du Core (signalée au CTO, non ajoutée) : uuid en texte (la règle uuid du Core n'accepte qu'un UUID natif) : remplacé par regex
- [x] `effects` : POST /v2/routing-forms/{routingFormId}/calculate-slots : effet read imposé par les réglages
- [x] `i18n` : clés lyxal_i18n connect.cal_com.name, connect.cal_com.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : PATCH /v2/event-types/{eventTypeId} : propriétés du corps non reprises (réglages [inputs.body_omitted]) : destinationCalendar ; PATCH /v2/me : propriétés du corps non reprises (réglages [inputs.body_omitted]) : email ; PATCH /v2/teams/{teamId}/event-types/{eventTypeId} : propriétés du corps non reprises (réglages [inputs.body_omitted]) : destinationCalendar ; POST /v2/bookings : propriétés du corps non reprises (réglages [inputs.body_omitted]) : emailVerificationCode, meetingUrl ; POST /v2/bookings/{bookingUid}/reschedule : propriétés du corps non reprises (réglages [inputs.body_omitted]) : emailVerificationCode ; POST /v2/event-types : propriétés du corps non reprises (réglages [inputs.body_omitted]) : destinationCalendar ; POST /v2/teams/{teamId}/event-types : propriétés du corps non reprises (réglages [inputs.body_omitted]) : destinationCalendar ; absence_list.take : valeur par défaut 250 (réglages [inputs.defaults]) ; booking_create.location : oneOf : formes au choix, propriétés de toutes les formes admises ; booking_location_update.location : oneOf : formes au choix, propriétés de toutes les formes admises ; en-tête Authorization non repris (réglages [inputs] headers_omitted) ; en-tête x-cal-client-id non repris (réglages [inputs] headers_omitted) ; en-tête x-cal-secret-key non repris (réglages [inputs] headers_omitted) ; event_type_create.booker_active_bookings_limit : oneOf : formes au choix, propriétés de toutes les formes admises ; event_type_create.booking_limits_count : oneOf : formes au choix, propriétés de toutes les formes admises ; event_type_create.booking_limits_duration : oneOf : formes au choix, propriétés de toutes les formes admises ; event_type_create.booking_window : oneOf : formes au choix, propriétés de toutes les formes admises ; event_type_create.booking_window.value : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; event_type_create.confirmation_policy : oneOf : formes au choix, propriétés de toutes les formes admises ; event_type_create.recurrence : oneOf : formes au choix, propriétés de toutes les formes admises ; event_type_create.seats : oneOf : formes au choix, propriétés de toutes les formes admises ; event_type_get.event_type_id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; event_type_update.booker_active_bookings_limit : oneOf : formes au choix, propriétés de toutes les formes admises ; event_type_update.booking_limits_count : oneOf : formes au choix, propriétés de toutes les formes admises ; event_type_update.booking_limits_duration : oneOf : formes au choix, propriétés de toutes les formes admises ; event_type_update.booking_window : oneOf : formes au choix, propriétés de toutes les formes admises ; event_type_update.booking_window.value : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; event_type_update.confirmation_policy : oneOf : formes au choix, propriétés de toutes les formes admises ; event_type_update.recurrence : oneOf : formes au choix, propriétés de toutes les formes admises ; event_type_update.seats : oneOf : formes au choix, propriétés de toutes les formes admises ; event_type_webhook_list.take : valeur par défaut 250 (réglages [inputs.defaults]) ; slot_list.host_usernames : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; team_absence_create.team_id : anyOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; team_absence_list.take : valeur par défaut 250 (réglages [inputs.defaults]) ; team_absence_list.team_id : anyOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; team_absence_update.team_id : anyOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; team_booking_list.take : valeur par défaut 100 (réglages [inputs.defaults]) ; team_booking_list.team_id : anyOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; team_delete.team_id : anyOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; team_event_type_create.booker_active_bookings_limit : oneOf : formes au choix, propriétés de toutes les formes admises ; team_event_type_create.booking_limits_count : oneOf : formes au choix, propriétés de toutes les formes admises ; team_event_type_create.booking_limits_duration : oneOf : formes au choix, propriétés de toutes les formes admises ; team_event_type_create.booking_window : oneOf : formes au choix, propriétés de toutes les formes admises ; team_event_type_create.booking_window.value : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; team_event_type_create.confirmation_policy : oneOf : formes au choix, propriétés de toutes les formes admises ; team_event_type_create.recurrence : oneOf : formes au choix, propriétés de toutes les formes admises ; team_event_type_create.seats : oneOf : formes au choix, propriétés de toutes les formes admises ; team_event_type_create.team_id : anyOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; team_event_type_delete.event_type_id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; team_event_type_delete.team_id : anyOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; team_event_type_field_add.event_type_id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; team_event_type_field_add.team_id : anyOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; team_event_type_field_delete.event_type_id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; team_event_type_field_delete.team_id : anyOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; team_event_type_field_list.event_type_id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; team_event_type_field_list.team_id : anyOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; team_event_type_field_replace.event_type_id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; team_event_type_field_replace.team_id : anyOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; team_event_type_field_update.event_type_id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; team_event_type_field_update.team_id : anyOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; team_event_type_get.event_type_id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; team_event_type_get.team_id : anyOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; team_event_type_invite_get.event_type_id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; team_event_type_invite_get.team_id : anyOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; team_event_type_invite_update.event_type_id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; team_event_type_invite_update.team_id : anyOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; team_event_type_list.team_id : anyOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; team_event_type_update.booker_active_bookings_limit : oneOf : formes au choix, propriétés de toutes les formes admises ; team_event_type_update.booking_limits_count : oneOf : formes au choix, propriétés de toutes les formes admises ; team_event_type_update.booking_limits_duration : oneOf : formes au choix, propriétés de toutes les formes admises ; team_event_type_update.booking_window : oneOf : formes au choix, propriétés de toutes les formes admises ; team_event_type_update.booking_window.value : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; team_event_type_update.confirmation_policy : oneOf : formes au choix, propriétés de toutes les formes admises ; team_event_type_update.event_type_id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; team_event_type_update.recurrence : oneOf : formes au choix, propriétés de toutes les formes admises ; team_event_type_update.seats : oneOf : formes au choix, propriétés de toutes les formes admises ; team_event_type_update.team_id : anyOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; team_event_type_webhook_delete.team_id : anyOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; team_event_type_webhook_get.team_id : anyOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; team_event_type_webhook_list.take : valeur par défaut 250 (réglages [inputs.defaults]) ; team_event_type_webhook_list.team_id : anyOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; team_get.team_id : anyOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; team_member_add.team_id : anyOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; team_member_get.team_id : anyOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; team_member_list.take : valeur par défaut 250 (réglages [inputs.defaults]) ; team_member_list.team_id : anyOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; team_member_remove.team_id : anyOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; team_member_update.team_id : anyOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; team_schedule_list.take : valeur par défaut 250 (réglages [inputs.defaults]) ; team_schedule_list.team_id : anyOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; team_update.team_id : anyOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; webhook_list.take : valeur par défaut 250 (réglages [inputs.defaults])
- [x] `license` : licence de la spécification : dépôt de Cal.com sous AGPL-3.0, aucune licence propre à la description : non recopiée dans le dépôt (sha256 42df64bf7ea6ba26b459665e9df6a9b814b8a6e5bbee6b11760ee90f25dcf52f, relevée en décembre 2026), lue pour les noms, chemins et schémas
- [x] `pagination` : booking_attendee_list : liste sans pagination reconnue (none) ; conferencing_app_list : liste sans pagination reconnue (none) ; event_type_list : liste sans pagination reconnue (none) ; schedule_list : liste sans pagination reconnue (none) ; team_event_type_list : liste sans pagination reconnue (none) ; team_list : liste sans pagination reconnue (none) ; timezone_list : liste sans pagination reconnue (none)
- [x] `rate_limit` : débit déclaré : {"level": "connection", "per_second": 2} (documentation du service) et limites des réponses (4 Mio)
- [x] `secrets` : champs secrets retirés des réponses (output.redact) : /**/metadata/videoCallUrl (12), appLink (1), customHeaders (9), externalId (9), link (8), location (20), meetingUrl (12), secret (9), subscriberUrl (9)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : absence_delete, booking_cancel, booking_reschedule_request, contact_delete, contact_tag_remove, event_type_delete, event_type_field_delete, event_type_webhook_delete, schedule_delete, slot_reservation_delete, team_delete, team_event_type_delete, team_event_type_field_delete, team_event_type_webhook_delete, team_member_add, team_member_remove, team_member_update, user_booking_limit_clear, webhook_delete
