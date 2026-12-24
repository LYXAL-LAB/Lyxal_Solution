# Couverture du connecteur `iadvize`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : iAdvize GraphQL API, version `2026-12` (GraphQL (schéma SDL))
* Empreinte de la spécification : `sha256:3df87a1ff13954d8f61cbe8dc41b39e6f652bd01e4bdf471febef9df5535fdaf`
* Source : https://graphql.iadvize.dev/ (documentation statique du schéma GraphQL ; texte SDL extrait du script de la page le 2026-12-23, non recopié)
* Licence de la spécification : aucune licence déclarée pour le schéma : non recopié dans le dépôt, lu pour les noms, arguments et types
* Version du connecteur : `0.1.0`
* Opérations : 55 générées, 23 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `conversations` | `closed_conversation_list` | `query closedConversations` | read | graphql_cursor | graphql_errors |
| `conversations` | `conversation_custom_data_set` | `mutation conversationCustomDataSet` | write | — | graphql_errors |
| `conversations` | `conversation_get` | `query conversation` | read | — | graphql_errors |
| `conversations` | `conversation_tag_create` | `mutation conversationTagCreate` | write | — | graphql_errors |
| `conversations` | `conversation_tag_get` | `query conversationTag` | read | — | graphql_errors |
| `conversations` | `conversation_tag_list` | `query conversationTags` | read | graphql_cursor | graphql_errors |
| `conversations` | `conversion_get` | `query conversion` | read | — | graphql_errors |
| `conversations` | `conversion_list` | `query conversions` | read | graphql_cursor | graphql_errors |
| `conversations` | `visitor_custom_data_list` | `query visitorCustomData` | read | — | graphql_errors |
| `conversations` | `visitor_get` | `query visitor` | read | — | graphql_errors |
| `conversations` | `visitor_list` | `query visitors` | read | graphql_cursor | graphql_errors |
| `knowledge` | `knowledge_faqs_delete` | `mutation knowledgeFAQsDelete` | write | — | graphql_errors |
| `knowledge` | `knowledge_faqs_upsert` | `mutation knowledgeFAQsUpsert` | write | — | graphql_errors |
| `knowledge` | `knowledge_product_get` | `query knowledgeProduct` | read | — | graphql_errors |
| `knowledge` | `knowledge_product_list` | `query knowledgeProducts` | read | graphql_cursor | graphql_errors |
| `knowledge` | `knowledge_products_delete` | `mutation knowledgeProductsDelete` | write | — | graphql_errors |
| `knowledge` | `knowledge_products_patch` | `mutation knowledgeProductsPatch` | write | — | graphql_errors |
| `knowledge` | `knowledge_products_upsert` | `mutation knowledgeProductsUpsert` | write | — | graphql_errors |
| `knowledge` | `knowledge_source_create` | `mutation knowledgeSourceCreate` | write | — | graphql_errors |
| `knowledge` | `knowledge_source_get` | `query knowledgeSource` | read | — | graphql_errors |
| `messages` | `sms_outbound_message_send` | `mutation smsOutboundMessageSend` | write | — | graphql_errors |
| `messages` | `whatsapp_outbound_message_send` | `mutation whatsAppOutboundMessageSend` | write | — | graphql_errors |
| `projects` | `connected_users_indicator_get` | `query connectedUsersIndicator` | read | — | graphql_errors |
| `projects` | `connector_list` | `query connectors` | read | graphql_cursor | graphql_errors |
| `projects` | `connector_version_get` | `query connectorVersion` | read | — | graphql_errors |
| `projects` | `production_indicator_get` | `query productionIndicator` | read | — | graphql_errors |
| `projects` | `project_get` | `query project` | read | — | graphql_errors |
| `projects` | `project_list` | `query projects` | read | graphql_cursor | graphql_errors |
| `routing` | `engagement_campaign_get` | `query engagementCampaign` | read | — | graphql_errors |
| `routing` | `engagement_campaign_list` | `query engagementCampaignsV2` | read | graphql_cursor | graphql_errors |
| `routing` | `routing_group_create` | `mutation routingGroupCreate` | write | — | graphql_errors |
| `routing` | `routing_group_delete` | `mutation routingGroupDelete` | write | — | graphql_errors |
| `routing` | `routing_group_get` | `query routingGroup` | read | — | graphql_errors |
| `routing` | `routing_group_list` | `query routingGroupsV2` | read | graphql_cursor | graphql_errors |
| `routing` | `routing_group_update` | `mutation routingGroupUpdate` | write | — | graphql_errors |
| `routing` | `routing_rule_create` | `mutation routingRuleCreate` | write | — | graphql_errors |
| `routing` | `routing_rule_delete` | `mutation routingRuleDelete` | write | — | graphql_errors |
| `routing` | `routing_rule_get` | `query routingRule` | read | — | graphql_errors |
| `routing` | `routing_rule_list` | `query routingRulesV2` | read | graphql_cursor | graphql_errors |
| `routing` | `routing_rule_update` | `mutation routingRuleUpdate` | write | — | graphql_errors |
| `users` | `professional_base_role_list` | `query professionalBaseRoles` | read | — | graphql_errors |
| `users` | `professional_role_list` | `query professionalRoles` | read | graphql_cursor | graphql_errors |
| `users` | `skill_create` | `mutation skillCreate` | write | — | graphql_errors |
| `users` | `skill_delete` | `mutation skillDelete` | write | — | graphql_errors |
| `users` | `skill_get` | `query skill` | read | — | graphql_errors |
| `users` | `skill_list` | `query skills` | read | graphql_cursor | graphql_errors |
| `users` | `skill_update` | `mutation skillUpdate` | write | — | graphql_errors |
| `users` | `user_availability_status_update` | `mutation userAvailabilityStatusUpdate` | write | — | graphql_errors |
| `users` | `user_cancel_extended_presence` | `mutation userCancelExtendedPresence` | write | — | graphql_errors |
| `users` | `user_get` | `query user` | read | — | graphql_errors |
| `users` | `user_group_list` | `query userGroups` | read | graphql_cursor | graphql_errors |
| `users` | `user_list` | `query users` | read | graphql_cursor | graphql_errors |
| `users` | `user_skills_add` | `mutation userSkillsAdd` | write | — | graphql_errors |
| `users` | `user_skills_remove` | `mutation userSkillsRemove` | write | — | graphql_errors |
| `users` | `user_skills_set` | `mutation userSkillsSet` | write | — | graphql_errors |

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `mutation authenticatedMessagingSettingsSet` | clé publique de la messagerie authentifiée d'un projet en entrée et en sortie (publicKey) : réglage d'authentification, exclu par prudence (plan §17.24) | réglages |
| `mutation chatbotMessageSend` | refus rendus dans userErrors (liste d'une union) d'une réponse 200, que le format déclaré ne lit pas : un refus sortirait comme un succès vide ; à écrire à la main (ROADMAP) | réglages |
| `mutation closedConversationAnonymize` | issue rendue par le champ succeeded à côté de l'objet, que la sortie déclarée (un seul champ) ne lit pas : à écrire à la main (ROADMAP) | réglages |
| `mutation professionalCreate` | mot de passe du nouvel utilisateur en entrée (password) : un secret ne passe jamais par l'entrée d'une opération | réglages |
| `mutation professionalSetExternalId` | refus rendus dans userErrors (liste d'une union) d'une réponse 200, que le format déclaré ne lit pas : un refus sortirait comme un succès vide ; à écrire à la main (ROADMAP) | réglages |
| `mutation professionalSetGroup` | refus rendus dans userErrors (liste d'une union) d'une réponse 200, que le format déclaré ne lit pas : un refus sortirait comme un succès vide ; à écrire à la main (ROADMAP) | réglages |
| `mutation professionalSetProjects` | refus rendus dans userErrors (liste d'une union) d'une réponse 200, que le format déclaré ne lit pas : un refus sortirait comme un succès vide ; à écrire à la main (ROADMAP) | réglages |
| `mutation professionalSetSkills` | refus rendus dans userErrors (liste d'une union) d'une réponse 200, que le format déclaré ne lit pas : un refus sortirait comme un succès vide ; à écrire à la main (ROADMAP) | réglages |
| `mutation professionalUnsetExternalId` | refus rendus dans userErrors (liste d'une union) d'une réponse 200, que le format déclaré ne lit pas : un refus sortirait comme un succès vide ; à écrire à la main (ROADMAP) | réglages |
| `mutation professionalUnsetGroup` | refus rendus dans userErrors (liste d'une union) d'une réponse 200, que le format déclaré ne lit pas : un refus sortirait comme un succès vide ; à écrire à la main (ROADMAP) | réglages |
| `mutation professionalUpdate` | mot de passe de l'utilisateur en entrée (password) : un secret ne passe jamais par l'entrée d'une opération | réglages |
| `mutation testVisitorAuthenticateFromCredentials` | identifiants d'un visiteur d'essai en entrée (credentials) et jeton de session rendu (accessToken) : un secret ne passe jamais par une opération | réglages |
| `mutation userCreate` | mot de passe du nouvel utilisateur en entrée (password) : un secret ne passe jamais par l'entrée d'une opération | réglages |
| `mutation userDelete` | refus rendus dans userErrors (liste d'une union) d'une réponse 200, que le format déclaré ne lit pas : un refus sortirait comme un succès ; à écrire à la main (ROADMAP) | réglages |
| `mutation userUpdate` | mot de passe de l'utilisateur en entrée (password) : un secret ne passe jamais par l'entrée d'une opération | réglages |
| `mutation visitorAnonymize` | issue rendue par le champ succeeded à côté de l'objet, que la sortie déclarée (un seul champ) ne lit pas : à écrire à la main (ROADMAP) | réglages |
| `query connectorConversationClosingFormValues` | dépréciée par la spécification | automatique |
| `query metrics` | indicateurs lus par des champs à arguments obligatoires, que le document généré ne sélectionne pas : à écrire à la main (ROADMAP) | réglages |
| `query routingGroups` | dépréciée par la spécification | automatique |
| `query routingRules` | dépréciée par la spécification | automatique |
| `query satisfactionSurveyResponses` | réponses rendues par une connexion sans nœud sélectionnable par le document généré : à écrire à la main (ROADMAP) | réglages |
| `query searchClosedConversations` | dépréciée par la spécification | automatique |
| `query visitorConversationCustomData` | données rendues en liste d'une union que le document généré ne développe pas : à écrire à la main (ROADMAP) | réglages |

## Écarts depuis la génération précédente

Première génération (version `0.1.0`, spécification `2026-12`).

## Points à relire

- [x] `auth` : moyens session : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai project_list ; « qui suis-je » absent
- [x] `core` : règle manquante du Core (signalée au CTO, non ajoutée) : uuid en texte (la règle uuid du Core n'accepte qu'un UUID natif) : remplacé par regex
- [x] `excluded` : exclusions automatiques à confirmer (ou opérations à écrire à la main) : query connectorConversationClosingFormValues, query routingGroups, query routingRules, query searchClosedConversations
- [x] `graphql` : champs jamais sélectionnés ([graphql] omit_fields) : AuthenticatedMessagingSettings.publicKey ; connexions imbriquées non sélectionnées ([graphql] skip_connections) : 6 types, à lire par leur propre requête ; documents GraphQL générés (champs scalaires et identifiants des objets liés, profondeur 2) : sélection à relire, champs à arguments obligatoires omis ; nœuds des arêtes des connexions sélectionnés comme des objets de premier niveau ([graphql] edge_nodes) ; unions GraphQL non développées (fragments à écrire à la main) : ChatbotMessageSendPayload.userErrors, ConnectorVersionParameter.value, Conversation.customData, Conversation.distributionStatus, ConversationCustomData.customData, KnowledgeSource.details, KnowledgeSource.status, ProfessionalCreatePayload.userErrors, ProfessionalSetExternalIdPayload.userErrors, ProfessionalSetGroupPayload.userErrors, ProfessionalSetProjectsPayload.userErrors, ProfessionalSetSkillsPayload.userErrors, ProfessionalUnsetExternalIdPayload.userErrors, ProfessionalUnsetGroupPayload.userErrors, ProfessionalUpdatePayload.userErrors, RoutingRule.routingMode, UserCreatePayload.userErrors, UserDeletePayload.userErrors, UserUpdatePayload.userErrors, VisitorConversationCustomData.customData
- [x] `i18n` : clés lyxal_i18n connect.iadvize.name, connect.iadvize.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : knowledge_products_patch.input.products[].productDetails[] : objet de plus de 4 niveaux, taille sérialisée bornée ; knowledge_products_upsert.input.products[].productDetails[] : objet de plus de 4 niveaux, taille sérialisée bornée ; routing_rule_create.input.routingMode.customMode.conversationQueueSlots[] : objet de plus de 4 niveaux, taille sérialisée bornée ; routing_rule_create.input.routingMode.customMode.percents[] : objet de plus de 4 niveaux, taille sérialisée bornée ; routing_rule_create.input.routingMode.escalationMode.conversationQueueSlots[] : objet de plus de 4 niveaux, taille sérialisée bornée ; routing_rule_create.input.routingMode.fairMode.conversationQueueSlots[] : objet de plus de 4 niveaux, taille sérialisée bornée ; routing_rule_create.input.routingMode.reactiveMode.conversationQueueSlots[] : objet de plus de 4 niveaux, taille sérialisée bornée ; routing_rule_update.input.routingMode.customMode.conversationQueueSlots[] : objet de plus de 4 niveaux, taille sérialisée bornée ; routing_rule_update.input.routingMode.customMode.percents[] : objet de plus de 4 niveaux, taille sérialisée bornée ; routing_rule_update.input.routingMode.escalationMode.conversationQueueSlots[] : objet de plus de 4 niveaux, taille sérialisée bornée ; routing_rule_update.input.routingMode.fairMode.conversationQueueSlots[] : objet de plus de 4 niveaux, taille sérialisée bornée ; routing_rule_update.input.routingMode.reactiveMode.conversationQueueSlots[] : objet de plus de 4 niveaux, taille sérialisée bornée ; scalaires propres au schéma typés par [graphql.scalars] : Duration (string), LegacyId (integer) ; corrigé à la main au lot C9 a (paquet non régénérable à l'identique) : last et before des 14 connexions paginées par after non repris (contraires au curseur)
- [x] `license` : licence de la spécification : aucune licence déclarée pour le schéma : non recopié dans le dépôt, lu pour les noms, arguments et types
- [x] `rate_limit` : débit non déclaré (documentation du service) et limites des réponses (4 Mio)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : knowledge_faqs_delete, knowledge_products_delete, routing_group_delete, routing_rule_delete, skill_delete, sms_outbound_message_send, user_skills_remove, whatsapp_outbound_message_send
