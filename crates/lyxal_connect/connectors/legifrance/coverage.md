# Couverture du connecteur `legifrance`

Rapport écrit par `scripts/connect/generate.py` (plan §6) : ne pas le modifier à la main, sauf
les cases des points à relire (`[x]` une fois le point relu ; la CI refuse un point non coché).

* Spécification : DILA - Légifrance, version `1.6.2.5` (Swagger 2.0 (converti))
* Empreinte de la spécification : `sha256:0aa4f61db2750c82a806fe51b31f25a373b7e0ec79eaf8f95b478b56d9b2ad69`
* Source : https://raw.githubusercontent.com/betagouv/api_gouv_swaggers/main/swaggers/api-legifrance-v2.json (version 1.6.2.5, lue le 2026-12-21)
* Licence de la spécification : Licence Ouverte 2.0 (déclarée par la description), recopiée avec le texte de la licence dans crates/lyxal_connect/specs/legifrance/LICENSE
* Version du connecteur : `0.1.0`
* Opérations : 61 générées, 0 exclues

## Opérations couvertes

| Service | Opération | Méthode et chemin | Effet | Pagination | Erreurs |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `chrono` | `chrono_ping_get` | `GET /chrono/ping` | read | — | http_status |
| `chrono` | `text_element_version_list` | `POST /chrono/textCidAndElementCid` | read | — | http_status |
| `chrono` | `text_has_versions_get` | `GET /chrono/textCid/{textCid}` | read | — | http_status |
| `chrono` | `text_version_list` | `POST /chrono/textCid` | read | — | http_status |
| `consult` | `annual_table_list` | `POST /consult/getTables` | read | — | http_status |
| `consult` | `article_by_eli_get` | `POST /consult/getArticleWithIdEliOrAlias` | read | — | http_status |
| `consult` | `article_by_text_and_number_get` | `POST /consult/getArticleWithIdAndNum` | read | — | http_status |
| `consult` | `article_concordance_link_list` | `POST /consult/concordanceLinksArticle` | read | — | http_status |
| `consult` | `article_get` | `POST /consult/getArticle` | read | — | http_status |
| `consult` | `article_related_link_list` | `POST /consult/relatedLinksArticle` | read | — | http_status |
| `consult` | `article_same_number_list` | `POST /consult/sameNumArticle` | read | — | http_status |
| `consult` | `article_version_list` | `POST /consult/getArticleByCid` | read | — | http_status |
| `consult` | `bocc_text_pdf_metadata_get` | `POST /consult/getBoccTextPdfMetadata` | read | — | http_status |
| `consult` | `case_law_by_former_id_get` | `POST /consult/getJuriWithAncienId` | read | — | http_status |
| `consult` | `case_law_get` | `POST /consult/juri` | read | — | http_status |
| `consult` | `circular_get` | `POST /consult/circulaire` | read | — | http_status |
| `consult` | `cnil_text_by_former_id_get` | `POST /consult/getCnilWithAncienId` | read | — | http_status |
| `consult` | `cnil_text_get` | `POST /consult/cnil` | read | — | http_status |
| `consult` | `code_by_former_id_get` | `POST /consult/getCodeWithAncienId` | read | — | http_status |
| `consult` | `code_get` | `POST /consult/code` | read | — | http_status |
| `consult` | `code_table_of_contents_get` | `POST /consult/code/tableMatieres` | read | — | http_status |
| `consult` | `collective_agreement_by_article_get` | `POST /consult/kaliArticle` | read | — | http_status |
| `consult` | `collective_agreement_by_section_get` | `POST /consult/kaliSection` | read | — | http_status |
| `consult` | `collective_agreement_container_by_idcc_get` | `POST /consult/kaliContIdcc` | read | — | http_status |
| `consult` | `collective_agreement_container_get` | `POST /consult/kaliCont` | read | — | http_status |
| `consult` | `collective_agreement_text_get` | `POST /consult/kaliText` | read | — | http_status |
| `consult` | `company_agreement_get` | `POST /consult/acco` | read | — | http_status |
| `consult` | `consult_ping_get` | `GET /consult/ping` | read | — | http_status |
| `consult` | `jorf_latest_list` | `POST /consult/lastNJo` | read | — | http_status |
| `consult` | `jorf_summary_list` | `POST /consult/jorfCont` | read | — | http_status |
| `consult` | `jorf_text_by_eli_get` | `POST /consult/eliAndAliasRedirectionTexte` | read | — | http_status |
| `consult` | `jorf_text_by_nor_get` | `POST /consult/getJoWithNor` | read | — | http_status |
| `consult` | `jorf_text_by_part_get` | `POST /consult/jorfPart` | read | — | http_status |
| `consult` | `jorf_text_get` | `POST /consult/jorf` | read | — | http_status |
| `consult` | `law_decree_get` | `POST /consult/lawDecree` | read | — | http_status |
| `consult` | `legi_text_get` | `POST /consult/legiPart` | read | — | http_status |
| `consult` | `legislative_file_get` | `POST /consult/dossierLegislatif` | read | — | http_status |
| `consult` | `parliamentary_debate_get` | `POST /consult/debat` | read | — | http_status |
| `consult` | `section_version_list` | `POST /consult/getSectionByCid` | read | — | http_status |
| `lists` | `administrative_document_list` | `POST /list/docsAdmins` | read | — | http_status |
| `lists` | `bocc_list` | `POST /list/bocc` | read | — | http_status |
| `lists` | `bocc_text_list` | `POST /list/boccTexts` | read | — | http_status |
| `lists` | `code_list` | `POST /list/code` | read | — | http_status |
| `lists` | `collective_agreement_list` | `POST /list/conventions` | read | — | http_status |
| `lists` | `law_decree_list` | `POST /list/loda` | read | — | http_status |
| `lists` | `legislative_file_list` | `POST /list/dossiersLegislatifs` | read | — | http_status |
| `lists` | `legislature_list` | `POST /list/legislatures` | read | — | http_status |
| `lists` | `list_ping_get` | `GET /list/ping` | read | — | http_status |
| `lists` | `parliamentary_debate_list` | `POST /list/debatsParlementaires` | read | — | http_status |
| `lists` | `parliamentary_written_question_list` | `POST /list/questionsEcritesParlementaires` | read | — | http_status |
| `misc` | `dates_without_jo_list` | `GET /misc/datesWithoutJo` | read | — | http_status |
| `misc` | `deployment_information_get` | `GET /misc/commitId` | read | — | http_status |
| `misc` | `years_without_table_list` | `GET /misc/yearsWithoutTable` | read | — | http_status |
| `search` | `canonical_article_version_list` | `POST /search/canonicalArticleVersion` | read | — | http_status |
| `search` | `canonical_version_get` | `POST /search/canonicalVersion` | read | — | http_status |
| `search` | `document_search` | `POST /search` | read | — | http_status |
| `search` | `nearest_version_get` | `POST /search/nearestVersion` | read | — | http_status |
| `search` | `search_ping_get` | `GET /search/ping` | read | — | http_status |
| `suggest` | `company_agreement_suggestion_list` | `POST /suggest/acco` | read | — | http_status |
| `suggest` | `suggest_ping_get` | `GET /suggest/ping` | read | — | http_status |
| `suggest` | `suggestion_list` | `POST /suggest` | read | — | http_status |

## Opérations exclues

Aucune.

## Écarts depuis la génération précédente

Version `0.1.1` (spécification `1.6.2.5`) : ajouts ou modifications compatibles.
* Modifiées : `chrono_ping_get`, `consult_ping_get`, `list_ping_get`, `search_ping_get`, `suggest_ping_get`

## Points à relire

- [x] `auth` : moyens oauth2_client_credentials : adresses, portées par opération, PKCE, authentification du client, durée et rotation des jetons ; essai consult_ping_get ; « qui suis-je » absent
- [x] `cases` : administrative_document_list : entrées du cas fixées par les réglages (years)
- [x] `effects` : POST /chrono/textCid : effet read imposé par les réglages ; POST /chrono/textCidAndElementCid : effet read imposé par les réglages ; POST /consult/acco : effet read imposé par les réglages ; POST /consult/circulaire : effet read imposé par les réglages ; POST /consult/cnil : effet read imposé par les réglages ; POST /consult/code : effet read imposé par les réglages ; POST /consult/code/tableMatieres : effet read imposé par les réglages ; POST /consult/concordanceLinksArticle : effet read imposé par les réglages ; POST /consult/debat : effet read imposé par les réglages ; POST /consult/dossierLegislatif : effet read imposé par les réglages ; POST /consult/eliAndAliasRedirectionTexte : effet read imposé par les réglages ; POST /consult/getArticle : effet read imposé par les réglages ; POST /consult/getArticleByCid : effet read imposé par les réglages ; POST /consult/getArticleWithIdAndNum : effet read imposé par les réglages ; POST /consult/getArticleWithIdEliOrAlias : effet read imposé par les réglages ; POST /consult/getBoccTextPdfMetadata : effet read imposé par les réglages ; POST /consult/getCnilWithAncienId : effet read imposé par les réglages ; POST /consult/getCodeWithAncienId : effet read imposé par les réglages ; POST /consult/getJoWithNor : effet read imposé par les réglages ; POST /consult/getJuriWithAncienId : effet read imposé par les réglages ; POST /consult/getSectionByCid : effet read imposé par les réglages ; POST /consult/getTables : effet read imposé par les réglages ; POST /consult/jorf : effet read imposé par les réglages ; POST /consult/jorfCont : effet read imposé par les réglages ; POST /consult/jorfPart : effet read imposé par les réglages ; POST /consult/juri : effet read imposé par les réglages ; POST /consult/kaliArticle : effet read imposé par les réglages ; POST /consult/kaliCont : effet read imposé par les réglages ; POST /consult/kaliContIdcc : effet read imposé par les réglages ; POST /consult/kaliSection : effet read imposé par les réglages ; POST /consult/kaliText : effet read imposé par les réglages ; POST /consult/lastNJo : effet read imposé par les réglages ; POST /consult/lawDecree : effet read imposé par les réglages ; POST /consult/legiPart : effet read imposé par les réglages ; POST /consult/relatedLinksArticle : effet read imposé par les réglages ; POST /consult/sameNumArticle : effet read imposé par les réglages ; POST /list/bocc : effet read imposé par les réglages ; POST /list/boccTexts : effet read imposé par les réglages ; POST /list/code : effet read imposé par les réglages ; POST /list/conventions : effet read imposé par les réglages ; POST /list/debatsParlementaires : effet read imposé par les réglages ; POST /list/docsAdmins : effet read imposé par les réglages ; POST /list/dossiersLegislatifs : effet read imposé par les réglages ; POST /list/legislatures : effet read imposé par les réglages ; POST /list/loda : effet read imposé par les réglages ; POST /list/questionsEcritesParlementaires : effet read imposé par les réglages ; POST /search : effet read imposé par les réglages ; POST /search/canonicalArticleVersion : effet read imposé par les réglages ; POST /search/canonicalVersion : effet read imposé par les réglages ; POST /search/nearestVersion : effet read imposé par les réglages ; POST /suggest : effet read imposé par les réglages ; POST /suggest/acco : effet read imposé par les réglages
- [x] `errors` : administrative_document_list : aucune forme d'erreur reconnue (http_status) ; annual_table_list : aucune forme d'erreur reconnue (http_status) ; article_by_eli_get : aucune forme d'erreur reconnue (http_status) ; article_by_text_and_number_get : aucune forme d'erreur reconnue (http_status) ; article_concordance_link_list : aucune forme d'erreur reconnue (http_status) ; article_get : aucune forme d'erreur reconnue (http_status) ; article_related_link_list : aucune forme d'erreur reconnue (http_status) ; article_same_number_list : aucune forme d'erreur reconnue (http_status) ; article_version_list : aucune forme d'erreur reconnue (http_status) ; bocc_list : aucune forme d'erreur reconnue (http_status) ; bocc_text_list : aucune forme d'erreur reconnue (http_status) ; bocc_text_pdf_metadata_get : aucune forme d'erreur reconnue (http_status) ; canonical_article_version_list : aucune forme d'erreur reconnue (http_status) ; canonical_version_get : aucune forme d'erreur reconnue (http_status) ; case_law_by_former_id_get : aucune forme d'erreur reconnue (http_status) ; case_law_get : aucune forme d'erreur reconnue (http_status) ; chrono_ping_get : aucune forme d'erreur reconnue (http_status) ; circular_get : aucune forme d'erreur reconnue (http_status) ; cnil_text_by_former_id_get : aucune forme d'erreur reconnue (http_status) ; cnil_text_get : aucune forme d'erreur reconnue (http_status) ; code_by_former_id_get : aucune forme d'erreur reconnue (http_status) ; code_get : aucune forme d'erreur reconnue (http_status) ; code_list : aucune forme d'erreur reconnue (http_status) ; code_table_of_contents_get : aucune forme d'erreur reconnue (http_status) ; collective_agreement_by_article_get : aucune forme d'erreur reconnue (http_status) ; collective_agreement_by_section_get : aucune forme d'erreur reconnue (http_status) ; collective_agreement_container_by_idcc_get : aucune forme d'erreur reconnue (http_status) ; collective_agreement_container_get : aucune forme d'erreur reconnue (http_status) ; collective_agreement_list : aucune forme d'erreur reconnue (http_status) ; collective_agreement_text_get : aucune forme d'erreur reconnue (http_status) ; company_agreement_get : aucune forme d'erreur reconnue (http_status) ; company_agreement_suggestion_list : aucune forme d'erreur reconnue (http_status) ; consult_ping_get : aucune forme d'erreur reconnue (http_status) ; dates_without_jo_list : aucune forme d'erreur reconnue (http_status) ; deployment_information_get : aucune forme d'erreur reconnue (http_status) ; document_search : aucune forme d'erreur reconnue (http_status) ; jorf_latest_list : aucune forme d'erreur reconnue (http_status) ; jorf_summary_list : aucune forme d'erreur reconnue (http_status) ; jorf_text_by_eli_get : aucune forme d'erreur reconnue (http_status) ; jorf_text_by_nor_get : aucune forme d'erreur reconnue (http_status) ; jorf_text_by_part_get : aucune forme d'erreur reconnue (http_status) ; jorf_text_get : aucune forme d'erreur reconnue (http_status) ; law_decree_get : aucune forme d'erreur reconnue (http_status) ; law_decree_list : aucune forme d'erreur reconnue (http_status) ; legi_text_get : aucune forme d'erreur reconnue (http_status) ; legislative_file_get : aucune forme d'erreur reconnue (http_status) ; legislative_file_list : aucune forme d'erreur reconnue (http_status) ; legislature_list : aucune forme d'erreur reconnue (http_status) ; list_ping_get : aucune forme d'erreur reconnue (http_status) ; nearest_version_get : aucune forme d'erreur reconnue (http_status) ; parliamentary_debate_get : aucune forme d'erreur reconnue (http_status) ; parliamentary_debate_list : aucune forme d'erreur reconnue (http_status) ; parliamentary_written_question_list : aucune forme d'erreur reconnue (http_status) ; search_ping_get : aucune forme d'erreur reconnue (http_status) ; section_version_list : aucune forme d'erreur reconnue (http_status) ; suggest_ping_get : aucune forme d'erreur reconnue (http_status) ; suggestion_list : aucune forme d'erreur reconnue (http_status) ; text_element_version_list : aucune forme d'erreur reconnue (http_status) ; text_has_versions_get : aucune forme d'erreur reconnue (http_status) ; text_version_list : aucune forme d'erreur reconnue (http_status) ; years_without_table_list : aucune forme d'erreur reconnue (http_status)
- [x] `i18n` : clés lyxal_i18n connect.legifrance.name, connect.legifrance.description et des catégories dans seeds/connect_i18n.surql (connecteur publié)
- [x] `inputs` : document_search.recherche.champs[].criteres[] : objet de plus de 4 niveaux, taille sérialisée bornée ; document_search.recherche.filtres[].dates.end : format date-time contredit par l'exemple, écarté ; document_search.recherche.filtres[].dates.start : format date-time contredit par l'exemple, écarté ; document_search.recherche.filtres[].singleDate : format date-time contredit par l'exemple, écarté ; jorf_summary_list.date : format date-time contredit par l'exemple, écarté ; law_decree_list.publication_date.end : format date-time contredit par l'exemple, écarté ; law_decree_list.publication_date.start : format date-time contredit par l'exemple, écarté ; law_decree_list.signature_date.end : format date-time contredit par l'exemple, écarté ; law_decree_list.signature_date.start : format date-time contredit par l'exemple, écarté
- [x] `license` : licence de la spécification : Licence Ouverte 2.0 (déclarée par la description), recopiée avec le texte de la licence dans crates/lyxal_connect/specs/legifrance/LICENSE
- [x] `output` : 5 succès dont la description ne dit pas le contenu, rendus tels quels sauf une page HTML (output.format any) : chrono_ping_get, consult_ping_get, list_ping_get, search_ping_get, suggest_ping_get ; administrative_document_list : réponse entière (executionTime, totalResultNumber, years à côté de results) ; annual_table_list : réponse entière (executionTime, totalNbResult à côté de tables) ; article_version_list : réponse entière (executionTime à côté de listArticle) ; bocc_list : réponse entière (executionTime, totalResultNumber à côté de results) ; bocc_text_list : réponse entière (departments, executionTime, idccs, totalResultNumber à côté de texts) ; code_list : réponse entière (codeNames, executionTime, states, totalResultNumber à côté de results) ; collective_agreement_list : réponse entière (executionTime, legalStatus, moteCles, totalResultNumber, typeTexte à côté de results) ; dates_without_jo_list : réponse entière (executionTime à côté de lstDateDisabled) ; document_search : réponse entière (executionTime, facets, totalResultNumber, typePagination à côté de results) ; jorf_latest_list : réponse entière (executionTime, totalNbResult à côté de containers) ; jorf_summary_list : réponse entière (executionTime, totalNbResult à côté de items) ; law_decree_list : réponse entière (executionTime, legalStatus, natures, totalResultNumber à côté de results) ; legislative_file_list : réponse entière (executionTime, legislature à côté de dossiersLegislatifs) ; legislature_list : réponse entière (executionTime à côté de legislatures) ; parliamentary_debate_list : réponse entière (displaySize, executionTime, totalResultNumber, typePublicationFacet, typesPublication à côté de results) ; parliamentary_written_question_list : réponse entière (displaySize, executionTime, totalResultNumber, typesParlement à côté de results) ; section_version_list : réponse entière (executionTime à côté de listSection) ; text_element_version_list : réponse entière (datePublication, executionTime à côté de regroupements) ; text_version_list : réponse entière (datePublication, executionTime à côté de regroupements)
- [x] `rate_limit` : débit non déclaré (documentation du service) et limites des réponses (4 Mio)
