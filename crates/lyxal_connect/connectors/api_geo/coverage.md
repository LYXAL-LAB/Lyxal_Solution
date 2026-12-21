# Couverture du connecteur `api_geo`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : API Géo, version `1.1` (Swagger 2.0 (converti))
* Empreinte de la spécification : `sha256:287cad99fe8a57ce4b562bf0e77adc6706fbefc8fb8c856115785d9c48fd76c4`
* Source : https://geo.api.gouv.fr/definition.yml (téléchargée le 2026-12-21, non recopiée)
* Licence de la spécification : aucune licence déclarée par la description : non recopiée dans le dépôt, lue pour les noms, chemins et schémas
* Version du connecteur : `0.1.0`
* Opérations : 13 générées, 0 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `associated_communes` | `associated_commune_get` | `GET /communes_associees_deleguees/{code}` | read | — | json_pointer |
| `associated_communes` | `associated_commune_list` | `GET /communes_associees_deleguees` | read | — | json_pointer |
| `communes` | `commune_get` | `GET /communes/{code}` | read | — | json_pointer |
| `communes` | `commune_list` | `GET /communes` | read | — | json_pointer |
| `departements` | `departement_commune_list` | `GET /departements/{code}/communes` | read | — | json_pointer |
| `departements` | `departement_get` | `GET /departements/{code}` | read | — | json_pointer |
| `departements` | `departement_list` | `GET /departements` | read | — | json_pointer |
| `departements` | `region_departement_list` | `GET /regions/{code}/departements` | read | — | json_pointer |
| `epcis` | `epci_commune_list` | `GET /epcis/{code}/communes` | read | — | json_pointer |
| `epcis` | `epci_get` | `GET /epcis/{code}` | read | — | json_pointer |
| `epcis` | `epci_list` | `GET /epcis` | read | — | json_pointer |
| `regions` | `region_get` | `GET /regions/{code}` | read | — | json_pointer |
| `regions` | `region_list` | `GET /regions` | read | — | json_pointer |

## Opérations exclues

Aucune.

## Écarts depuis la génération précédente

Première génération (version `0.1.0`, spécification `1.1`).

## Points à relire

- [x] `auth` : moyens none : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai region_list ; « qui suis-je » absent
- [x] `i18n` : clés lyxal_i18n connect.api_geo.name, connect.api_geo.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : associated_commune_get.fields : liste sans explode lue comme un texte à virgules ; associated_commune_list.fields : liste sans explode lue comme un texte à virgules ; associated_commune_list.type : liste sans explode lue comme un texte à virgules ; commune_get.fields : liste sans explode lue comme un texte à virgules ; commune_list.fields : liste sans explode lue comme un texte à virgules ; commune_list.siren : règle siren déduite du nom ; commune_list.type : liste sans explode lue comme un texte à virgules ; commune_list.zone : liste sans explode lue comme un texte à virgules ; departement_commune_list.fields : liste sans explode lue comme un texte à virgules ; departement_get.fields : liste sans explode lue comme un texte à virgules ; departement_list.fields : liste sans explode lue comme un texte à virgules ; departement_list.zone : liste sans explode lue comme un texte à virgules ; epci_commune_list.fields : liste sans explode lue comme un texte à virgules ; epci_get.fields : liste sans explode lue comme un texte à virgules ; epci_list.fields : liste sans explode lue comme un texte à virgules ; epci_list.zone : liste sans explode lue comme un texte à virgules ; region_departement_list.fields : liste sans explode lue comme un texte à virgules ; region_get.fields : liste sans explode lue comme un texte à virgules ; region_list.fields : liste sans explode lue comme un texte à virgules ; region_list.zone : liste sans explode lue comme un texte à virgules
- [x] `license` : licence de la spécification : aucune licence déclarée par la description : non recopiée dans le dépôt, lue pour les noms, chemins et schémas
- [x] `rate_limit` : débit déclaré : {"level": "installation", "per_second": 50} (documentation du service) et limites des réponses (4 Mio)
