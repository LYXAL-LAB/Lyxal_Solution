# Couverture du connecteur `buffer`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : Buffer API, version `2027-01-01` (GraphQL (schéma SDL))
* Empreinte de la spécification : `sha256:0ceacbfdadf5e485e626e2f1a8d931c821c6dd116be1d92532287880cd5ce31a`
* Source : https://developers.buffer.com/reference.md (référence lue le 2027-01-01)
* Licence de la spécification : aucune : non recopiée dans le dépôt (empreinte dans coverage.md)
* Version du connecteur : `0.1.0`
* Opérations : 72 générées, 2 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `account` | `account_get` | `query account` | read | — | graphql_errors |
| `account` | `channel_get` | `query channel` | read | — | graphql_errors |
| `account` | `channel_list` | `query channels` | read | — | graphql_errors |
| `account` | `daily_posting_limit_list` | `query dailyPostingLimits` | read | — | graphql_errors |
| `account` | `pinterest_board_create` | `mutation createPinterestBoard` | write | — | graphql_errors |
| `account` | `pinterest_board_refresh` | `mutation refreshPinterestBoards` | write | — | graphql_errors |
| `account` | `tag_create` | `mutation createTag` | write | — | graphql_errors |
| `account` | `tag_delete` | `mutation deleteTag` | write | — | graphql_errors |
| `account` | `tag_get` | `query tag` | read | — | graphql_errors |
| `account` | `tag_list` | `query tagsV2` | read | graphql_cursor | graphql_errors |
| `account` | `tag_update` | `mutation updateTag` | write | — | graphql_errors |
| `engagements` | `engagement_channel_count` | `query engagementCountsByChannelIds` | read | — | graphql_errors |
| `engagements` | `engagement_channel_dismiss_all` | `mutation dismissAllEngagementsByChannelIds` | write | — | graphql_errors |
| `engagements` | `engagement_commented_post_list` | `query postsWithEngagements` | read | graphql_cursor | graphql_errors |
| `engagements` | `engagement_conversation_get` | `query engagementConversationById` | read | — | graphql_errors |
| `engagements` | `engagement_conversation_list` | `query engagementConversations` | read | — | graphql_errors |
| `engagements` | `engagement_dismiss` | `mutation dismissEngagement` | write | — | graphql_errors |
| `engagements` | `engagement_get` | `query engagementById` | read | — | graphql_errors |
| `engagements` | `engagement_list` | `query engagementInboxByChannelIds` | read | graphql_cursor | graphql_errors |
| `engagements` | `engagement_own_count` | `query engagementOwnCountsByPostIds` | read | — | graphql_errors |
| `engagements` | `engagement_post_count` | `query engagementCountsByPostIds` | read | — | graphql_errors |
| `engagements` | `engagement_post_dismiss_all` | `mutation dismissAllEngagementsByPostId` | write | — | graphql_errors |
| `engagements` | `engagement_post_list` | `query engagementInboxByPostIds` | read | graphql_cursor | graphql_errors |
| `engagements` | `engagement_react` | `mutation reactToEngagement` | write | — | graphql_errors |
| `engagements` | `engagement_reply` | `mutation replyToEngagement` | write | — | graphql_errors |
| `engagements` | `engagement_score_get` | `query engagementScoreForChannels` | read | — | graphql_errors |
| `engagements` | `engagement_undismiss` | `mutation undismissEngagement` | write | — | graphql_errors |
| `ideas` | `content_item_create` | `mutation createContentItem` | write | — | graphql_errors |
| `ideas` | `content_item_delete` | `mutation deleteContentItem` | write | — | graphql_errors |
| `ideas` | `content_item_draft_create` | `mutation createContentItemDraft` | write | — | graphql_errors |
| `ideas` | `content_item_draft_promote` | `mutation promoteContentItemDraftToPosts` | write | — | graphql_errors |
| `ideas` | `content_item_draft_update` | `mutation updateContentItemDraft` | write | — | graphql_errors |
| `ideas` | `content_item_get` | `query contentItem` | read | — | graphql_errors |
| `ideas` | `content_item_list` | `query contentItems` | read | graphql_cursor | graphql_errors |
| `ideas` | `content_item_post_add` | `mutation addPostToContentItem` | write | — | graphql_errors |
| `ideas` | `content_item_post_remove` | `mutation removePostFromContentItem` | write | — | graphql_errors |
| `ideas` | `content_item_update` | `mutation updateContentItem` | write | — | graphql_errors |
| `ideas` | `idea_create` | `mutation createIdea` | write | — | graphql_errors |
| `ideas` | `idea_group_list` | `query ideaGroups` | read | — | graphql_errors |
| `ideas` | `idea_list` | `query ideas` | read | graphql_cursor | graphql_errors |
| `library` | `post_template_catalog_entry_get` | `query postTemplateCatalogEntry` | read | — | graphql_errors |
| `library` | `post_template_catalog_list` | `query postTemplateCatalog` | read | graphql_cursor | graphql_errors |
| `library` | `post_template_create` | `mutation createPostTemplate` | write | — | graphql_errors |
| `library` | `post_template_delete` | `mutation deletePostTemplate` | write | — | graphql_errors |
| `library` | `post_template_get` | `query postTemplate` | read | — | graphql_errors |
| `library` | `post_template_list` | `query postTemplates` | read | graphql_cursor | graphql_errors |
| `library` | `post_template_taxonomy_get` | `query postTemplateTaxonomy` | read | — | graphql_errors |
| `library` | `post_template_update` | `mutation updatePostTemplate` | write | — | graphql_errors |
| `library` | `snippet_create` | `mutation createSnippet` | write | — | graphql_errors |
| `library` | `snippet_delete` | `mutation deleteSnippet` | write | — | graphql_errors |
| `library` | `snippet_list` | `query snippets` | read | graphql_cursor | graphql_errors |
| `library` | `snippet_update` | `mutation updateSnippet` | write | — | graphql_errors |
| `notes` | `note_create` | `mutation createCollaborationNote` | write | — | graphql_errors |
| `notes` | `note_delete` | `mutation deleteCollaborationNote` | write | — | graphql_errors |
| `notes` | `note_list` | `query collaborationNotes` | read | graphql_cursor | graphql_errors |
| `notes` | `note_update` | `mutation updateCollaborationNote` | write | — | graphql_errors |
| `notes` | `team_member_list` | `query selectableTeamMembers` | read | graphql_cursor | graphql_errors |
| `posts` | `asset_list` | `query assets` | read | graphql_cursor | graphql_errors |
| `posts` | `instagram_audio_catalog_get` | `query instagramAudioCatalog` | read | — | graphql_errors |
| `posts` | `instagram_audio_catalog_search` | `query searchInstagramAudioCatalog` | read | — | graphql_errors |
| `posts` | `instagram_audio_get` | `query instagramAudio` | read | — | graphql_errors |
| `posts` | `instagram_audio_search` | `query searchInstagramAudio` | read | — | graphql_errors |
| `posts` | `instagram_audio_trending` | `query trendingInstagramAudio` | read | — | graphql_errors |
| `posts` | `link_shorten` | `mutation shortenLink` | write | — | graphql_errors |
| `posts` | `post_create` | `mutation createPost` | write | — | graphql_errors |
| `posts` | `post_delete` | `mutation deletePost` | write | — | graphql_errors |
| `posts` | `post_get` | `query post` | read | — | graphql_errors |
| `posts` | `post_list` | `query posts` | read | graphql_cursor | graphql_errors |
| `posts` | `post_metrics_aggregate` | `query aggregatedPostMetrics` | read | — | graphql_errors |
| `posts` | `post_publish_now` | `mutation publishPostNow` | write | — | graphql_errors |
| `posts` | `post_queue_move` | `mutation movePostInQueue` | write | — | graphql_errors |
| `posts` | `post_update` | `mutation editPost` | write | — | graphql_errors |

Écrites à la main et gardées : `account_whoami`, `post_changes`.

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `query configuration` | réglages internes des écrans de Buffer | réglages |
| `query instagramAudioPreview` | extrait sonore en adresse de données, fait pour un lecteur de navigateur | réglages |

## Écarts depuis la génération précédente

Première génération (version `0.1.0`, spécification `2027-01-01`).

## Points à relire

- [x] `auth` : moyens bearer, oauth2_code : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai account_whoami ; « qui suis-je » account_whoami
- [x] `graphql` : champs jamais sélectionnés ([graphql] omit_fields) : Account.backupEmail, Account.connectedApps, Account.preferences, Post.notes ; connexions imbriquées non sélectionnées ([graphql] skip_connections) : 1 types, à lire par leur propre requête ; documents GraphQL générés (champs scalaires et identifiants des objets liés, profondeur 2) : sélection à relire, champs à arguments obligatoires omis ; mutations à résultat en union ([graphql] union_results) : 35 dont les rejets typés sont lus par errors.rejection (membre rendu hors des succès : CONNECT_REMOTE_REJECTED, nom du type en provider_code ; rien d'un rejet n'est sélectionné) ; 28 dont la sortie pointe le champ du succès ; mutations à résultat en union sans champ de succès unique (membre de succès rendu entier, avec __typename ; un champ se choisit par [graphql.results]) : addPostToContentItem, createIdea, dismissAllEngagementsByPostId, reactToEngagement, removePostFromContentItem, replyToEngagement, shortenLink ; nœuds des arêtes des connexions sélectionnés comme des objets de premier niveau ([graphql] edge_nodes) ; taille de page par défaut des connexions : first = 50 ([graphql] page_size) ; unions GraphQL non développées (fragments à écrire à la main) : Channel.metadata, ContentItem.body, EngagementConversationByIdResponse.post, EngagementConversationResults.post, Post.metadata
- [x] `i18n` : clés lyxal_i18n connect.buffer.name, connect.buffer.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : content_item_create.input.posts[].assets[] : objet de plus de 4 niveaux, taille sérialisée bornée ; content_item_create.input.posts[].metadata.bluesky : objet de plus de 4 niveaux, taille sérialisée bornée ; content_item_create.input.posts[].metadata.facebook : objet de plus de 4 niveaux, taille sérialisée bornée ; content_item_create.input.posts[].metadata.google : objet de plus de 4 niveaux, taille sérialisée bornée ; content_item_create.input.posts[].metadata.instagram : objet de plus de 4 niveaux, taille sérialisée bornée ; content_item_create.input.posts[].metadata.linkedin : objet de plus de 4 niveaux, taille sérialisée bornée ; content_item_create.input.posts[].metadata.mastodon : objet de plus de 4 niveaux, taille sérialisée bornée ; content_item_create.input.posts[].metadata.pinterest : objet de plus de 4 niveaux, taille sérialisée bornée ; content_item_create.input.posts[].metadata.substack : objet de plus de 4 niveaux, taille sérialisée bornée ; content_item_create.input.posts[].metadata.threads : objet de plus de 4 niveaux, taille sérialisée bornée ; content_item_create.input.posts[].metadata.tiktok : objet de plus de 4 niveaux, taille sérialisée bornée ; content_item_create.input.posts[].metadata.twitter : objet de plus de 4 niveaux, taille sérialisée bornée ; content_item_create.input.posts[].metadata.youtube : objet de plus de 4 niveaux, taille sérialisée bornée ; content_item_draft_create.input.draft.assets[].document : objet de plus de 4 niveaux, taille sérialisée bornée ; content_item_draft_create.input.draft.assets[].image : objet de plus de 4 niveaux, taille sérialisée bornée ; content_item_draft_create.input.draft.assets[].video : objet de plus de 4 niveaux, taille sérialisée bornée ; content_item_draft_promote.input.posts[].assets[] : objet de plus de 4 niveaux, taille sérialisée bornée ; content_item_draft_promote.input.posts[].metadata.bluesky : objet de plus de 4 niveaux, taille sérialisée bornée ; content_item_draft_promote.input.posts[].metadata.facebook : objet de plus de 4 niveaux, taille sérialisée bornée ; content_item_draft_promote.input.posts[].metadata.google : objet de plus de 4 niveaux, taille sérialisée bornée ; content_item_draft_promote.input.posts[].metadata.instagram : objet de plus de 4 niveaux, taille sérialisée bornée ; content_item_draft_promote.input.posts[].metadata.linkedin : objet de plus de 4 niveaux, taille sérialisée bornée ; content_item_draft_promote.input.posts[].metadata.mastodon : objet de plus de 4 niveaux, taille sérialisée bornée ; content_item_draft_promote.input.posts[].metadata.pinterest : objet de plus de 4 niveaux, taille sérialisée bornée ; content_item_draft_promote.input.posts[].metadata.substack : objet de plus de 4 niveaux, taille sérialisée bornée ; content_item_draft_promote.input.posts[].metadata.threads : objet de plus de 4 niveaux, taille sérialisée bornée ; content_item_draft_promote.input.posts[].metadata.tiktok : objet de plus de 4 niveaux, taille sérialisée bornée ; content_item_draft_promote.input.posts[].metadata.twitter : objet de plus de 4 niveaux, taille sérialisée bornée ; content_item_draft_promote.input.posts[].metadata.youtube : objet de plus de 4 niveaux, taille sérialisée bornée ; content_item_draft_update.input.draft.assets[].document : objet de plus de 4 niveaux, taille sérialisée bornée ; content_item_draft_update.input.draft.assets[].image : objet de plus de 4 niveaux, taille sérialisée bornée ; content_item_draft_update.input.draft.assets[].video : objet de plus de 4 niveaux, taille sérialisée bornée ; idea_create.input.content.media[].source : objet de plus de 4 niveaux, taille sérialisée bornée ; post_create.input.assets[].image.metadata : objet de plus de 4 niveaux, taille sérialisée bornée ; post_create.input.assets[].video.metadata : objet de plus de 4 niveaux, taille sérialisée bornée ; post_create.input.metadata.bluesky.linkAttachment.thumbnail : objet de plus de 4 niveaux, taille sérialisée bornée ; post_create.input.metadata.bluesky.thread[] : objet de plus de 4 niveaux, taille sérialisée bornée ; post_create.input.metadata.facebook.annotations[] : objet de plus de 4 niveaux, taille sérialisée bornée ; post_create.input.metadata.facebook.linkAttachment.thumbnail : objet de plus de 4 niveaux, taille sérialisée bornée ; post_create.input.metadata.linkedin.annotations[] : objet de plus de 4 niveaux, taille sérialisée bornée ; post_create.input.metadata.linkedin.linkAttachment.thumbnail : objet de plus de 4 niveaux, taille sérialisée bornée ; post_create.input.metadata.mastodon.thread[] : objet de plus de 4 niveaux, taille sérialisée bornée ; post_create.input.metadata.substack.linkAttachment.thumbnail : objet de plus de 4 niveaux, taille sérialisée bornée ; post_create.input.metadata.threads.linkAttachment.thumbnail : objet de plus de 4 niveaux, taille sérialisée bornée ; post_create.input.metadata.threads.thread[] : objet de plus de 4 niveaux, taille sérialisée bornée ; post_create.input.metadata.twitter.thread[] : objet de plus de 4 niveaux, taille sérialisée bornée ; post_update.input.assets[].image.metadata : objet de plus de 4 niveaux, taille sérialisée bornée ; post_update.input.assets[].video.metadata : objet de plus de 4 niveaux, taille sérialisée bornée ; post_update.input.metadata.bluesky.linkAttachment.thumbnail : objet de plus de 4 niveaux, taille sérialisée bornée ; post_update.input.metadata.bluesky.thread[] : objet de plus de 4 niveaux, taille sérialisée bornée ; post_update.input.metadata.facebook.annotations[] : objet de plus de 4 niveaux, taille sérialisée bornée ; post_update.input.metadata.facebook.linkAttachment.thumbnail : objet de plus de 4 niveaux, taille sérialisée bornée ; post_update.input.metadata.linkedin.annotations[] : objet de plus de 4 niveaux, taille sérialisée bornée ; post_update.input.metadata.linkedin.linkAttachment.thumbnail : objet de plus de 4 niveaux, taille sérialisée bornée ; post_update.input.metadata.mastodon.thread[] : objet de plus de 4 niveaux, taille sérialisée bornée ; post_update.input.metadata.substack.linkAttachment.thumbnail : objet de plus de 4 niveaux, taille sérialisée bornée ; post_update.input.metadata.threads.linkAttachment.thumbnail : objet de plus de 4 niveaux, taille sérialisée bornée ; post_update.input.metadata.threads.thread[] : objet de plus de 4 niveaux, taille sérialisée bornée ; post_update.input.metadata.twitter.thread[] : objet de plus de 4 niveaux, taille sérialisée bornée ; scalaires propres au schéma typés par [graphql.scalars] : AccountId (string), AssetId (string), ChannelId (string), ContentItemId (string), DateTime (string), DraftContentId (string), DraftId (string), Email (string), EngagementId (string), IdeaId (string), InvitationId (string), NoteId (string), OrganizationId (string), PostId (string), PostTemplateId (string), SnippetId (string), TagId (string), URL (string), Uuid (string)
- [x] `license` : licence de la spécification : aucune : non recopiée dans le dépôt (empreinte dans coverage.md)
- [x] `rate_limit` : débit déclaré : {"burst": 10, "level": "connection", "per_second": 1} (documentation du service) et limites des réponses (4 Mio)
- [x] `secrets` : champs secrets retirés des réponses (output.redact) : coverArtworkUrl (5), previewUrl (5)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : content_item_create, content_item_delete, content_item_draft_promote, content_item_post_remove, engagement_channel_dismiss_all, engagement_post_dismiss_all, engagement_reply, note_delete, pinterest_board_create, post_create, post_delete, post_publish_now, post_template_delete, post_update, snippet_delete, tag_delete
