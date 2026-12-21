# Couverture du connecteur `mon_entreprise`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : Mon-entreprise API, version `v1` (OpenAPI 3.0.0)
* Empreinte de la spécification : `sha256:4f32b763dc1f612f214bf6a95e5544b9542d52935d9c9f7e81ccc4f6ca4fb672`
* Source : https://mon-entreprise.urssaf.fr/api/v1/openapi.json (version v1, téléchargée le 2026-12-21, non recopiée)
* Licence de la spécification : aucune licence déclarée par la description : non recopiée dans le dépôt, lue pour les noms, chemins et schémas
* Version du connecteur : `0.1.0`
* Opérations : 6 générées, 0 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `api` | `evaluate` | `POST /evaluate` | read | — | http_status |
| `api` | `model_evaluate` | `POST /modeles/{modele}/evaluate` | read | — | http_status |
| `api` | `model_rule_get` | `GET /modeles/{modele}/rules/{rule}` | read | — | http_status |
| `api` | `model_rule_list` | `GET /modeles/{modele}/rules` | read | — | http_status |
| `api` | `rule_get` | `GET /rules/{rule}` | read | — | http_status |
| `api` | `rule_list` | `GET /rules` | read | — | http_status |

## Opérations exclues

Aucune.

## Écarts depuis la génération précédente

Première génération (version `0.1.0`, spécification `v1`).

## Points à relire

- [x] `auth` : moyens none : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai rule_list ; « qui suis-je » absent
- [x] `effects` : POST /evaluate : effet read imposé par les réglages ; POST /modeles/{modele}/evaluate : effet read imposé par les réglages
- [x] `errors` : evaluate : aucune forme d'erreur reconnue (http_status) ; model_evaluate : aucune forme d'erreur reconnue (http_status) ; model_rule_get : aucune forme d'erreur reconnue (http_status) ; model_rule_list : aucune forme d'erreur reconnue (http_status) ; rule_get : aucune forme d'erreur reconnue (http_status) ; rule_list : aucune forme d'erreur reconnue (http_status)
- [x] `i18n` : clés lyxal_i18n connect.mon_entreprise.name, connect.mon_entreprise.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : model_evaluate.expressions : oneOf : forme la plus large (taille sérialisée bornée)
- [x] `license` : licence de la spécification : aucune licence déclarée par la description : non recopiée dans le dépôt, lue pour les noms, chemins et schémas
- [x] `rate_limit` : débit non déclaré (documentation du service) et limites des réponses (4 Mio)
