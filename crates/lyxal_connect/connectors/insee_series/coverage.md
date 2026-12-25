# Couverture du connecteur `insee_series`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : Séries chronologiques (BDM), version `V1` (OpenAPI 3.0.1)
* Empreinte de la spécification : `sha256:db4e0805982e131caae1dcf7f68cebd8eddcf978454d0a9b83e6abe0d855c790`
* Source : https://api-apimanager.insee.fr/portal/environments/DEFAULT/apis/eebab65a-9aef-4da5-bab6-5a9aefeda552/pages/dac9f53b-b63d-4710-89f5-3bb63d071056/content (version V1, téléchargée le 2026-12-21, non recopiée)
* Licence de la spécification : aucune licence déclarée par la description : non recopiée dans le dépôt, lue pour les noms, chemins et schémas
* Version du connecteur : `0.1.0`
* Opérations : 4 générées, 0 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `dataflows` | `dataflow_series_get` | `GET /data/{dataflow}/{cle}` | read | — | http_status |
| `dataflows` | `dataflow_series_list` | `GET /data/{dataflow}/` | read | — | http_status |
| `series` | `series_get` | `GET /data/SERIES_BDM/{idbanks}` | read | — | http_status |
| `structures` | `structure_get` | `GET /{ressource}/FR1/{identifiant}` | read | — | http_status |

## Opérations exclues

Aucune.

## Écarts depuis la génération précédente

Version `0.1.1` (spécification `V1`) : ajouts ou modifications compatibles.
* Modifiées : `dataflow_series_get`, `dataflow_series_list`, `series_get`, `structure_get`

## Points à relire

- [x] `auth` : moyens none : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai structure_get ; « qui suis-je » absent
- [x] `cases` : structure_get : entrées du cas fixées par les réglages (identifiant, ressource)
- [x] `errors` : dataflow_series_get : aucune forme d'erreur reconnue (http_status) ; dataflow_series_list : aucune forme d'erreur reconnue (http_status) ; series_get : aucune forme d'erreur reconnue (http_status) ; structure_get : aucune forme d'erreur reconnue (http_status)
- [x] `i18n` : clés lyxal_i18n connect.insee_series.name, connect.insee_series.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : dataflow_series_get.firstNObservations : texte de la spécification lu comme un entier (réglages [inputs] integers) ; dataflow_series_get.lastNObservations : texte de la spécification lu comme un entier (réglages [inputs] integers) ; dataflow_series_list.firstNObservations : texte de la spécification lu comme un entier (réglages [inputs] integers) ; dataflow_series_list.lastNObservations : texte de la spécification lu comme un entier (réglages [inputs] integers) ; series_get.firstNObservations : texte de la spécification lu comme un entier (réglages [inputs] integers) ; series_get.lastNObservations : texte de la spécification lu comme un entier (réglages [inputs] integers) ; structure_get.firstNObservations : texte de la spécification lu comme un entier (réglages [inputs] integers) ; structure_get.identifiant : valeur par défaut "CL_PERIODICITE" (réglages [inputs.defaults]) ; structure_get.lastNObservations : texte de la spécification lu comme un entier (réglages [inputs] integers) ; structure_get.ressource : valeur par défaut "codelist" (réglages [inputs.defaults])
- [x] `license` : licence de la spécification : aucune licence déclarée par la description : non recopiée dans le dépôt, lue pour les noms, chemins et schémas
- [x] `output` : 1 succès dont la description ne dit pas le contenu, rendus tels quels sauf une page HTML (output.format any) : structure_get ; dataflow_series_get : réponse en texte (output.format) ; dataflow_series_list : réponse en texte (output.format) ; series_get : réponse en texte (output.format)
- [x] `rate_limit` : débit déclaré : {"level": "installation", "per_second": 1} (documentation du service) et limites des réponses (4 Mio)
