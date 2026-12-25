# Couverture du connecteur `annuaire_administration`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : Explore API, version `v2.1` (OpenAPI 3.0.3)
* Empreinte de la spécification : `sha256:67f8cc34a5f094beab31595882077eccddba18803298d1fcd750bf29ef0bee2d`
* Source : https://api-lannuaire.service-public.gouv.fr/api/explore/v2.1/swagger.json (version v2.1, téléchargée le 2026-12-21, non recopiée)
* Licence de la spécification : Copyright Opendatasoft (conditions d'utilisation d'Opendatasoft) : non recopiée dans le dépôt, lue pour les noms, chemins et schémas
* Version du connecteur : `0.1.0`
* Opérations : 7 générées, 9 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `catalog` | `dataset_facet_list` | `GET /catalog/facets` | read | — | json_pointer |
| `catalog` | `dataset_get` | `GET /catalog/datasets/{dataset_id}` | read | — | json_pointer |
| `catalog` | `dataset_list` | `GET /catalog/datasets` | read | offset_limit | json_pointer |
| `datasets` | `dataset_attachment_list` | `GET /catalog/datasets/{dataset_id}/attachments` | read | — | json_pointer |
| `datasets` | `record_facet_list` | `GET /catalog/datasets/{dataset_id}/facets` | read | — | json_pointer |
| `datasets` | `record_get` | `GET /catalog/datasets/{dataset_id}/records/{record_id}` | read | — | json_pointer |
| `datasets` | `record_list` | `GET /catalog/datasets/{dataset_id}/records` | read | offset_limit | json_pointer |

## Opérations exclues

| Méthode et chemin | Raison | Origine |
| :--- | :--- | :--- |
| `GET /catalog/datasets/{dataset_id}/exports` | formats d'export d'un jeu de données : exports exclus (fichiers entiers) | réglages |
| `GET /catalog/datasets/{dataset_id}/exports/csv` | export CSV d'un jeu de données entier (fichier ; lecture par pages : record_list) | réglages |
| `GET /catalog/datasets/{dataset_id}/exports/gpx` | export GPX d'un jeu de données entier (fichier ; lecture par pages : record_list) | réglages |
| `GET /catalog/datasets/{dataset_id}/exports/parquet` | export Parquet d'un jeu de données entier (fichier ; lecture par pages : record_list) | réglages |
| `GET /catalog/datasets/{dataset_id}/exports/{format}` | export d'un jeu de données entier (fichier, au-delà de la taille de réponse permise ; lecture par pages : record_list) | réglages |
| `GET /catalog/exports` | formats d'export du catalogue : exports exclus (fichiers entiers) | réglages |
| `GET /catalog/exports/csv` | export du catalogue entier en CSV (fichier, au-delà de la taille de réponse permise) | réglages |
| `GET /catalog/exports/dcat{dcat_ap_format}` | export DCAT du catalogue entier (fichier RDF, au-delà de la taille de réponse permise) | réglages |
| `GET /catalog/exports/{format}` | export du catalogue entier (fichier, au-delà de la taille de réponse permise) | réglages |

## Écarts depuis la génération précédente

Version `0.1.1` (spécification `v2.1`) : ajouts ou modifications compatibles.
* Modifiées : `dataset_list`, `record_list`

## Points à relire

- [x] `auth` : moyens none : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai dataset_list ; « qui suis-je » absent
- [x] `i18n` : clés lyxal_i18n connect.annuaire_administration.name, connect.annuaire_administration.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `license` : licence de la spécification : Copyright Opendatasoft (conditions d'utilisation d'Opendatasoft) : non recopiée dans le dépôt, lue pour les noms, chemins et schémas
- [x] `rate_limit` : débit non déclaré (documentation du service) et limites des réponses (4 Mio)
