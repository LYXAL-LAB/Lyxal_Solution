# Couverture du connecteur `twilio`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : 4 descriptions OpenAPI, version `1.0.0` (OpenAPI en 4 fichiers)
* Empreinte de la spécification : `sha256:91202852166e335de5ebef98ae03dabf8830241d3416767ff64273581b4c6c3d`
* Source : https://github.com/twilio/twilio-oai (spec/json/twilio_api_v2010.json, twilio_messaging_v1.json, twilio_verify_v2.json et twilio_lookups_v2.json, téléchargées le 2026-12-24)
* Licence de la spécification : MIT (dépôt twilio/twilio-oai ; info.license de chaque description : Apache 2.0), recopiées avec le texte de la licence dans crates/lyxal_connect/specs/twilio/LICENSE
* Version du connecteur : `0.1.0`
* Opérations : 149 générées, 179 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `account` | `application_delete` | `DELETE /2010-04-01/Accounts/{AccountSid}/Applications/{Sid}.json` | write | — | json_pointer |
| `account` | `application_get` | `GET /2010-04-01/Accounts/{AccountSid}/Applications/{Sid}.json` | read | — | json_pointer |
| `account` | `application_list` | `GET /2010-04-01/Accounts/{AccountSid}/Applications.json` | read | next_url | json_pointer |
| `account` | `balance_get` | `GET /2010-04-01/Accounts/{AccountSid}/Balance.json` | read | — | json_pointer |
| `account` | `usage_all_time_list` | `GET /2010-04-01/Accounts/{AccountSid}/Usage/Records/AllTime.json` | read | next_url | json_pointer |
| `account` | `usage_daily_list` | `GET /2010-04-01/Accounts/{AccountSid}/Usage/Records/Daily.json` | read | next_url | json_pointer |
| `account` | `usage_last_month_list` | `GET /2010-04-01/Accounts/{AccountSid}/Usage/Records/LastMonth.json` | read | next_url | json_pointer |
| `account` | `usage_monthly_list` | `GET /2010-04-01/Accounts/{AccountSid}/Usage/Records/Monthly.json` | read | next_url | json_pointer |
| `account` | `usage_record_list` | `GET /2010-04-01/Accounts/{AccountSid}/Usage/Records.json` | read | next_url | json_pointer |
| `account` | `usage_this_month_list` | `GET /2010-04-01/Accounts/{AccountSid}/Usage/Records/ThisMonth.json` | read | next_url | json_pointer |
| `account` | `usage_today_list` | `GET /2010-04-01/Accounts/{AccountSid}/Usage/Records/Today.json` | read | next_url | json_pointer |
| `account` | `usage_trigger_delete` | `DELETE /2010-04-01/Accounts/{AccountSid}/Usage/Triggers/{Sid}.json` | write | — | json_pointer |
| `account` | `usage_trigger_get` | `GET /2010-04-01/Accounts/{AccountSid}/Usage/Triggers/{Sid}.json` | read | — | json_pointer |
| `account` | `usage_trigger_list` | `GET /2010-04-01/Accounts/{AccountSid}/Usage/Triggers.json` | read | next_url | json_pointer |
| `account` | `usage_yearly_list` | `GET /2010-04-01/Accounts/{AccountSid}/Usage/Records/Yearly.json` | read | next_url | json_pointer |
| `account` | `usage_yesterday_list` | `GET /2010-04-01/Accounts/{AccountSid}/Usage/Records/Yesterday.json` | read | next_url | json_pointer |
| `calls` | `call_create` | `POST /2010-04-01/Accounts/{AccountSid}/Calls.json` | write | — | json_pointer |
| `calls` | `call_delete` | `DELETE /2010-04-01/Accounts/{AccountSid}/Calls/{Sid}.json` | write | — | json_pointer |
| `calls` | `call_get` | `GET /2010-04-01/Accounts/{AccountSid}/Calls/{Sid}.json` | read | — | json_pointer |
| `calls` | `call_list` | `GET /2010-04-01/Accounts/{AccountSid}/Calls.json` | read | next_url | json_pointer |
| `calls` | `call_update` | `POST /2010-04-01/Accounts/{AccountSid}/Calls/{Sid}.json` | write | — | json_pointer |
| `calls` | `queue_create` | `POST /2010-04-01/Accounts/{AccountSid}/Queues.json` | write | — | json_pointer |
| `calls` | `queue_delete` | `DELETE /2010-04-01/Accounts/{AccountSid}/Queues/{Sid}.json` | write | — | json_pointer |
| `calls` | `queue_get` | `GET /2010-04-01/Accounts/{AccountSid}/Queues/{Sid}.json` | read | — | json_pointer |
| `calls` | `queue_list` | `GET /2010-04-01/Accounts/{AccountSid}/Queues.json` | read | next_url | json_pointer |
| `calls` | `queue_member_get` | `GET /2010-04-01/Accounts/{AccountSid}/Queues/{QueueSid}/Members/{CallSid}.json` | read | — | json_pointer |
| `calls` | `queue_member_list` | `GET /2010-04-01/Accounts/{AccountSid}/Queues/{QueueSid}/Members.json` | read | next_url | json_pointer |
| `calls` | `queue_update` | `POST /2010-04-01/Accounts/{AccountSid}/Queues/{Sid}.json` | write | — | json_pointer |
| `conferences` | `conference_get` | `GET /2010-04-01/Accounts/{AccountSid}/Conferences/{Sid}.json` | read | — | json_pointer |
| `conferences` | `conference_list` | `GET /2010-04-01/Accounts/{AccountSid}/Conferences.json` | read | next_url | json_pointer |
| `conferences` | `conference_participant_add` | `POST /2010-04-01/Accounts/{AccountSid}/Conferences/{ConferenceSid}/Participants.json` | write | — | json_pointer |
| `conferences` | `conference_participant_get` | `GET /2010-04-01/Accounts/{AccountSid}/Conferences/{ConferenceSid}/Participants/{CallSid}.json` | read | — | json_pointer |
| `conferences` | `conference_participant_list` | `GET /2010-04-01/Accounts/{AccountSid}/Conferences/{ConferenceSid}/Participants.json` | read | next_url | json_pointer |
| `conferences` | `conference_participant_remove` | `DELETE /2010-04-01/Accounts/{AccountSid}/Conferences/{ConferenceSid}/Participants/{CallSid}.json` | write | — | json_pointer |
| `conferences` | `conference_participant_update` | `POST /2010-04-01/Accounts/{AccountSid}/Conferences/{ConferenceSid}/Participants/{CallSid}.json` | write | — | json_pointer |
| `conferences` | `conference_update` | `POST /2010-04-01/Accounts/{AccountSid}/Conferences/{Sid}.json` | write | — | json_pointer |
| `lookup` | `phone_number_lookup` | `GET /v2/PhoneNumbers/{PhoneNumber}` | read | — | json_pointer |
| `messages` | `message_create` | `POST /2010-04-01/Accounts/{AccountSid}/Messages.json` | write | — | json_pointer |
| `messages` | `message_delete` | `DELETE /2010-04-01/Accounts/{AccountSid}/Messages/{Sid}.json` | write | — | json_pointer |
| `messages` | `message_feedback_create` | `POST /2010-04-01/Accounts/{AccountSid}/Messages/{MessageSid}/Feedback.json` | write | — | json_pointer |
| `messages` | `message_get` | `GET /2010-04-01/Accounts/{AccountSid}/Messages/{Sid}.json` | read | — | json_pointer |
| `messages` | `message_list` | `GET /2010-04-01/Accounts/{AccountSid}/Messages.json` | read | next_url | json_pointer |
| `messages` | `message_media_delete` | `DELETE /2010-04-01/Accounts/{AccountSid}/Messages/{MessageSid}/Media/{Sid}.json` | write | — | json_pointer |
| `messages` | `message_media_get` | `GET /2010-04-01/Accounts/{AccountSid}/Messages/{MessageSid}/Media/{Sid}.json` | read | — | json_pointer |
| `messages` | `message_media_list` | `GET /2010-04-01/Accounts/{AccountSid}/Messages/{MessageSid}/Media.json` | read | next_url | json_pointer |
| `messages` | `message_update` | `POST /2010-04-01/Accounts/{AccountSid}/Messages/{Sid}.json` | write | — | json_pointer |
| `messages` | `short_code_get` | `GET /2010-04-01/Accounts/{AccountSid}/SMS/ShortCodes/{Sid}.json` | read | — | json_pointer |
| `messages` | `short_code_list` | `GET /2010-04-01/Accounts/{AccountSid}/SMS/ShortCodes.json` | read | next_url | json_pointer |
| `messaging` | `messaging_alpha_sender_add` | `POST /v1/Services/{ServiceSid}/AlphaSenders` | write | — | json_pointer |
| `messaging` | `messaging_alpha_sender_get` | `GET /v1/Services/{ServiceSid}/AlphaSenders/{Sid}` | read | — | json_pointer |
| `messaging` | `messaging_alpha_sender_list` | `GET /v1/Services/{ServiceSid}/AlphaSenders` | read | next_url | json_pointer |
| `messaging` | `messaging_alpha_sender_remove` | `DELETE /v1/Services/{ServiceSid}/AlphaSenders/{Sid}` | write | — | json_pointer |
| `messaging` | `messaging_channel_sender_add` | `POST /v1/Services/{MessagingServiceSid}/ChannelSenders` | write | — | json_pointer |
| `messaging` | `messaging_channel_sender_get` | `GET /v1/Services/{MessagingServiceSid}/ChannelSenders/{Sid}` | read | — | json_pointer |
| `messaging` | `messaging_channel_sender_list` | `GET /v1/Services/{MessagingServiceSid}/ChannelSenders` | read | next_url | json_pointer |
| `messaging` | `messaging_channel_sender_remove` | `DELETE /v1/Services/{MessagingServiceSid}/ChannelSenders/{Sid}` | write | — | json_pointer |
| `messaging` | `messaging_country_sender_add` | `POST /v1/Services/{ServiceSid}/DestinationAlphaSenders` | write | — | json_pointer |
| `messaging` | `messaging_country_sender_get` | `GET /v1/Services/{ServiceSid}/DestinationAlphaSenders/{Sid}` | read | — | json_pointer |
| `messaging` | `messaging_country_sender_list` | `GET /v1/Services/{ServiceSid}/DestinationAlphaSenders` | read | next_url | json_pointer |
| `messaging` | `messaging_country_sender_remove` | `DELETE /v1/Services/{ServiceSid}/DestinationAlphaSenders/{Sid}` | write | — | json_pointer |
| `messaging` | `messaging_phone_number_add` | `POST /v1/Services/{ServiceSid}/PhoneNumbers` | write | — | json_pointer |
| `messaging` | `messaging_phone_number_get` | `GET /v1/Services/{ServiceSid}/PhoneNumbers/{Sid}` | read | — | json_pointer |
| `messaging` | `messaging_phone_number_list` | `GET /v1/Services/{ServiceSid}/PhoneNumbers` | read | next_url | json_pointer |
| `messaging` | `messaging_phone_number_remove` | `DELETE /v1/Services/{ServiceSid}/PhoneNumbers/{Sid}` | write | — | json_pointer |
| `messaging` | `messaging_service_create` | `POST /v1/Services` | write | — | json_pointer |
| `messaging` | `messaging_service_delete` | `DELETE /v1/Services/{Sid}` | write | — | json_pointer |
| `messaging` | `messaging_service_get` | `GET /v1/Services/{Sid}` | read | — | json_pointer |
| `messaging` | `messaging_service_list` | `GET /v1/Services` | read | next_url | json_pointer |
| `messaging` | `messaging_service_update` | `POST /v1/Services/{Sid}` | write | — | json_pointer |
| `messaging` | `messaging_short_code_add` | `POST /v1/Services/{ServiceSid}/ShortCodes` | write | — | json_pointer |
| `messaging` | `messaging_short_code_get` | `GET /v1/Services/{ServiceSid}/ShortCodes/{Sid}` | read | — | json_pointer |
| `messaging` | `messaging_short_code_list` | `GET /v1/Services/{ServiceSid}/ShortCodes` | read | next_url | json_pointer |
| `messaging` | `messaging_short_code_remove` | `DELETE /v1/Services/{ServiceSid}/ShortCodes/{Sid}` | write | — | json_pointer |
| `messaging` | `messaging_use_case_list` | `GET /v1/Services/Usecases` | read | — | json_pointer |
| `numbers` | `address_create` | `POST /2010-04-01/Accounts/{AccountSid}/Addresses.json` | write | — | json_pointer |
| `numbers` | `address_delete` | `DELETE /2010-04-01/Accounts/{AccountSid}/Addresses/{Sid}.json` | write | — | json_pointer |
| `numbers` | `address_get` | `GET /2010-04-01/Accounts/{AccountSid}/Addresses/{Sid}.json` | read | — | json_pointer |
| `numbers` | `address_list` | `GET /2010-04-01/Accounts/{AccountSid}/Addresses.json` | read | next_url | json_pointer |
| `numbers` | `address_phone_number_list` | `GET /2010-04-01/Accounts/{AccountSid}/Addresses/{AddressSid}/DependentPhoneNumbers.json` | read | next_url | json_pointer |
| `numbers` | `address_update` | `POST /2010-04-01/Accounts/{AccountSid}/Addresses/{Sid}.json` | write | — | json_pointer |
| `numbers` | `available_country_get` | `GET /2010-04-01/Accounts/{AccountSid}/AvailablePhoneNumbers/{CountryCode}.json` | read | — | json_pointer |
| `numbers` | `available_country_list` | `GET /2010-04-01/Accounts/{AccountSid}/AvailablePhoneNumbers.json` | read | next_url | json_pointer |
| `numbers` | `available_local_search` | `GET /2010-04-01/Accounts/{AccountSid}/AvailablePhoneNumbers/{CountryCode}/Local.json` | read | next_url | json_pointer |
| `numbers` | `available_machine_search` | `GET /2010-04-01/Accounts/{AccountSid}/AvailablePhoneNumbers/{CountryCode}/MachineToMachine.json` | read | next_url | json_pointer |
| `numbers` | `available_mobile_search` | `GET /2010-04-01/Accounts/{AccountSid}/AvailablePhoneNumbers/{CountryCode}/Mobile.json` | read | next_url | json_pointer |
| `numbers` | `available_national_search` | `GET /2010-04-01/Accounts/{AccountSid}/AvailablePhoneNumbers/{CountryCode}/National.json` | read | next_url | json_pointer |
| `numbers` | `available_shared_cost_search` | `GET /2010-04-01/Accounts/{AccountSid}/AvailablePhoneNumbers/{CountryCode}/SharedCost.json` | read | next_url | json_pointer |
| `numbers` | `available_toll_free_search` | `GET /2010-04-01/Accounts/{AccountSid}/AvailablePhoneNumbers/{CountryCode}/TollFree.json` | read | next_url | json_pointer |
| `numbers` | `available_voip_search` | `GET /2010-04-01/Accounts/{AccountSid}/AvailablePhoneNumbers/{CountryCode}/Voip.json` | read | next_url | json_pointer |
| `numbers` | `caller_id_delete` | `DELETE /2010-04-01/Accounts/{AccountSid}/OutgoingCallerIds/{Sid}.json` | write | — | json_pointer |
| `numbers` | `caller_id_get` | `GET /2010-04-01/Accounts/{AccountSid}/OutgoingCallerIds/{Sid}.json` | read | — | json_pointer |
| `numbers` | `caller_id_list` | `GET /2010-04-01/Accounts/{AccountSid}/OutgoingCallerIds.json` | read | next_url | json_pointer |
| `numbers` | `caller_id_update` | `POST /2010-04-01/Accounts/{AccountSid}/OutgoingCallerIds/{Sid}.json` | write | — | json_pointer |
| `numbers` | `phone_number_buy` | `POST /2010-04-01/Accounts/{AccountSid}/IncomingPhoneNumbers.json` | write | — | json_pointer |
| `numbers` | `phone_number_get` | `GET /2010-04-01/Accounts/{AccountSid}/IncomingPhoneNumbers/{Sid}.json` | read | — | json_pointer |
| `numbers` | `phone_number_list` | `GET /2010-04-01/Accounts/{AccountSid}/IncomingPhoneNumbers.json` | read | next_url | json_pointer |
| `numbers` | `phone_number_local_list` | `GET /2010-04-01/Accounts/{AccountSid}/IncomingPhoneNumbers/Local.json` | read | next_url | json_pointer |
| `numbers` | `phone_number_mobile_list` | `GET /2010-04-01/Accounts/{AccountSid}/IncomingPhoneNumbers/Mobile.json` | read | next_url | json_pointer |
| `numbers` | `phone_number_release` | `DELETE /2010-04-01/Accounts/{AccountSid}/IncomingPhoneNumbers/{Sid}.json` | write | — | json_pointer |
| `numbers` | `phone_number_toll_free_list` | `GET /2010-04-01/Accounts/{AccountSid}/IncomingPhoneNumbers/TollFree.json` | read | next_url | json_pointer |
| `numbers` | `phone_number_update` | `POST /2010-04-01/Accounts/{AccountSid}/IncomingPhoneNumbers/{Sid}.json` | write | — | json_pointer |
| `recordings` | `call_recording_delete` | `DELETE /2010-04-01/Accounts/{AccountSid}/Calls/{CallSid}/Recordings/{Sid}.json` | write | — | json_pointer |
| `recordings` | `call_recording_get` | `GET /2010-04-01/Accounts/{AccountSid}/Calls/{CallSid}/Recordings/{Sid}.json` | read | — | json_pointer |
| `recordings` | `call_recording_list` | `GET /2010-04-01/Accounts/{AccountSid}/Calls/{CallSid}/Recordings.json` | read | next_url | json_pointer |
| `recordings` | `call_recording_start` | `POST /2010-04-01/Accounts/{AccountSid}/Calls/{CallSid}/Recordings.json` | write | — | json_pointer |
| `recordings` | `call_recording_update` | `POST /2010-04-01/Accounts/{AccountSid}/Calls/{CallSid}/Recordings/{Sid}.json` | write | — | json_pointer |
| `recordings` | `conference_recording_delete` | `DELETE /2010-04-01/Accounts/{AccountSid}/Conferences/{ConferenceSid}/Recordings/{Sid}.json` | write | — | json_pointer |
| `recordings` | `conference_recording_get` | `GET /2010-04-01/Accounts/{AccountSid}/Conferences/{ConferenceSid}/Recordings/{Sid}.json` | read | — | json_pointer |
| `recordings` | `conference_recording_list` | `GET /2010-04-01/Accounts/{AccountSid}/Conferences/{ConferenceSid}/Recordings.json` | read | next_url | json_pointer |
| `recordings` | `conference_recording_update` | `POST /2010-04-01/Accounts/{AccountSid}/Conferences/{ConferenceSid}/Recordings/{Sid}.json` | write | — | json_pointer |
| `recordings` | `recording_delete` | `DELETE /2010-04-01/Accounts/{AccountSid}/Recordings/{Sid}.json` | write | — | json_pointer |
| `recordings` | `recording_get` | `GET /2010-04-01/Accounts/{AccountSid}/Recordings/{Sid}.json` | read | — | json_pointer |
| `recordings` | `recording_list` | `GET /2010-04-01/Accounts/{AccountSid}/Recordings.json` | read | next_url | json_pointer |
| `recordings` | `recording_transcription_delete` | `DELETE /2010-04-01/Accounts/{AccountSid}/Recordings/{RecordingSid}/Transcriptions/{Sid}.json` | write | — | json_pointer |
| `recordings` | `recording_transcription_get` | `GET /2010-04-01/Accounts/{AccountSid}/Recordings/{RecordingSid}/Transcriptions/{Sid}.json` | read | — | json_pointer |
| `recordings` | `recording_transcription_list` | `GET /2010-04-01/Accounts/{AccountSid}/Recordings/{RecordingSid}/Transcriptions.json` | read | next_url | json_pointer |
| `recordings` | `transcription_delete` | `DELETE /2010-04-01/Accounts/{AccountSid}/Transcriptions/{Sid}.json` | write | — | json_pointer |
| `recordings` | `transcription_get` | `GET /2010-04-01/Accounts/{AccountSid}/Transcriptions/{Sid}.json` | read | — | json_pointer |
| `recordings` | `transcription_list` | `GET /2010-04-01/Accounts/{AccountSid}/Transcriptions.json` | read | next_url | json_pointer |
| `verify` | `verification_attempt_get` | `GET /v2/Attempts/{Sid}` | read | — | json_pointer |
| `verify` | `verification_attempt_list` | `GET /v2/Attempts` | read | next_url | json_pointer |
| `verify` | `verification_attempt_summary_get` | `GET /v2/Attempts/Summary` | read | — | json_pointer |
| `verify` | `verification_get` | `GET /v2/Services/{ServiceSid}/Verifications/{Sid}` | read | — | json_pointer |
| `verify` | `verification_start` | `POST /v2/Services/{ServiceSid}/Verifications` | write | — | json_pointer |
| `verify` | `verification_update` | `POST /v2/Services/{ServiceSid}/Verifications/{Sid}` | write | — | json_pointer |
| `verify` | `verify_bucket_create` | `POST /v2/Services/{ServiceSid}/RateLimits/{RateLimitSid}/Buckets` | write | — | json_pointer |
| `verify` | `verify_bucket_delete` | `DELETE /v2/Services/{ServiceSid}/RateLimits/{RateLimitSid}/Buckets/{Sid}` | write | — | json_pointer |
| `verify` | `verify_bucket_get` | `GET /v2/Services/{ServiceSid}/RateLimits/{RateLimitSid}/Buckets/{Sid}` | read | — | json_pointer |
| `verify` | `verify_bucket_list` | `GET /v2/Services/{ServiceSid}/RateLimits/{RateLimitSid}/Buckets` | read | next_url | json_pointer |
| `verify` | `verify_bucket_update` | `POST /v2/Services/{ServiceSid}/RateLimits/{RateLimitSid}/Buckets/{Sid}` | write | — | json_pointer |
| `verify` | `verify_messaging_configuration_create` | `POST /v2/Services/{ServiceSid}/MessagingConfigurations` | write | — | json_pointer |
| `verify` | `verify_messaging_configuration_delete` | `DELETE /v2/Services/{ServiceSid}/MessagingConfigurations/{Country}` | write | — | json_pointer |
| `verify` | `verify_messaging_configuration_get` | `GET /v2/Services/{ServiceSid}/MessagingConfigurations/{Country}` | read | — | json_pointer |
| `verify` | `verify_messaging_configuration_list` | `GET /v2/Services/{ServiceSid}/MessagingConfigurations` | read | next_url | json_pointer |
| `verify` | `verify_messaging_configuration_update` | `POST /v2/Services/{ServiceSid}/MessagingConfigurations/{Country}` | write | — | json_pointer |
| `verify` | `verify_rate_limit_create` | `POST /v2/Services/{ServiceSid}/RateLimits` | write | — | json_pointer |
| `verify` | `verify_rate_limit_delete` | `DELETE /v2/Services/{ServiceSid}/RateLimits/{Sid}` | write | — | json_pointer |
| `verify` | `verify_rate_limit_get` | `GET /v2/Services/{ServiceSid}/RateLimits/{Sid}` | read | — | json_pointer |
| `verify` | `verify_rate_limit_list` | `GET /v2/Services/{ServiceSid}/RateLimits` | read | next_url | json_pointer |
| `verify` | `verify_rate_limit_update` | `POST /v2/Services/{ServiceSid}/RateLimits/{Sid}` | write | — | json_pointer |
| `verify` | `verify_safe_number_add` | `POST /v2/SafeList/Numbers` | write | — | json_pointer |
| `verify` | `verify_safe_number_get` | `GET /v2/SafeList/Numbers/{PhoneNumber}` | read | — | json_pointer |
| `verify` | `verify_safe_number_remove` | `DELETE /v2/SafeList/Numbers/{PhoneNumber}` | write | — | json_pointer |
| `verify` | `verify_service_create` | `POST /v2/Services` | write | — | json_pointer |
| `verify` | `verify_service_delete` | `DELETE /v2/Services/{Sid}` | write | — | json_pointer |
| `verify` | `verify_service_get` | `GET /v2/Services/{Sid}` | read | — | json_pointer |
| `verify` | `verify_service_list` | `GET /v2/Services` | read | next_url | json_pointer |
| `verify` | `verify_service_update` | `POST /v2/Services/{Sid}` | write | — | json_pointer |
| `verify` | `verify_template_list` | `GET /v2/Templates` | read | next_url | json_pointer |

Écrites à la main et gardées : `account_whoami`.

## Opérations exclues

Hors du périmètre retenu (`[scope]` des réglages), par raison :

| Raison | Opérations |
| :--- | ---: |
| hors du périmètre retenu au lot C9 a (messages, appels, conférences, enregistrements, numéros, consommation, services de messagerie, vérification, contrôle d'un numéro) | 58 |
| téléphonie SIP : identifiants et mots de passe des terminaux | 45 |
| reçoit ou rend un code, un secret ou un jeton de vérification d'une personne | 21 |
| crée, rend ou gère des clés d'API et des jetons | 11 |
| flux en temps réel vers une adresse de rappel, qui peut porter des identifiants | 9 |
| résultats d'extensions rendus par une adresse de téléchargement signée | 7 |
| rend les adresses de rappel appelées et leurs paramètres, qui peuvent porter des identifiants | 5 |
| reçoit ou rend une adresse de rappel, qui peut porter des identifiants | 5 |
| rend le jeton d'authentification (auth_token) du compte et de ses sous-comptes | 4 |
| achat d'un numéro déjà couvert par phone_number_buy | 3 |
| application TwiML faite d'adresses de rappel, qui peuvent porter des identifiants | 2 |
| exige ou modifie une adresse de rappel, qui peut porter des identifiants | 2 |
| saisie d'une carte bancaire pendant un appel | 2 |
| exige une adresse d'instructions, qui peut porter des identifiants | 1 |
| formulaire des clés d'accès, rend un jeton | 1 |
| modifie surtout les adresses de rappel du numéro court | 1 |
| redirection vers une adresse de téléchargement signée | 1 |
| rend le code de validation à composer par la personne appelée | 1 |

## Écarts depuis la génération précédente

Première génération (version `0.1.0`, spécification `1.0.0`).

## Points à relire

- [x] `auth` : moyens basic : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai account_whoami ; « qui suis-je » account_whoami
- [x] `cases` : available_local_search : exemple du paramètre Beta contraire à son schéma, écarté ; available_machine_search : exemple du paramètre Beta contraire à son schéma, écarté ; available_mobile_search : exemple du paramètre Beta contraire à son schéma, écarté ; available_national_search : exemple du paramètre Beta contraire à son schéma, écarté ; available_shared_cost_search : exemple du paramètre Beta contraire à son schéma, écarté ; available_toll_free_search : exemple du paramètre Beta contraire à son schéma, écarté ; available_voip_search : exemple du paramètre Beta contraire à son schéma, écarté ; conference_participant_list : exemple du paramètre Hold contraire à son schéma, écarté ; conference_participant_list : exemple du paramètre Muted contraire à son schéma, écarté ; phone_number_list : exemple du paramètre Beta contraire à son schéma, écarté ; phone_number_local_list : exemple du paramètre Beta contraire à son schéma, écarté ; phone_number_mobile_list : exemple du paramètre Beta contraire à son schéma, écarté ; phone_number_toll_free_list : exemple du paramètre Beta contraire à son schéma, écarté
- [x] `i18n` : clés lyxal_i18n connect.twilio.name, connect.twilio.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : POST /2010-04-01/Accounts/{AccountSid}/Calls.json : propriétés du corps non reprises (réglages [inputs.body_omitted]) : AsyncAmdStatusCallback, AsyncAmdStatusCallbackMethod, CallToken, ClientNotificationUrl, FallbackMethod, FallbackUrl, Method, Passports, RecordingStatusCallback, RecordingStatusCallbackEvent, RecordingStatusCallbackMethod, SendDigits, SipAuthPassword, SipAuthUsername, StatusCallback, StatusCallbackEvent, StatusCallbackMethod, Url ; POST /2010-04-01/Accounts/{AccountSid}/Calls/{CallSid}/Recordings.json : propriétés du corps non reprises (réglages [inputs.body_omitted]) : RecordingStatusCallback, RecordingStatusCallbackEvent, RecordingStatusCallbackMethod ; POST /2010-04-01/Accounts/{AccountSid}/Calls/{Sid}.json : propriétés du corps non reprises (réglages [inputs.body_omitted]) : FallbackMethod, FallbackUrl, Method, StatusCallback, StatusCallbackMethod, Url ; POST /2010-04-01/Accounts/{AccountSid}/Conferences/{ConferenceSid}/Participants.json : propriétés du corps non reprises (réglages [inputs.body_omitted]) : AmdStatusCallback, AmdStatusCallbackMethod, CallToken, ClientNotificationUrl, ConferenceRecordingStatusCallback, ConferenceRecordingStatusCallbackEvent, ConferenceRecordingStatusCallbackMethod, ConferenceStatusCallback, ConferenceStatusCallbackEvent, ConferenceStatusCallbackMethod, Passports, RecordingStatusCallback, RecordingStatusCallbackEvent, RecordingStatusCallbackMethod, SipAuthPassword, SipAuthUsername, StatusCallback, StatusCallbackEvent, StatusCallbackMethod, WaitMethod, WaitUrl ; POST /2010-04-01/Accounts/{AccountSid}/Conferences/{ConferenceSid}/Participants/{CallSid}.json : propriétés du corps non reprises (réglages [inputs.body_omitted]) : AnnounceMethod, AnnounceUrl, HoldMethod, HoldUrl, WaitMethod, WaitUrl ; POST /2010-04-01/Accounts/{AccountSid}/Conferences/{Sid}.json : propriétés du corps non reprises (réglages [inputs.body_omitted]) : AnnounceMethod, AnnounceUrl ; POST /2010-04-01/Accounts/{AccountSid}/IncomingPhoneNumbers.json : propriétés du corps non reprises (réglages [inputs.body_omitted]) : ApiVersion, SmsFallbackMethod, SmsFallbackUrl, SmsMethod, SmsUrl, StatusCallback, StatusCallbackMethod, VoiceFallbackMethod, VoiceFallbackUrl, VoiceMethod, VoiceUrl ; POST /2010-04-01/Accounts/{AccountSid}/IncomingPhoneNumbers/{Sid}.json : propriétés du corps non reprises (réglages [inputs.body_omitted]) : AccountSid, ApiVersion, SmsFallbackMethod, SmsFallbackUrl, SmsMethod, SmsUrl, StatusCallback, StatusCallbackMethod, VoiceFallbackMethod, VoiceFallbackUrl, VoiceMethod, VoiceUrl ; POST /2010-04-01/Accounts/{AccountSid}/Messages.json : propriétés du corps non reprises (réglages [inputs.body_omitted]) : MediaUrl, PersistentAction, StatusCallback ; POST /v1/Services : propriétés du corps non reprises (réglages [inputs.body_omitted]) : FallbackMethod, FallbackUrl, InboundMethod, InboundRequestUrl, StatusCallback, UseInboundWebhookOnNumber ; POST /v1/Services/{Sid} : propriétés du corps non reprises (réglages [inputs.body_omitted]) : FallbackMethod, FallbackUrl, InboundMethod, InboundRequestUrl, StatusCallback, UseInboundWebhookOnNumber ; POST /v2/Services/{ServiceSid}/Verifications : propriétés du corps non reprises (réglages [inputs.body_omitted]) : CustomCode, EnableSnaClientToken, SendDigits ; address_list.iso_country : règle country_code_iso2 déduite du nom ; available_country_get.country_code : règle country_code_iso2 déduite du nom ; available_local_search.country_code : règle country_code_iso2 déduite du nom ; available_machine_search.country_code : règle country_code_iso2 déduite du nom ; available_mobile_search.country_code : règle country_code_iso2 déduite du nom ; available_national_search.country_code : règle country_code_iso2 déduite du nom ; available_shared_cost_search.country_code : règle country_code_iso2 déduite du nom ; available_toll_free_search.country_code : règle country_code_iso2 déduite du nom ; available_voip_search.country_code : règle country_code_iso2 déduite du nom ; call_list.EndTime : motif remplacé par les réglages ([inputs.patterns]) ; call_list.EndTime< : motif remplacé par les réglages ([inputs.patterns]) ; call_list.EndTime> : motif remplacé par les réglages ([inputs.patterns]) ; call_list.StartTime : motif remplacé par les réglages ([inputs.patterns]) ; call_list.StartTime< : motif remplacé par les réglages ([inputs.patterns]) ; call_list.StartTime> : motif remplacé par les réglages ([inputs.patterns]) ; call_list.end_time : format date-time écarté (réglages [inputs] plain) ; call_list.end_time_after : format date-time écarté (réglages [inputs] plain) ; call_list.end_time_before : format date-time écarté (réglages [inputs] plain) ; call_list.start_time : format date-time écarté (réglages [inputs] plain) ; call_list.start_time_after : format date-time écarté (réglages [inputs] plain) ; call_list.start_time_before : format date-time écarté (réglages [inputs] plain) ; call_recording_list.DateCreated : motif remplacé par les réglages ([inputs.patterns]) ; call_recording_list.DateCreated< : motif remplacé par les réglages ([inputs.patterns]) ; call_recording_list.DateCreated> : motif remplacé par les réglages ([inputs.patterns]) ; call_recording_list.date_created : format date écarté (réglages [inputs] plain) ; call_recording_list.date_created_after : format date écarté (réglages [inputs] plain) ; call_recording_list.date_created_before : format date écarté (réglages [inputs] plain) ; caller_id_list.phone_number : règle phone déduite du nom ; conference_list.DateCreated : motif remplacé par les réglages ([inputs.patterns]) ; conference_list.DateCreated< : motif remplacé par les réglages ([inputs.patterns]) ; conference_list.DateCreated> : motif remplacé par les réglages ([inputs.patterns]) ; conference_list.DateUpdated : motif remplacé par les réglages ([inputs.patterns]) ; conference_list.DateUpdated< : motif remplacé par les réglages ([inputs.patterns]) ; conference_list.DateUpdated> : motif remplacé par les réglages ([inputs.patterns]) ; conference_list.date_created : format date écarté (réglages [inputs] plain) ; conference_list.date_created_after : format date écarté (réglages [inputs] plain) ; conference_list.date_created_before : format date écarté (réglages [inputs] plain) ; conference_list.date_updated : format date écarté (réglages [inputs] plain) ; conference_list.date_updated_after : format date écarté (réglages [inputs] plain) ; conference_list.date_updated_before : format date écarté (réglages [inputs] plain) ; conference_recording_list.DateCreated : motif remplacé par les réglages ([inputs.patterns]) ; conference_recording_list.DateCreated< : motif remplacé par les réglages ([inputs.patterns]) ; conference_recording_list.DateCreated> : motif remplacé par les réglages ([inputs.patterns]) ; conference_recording_list.date_created : format date écarté (réglages [inputs] plain) ; conference_recording_list.date_created_after : format date écarté (réglages [inputs] plain) ; conference_recording_list.date_created_before : format date écarté (réglages [inputs] plain) ; message_list.DateSent : motif remplacé par les réglages ([inputs.patterns]) ; message_list.DateSent< : motif remplacé par les réglages ([inputs.patterns]) ; message_list.DateSent> : motif remplacé par les réglages ([inputs.patterns]) ; message_list.date_sent : format date-time écarté (réglages [inputs] plain) ; message_list.date_sent_after : format date-time écarté (réglages [inputs] plain) ; message_list.date_sent_before : format date-time écarté (réglages [inputs] plain) ; message_media_list.DateCreated : motif remplacé par les réglages ([inputs.patterns]) ; message_media_list.DateCreated< : motif remplacé par les réglages ([inputs.patterns]) ; message_media_list.DateCreated> : motif remplacé par les réglages ([inputs.patterns]) ; message_media_list.date_created : format date-time écarté (réglages [inputs] plain) ; message_media_list.date_created_after : format date-time écarté (réglages [inputs] plain) ; message_media_list.date_created_before : format date-time écarté (réglages [inputs] plain) ; messaging_country_sender_list.iso_country_code : règle country_code_iso2 déduite du nom ; paramètre DateOfBirth non repris (réglages [inputs] query_omitted) ; paramètre NationalId non repris (réglages [inputs] query_omitted) ; paramètre Page non repris (réglages [inputs] query_omitted) ; paramètre PageToken non repris (réglages [inputs] query_omitted) ; paramètre PartnerSubId non repris (réglages [inputs] query_omitted) ; phone_number_list.phone_number : règle phone déduite du nom ; phone_number_local_list.phone_number : règle phone déduite du nom ; phone_number_lookup.address_country_code : règle country_code_iso2 déduite du nom ; phone_number_lookup.country_code : règle country_code_iso2 déduite du nom ; phone_number_lookup.phone_number : règle phone déduite du nom ; phone_number_mobile_list.phone_number : règle phone déduite du nom ; phone_number_toll_free_list.phone_number : règle phone déduite du nom ; recording_list.DateCreated : motif remplacé par les réglages ([inputs.patterns]) ; recording_list.DateCreated< : motif remplacé par les réglages ([inputs.patterns]) ; recording_list.DateCreated> : motif remplacé par les réglages ([inputs.patterns]) ; recording_list.date_created : format date-time écarté (réglages [inputs] plain) ; recording_list.date_created_after : format date-time écarté (réglages [inputs] plain) ; recording_list.date_created_before : format date-time écarté (réglages [inputs] plain) ; texte vide accepté dans les champs facultatifs des corps d'écriture (réglages [inputs] empty_strings) ; verification_attempt_list.country : règle country_code_iso2 déduite du nom ; verification_attempt_list.date_created_after : format date-time écarté (réglages [inputs] plain) ; verification_attempt_list.date_created_before : format date-time écarté (réglages [inputs] plain) ; verification_attempt_summary_get.country : règle country_code_iso2 déduite du nom ; verification_attempt_summary_get.date_created_after : format date-time écarté (réglages [inputs] plain) ; verification_attempt_summary_get.date_created_before : format date-time écarté (réglages [inputs] plain) ; verify_messaging_configuration_create.country : règle country_code_iso2 déduite du nom ; verify_messaging_configuration_delete.country : règle country_code_iso2 déduite du nom ; verify_messaging_configuration_get.country : règle country_code_iso2 déduite du nom ; verify_messaging_configuration_update.country : règle country_code_iso2 déduite du nom ; verify_safe_number_get.phone_number : règle phone déduite du nom ; verify_safe_number_remove.phone_number : règle phone déduite du nom
- [x] `license` : licence de la spécification : MIT (dépôt twilio/twilio-oai ; info.license de chaque description : Apache 2.0), recopiées avec le texte de la licence dans crates/lyxal_connect/specs/twilio/LICENSE
- [x] `pagination` : messaging_use_case_list : liste sans pagination reconnue (none)
- [x] `rate_limit` : débit déclaré : {"level": "connection", "per_second": 10} (documentation du service) et limites des réponses (4 Mio)
- [x] `secrets` : champs au nom secret acceptés avec leur raison ([secrets.exceptions]) : access_tokens, apn_credential_sid, fcm_credential_sid, totp ; champs secrets retirés des réponses (output.redact) : callback_url (2), fallback_url (4), inbound_request_url (4), media_url (2), message_status_callback (2), sms_fallback_url (12), sms_status_callback (2), sms_url (12), sna (3), status_callback (14), uri (11), voice_fallback_url (10), voice_url (10) ; entrées au nom secret acceptées avec leur raison ([secrets.inputs]) : passkeys_discoverable_credentials, push_apn_credential_sid, push_fcm_credential_sid, totp_issuer
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : address_delete, application_delete, call_create, call_delete, call_recording_delete, call_recording_start, call_update, caller_id_delete, conference_participant_add, conference_participant_remove, conference_participant_update, conference_recording_delete, conference_update, message_create, message_delete, message_media_delete, message_update, messaging_alpha_sender_remove, messaging_channel_sender_remove, messaging_country_sender_remove, messaging_phone_number_remove, messaging_service_delete, messaging_service_update, messaging_short_code_remove, phone_number_buy, phone_number_release, phone_number_update, queue_delete, recording_delete, recording_transcription_delete, transcription_delete, usage_trigger_delete, verification_start, verification_update, verify_bucket_delete, verify_messaging_configuration_delete, verify_rate_limit_delete, verify_safe_number_add, verify_safe_number_remove, verify_service_delete, verify_service_update
