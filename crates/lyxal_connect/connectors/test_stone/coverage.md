# Couverture du connecteur `test_stone`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : Coffre (essai), version `2026-12` (Dropbox Stone)
* Empreinte de la spécification : `sha256:5629cc9ad8ca197d2b07a11168c9028201316111c0fdfaac037f6581e1fd637a`
* Source : crates/lyxal_connect/tests/fixtures/stone/test_stone/ (écrits pour les essais)
* Licence de la spécification : écrits pour Lyxal (essais), MIT OR Apache-2.0
* Version du connecteur : `0.1.0`
* Opérations : 6 générées, 3 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `files` | `files_create_folder_v2` | `POST /files/create_folder_v2` | write | — | json_pointer |
| `files` | `files_delete_v2` | `POST /files/delete_v2` | write | — | json_pointer |
| `files` | `files_list_folder` | `POST /files/list_folder` | read | continue_operation | json_pointer |
| `files` | `files_list_folder_continue` | `POST /files/list_folder/continue` | read | continue_operation | json_pointer |
| `users` | `users_get_account` | `POST /users/get_account` | read | — | json_pointer |
| `users` | `users_get_current_account` | `POST /users/get_current_account` | read | — | json_pointer |

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `POST /files/create_folder` | dépréciée par la spécification | automatique |
| `POST /files/download` | route download sur l'hôte content (Dropbox-API-Arg, contenu binaire) : fonction propre à écrire | automatique |
| `POST /files/search_beta` | route en aperçu (is_preview) : contrat instable | automatique |

## Écarts depuis la génération précédente

Première génération (version `0.1.0`, spécification `2026-12`).

## Points à relire

- [x] `auth` : Stone ne donne pas les adresses d'autorisation ni de jeton : moyens à écrire dans [auth] entries ; moyens bearer, oauth2_code : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai users_get_current_account ; « qui suis-je » users_get_current_account
- [x] `excluded` : exclusions automatiques à confirmer (ou opérations à écrire à la main) : POST /files/create_folder, POST /files/download, POST /files/search_beta
- [x] `i18n` : clés lyxal_i18n connect.test_stone.name, connect.test_stone.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : files.Metadata : sous-types énumérés lus par les seuls champs du type de base
- [x] `license` : licence de la spécification : écrits pour Lyxal (essais), MIT OR Apache-2.0
- [x] `rate_limit` : débit déclaré : {"level": "connection", "per_second": 10} (documentation du service) et limites des réponses (4 Mio)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : files_delete_v2
