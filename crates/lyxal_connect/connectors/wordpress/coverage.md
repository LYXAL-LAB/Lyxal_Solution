# Couverture du connecteur `wordpress`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : WordPress REST (wp/v2) (description minimale), version `6.9` (OpenAPI 3.0.3)
* Empreinte de la spécification : `sha256:9a9a1d1d7c87ca8d8d444ad91f9b93e016bcc8c00995777e2b5afcec62bba169`
* Source : https://developer.wordpress.org/rest-api/reference/ (documentation publique lue le 2026-12-26 : description écrite d'après elle)
* Licence de la spécification : description écrite pour Lyxal d'après la documentation publique (faits seulement), sous la licence du crate
* Version du connecteur : `0.1.0`
* Opérations : 34 générées, 0 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `comments` | `comment_create` | `POST /wp-json/wp/v2/comments` | write | — | json_pointer |
| `comments` | `comment_delete` | `DELETE /wp-json/wp/v2/comments/{id}` | write | — | json_pointer |
| `comments` | `comment_get` | `GET /wp-json/wp/v2/comments/{id}` | read | — | json_pointer |
| `comments` | `comment_list` | `GET /wp-json/wp/v2/comments` | read | link_header | json_pointer |
| `comments` | `comment_update` | `POST /wp-json/wp/v2/comments/{id}` | write | — | json_pointer |
| `media` | `media_item_delete` | `DELETE /wp-json/wp/v2/media/{id}` | write | — | json_pointer |
| `media` | `media_item_get` | `GET /wp-json/wp/v2/media/{id}` | read | — | json_pointer |
| `media` | `media_item_list` | `GET /wp-json/wp/v2/media` | read | link_header | json_pointer |
| `media` | `media_item_update` | `POST /wp-json/wp/v2/media/{id}` | write | — | json_pointer |
| `posts` | `page_create` | `POST /wp-json/wp/v2/pages` | write | — | json_pointer |
| `posts` | `page_delete` | `DELETE /wp-json/wp/v2/pages/{id}` | write | — | json_pointer |
| `posts` | `page_get` | `GET /wp-json/wp/v2/pages/{id}` | read | — | json_pointer |
| `posts` | `page_list` | `GET /wp-json/wp/v2/pages` | read | link_header | json_pointer |
| `posts` | `page_update` | `POST /wp-json/wp/v2/pages/{id}` | write | — | json_pointer |
| `posts` | `post_create` | `POST /wp-json/wp/v2/posts` | write | — | json_pointer |
| `posts` | `post_delete` | `DELETE /wp-json/wp/v2/posts/{id}` | write | — | json_pointer |
| `posts` | `post_get` | `GET /wp-json/wp/v2/posts/{id}` | read | — | json_pointer |
| `posts` | `post_list` | `GET /wp-json/wp/v2/posts` | read | link_header | json_pointer |
| `posts` | `post_update` | `POST /wp-json/wp/v2/posts/{id}` | write | — | json_pointer |
| `site` | `content_search` | `GET /wp-json/wp/v2/search` | read | link_header | json_pointer |
| `site` | `content_type_list` | `GET /wp-json/wp/v2/types` | read | — | json_pointer |
| `site` | `current_user_get` | `GET /wp-json/wp/v2/users/me` | read | — | json_pointer |
| `site` | `user_get` | `GET /wp-json/wp/v2/users/{id}` | read | — | json_pointer |
| `site` | `user_list` | `GET /wp-json/wp/v2/users` | read | link_header | json_pointer |
| `taxonomies` | `category_create` | `POST /wp-json/wp/v2/categories` | write | — | json_pointer |
| `taxonomies` | `category_delete` | `DELETE /wp-json/wp/v2/categories/{id}` | write | — | json_pointer |
| `taxonomies` | `category_get` | `GET /wp-json/wp/v2/categories/{id}` | read | — | json_pointer |
| `taxonomies` | `category_list` | `GET /wp-json/wp/v2/categories` | read | link_header | json_pointer |
| `taxonomies` | `category_update` | `POST /wp-json/wp/v2/categories/{id}` | write | — | json_pointer |
| `taxonomies` | `tag_create` | `POST /wp-json/wp/v2/tags` | write | — | json_pointer |
| `taxonomies` | `tag_delete` | `DELETE /wp-json/wp/v2/tags/{id}` | write | — | json_pointer |
| `taxonomies` | `tag_get` | `GET /wp-json/wp/v2/tags/{id}` | read | — | json_pointer |
| `taxonomies` | `tag_list` | `GET /wp-json/wp/v2/tags` | read | link_header | json_pointer |
| `taxonomies` | `tag_update` | `POST /wp-json/wp/v2/tags/{id}` | write | — | json_pointer |

## Opérations exclues

Aucune.

## Écarts depuis la génération précédente

Première génération (version `0.1.0`, spécification `6.9`).

## Points à relire

- [x] `auth` : moyens basic : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai current_user_get ; « qui suis-je » absent
- [x] `i18n` : clés lyxal_i18n connect.wordpress.name, connect.wordpress.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : category_list.exclude : liste sans explode lue comme un texte à virgules ; category_list.include : liste sans explode lue comme un texte à virgules ; category_list.per_page : valeur par défaut 100 (réglages [inputs.defaults]) ; category_list.slug : liste sans explode lue comme un texte à virgules ; comment_create.content : longueur admise 1000000 (réglages [inputs.text_lengths]) ; comment_list.author : liste sans explode lue comme un texte à virgules ; comment_list.exclude : liste sans explode lue comme un texte à virgules ; comment_list.include : liste sans explode lue comme un texte à virgules ; comment_list.parent : liste sans explode lue comme un texte à virgules ; comment_list.per_page : valeur par défaut 100 (réglages [inputs.defaults]) ; comment_list.post : liste sans explode lue comme un texte à virgules ; comment_update.content : longueur admise 1000000 (réglages [inputs.text_lengths]) ; content_search.exclude : liste sans explode lue comme un texte à virgules ; content_search.include : liste sans explode lue comme un texte à virgules ; content_search.per_page : valeur par défaut 100 (réglages [inputs.defaults]) ; content_search.subtype : liste sans explode lue comme un texte à virgules ; media_item_list.author : liste sans explode lue comme un texte à virgules ; media_item_list.exclude : liste sans explode lue comme un texte à virgules ; media_item_list.include : liste sans explode lue comme un texte à virgules ; media_item_list.parent : liste sans explode lue comme un texte à virgules ; media_item_list.per_page : valeur par défaut 100 (réglages [inputs.defaults]) ; page_create.content : longueur admise 1000000 (réglages [inputs.text_lengths]) ; page_create.excerpt : longueur admise 200000 (réglages [inputs.text_lengths]) ; page_list.author : liste sans explode lue comme un texte à virgules ; page_list.author_exclude : liste sans explode lue comme un texte à virgules ; page_list.exclude : liste sans explode lue comme un texte à virgules ; page_list.include : liste sans explode lue comme un texte à virgules ; page_list.parent : liste sans explode lue comme un texte à virgules ; page_list.parent_exclude : liste sans explode lue comme un texte à virgules ; page_list.per_page : valeur par défaut 20 (réglages [inputs.defaults]) ; page_list.slug : liste sans explode lue comme un texte à virgules ; page_list.status : liste sans explode lue comme un texte à virgules ; page_update.content : longueur admise 1000000 (réglages [inputs.text_lengths]) ; page_update.excerpt : longueur admise 200000 (réglages [inputs.text_lengths]) ; post_create.content : longueur admise 1000000 (réglages [inputs.text_lengths]) ; post_create.excerpt : longueur admise 200000 (réglages [inputs.text_lengths]) ; post_list.author : liste sans explode lue comme un texte à virgules ; post_list.author_exclude : liste sans explode lue comme un texte à virgules ; post_list.categories : liste sans explode lue comme un texte à virgules ; post_list.categories_exclude : liste sans explode lue comme un texte à virgules ; post_list.exclude : liste sans explode lue comme un texte à virgules ; post_list.include : liste sans explode lue comme un texte à virgules ; post_list.per_page : valeur par défaut 20 (réglages [inputs.defaults]) ; post_list.slug : liste sans explode lue comme un texte à virgules ; post_list.status : liste sans explode lue comme un texte à virgules ; post_list.tags : liste sans explode lue comme un texte à virgules ; post_list.tags_exclude : liste sans explode lue comme un texte à virgules ; post_update.content : longueur admise 1000000 (réglages [inputs.text_lengths]) ; post_update.excerpt : longueur admise 200000 (réglages [inputs.text_lengths]) ; tag_list.exclude : liste sans explode lue comme un texte à virgules ; tag_list.include : liste sans explode lue comme un texte à virgules ; tag_list.per_page : valeur par défaut 100 (réglages [inputs.defaults]) ; tag_list.slug : liste sans explode lue comme un texte à virgules ; texte vide accepté dans les champs facultatifs des corps d'écriture (réglages [inputs] empty_strings) ; user_list.exclude : liste sans explode lue comme un texte à virgules ; user_list.include : liste sans explode lue comme un texte à virgules ; user_list.per_page : valeur par défaut 100 (réglages [inputs.defaults]) ; user_list.roles : liste sans explode lue comme un texte à virgules ; user_list.slug : liste sans explode lue comme un texte à virgules
- [x] `license` : licence de la spécification : description écrite pour Lyxal d'après la documentation publique (faits seulement), sous la licence du crate
- [x] `rate_limit` : débit déclaré : {"level": "connection", "per_second": 3} (documentation du service) et limites des réponses (4 Mio)
- [x] `secrets` : champs secrets retirés des réponses (output.redact) : meta (29), password (10)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : category_delete, comment_create, comment_delete, comment_update, media_item_delete, page_create, page_delete, page_update, post_create, post_delete, post_update, tag_delete
