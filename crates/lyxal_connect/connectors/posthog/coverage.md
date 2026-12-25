# Couverture du connecteur `posthog`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : PostHog API, version `1.0.0` (OpenAPI 3.1.0)
* Empreinte de la spécification : `sha256:3d33e8a4f0f43c2e41bf264998de4d0ddc934d10b7d881640b838a7fab8ec6e3`
* Source : non notée
* Licence de la spécification : aucune licence déclarée par la description : non recopiée dans le dépôt, lue pour les noms, chemins et schémas
* Version du connecteur : `0.1.0`
* Opérations : 143 générées, 2946 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `actions` | `action_create` | `POST /api/projects/{project_id}/actions/` | write | — | json_pointer |
| `actions` | `action_get` | `GET /api/projects/{project_id}/actions/{id}/` | read | — | json_pointer |
| `actions` | `action_list` | `GET /api/projects/{project_id}/actions/` | read | offset_limit | json_pointer |
| `actions` | `action_update` | `PATCH /api/projects/{project_id}/actions/{id}/` | write | — | json_pointer |
| `annotations` | `annotation_create` | `POST /api/projects/{project_id}/annotations/` | write | — | json_pointer |
| `annotations` | `annotation_get` | `GET /api/projects/{project_id}/annotations/{id}/` | read | — | json_pointer |
| `annotations` | `annotation_list` | `GET /api/projects/{project_id}/annotations/` | read | next_url | json_pointer |
| `annotations` | `annotation_update` | `PATCH /api/projects/{project_id}/annotations/{id}/` | write | — | json_pointer |
| `cohorts` | `cohort_calculation_list` | `GET /api/projects/{project_id}/cohorts/{id}/calculation_history/` | read | next_url | json_pointer |
| `cohorts` | `cohort_create` | `POST /api/projects/{project_id}/cohorts/` | write | — | json_pointer |
| `cohorts` | `cohort_get` | `GET /api/projects/{project_id}/cohorts/{id}/` | read | — | json_pointer |
| `cohorts` | `cohort_list` | `GET /api/projects/{project_id}/cohorts/` | read | next_url | json_pointer |
| `cohorts` | `cohort_person_add` | `PATCH /api/projects/{project_id}/cohorts/{id}/add_persons_to_static_cohort/` | write | — | json_pointer |
| `cohorts` | `cohort_person_list` | `GET /api/projects/{project_id}/cohorts/{id}/persons/` | read | next_url | json_pointer |
| `cohorts` | `cohort_person_remove` | `PATCH /api/projects/{project_id}/cohorts/{id}/remove_person_from_static_cohort/` | write | — | json_pointer |
| `cohorts` | `cohort_update` | `PATCH /api/projects/{project_id}/cohorts/{id}/` | write | — | json_pointer |
| `cohorts` | `cohort_usage_get` | `GET /api/projects/{project_id}/cohorts/{id}/used_in/` | read | — | json_pointer |
| `comments` | `comment_create` | `POST /api/projects/{project_id}/comments/` | write | — | json_pointer |
| `comments` | `comment_get` | `GET /api/projects/{project_id}/comments/{id}/` | read | — | json_pointer |
| `comments` | `comment_list` | `GET /api/projects/{project_id}/comments/` | read | next_url | json_pointer |
| `comments` | `comment_update` | `PATCH /api/projects/{project_id}/comments/{id}/` | write | — | json_pointer |
| `dashboards` | `dashboard_create` | `POST /api/projects/{project_id}/dashboards/` | write | — | json_pointer |
| `dashboards` | `dashboard_get` | `GET /api/projects/{project_id}/dashboards/{id}/` | read | — | json_pointer |
| `dashboards` | `dashboard_insight_add` | `POST /api/projects/{project_id}/dashboards/{id}/add_insight/` | write | — | json_pointer |
| `dashboards` | `dashboard_list` | `GET /api/projects/{project_id}/dashboards/` | read | next_url | json_pointer |
| `dashboards` | `dashboard_template_get` | `GET /api/projects/{project_id}/dashboard_templates/{id}/` | read | — | json_pointer |
| `dashboards` | `dashboard_template_list` | `GET /api/projects/{project_id}/dashboard_templates/` | read | next_url | json_pointer |
| `dashboards` | `dashboard_text_tile_create` | `POST /api/projects/{project_id}/dashboards/{id}/create_text_tile/` | write | — | json_pointer |
| `dashboards` | `dashboard_text_tile_update` | `POST /api/projects/{project_id}/dashboards/{id}/update_text_tile/` | write | — | json_pointer |
| `dashboards` | `dashboard_tile_copy` | `POST /api/projects/{project_id}/dashboards/{id}/copy_tile/` | write | — | json_pointer |
| `dashboards` | `dashboard_tile_delete` | `POST /api/projects/{project_id}/dashboards/{id}/delete_tile/` | write | — | json_pointer |
| `dashboards` | `dashboard_tile_reorder` | `POST /api/projects/{project_id}/dashboards/{id}/reorder_tiles/` | write | — | json_pointer |
| `dashboards` | `dashboard_update` | `PATCH /api/projects/{project_id}/dashboards/{id}/` | write | — | json_pointer |
| `definitions` | `event_definition_create` | `POST /api/projects/{project_id}/event_definitions/` | write | — | json_pointer |
| `definitions` | `event_definition_delete` | `DELETE /api/projects/{project_id}/event_definitions/{id}/` | write | — | json_pointer |
| `definitions` | `event_definition_find` | `GET /api/projects/{project_id}/event_definitions/by_name/` | read | — | json_pointer |
| `definitions` | `event_definition_get` | `GET /api/projects/{project_id}/event_definitions/{id}/` | read | — | json_pointer |
| `definitions` | `event_definition_list` | `GET /api/projects/{project_id}/event_definitions/` | read | next_url | json_pointer |
| `definitions` | `event_definition_update` | `PATCH /api/projects/{project_id}/event_definitions/{id}/` | write | — | json_pointer |
| `definitions` | `property_definition_delete` | `DELETE /api/projects/{project_id}/property_definitions/{id}/` | write | — | json_pointer |
| `definitions` | `property_definition_get` | `GET /api/projects/{project_id}/property_definitions/{id}/` | read | — | json_pointer |
| `definitions` | `property_definition_list` | `GET /api/projects/{project_id}/property_definitions/` | read | next_url | json_pointer |
| `definitions` | `property_definition_update` | `PATCH /api/projects/{project_id}/property_definitions/{id}/` | write | — | json_pointer |
| `error_tracking` | `error_fingerprint_list` | `GET /api/projects/{project_id}/error_tracking/fingerprints/` | read | next_url | json_pointer |
| `error_tracking` | `error_issue_activity_list` | `GET /api/projects/{project_id}/error_tracking/issues/{id}/activity/` | read | — | json_pointer |
| `error_tracking` | `error_issue_assign` | `PATCH /api/projects/{project_id}/error_tracking/issues/{id}/assign/` | write | — | success_code |
| `error_tracking` | `error_issue_detail_get` | `POST /api/projects/{project_id}/error_tracking/query/issue/` | read | — | json_pointer |
| `error_tracking` | `error_issue_event_list` | `POST /api/projects/{project_id}/error_tracking/query/issue_events/` | read | — | json_pointer |
| `error_tracking` | `error_issue_get` | `GET /api/projects/{project_id}/error_tracking/issues/{id}/` | read | — | json_pointer |
| `error_tracking` | `error_issue_list` | `GET /api/projects/{project_id}/error_tracking/issues/` | read | next_url | json_pointer |
| `error_tracking` | `error_issue_merge` | `POST /api/projects/{project_id}/error_tracking/issues/{id}/merge/` | write | — | success_code |
| `error_tracking` | `error_issue_search` | `POST /api/projects/{project_id}/error_tracking/query/issues/` | read | — | json_pointer |
| `error_tracking` | `error_issue_split` | `POST /api/projects/{project_id}/error_tracking/issues/{id}/split/` | write | — | success_code |
| `error_tracking` | `error_issue_tag_set` | `PATCH /api/projects/{project_id}/error_tracking/issues/{id}/tag/` | write | — | json_pointer |
| `error_tracking` | `error_issue_update` | `PATCH /api/projects/{project_id}/error_tracking/issues/{id}/` | write | — | json_pointer |
| `error_tracking` | `error_release_create` | `POST /api/projects/{project_id}/error_tracking/releases/` | write | — | json_pointer |
| `error_tracking` | `error_release_delete` | `DELETE /api/projects/{project_id}/error_tracking/releases/{id}/` | write | — | json_pointer |
| `error_tracking` | `error_release_find` | `GET /api/projects/{project_id}/error_tracking/releases/hash/{hash_id}/` | read | — | json_pointer |
| `error_tracking` | `error_release_get` | `GET /api/projects/{project_id}/error_tracking/releases/{id}/` | read | — | json_pointer |
| `error_tracking` | `error_release_list` | `GET /api/projects/{project_id}/error_tracking/releases/` | read | next_url | json_pointer |
| `error_tracking` | `error_spike_list` | `GET /api/projects/{project_id}/error_tracking/spike_events/` | read | next_url | json_pointer |
| `events` | `event_get` | `GET /api/projects/{project_id}/events/{id}/` | read | — | json_pointer |
| `events` | `event_value_list` | `GET /api/projects/{project_id}/events/values/` | read | — | json_pointer |
| `experiments` | `experiment_archive` | `POST /api/projects/{project_id}/experiments/{id}/archive/` | write | — | json_pointer |
| `experiments` | `experiment_create` | `POST /api/projects/{project_id}/experiments/` | write | — | json_pointer |
| `experiments` | `experiment_duplicate` | `POST /api/projects/{project_id}/experiments/{id}/duplicate/` | write | — | json_pointer |
| `experiments` | `experiment_end` | `POST /api/projects/{project_id}/experiments/{id}/end/` | write | — | json_pointer |
| `experiments` | `experiment_get` | `GET /api/projects/{project_id}/experiments/{id}/` | read | — | json_pointer |
| `experiments` | `experiment_launch` | `POST /api/projects/{project_id}/experiments/{id}/launch/` | write | — | json_pointer |
| `experiments` | `experiment_list` | `GET /api/projects/{project_id}/experiments/` | read | next_url | json_pointer |
| `experiments` | `experiment_pause` | `POST /api/projects/{project_id}/experiments/{id}/pause/` | write | — | json_pointer |
| `experiments` | `experiment_reset` | `POST /api/projects/{project_id}/experiments/{id}/reset/` | write | — | json_pointer |
| `experiments` | `experiment_resume` | `POST /api/projects/{project_id}/experiments/{id}/resume/` | write | — | json_pointer |
| `experiments` | `experiment_stats_get` | `GET /api/projects/{project_id}/experiments/stats/` | read | — | json_pointer |
| `experiments` | `experiment_timeseries_get` | `GET /api/projects/{project_id}/experiments/{id}/timeseries_results/` | read | — | json_pointer |
| `experiments` | `experiment_unarchive` | `POST /api/projects/{project_id}/experiments/{id}/unarchive/` | write | — | json_pointer |
| `experiments` | `experiment_update` | `PATCH /api/projects/{project_id}/experiments/{id}/` | write | — | json_pointer |
| `experiments` | `experiment_variant_ship` | `POST /api/projects/{project_id}/experiments/{id}/ship_variant/` | write | — | json_pointer |
| `feature_flags` | `early_access_feature_create` | `POST /api/projects/{project_id}/early_access_feature/` | write | — | json_pointer |
| `feature_flags` | `early_access_feature_delete` | `DELETE /api/projects/{project_id}/early_access_feature/{id}/` | write | — | json_pointer |
| `feature_flags` | `early_access_feature_get` | `GET /api/projects/{project_id}/early_access_feature/{id}/` | read | — | json_pointer |
| `feature_flags` | `early_access_feature_list` | `GET /api/projects/{project_id}/early_access_feature/` | read | next_url | json_pointer |
| `feature_flags` | `early_access_feature_update` | `PATCH /api/projects/{project_id}/early_access_feature/{id}/` | write | — | json_pointer |
| `feature_flags` | `feature_flag_activity_list` | `GET /api/projects/{project_id}/feature_flags/{id}/activity/` | read | next_url | json_pointer |
| `feature_flags` | `feature_flag_archive` | `POST /api/projects/{project_id}/feature_flags/{id}/archive/` | write | — | json_pointer |
| `feature_flags` | `feature_flag_audience_estimate` | `POST /api/projects/{project_id}/feature_flags/user_blast_radius/` | read | — | json_pointer |
| `feature_flags` | `feature_flag_create` | `POST /api/projects/{project_id}/feature_flags/` | write | — | json_pointer |
| `feature_flags` | `feature_flag_dependent_list` | `GET /api/projects/{project_id}/feature_flags/{id}/dependent_flags/` | read | — | json_pointer |
| `feature_flags` | `feature_flag_disable` | `POST /api/projects/{project_id}/feature_flags/{id}/disable/` | write | — | json_pointer |
| `feature_flags` | `feature_flag_enable` | `POST /api/projects/{project_id}/feature_flags/{id}/enable/` | write | — | json_pointer |
| `feature_flags` | `feature_flag_evaluation_get` | `GET /api/projects/{project_id}/feature_flags/evaluation_reasons/` | read | — | json_pointer |
| `feature_flags` | `feature_flag_get` | `GET /api/projects/{project_id}/feature_flags/{id}/` | read | — | json_pointer |
| `feature_flags` | `feature_flag_list` | `GET /api/projects/{project_id}/feature_flags/` | read | next_url | json_pointer |
| `feature_flags` | `feature_flag_rollout_all` | `POST /api/projects/{project_id}/feature_flags/{id}/roll_out_to_everyone/` | write | — | json_pointer |
| `feature_flags` | `feature_flag_rollout_set` | `POST /api/projects/{project_id}/feature_flags/{id}/set_release_condition_rollout/` | write | — | json_pointer |
| `feature_flags` | `feature_flag_status_get` | `GET /api/projects/{project_id}/feature_flags/{id}/status/` | read | — | json_pointer |
| `feature_flags` | `feature_flag_unarchive` | `POST /api/projects/{project_id}/feature_flags/{id}/unarchive/` | write | — | json_pointer |
| `feature_flags` | `feature_flag_update` | `PATCH /api/projects/{project_id}/feature_flags/{id}/` | write | — | json_pointer |
| `feature_flags` | `feature_flag_version_get` | `GET /api/projects/{project_id}/feature_flags/{id}/versions/{version_number}/` | read | — | json_pointer |
| `groups` | `group_create` | `POST /api/projects/{project_id}/groups/` | write | — | json_pointer |
| `groups` | `group_get` | `GET /api/projects/{project_id}/groups/find/` | write | — | json_pointer |
| `groups` | `group_list` | `GET /api/projects/{project_id}/groups/` | read | — | json_pointer |
| `groups` | `group_property_delete` | `POST /api/projects/{project_id}/groups/delete_property/` | write | — | json_pointer |
| `groups` | `group_property_update` | `POST /api/projects/{project_id}/groups/update_property/` | write | — | json_pointer |
| `groups` | `group_related_list` | `GET /api/projects/{project_id}/groups/related/` | read | — | json_pointer |
| `groups` | `group_type_list` | `GET /api/projects/{project_id}/groups_types/` | read | — | json_pointer |
| `insights` | `insight_activity_list` | `GET /api/projects/{project_id}/insights/{id}/activity/` | read | next_url | json_pointer |
| `insights` | `insight_create` | `POST /api/projects/{project_id}/insights/` | write | — | json_pointer |
| `insights` | `insight_get` | `GET /api/projects/{project_id}/insights/{id}/` | read | — | json_pointer |
| `insights` | `insight_list` | `GET /api/projects/{project_id}/insights/` | read | next_url | json_pointer |
| `insights` | `insight_trending_list` | `GET /api/projects/{project_id}/insights/trending/` | read | next_url | json_pointer |
| `insights` | `insight_update` | `PATCH /api/projects/{project_id}/insights/{id}/` | write | — | json_pointer |
| `persons` | `person_activity_list` | `GET /api/projects/{project_id}/persons/{id}/activity/` | read | — | json_pointer |
| `persons` | `person_cohort_list` | `GET /api/projects/{project_id}/persons/cohorts/` | read | — | json_pointer |
| `persons` | `person_get` | `GET /api/projects/{project_id}/persons/{id}/` | read | — | json_pointer |
| `persons` | `person_list` | `GET /api/projects/{project_id}/persons/` | read | next_url | json_pointer |
| `persons` | `person_properties_at_time_get` | `GET /api/projects/{project_id}/persons/properties_at_time/` | read | — | json_pointer |
| `persons` | `person_property_delete` | `POST /api/projects/{project_id}/persons/{id}/delete_property/` | write | — | json_pointer |
| `persons` | `person_property_update` | `POST /api/projects/{project_id}/persons/{id}/update_property/` | write | — | json_pointer |
| `persons` | `person_property_value_list` | `GET /api/projects/{project_id}/persons/values/` | read | — | json_pointer |
| `persons` | `person_split` | `POST /api/projects/{project_id}/persons/{id}/split/` | write | — | json_pointer |
| `session_recordings` | `recording_playlist_create` | `POST /api/projects/{project_id}/session_recording_playlists/` | write | — | json_pointer |
| `session_recordings` | `recording_playlist_get` | `GET /api/projects/{project_id}/session_recording_playlists/{short_id}/` | read | — | json_pointer |
| `session_recordings` | `recording_playlist_list` | `GET /api/projects/{project_id}/session_recording_playlists/` | read | next_url | json_pointer |
| `session_recordings` | `recording_playlist_recording_add` | `POST /api/projects/{project_id}/session_recording_playlists/{short_id}/recordings/{session_recording_id}/` | write | — | json_pointer |
| `session_recordings` | `recording_playlist_recording_list` | `GET /api/projects/{project_id}/session_recording_playlists/{short_id}/recordings/` | read | offset_limit | json_pointer |
| `session_recordings` | `recording_playlist_recording_remove` | `DELETE /api/projects/{project_id}/session_recording_playlists/{short_id}/recordings/{session_recording_id}/` | write | — | json_pointer |
| `session_recordings` | `recording_playlist_update` | `PATCH /api/projects/{project_id}/session_recording_playlists/{short_id}/` | write | — | json_pointer |
| `session_recordings` | `session_property_list` | `GET /api/projects/{project_id}/sessions/property_definitions/` | read | — | json_pointer |
| `session_recordings` | `session_recording_delete` | `DELETE /api/projects/{project_id}/session_recordings/{id}/` | write | — | json_pointer |
| `session_recordings` | `session_recording_get` | `GET /api/projects/{project_id}/session_recordings/{id}/` | read | — | json_pointer |
| `session_recordings` | `session_recording_list` | `GET /api/projects/{project_id}/session_recordings/` | read | cursor_param | json_pointer |
| `surveys` | `survey_create` | `POST /api/projects/{project_id}/surveys/` | write | — | json_pointer |
| `surveys` | `survey_delete` | `DELETE /api/projects/{project_id}/surveys/{id}/` | write | — | json_pointer |
| `surveys` | `survey_get` | `GET /api/projects/{project_id}/surveys/{id}/` | read | — | json_pointer |
| `surveys` | `survey_global_stats_get` | `GET /api/projects/{project_id}/surveys/stats/` | read | — | json_pointer |
| `surveys` | `survey_launch` | `POST /api/projects/{project_id}/surveys/{id}/launch/` | write | — | json_pointer |
| `surveys` | `survey_list` | `GET /api/projects/{project_id}/surveys/` | read | next_url | json_pointer |
| `surveys` | `survey_response_count_get` | `GET /api/projects/{project_id}/surveys/responses_count/` | read | — | json_pointer |
| `surveys` | `survey_response_list` | `GET /api/projects/{project_id}/surveys/{id}/responses/` | read | next_url | json_pointer |
| `surveys` | `survey_stats_get` | `GET /api/projects/{project_id}/surveys/{id}/stats/` | read | — | json_pointer |
| `surveys` | `survey_stop` | `POST /api/projects/{project_id}/surveys/{id}/stop/` | write | — | json_pointer |
| `surveys` | `survey_update` | `PATCH /api/projects/{project_id}/surveys/{id}/` | write | — | json_pointer |

Écrites à la main et gardées : `user_whoami`.

## Opérations exclues

Hors du périmètre retenu (`[scope]` des réglages), par raison :

| Raison | Opérations |
| :--- | ---: |
| hors du périmètre retenu au lot C11 a (analyse d'un projet, drapeaux, expériences, personnes, enquêtes et erreurs ; le reste de l'API : ROADMAP) | 2559 |
| clé, jeton, invitation, ou configuration d'une intégration ou d'une destination, qui porte des secrets | 182 |
| travail groupé : résultat par élément dans un 2xx | 53 |
| interface en accès anticipé, modifiée sans préavis d'après sa description | 51 |
| compte d'une personne : jetons des projets, double facteur, sessions ; le « qui suis-je » est écrit à la main | 45 |
| partage public : la réponse porte le jeton d'accès de la page partagée ou ses mots de passe | 16 |
| remplacement entier : la modification partielle (PATCH) le couvre | 14 |
| requête libre (HogQL) : la documentation publique ne garantit pas la lecture seule | 9 |
| suppression définitive refusée par PostHog (405) : se fait en modifiant deleted | 8 |
| paramètres exigés par le service mais absents de la description | 3 |
| corps décrit par erreur (celui de l'enquête entière, exigé) | 2 |
| liste d'événements déclarée dépréciée par PostHog ; analyses d'un tableau exécutées ensemble, chacune avec sa propre erreur dans un 2xx | 2 |
| configuration distante déchiffrée : contenu secret par nature | 1 |
| journal de tout le projet : valeurs avant et après de toute sorte, réglages des intégrations et des destinations compris | 1 |

## Écarts depuis la génération précédente

Version `0.1.1` (spécification `1.0.0`) : ajouts ou modifications compatibles.
* Modifiées : `action_list`, `cohort_person_add`, `cohort_person_remove`, `error_issue_activity_list`, `error_release_find`, `experiment_duplicate`, `experiment_stats_get`, `feature_flag_evaluation_get`, `person_activity_list`, `person_property_delete`, `person_property_update`, `person_property_value_list`, `recording_playlist_recording_add`, `recording_playlist_recording_list`, `session_property_list`, `survey_response_count_get`

## Points à relire

- [x] `auth` : moyens bearer : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai user_whoami ; « qui suis-je » user_whoami
- [x] `core` : règle manquante du Core (signalée au CTO, non ajoutée) : uuid en texte (la règle uuid du Core n'accepte qu'un UUID natif) : remplacé par regex
- [x] `effects` : GET /api/projects/{project_id}/groups/find/ : effet write imposé par les réglages ; POST /api/projects/{project_id}/error_tracking/query/issue/ : effet read imposé par les réglages ; POST /api/projects/{project_id}/error_tracking/query/issue_events/ : effet read imposé par les réglages ; POST /api/projects/{project_id}/error_tracking/query/issues/ : effet read imposé par les réglages ; POST /api/projects/{project_id}/feature_flags/user_blast_radius/ : effet read imposé par les réglages
- [x] `i18n` : clés lyxal_i18n connect.posthog.name, connect.posthog.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : PATCH /api/projects/{project_id}/feature_flags/{id}/ : propriétés du corps non reprises (réglages [inputs.body_omitted]) : replicate_to, replicated_parts, replication_condition_ids, take_over_existing_flags ; POST /api/projects/{project_id}/experiments/{id}/end/ : propriétés du corps non reprises (réglages [inputs.body_omitted]) : open_cleanup_pr, repository, set_repository_as_team_default ; POST /api/projects/{project_id}/experiments/{id}/ship_variant/ : propriétés du corps non reprises (réglages [inputs.body_omitted]) : open_cleanup_pr, repository, set_repository_as_team_default ; POST /api/projects/{project_id}/feature_flags/ : propriétés du corps non reprises (réglages [inputs.body_omitted]) : replicate_to, replicated_parts, replication_condition_ids, take_over_existing_flags ; POST /api/projects/{project_id}/session_recording_playlists/{short_id}/recordings/{session_recording_id}/ : propriétés du corps non reprises (réglages [inputs.body_omitted]) : _create_in_folder, creation_method, deleted, derived_name, description, filters, name, pinned, type ; cohort_create.cohort_type : oneOf : forme la plus large (taille sérialisée bornée) ; cohort_update.cohort_type : oneOf : forme la plus large (taille sérialisée bornée) ; dashboard_update.filters.breakdown_filter.breakdown : anyOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; dashboard_update.filters.breakdown_filter.breakdowns[].property : anyOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; dashboard_update.tiles[].widget.config : oneOf : forme la plus large (taille sérialisée bornée) ; early_access_feature_create.documentation_url : oneOf : première forme retenue ; early_access_feature_create.image_url : oneOf : première forme retenue ; early_access_feature_update.documentation_url : oneOf : première forme retenue ; early_access_feature_update.image_url : oneOf : première forme retenue ; error_issue_assign.assignee.id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; error_issue_event_list.filter_group[].operator : oneOf : forme la plus large (taille sérialisée bornée) ; error_issue_event_list.filter_group[].type : oneOf : forme la plus large (taille sérialisée bornée) ; error_issue_event_list.filter_group[].value : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; error_issue_search.assignee.id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; error_issue_search.filter_group[].operator : oneOf : forme la plus large (taille sérialisée bornée) ; error_issue_search.filter_group[].type : oneOf : forme la plus large (taille sérialisée bornée) ; error_issue_search.filter_group[].value : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; error_issue_search.fingerprint : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; error_issue_search.library : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; experiment_create.feature_flag.filters.multivariate.variants[] : objet de plus de 4 niveaux, taille sérialisée bornée ; experiment_create.metrics[].completion_event.properties[] : objet de plus de 4 niveaux, taille sérialisée bornée ; experiment_create.metrics[].denominator : anyOf : forme la plus large (taille sérialisée bornée) ; experiment_create.metrics[].numerator : anyOf : forme la plus large (taille sérialisée bornée) ; experiment_create.metrics[].source : anyOf : forme la plus large (taille sérialisée bornée) ; experiment_create.metrics[].start_event.properties[] : objet de plus de 4 niveaux, taille sérialisée bornée ; experiment_create.metrics_secondary[].completion_event.properties[] : objet de plus de 4 niveaux, taille sérialisée bornée ; experiment_create.metrics_secondary[].denominator : anyOf : forme la plus large (taille sérialisée bornée) ; experiment_create.metrics_secondary[].numerator : anyOf : forme la plus large (taille sérialisée bornée) ; experiment_create.metrics_secondary[].source : anyOf : forme la plus large (taille sérialisée bornée) ; experiment_create.metrics_secondary[].start_event.properties[] : objet de plus de 4 niveaux, taille sérialisée bornée ; experiment_duplicate.metrics[].completion_event.properties[] : objet de plus de 4 niveaux, taille sérialisée bornée ; experiment_duplicate.metrics[].denominator : anyOf : forme la plus large (taille sérialisée bornée) ; experiment_duplicate.metrics[].numerator : anyOf : forme la plus large (taille sérialisée bornée) ; experiment_duplicate.metrics[].source : anyOf : forme la plus large (taille sérialisée bornée) ; experiment_duplicate.metrics[].start_event.properties[] : objet de plus de 4 niveaux, taille sérialisée bornée ; experiment_duplicate.metrics_secondary[].completion_event.properties[] : objet de plus de 4 niveaux, taille sérialisée bornée ; experiment_duplicate.metrics_secondary[].denominator : anyOf : forme la plus large (taille sérialisée bornée) ; experiment_duplicate.metrics_secondary[].numerator : anyOf : forme la plus large (taille sérialisée bornée) ; experiment_duplicate.metrics_secondary[].source : anyOf : forme la plus large (taille sérialisée bornée) ; experiment_duplicate.metrics_secondary[].start_event.properties[] : objet de plus de 4 niveaux, taille sérialisée bornée ; experiment_update.feature_flag.filters.multivariate.variants[] : objet de plus de 4 niveaux, taille sérialisée bornée ; experiment_update.metrics[].completion_event.properties[] : objet de plus de 4 niveaux, taille sérialisée bornée ; experiment_update.metrics[].denominator : anyOf : forme la plus large (taille sérialisée bornée) ; experiment_update.metrics[].numerator : anyOf : forme la plus large (taille sérialisée bornée) ; experiment_update.metrics[].source : anyOf : forme la plus large (taille sérialisée bornée) ; experiment_update.metrics[].start_event.properties[] : objet de plus de 4 niveaux, taille sérialisée bornée ; experiment_update.metrics_secondary[].completion_event.properties[] : objet de plus de 4 niveaux, taille sérialisée bornée ; experiment_update.metrics_secondary[].denominator : anyOf : forme la plus large (taille sérialisée bornée) ; experiment_update.metrics_secondary[].numerator : anyOf : forme la plus large (taille sérialisée bornée) ; experiment_update.metrics_secondary[].source : anyOf : forme la plus large (taille sérialisée bornée) ; experiment_update.metrics_secondary[].start_event.properties[] : objet de plus de 4 niveaux, taille sérialisée bornée ; group_property_update.value : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; insight_get.id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; insight_update.id : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; paramètre filters_override non repris (réglages [inputs] query_omitted) ; paramètre format non repris (réglages [inputs] query_omitted) ; paramètre include_dashboards non repris (réglages [inputs] query_omitted) ; paramètre variables_override non repris (réglages [inputs] query_omitted) ; person_list.properties[].values[].operator : oneOf : forme la plus large (taille sérialisée bornée) ; person_list.properties[].values[].type : oneOf : forme la plus large (taille sérialisée bornée) ; person_list.properties[].values[].value : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; person_property_delete.unset : oneOf : formes mêlées, types admis contrôlés (forme non contrôlée) ; property_definition_update.property_type : oneOf : forme la plus large (taille sérialisée bornée) ; survey_create.response_sampling_interval_type : oneOf : forme la plus large (taille sérialisée bornée) ; survey_update.response_sampling_interval_type : oneOf : forme la plus large (taille sérialisée bornée)
- [x] `license` : licence de la spécification : aucune licence déclarée par la description : non recopiée dans le dépôt, lue pour les noms, chemins et schémas
- [x] `output` : 14 succès dont la description ne dit pas le contenu, rendus tels quels sauf une page HTML (output.format any) : cohort_person_add, cohort_person_remove, error_issue_activity_list, error_release_find, experiment_duplicate, experiment_stats_get, feature_flag_evaluation_get, person_activity_list, person_property_delete, person_property_update, person_property_value_list, recording_playlist_recording_add, session_property_list, survey_response_count_get ; error_issue_event_list : réponse entière (nextOffset à côté de results) ; error_issue_search : réponse entière (nextOffset à côté de results) ; event_definition_find : réponse entière (action_id, created_at, created_by, enforcement_mode, id, is_action… à côté de tags) ; event_value_list : réponse entière (refreshing à côté de results) ; person_properties_at_time_get : réponse entière (created_at, id, last_seen_at, name, point_in_time_metadata, properties… à côté de distinct_ids) ; survey_stats_get : réponse entière (end_date, rates, start_date, stats, survey_id à côté de per_question_stats)
- [x] `pagination` : 2 listes sans maximum connu de taille de page, terminées sur une page vide : action_list, recording_playlist_recording_list ; person_cohort_list : liste sans pagination reconnue (none)
- [x] `polling` : déclencheurs polling proposés (opération de liste à réponse propre { items, cursor }, CONNECTORS.md §15) : survey_response_list (since)
- [x] `rate_limit` : débit déclaré : {"level": "connection", "per_second": 4} (documentation du service) et limites des réponses (4 Mio)
- [x] `secrets` : champs au nom secret acceptés avec leur raison ([secrets.exceptions]) : colorToken, productKey ; champs secrets retirés des réponses (output.redact) : media_preview_urls (4)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : cohort_create, cohort_update, dashboard_tile_delete, dashboard_update, early_access_feature_delete, error_issue_merge, error_issue_split, error_release_delete, event_definition_delete, experiment_create, experiment_duplicate, experiment_end, experiment_launch, experiment_pause, experiment_reset, experiment_resume, experiment_update, experiment_variant_ship, feature_flag_archive, feature_flag_create, feature_flag_disable, feature_flag_enable, feature_flag_rollout_all, feature_flag_rollout_set, feature_flag_update, group_property_delete, insight_create, insight_update, person_property_delete, person_split, property_definition_delete, recording_playlist_recording_remove, session_recording_delete, survey_delete, survey_launch, survey_stop
