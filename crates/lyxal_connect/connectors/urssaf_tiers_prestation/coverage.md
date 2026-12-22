# Couverture du connecteur `urssaf_tiers_prestation`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : API Tiers de prestations - HomePlus, version `1.29.1` (Swagger 2.0 (converti))
* Empreinte de la spécification : `sha256:8db90a9afc549b1aac3d3bb48c20264f130edad7ff29787586c4f4c283dce0ff`
* Source : https://raw.githubusercontent.com/betagouv/api_gouv_swaggers/main/swaggers/api-tiers-de-prestation.json (version 1.29.1, lue le 2026-12-22, non recopiée)
* Licence de la spécification : aucune licence déclarée par la description ni par le dépôt qui la publie : non recopiée dans le dépôt, lue pour les noms, chemins et schémas
* Version du connecteur : `0.1.0`
* Opérations : 3 générées, 0 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `demande_de_paiement` | `demande_paiement_create` | `POST /demandePaiement` | write | — | json_pointer |
| `demande_de_paiement` | `demande_paiement_search` | `POST /demandePaiement/rechercher` | read | — | json_pointer |
| `particulier` | `particulier_create` | `POST /particulier` | write | — | json_pointer |

## Opérations exclues

Aucune.

## Écarts depuis la génération précédente

Première génération (version `0.1.0`, spécification `1.29.1`).

## Points à relire

- [x] `auth` : moyens oauth2_client_credentials : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai demande_paiement_search ; « qui suis-je » absent
- [x] `cases` : demande_paiement_create : entrées du cas fixées par les réglages (body) ; particulier_create : entrées du cas fixées par les réglages (civilite) ; textes d'exemple remplacés par des textes fictifs ([cases.replace]) : 1
- [x] `effects` : POST /demandePaiement/rechercher : effet read imposé par les réglages
- [x] `i18n` : clés lyxal_i18n connect.urssaf_tiers_prestation.name, connect.urssaf_tiers_prestation.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : demande_paiement_create.body[].dateDebutEmploi : format date contredit par l'exemple, écarté ; demande_paiement_create.body[].dateFacture : format date contredit par l'exemple, écarté ; demande_paiement_create.body[].dateFinEmploi : format date contredit par l'exemple, écarté ; demande_paiement_create.body[].dateNaissanceClient : format date contredit par l'exemple, écarté ; demande_paiement_create.body[].dateVersementAcompte : format date contredit par l'exemple, écarté ; demande_paiement_create.body[].inputPrestations[].dateDebutEmploi : format date contredit par l'exemple, écarté ; demande_paiement_create.body[].inputPrestations[].dateFinEmploi : format date contredit par l'exemple, écarté ; demande_paiement_search.date_debut : format date contredit par l'exemple, écarté ; demande_paiement_search.date_fin : format date contredit par l'exemple, écarté ; particulier_create.adresse_postale.numeroVoie : motif remplacé par les réglages ([inputs.body_patterns]) ; particulier_create.coordonnee_bancaire.bic : règle bic déduite du nom ; particulier_create.coordonnee_bancaire.iban : règle iban déduite du nom ; particulier_create.date_naissance : format date contredit par l'exemple, écarté
- [x] `license` : licence de la spécification : aucune licence déclarée par la description ni par le dépôt qui la publie : non recopiée dans le dépôt, lue pour les noms, chemins et schémas
- [x] `rate_limit` : débit non déclaré (documentation du service) et limites des réponses (4 Mio)
- [x] `sensitive` : écritures sensibles (portées distinctes, désactivables, idempotence) : demande_paiement_create, particulier_create
