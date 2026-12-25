# Couverture du connecteur `recherche_entreprises`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : API Recherche d’entreprises, version `1.0.0` (OpenAPI 3.0.0)
* Empreinte de la spécification : `sha256:d5b0e87f21b912b3cca7bbd6010ebb089f3dd69c4c3f4a5e1bf71606c7f540c1`
* Source : https://recherche-entreprises.api.gouv.fr/openapi.json (version 1.0.0, lue le 2026-12-21)
* Licence de la spécification : MIT (déclarée par la description), recopiée avec le texte de la licence dans crates/lyxal_connect/specs/recherche_entreprises/LICENSE
* Version du connecteur : `0.1.0`
* Opérations : 2 générées, 0 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `companies` | `company_near_point_search` | `GET /near_point` | read | page_number | http_status |
| `companies` | `company_search` | `GET /search` | read | page_number | http_status |

Écrites à la main et gardées : `service_check`.

## Opérations exclues

Aucune.

## Écarts depuis la génération précédente

Version `0.1.1` (spécification `1.0.0`) : ajouts ou modifications compatibles.
* Modifiées : `company_near_point_search`, `company_search`

## Points à relire

- [x] `auth` : moyens none : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai service_check ; « qui suis-je » absent
- [x] `errors` : company_near_point_search : aucune forme d'erreur reconnue (http_status) ; company_search : aucune forme d'erreur reconnue (http_status)
- [x] `i18n` : clés lyxal_i18n connect.recherche_entreprises.name, connect.recherche_entreprises.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `license` : licence de la spécification : MIT (déclarée par la description), recopiée avec le texte de la licence dans crates/lyxal_connect/specs/recherche_entreprises/LICENSE
- [x] `rate_limit` : débit déclaré : {"level": "installation", "per_second": 7} (documentation du service) et limites des réponses (4 Mio)
