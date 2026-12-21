# Couverture du connecteur `jours_feries`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : Jours fériés en France, version `1.0.0` (OpenAPI 3.0.0)
* Empreinte de la spécification : `sha256:64694331d79465280d61fe1413b58cb3ca09515188353e7faaf4a0fb588681e7`
* Source : https://calendrier.api.gouv.fr/jours-feries/openapi.yml (téléchargée le 2026-12-21, non recopiée)
* Licence de la spécification : aucune licence déclarée par la description : non recopiée dans le dépôt, lue pour les noms, chemins et schémas
* Version du connecteur : `0.1.0`
* Opérations : 2 générées, 0 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `holidays` | `holiday_year_list` | `GET /{zone}/{annee}.json` | read | — | http_status |
| `holidays` | `holiday_zone_list` | `GET /{zone}.json` | read | — | http_status |

## Opérations exclues

Aucune.

## Écarts depuis la génération précédente

Première génération (version `0.1.0`, spécification `1.0.0`).

## Points à relire

- [x] `auth` : moyens none : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai holiday_zone_list ; « qui suis-je » absent
- [x] `errors` : holiday_year_list : aucune forme d'erreur reconnue (http_status) ; holiday_zone_list : aucune forme d'erreur reconnue (http_status)
- [x] `i18n` : clés lyxal_i18n connect.jours_feries.name, connect.jours_feries.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : holiday_year_list.zone : valeur par défaut "metropole" (réglages [inputs.defaults]) ; holiday_zone_list.zone : valeur par défaut "metropole" (réglages [inputs.defaults])
- [x] `license` : licence de la spécification : aucune licence déclarée par la description : non recopiée dans le dépôt, lue pour les noms, chemins et schémas
- [x] `rate_limit` : débit non déclaré (documentation du service) et limites des réponses (4 Mio)
