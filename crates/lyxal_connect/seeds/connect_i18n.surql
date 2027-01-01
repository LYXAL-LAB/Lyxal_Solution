-- ============================================================================
-- SEEDS : libellés des connecteurs (clés lyxal_i18n)
-- MODULE : lyxal_connect
-- TABLES : i18n_namespace, i18n_key, i18n_translation
-- ============================================================================
-- Rejouable et non destructif (CREATE protégé par record::exists). Espace de noms connect,
-- langue source fr, traduction anglaise fournie : catégories du catalogue, libellés du
-- connecteur d'essai test_echo, des connecteurs de la V1 (http, slack, stripe, google,
-- microsoft), du lot B (github, notion, dropbox, brevo, hubspot, whatsapp, qonto, pennylane,
-- shopify), du lot C1 (payfit, lucca, yousign, dropcontact, insee_sirene) et du lot C2
-- (administrations ouvertes : recherche_entreprises, api_geo, geoplateforme, api_carto,
-- jours_feries, bodacc, boamp, journal_officiel, annuaire_administration, open_urssaf,
-- data_economie, info_financiere, data_ademe, data_laposte, mon_entreprise, rnb) et du lot C3
-- (comptes gratuits : la_bonne_alternance, judilibre, legifrance, insee_melodi, insee_series,
-- insee_metadonnees, webstat, bdnb) et du lot C4 (facturation électronique : axonaut, sellsy, abby) et du
-- lot C5 (social et paie : factorial, taleez, urssaf_tiers_prestation) et du lot C6 (banque et
-- paiement : sumup, helloasso, spendesk) et du lot C6 bis (banque : swan) et du lot CM1 (evoliz, alma,
-- inpi_rne) et du lot CM2 (chorus_pro, bridge) et du lot C7 (BTP et comptabilité : procore, inqom) et du lot C7 bis
-- (commerce et logistique : sendcloud, boxtal, weezevent) et du lot C7 ter (téléphonie et
-- messagerie conversationnelle : ringover, iadvize) et du lot C7 quater (hébergeurs : scaleway, infomaniak,
-- ovhcloud) et du lot C7 quinquies (relation client et communication : agorapulse, mailjet, front) et du lot C7 sexies (prospection et
-- recherche : lemlist, algolia) et du lot C7 septies (webinaires et commerce de gros : livestorm,
-- ankorstore) et du lot C8 a (gestion du travail et prise de rendez-vous : asana, clickup, calendly,
-- todoist, trello) : nom,
-- description, déclencheurs. Les libellés d'un connecteur publié à chaud sont
-- des clés de cet espace, ajoutées par lyxal_i18n (CONNECTORS.md).

IF !record::exists(i18n_namespace:connect) THEN (
    CREATE i18n_namespace:connect CONTENT { key: "connect", module: "lyxal_connect", description: "Libellés des connecteurs", source_locale: i18n_locale:⟨fr⟩, created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.category.communication⟩) THEN (
    CREATE i18n_key:⟨connect.category.communication⟩ CONTENT { namespace: i18n_namespace:connect, name: "category.communication", full_key: "connect.category.communication", description: "Catégorie de connecteurs", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.category.communication", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.category.communication", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.category.communication⟩, locale: i18n_locale:⟨fr⟩, text: "Communication", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Communication"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.category.communication", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.category.communication", "en", "installation"] CONTENT { key: i18n_key:⟨connect.category.communication⟩, locale: i18n_locale:⟨en⟩, text: "Communication", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Communication"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.category.calendar⟩) THEN (
    CREATE i18n_key:⟨connect.category.calendar⟩ CONTENT { namespace: i18n_namespace:connect, name: "category.calendar", full_key: "connect.category.calendar", description: "Catégorie de connecteurs", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.category.calendar", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.category.calendar", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.category.calendar⟩, locale: i18n_locale:⟨fr⟩, text: "Agenda", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Agenda"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.category.calendar", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.category.calendar", "en", "installation"] CONTENT { key: i18n_key:⟨connect.category.calendar⟩, locale: i18n_locale:⟨en⟩, text: "Calendar", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Agenda"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.category.email⟩) THEN (
    CREATE i18n_key:⟨connect.category.email⟩ CONTENT { namespace: i18n_namespace:connect, name: "category.email", full_key: "connect.category.email", description: "Catégorie de connecteurs", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.category.email", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.category.email", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.category.email⟩, locale: i18n_locale:⟨fr⟩, text: "Courrier électronique", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Courrier électronique"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.category.email", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.category.email", "en", "installation"] CONTENT { key: i18n_key:⟨connect.category.email⟩, locale: i18n_locale:⟨en⟩, text: "Email", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Courrier électronique"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.category.storage⟩) THEN (
    CREATE i18n_key:⟨connect.category.storage⟩ CONTENT { namespace: i18n_namespace:connect, name: "category.storage", full_key: "connect.category.storage", description: "Catégorie de connecteurs", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.category.storage", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.category.storage", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.category.storage⟩, locale: i18n_locale:⟨fr⟩, text: "Stockage de fichiers", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Stockage de fichiers"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.category.storage", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.category.storage", "en", "installation"] CONTENT { key: i18n_key:⟨connect.category.storage⟩, locale: i18n_locale:⟨en⟩, text: "File storage", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Stockage de fichiers"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.category.payment⟩) THEN (
    CREATE i18n_key:⟨connect.category.payment⟩ CONTENT { namespace: i18n_namespace:connect, name: "category.payment", full_key: "connect.category.payment", description: "Catégorie de connecteurs", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.category.payment", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.category.payment", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.category.payment⟩, locale: i18n_locale:⟨fr⟩, text: "Paiement", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Paiement"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.category.payment", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.category.payment", "en", "installation"] CONTENT { key: i18n_key:⟨connect.category.payment⟩, locale: i18n_locale:⟨en⟩, text: "Payment", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Paiement"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.category.developer⟩) THEN (
    CREATE i18n_key:⟨connect.category.developer⟩ CONTENT { namespace: i18n_namespace:connect, name: "category.developer", full_key: "connect.category.developer", description: "Catégorie de connecteurs", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.category.developer", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.category.developer", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.category.developer⟩, locale: i18n_locale:⟨fr⟩, text: "Outils de développement", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Outils de développement"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.category.developer", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.category.developer", "en", "installation"] CONTENT { key: i18n_key:⟨connect.category.developer⟩, locale: i18n_locale:⟨en⟩, text: "Developer tools", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Outils de développement"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.category.generic⟩) THEN (
    CREATE i18n_key:⟨connect.category.generic⟩ CONTENT { namespace: i18n_namespace:connect, name: "category.generic", full_key: "connect.category.generic", description: "Catégorie de connecteurs", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.category.generic", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.category.generic", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.category.generic⟩, locale: i18n_locale:⟨fr⟩, text: "Générique", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Générique"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.category.generic", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.category.generic", "en", "installation"] CONTENT { key: i18n_key:⟨connect.category.generic⟩, locale: i18n_locale:⟨en⟩, text: "Generic", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Générique"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.category.test⟩) THEN (
    CREATE i18n_key:⟨connect.category.test⟩ CONTENT { namespace: i18n_namespace:connect, name: "category.test", full_key: "connect.category.test", description: "Catégorie de connecteurs", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.category.test", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.category.test", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.category.test⟩, locale: i18n_locale:⟨fr⟩, text: "Essai", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Essai"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.category.test", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.category.test", "en", "installation"] CONTENT { key: i18n_key:⟨connect.category.test⟩, locale: i18n_locale:⟨en⟩, text: "Test", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Essai"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.test_echo.name⟩) THEN (
    CREATE i18n_key:⟨connect.test_echo.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "test_echo.name", full_key: "connect.test_echo.name", description: "Nom du connecteur d'essai", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.test_echo.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.test_echo.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.test_echo.name⟩, locale: i18n_locale:⟨fr⟩, text: "Écho (essai)", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Écho (essai)"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.test_echo.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.test_echo.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.test_echo.name⟩, locale: i18n_locale:⟨en⟩, text: "Echo (test)", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Écho (essai)"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.test_echo.description⟩) THEN (
    CREATE i18n_key:⟨connect.test_echo.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "test_echo.description", full_key: "connect.test_echo.description", description: "Description du connecteur d'essai", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.test_echo.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.test_echo.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.test_echo.description⟩, locale: i18n_locale:⟨fr⟩, text: "Connecteur d'essai : jamais appelé chez un vrai service", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Connecteur d'essai : jamais appelé chez un vrai service"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.test_echo.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.test_echo.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.test_echo.description⟩, locale: i18n_locale:⟨en⟩, text: "Test connector: never called at a real service", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Connecteur d'essai : jamais appelé chez un vrai service"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.test_echo.event⟩) THEN (
    CREATE i18n_key:⟨connect.test_echo.event⟩ CONTENT { namespace: i18n_namespace:connect, name: "test_echo.event", full_key: "connect.test_echo.event", description: "Déclencheur du connecteur d'essai", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.test_echo.event", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.test_echo.event", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.test_echo.event⟩, locale: i18n_locale:⟨fr⟩, text: "Événement reçu", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement reçu"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.test_echo.event", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.test_echo.event", "en", "installation"] CONTENT { key: i18n_key:⟨connect.test_echo.event⟩, locale: i18n_locale:⟨en⟩, text: "Event received", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement reçu"), created_at: time::now(), updated_at: time::now() }
) END;

-- Libellés des connecteurs de la V1 (PR 3) : nom, description, opérations

IF !record::exists(i18n_key:⟨connect.http.name⟩) THEN (
    CREATE i18n_key:⟨connect.http.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "http.name", full_key: "connect.http.name", description: "Nom du connecteur http générique", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.http.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.http.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.http.name⟩, locale: i18n_locale:⟨fr⟩, text: "HTTP générique", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("HTTP générique"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.http.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.http.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.http.name⟩, locale: i18n_locale:⟨en⟩, text: "Generic HTTP", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("HTTP générique"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.http.description⟩) THEN (
    CREATE i18n_key:⟨connect.http.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "http.description", full_key: "connect.http.description", description: "Description du connecteur http générique", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.http.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.http.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.http.description⟩, locale: i18n_locale:⟨fr⟩, text: "Requêtes HTTPS vers un service choisi, avec ou sans clé d'API", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Requêtes HTTPS vers un service choisi, avec ou sans clé d'API"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.http.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.http.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.http.description⟩, locale: i18n_locale:⟨en⟩, text: "HTTPS requests to a chosen service, with or without an API key", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Requêtes HTTPS vers un service choisi, avec ou sans clé d'API"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.slack.name⟩) THEN (
    CREATE i18n_key:⟨connect.slack.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "slack.name", full_key: "connect.slack.name", description: "Nom du connecteur slack", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.slack.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.slack.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.slack.name⟩, locale: i18n_locale:⟨fr⟩, text: "Slack", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Slack"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.slack.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.slack.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.slack.name⟩, locale: i18n_locale:⟨en⟩, text: "Slack", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Slack"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.slack.description⟩) THEN (
    CREATE i18n_key:⟨connect.slack.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "slack.description", full_key: "connect.slack.description", description: "Description du connecteur slack", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.slack.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.slack.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.slack.description⟩, locale: i18n_locale:⟨fr⟩, text: "Messagerie d'équipe Slack : publier des messages, lister les canaux", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Messagerie d'équipe Slack : publier des messages, lister les canaux"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.slack.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.slack.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.slack.description⟩, locale: i18n_locale:⟨en⟩, text: "Slack team messaging: post messages, list channels", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Messagerie d'équipe Slack : publier des messages, lister les canaux"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.stripe.name⟩) THEN (
    CREATE i18n_key:⟨connect.stripe.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "stripe.name", full_key: "connect.stripe.name", description: "Nom du connecteur stripe", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.stripe.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.stripe.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.stripe.name⟩, locale: i18n_locale:⟨fr⟩, text: "Stripe", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Stripe"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.stripe.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.stripe.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.stripe.name⟩, locale: i18n_locale:⟨en⟩, text: "Stripe", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Stripe"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.stripe.description⟩) THEN (
    CREATE i18n_key:⟨connect.stripe.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "stripe.description", full_key: "connect.stripe.description", description: "Description du connecteur stripe", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.stripe.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.stripe.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.stripe.description⟩, locale: i18n_locale:⟨fr⟩, text: "Paiements en ligne Stripe : clients, paiements, factures", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Paiements en ligne Stripe : clients, paiements, factures"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.stripe.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.stripe.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.stripe.description⟩, locale: i18n_locale:⟨en⟩, text: "Stripe online payments: customers, payments, invoices", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Paiements en ligne Stripe : clients, paiements, factures"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.google.name⟩) THEN (
    CREATE i18n_key:⟨connect.google.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "google.name", full_key: "connect.google.name", description: "Nom du connecteur google", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.google.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.google.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.google.name⟩, locale: i18n_locale:⟨fr⟩, text: "Google Workspace", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Google Workspace"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.google.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.google.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.google.name⟩, locale: i18n_locale:⟨en⟩, text: "Google Workspace", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Google Workspace"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.google.description⟩) THEN (
    CREATE i18n_key:⟨connect.google.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "google.description", full_key: "connect.google.description", description: "Description du connecteur google", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.google.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.google.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.google.description⟩, locale: i18n_locale:⟨fr⟩, text: "Google : 36 services, dont Agenda, Drive, Gmail, Sheets, Docs, Contacts, Chat, Meet, YouTube, Cloud Storage, BigQuery, Ads et Maps", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Google : 36 services, dont Agenda, Drive, Gmail, Sheets, Docs, Contacts, Chat, Meet, YouTube, Cloud Storage, BigQuery, Ads et Maps"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.google.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.google.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.google.description⟩, locale: i18n_locale:⟨en⟩, text: "Google: 36 services, including Calendar, Drive, Gmail, Sheets, Docs, Contacts, Chat, Meet, YouTube, Cloud Storage, BigQuery, Ads and Maps", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Google : 36 services, dont Agenda, Drive, Gmail, Sheets, Docs, Contacts, Chat, Meet, YouTube, Cloud Storage, BigQuery, Ads et Maps"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.microsoft.name⟩) THEN (
    CREATE i18n_key:⟨connect.microsoft.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "microsoft.name", full_key: "connect.microsoft.name", description: "Nom du connecteur microsoft graph", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.microsoft.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.microsoft.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.microsoft.name⟩, locale: i18n_locale:⟨fr⟩, text: "Microsoft 365", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Microsoft 365"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.microsoft.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.microsoft.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.microsoft.name⟩, locale: i18n_locale:⟨en⟩, text: "Microsoft 365", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Microsoft 365"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.microsoft.description⟩) THEN (
    CREATE i18n_key:⟨connect.microsoft.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "microsoft.description", full_key: "connect.microsoft.description", description: "Description du connecteur microsoft graph", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.microsoft.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.microsoft.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.microsoft.description⟩, locale: i18n_locale:⟨fr⟩, text: "Microsoft 365 (Graph) : 29 services, dont Outlook, Agenda, OneDrive, SharePoint, Excel, Teams, Planner, To Do, OneNote, Entra ID et Intune", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Microsoft 365 (Graph) : 29 services, dont Outlook, Agenda, OneDrive, SharePoint, Excel, Teams, Planner, To Do, OneNote, Entra ID et Intune"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.microsoft.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.microsoft.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.microsoft.description⟩, locale: i18n_locale:⟨en⟩, text: "Microsoft 365 (Graph): 29 services, including Outlook, Calendar, OneDrive, SharePoint, Excel, Teams, Planner, To Do, OneNote, Entra ID and Intune", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Microsoft 365 (Graph) : 29 services, dont Outlook, Agenda, OneDrive, SharePoint, Excel, Teams, Planner, To Do, OneNote, Entra ID et Intune"), created_at: time::now(), updated_at: time::now() }
) END;

-- Déclencheurs de webhooks (PR 4) : connecteur webhook générique, Slack, Stripe, Google, Microsoft

IF !record::exists(i18n_key:⟨connect.webhook.name⟩) THEN (
    CREATE i18n_key:⟨connect.webhook.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "webhook.name", full_key: "connect.webhook.name", description: "Nom d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.webhook.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.webhook.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.webhook.name⟩, locale: i18n_locale:⟨fr⟩, text: "Webhook entrant", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Webhook entrant"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.webhook.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.webhook.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.webhook.name⟩, locale: i18n_locale:⟨en⟩, text: "Incoming webhook", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Webhook entrant"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.webhook.description⟩) THEN (
    CREATE i18n_key:⟨connect.webhook.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "webhook.description", full_key: "connect.webhook.description", description: "Description d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.webhook.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.webhook.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.webhook.description⟩, locale: i18n_locale:⟨fr⟩, text: "Recevoir les messages signés d'un service qui sait appeler une adresse", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Recevoir les messages signés d'un service qui sait appeler une adresse"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.webhook.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.webhook.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.webhook.description⟩, locale: i18n_locale:⟨en⟩, text: "Receive signed messages from a service that can call an address", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Recevoir les messages signés d'un service qui sait appeler une adresse"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.webhook.received⟩) THEN (
    CREATE i18n_key:⟨connect.webhook.received⟩ CONTENT { namespace: i18n_namespace:connect, name: "webhook.received", full_key: "connect.webhook.received", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.webhook.received", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.webhook.received", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.webhook.received⟩, locale: i18n_locale:⟨fr⟩, text: "Message signé (HMAC-SHA256)", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Message signé (HMAC-SHA256)"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.webhook.received", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.webhook.received", "en", "installation"] CONTENT { key: i18n_key:⟨connect.webhook.received⟩, locale: i18n_locale:⟨en⟩, text: "Signed message (HMAC-SHA256)", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Message signé (HMAC-SHA256)"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.webhook.received_token⟩) THEN (
    CREATE i18n_key:⟨connect.webhook.received_token⟩ CONTENT { namespace: i18n_namespace:connect, name: "webhook.received_token", full_key: "connect.webhook.received_token", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.webhook.received_token", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.webhook.received_token", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.webhook.received_token⟩, locale: i18n_locale:⟨fr⟩, text: "Message avec jeton partagé", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Message avec jeton partagé"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.webhook.received_token", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.webhook.received_token", "en", "installation"] CONTENT { key: i18n_key:⟨connect.webhook.received_token⟩, locale: i18n_locale:⟨en⟩, text: "Message with shared token", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Message avec jeton partagé"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.slack.events⟩) THEN (
    CREATE i18n_key:⟨connect.slack.events⟩ CONTENT { namespace: i18n_namespace:connect, name: "slack.events", full_key: "connect.slack.events", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.slack.events", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.slack.events", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.slack.events⟩, locale: i18n_locale:⟨fr⟩, text: "Événement Slack (Events API)", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement Slack (Events API)"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.slack.events", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.slack.events", "en", "installation"] CONTENT { key: i18n_key:⟨connect.slack.events⟩, locale: i18n_locale:⟨en⟩, text: "Slack event (Events API)", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement Slack (Events API)"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.stripe.events⟩) THEN (
    CREATE i18n_key:⟨connect.stripe.events⟩ CONTENT { namespace: i18n_namespace:connect, name: "stripe.events", full_key: "connect.stripe.events", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.stripe.events", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.stripe.events", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.stripe.events⟩, locale: i18n_locale:⟨fr⟩, text: "Événement Stripe", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement Stripe"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.stripe.events", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.stripe.events", "en", "installation"] CONTENT { key: i18n_key:⟨connect.stripe.events⟩, locale: i18n_locale:⟨en⟩, text: "Stripe event", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement Stripe"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.google.calendar_events⟩) THEN (
    CREATE i18n_key:⟨connect.google.calendar_events⟩ CONTENT { namespace: i18n_namespace:connect, name: "google.calendar_events", full_key: "connect.google.calendar_events", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.google.calendar_events", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.google.calendar_events", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.google.calendar_events⟩, locale: i18n_locale:⟨fr⟩, text: "Changement dans un agenda Google", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Changement dans un agenda Google"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.google.calendar_events", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.google.calendar_events", "en", "installation"] CONTENT { key: i18n_key:⟨connect.google.calendar_events⟩, locale: i18n_locale:⟨en⟩, text: "Change in a Google calendar", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Changement dans un agenda Google"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.microsoft.mail_messages⟩) THEN (
    CREATE i18n_key:⟨connect.microsoft.mail_messages⟩ CONTENT { namespace: i18n_namespace:connect, name: "microsoft.mail_messages", full_key: "connect.microsoft.mail_messages", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.microsoft.mail_messages", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.microsoft.mail_messages", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.microsoft.mail_messages⟩, locale: i18n_locale:⟨fr⟩, text: "Nouveau message Outlook", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Nouveau message Outlook"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.microsoft.mail_messages", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.microsoft.mail_messages", "en", "installation"] CONTENT { key: i18n_key:⟨connect.microsoft.mail_messages⟩, locale: i18n_locale:⟨en⟩, text: "New Outlook message", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Nouveau message Outlook"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.microsoft.calendar_events⟩) THEN (
    CREATE i18n_key:⟨connect.microsoft.calendar_events⟩ CONTENT { namespace: i18n_namespace:connect, name: "microsoft.calendar_events", full_key: "connect.microsoft.calendar_events", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.microsoft.calendar_events", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.microsoft.calendar_events", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.microsoft.calendar_events⟩, locale: i18n_locale:⟨fr⟩, text: "Changement dans l'agenda Outlook", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Changement dans l'agenda Outlook"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.microsoft.calendar_events", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.microsoft.calendar_events", "en", "installation"] CONTENT { key: i18n_key:⟨connect.microsoft.calendar_events⟩, locale: i18n_locale:⟨en⟩, text: "Change in the Outlook calendar", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Changement dans l'agenda Outlook"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.google.gmail_messages⟩) THEN (
    CREATE i18n_key:⟨connect.google.gmail_messages⟩ CONTENT { namespace: i18n_namespace:connect, name: "google.gmail_messages", full_key: "connect.google.gmail_messages", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.google.gmail_messages", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.google.gmail_messages", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.google.gmail_messages⟩, locale: i18n_locale:⟨fr⟩, text: "Nouveau courriel Gmail (interrogation)", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Nouveau courriel Gmail (interrogation)"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.google.gmail_messages", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.google.gmail_messages", "en", "installation"] CONTENT { key: i18n_key:⟨connect.google.gmail_messages⟩, locale: i18n_locale:⟨en⟩, text: "New Gmail email (polling)", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Nouveau courriel Gmail (interrogation)"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.google.calendar_changes⟩) THEN (
    CREATE i18n_key:⟨connect.google.calendar_changes⟩ CONTENT { namespace: i18n_namespace:connect, name: "google.calendar_changes", full_key: "connect.google.calendar_changes", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.google.calendar_changes", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.google.calendar_changes", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.google.calendar_changes⟩, locale: i18n_locale:⟨fr⟩, text: "Changement dans un agenda Google (interrogation)", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Changement dans un agenda Google (interrogation)"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.google.calendar_changes", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.google.calendar_changes", "en", "installation"] CONTENT { key: i18n_key:⟨connect.google.calendar_changes⟩, locale: i18n_locale:⟨en⟩, text: "Change in a Google calendar (polling)", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Changement dans un agenda Google (interrogation)"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.google.drive_changes⟩) THEN (
    CREATE i18n_key:⟨connect.google.drive_changes⟩ CONTENT { namespace: i18n_namespace:connect, name: "google.drive_changes", full_key: "connect.google.drive_changes", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.google.drive_changes", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.google.drive_changes", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.google.drive_changes⟩, locale: i18n_locale:⟨fr⟩, text: "Changement dans Google Drive (interrogation)", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Changement dans Google Drive (interrogation)"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.google.drive_changes", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.google.drive_changes", "en", "installation"] CONTENT { key: i18n_key:⟨connect.google.drive_changes⟩, locale: i18n_locale:⟨en⟩, text: "Change in Google Drive (polling)", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Changement dans Google Drive (interrogation)"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_key:⟨connect.microsoft.mail_changes⟩) THEN (
    CREATE i18n_key:⟨connect.microsoft.mail_changes⟩ CONTENT { namespace: i18n_namespace:connect, name: "microsoft.mail_changes", full_key: "connect.microsoft.mail_changes", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.microsoft.mail_changes", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.microsoft.mail_changes", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.microsoft.mail_changes⟩, locale: i18n_locale:⟨fr⟩, text: "Changement d'un courriel Outlook (interrogation)", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Changement d'un courriel Outlook (interrogation)"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.microsoft.mail_changes", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.microsoft.mail_changes", "en", "installation"] CONTENT { key: i18n_key:⟨connect.microsoft.mail_changes⟩, locale: i18n_locale:⟨en⟩, text: "Outlook email change (polling)", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Changement d'un courriel Outlook (interrogation)"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_key:⟨connect.microsoft.calendar_changes⟩) THEN (
    CREATE i18n_key:⟨connect.microsoft.calendar_changes⟩ CONTENT { namespace: i18n_namespace:connect, name: "microsoft.calendar_changes", full_key: "connect.microsoft.calendar_changes", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.microsoft.calendar_changes", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.microsoft.calendar_changes", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.microsoft.calendar_changes⟩, locale: i18n_locale:⟨fr⟩, text: "Changement dans l'agenda Outlook (interrogation)", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Changement dans l'agenda Outlook (interrogation)"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.microsoft.calendar_changes", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.microsoft.calendar_changes", "en", "installation"] CONTENT { key: i18n_key:⟨connect.microsoft.calendar_changes⟩, locale: i18n_locale:⟨en⟩, text: "Outlook calendar change (polling)", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Changement dans l'agenda Outlook (interrogation)"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_key:⟨connect.microsoft.drive_changes⟩) THEN (
    CREATE i18n_key:⟨connect.microsoft.drive_changes⟩ CONTENT { namespace: i18n_namespace:connect, name: "microsoft.drive_changes", full_key: "connect.microsoft.drive_changes", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.microsoft.drive_changes", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.microsoft.drive_changes", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.microsoft.drive_changes⟩, locale: i18n_locale:⟨fr⟩, text: "Changement dans OneDrive (interrogation)", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Changement dans OneDrive (interrogation)"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.microsoft.drive_changes", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.microsoft.drive_changes", "en", "installation"] CONTENT { key: i18n_key:⟨connect.microsoft.drive_changes⟩, locale: i18n_locale:⟨en⟩, text: "OneDrive change (polling)", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Changement dans OneDrive (interrogation)"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_key:⟨connect.stripe.events_polled⟩) THEN (
    CREATE i18n_key:⟨connect.stripe.events_polled⟩ CONTENT { namespace: i18n_namespace:connect, name: "stripe.events_polled", full_key: "connect.stripe.events_polled", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.stripe.events_polled", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.stripe.events_polled", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.stripe.events_polled⟩, locale: i18n_locale:⟨fr⟩, text: "Nouvel événement Stripe (interrogation)", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Nouvel événement Stripe (interrogation)"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.stripe.events_polled", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.stripe.events_polled", "en", "installation"] CONTENT { key: i18n_key:⟨connect.stripe.events_polled⟩, locale: i18n_locale:⟨en⟩, text: "New Stripe event (polling)", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Nouvel événement Stripe (interrogation)"), created_at: time::now(), updated_at: time::now() }
) END;

-- Connecteurs de la PR B1 (github, notion, dropbox) : nom, description, déclencheurs

IF !record::exists(i18n_key:⟨connect.category.productivity⟩) THEN (
    CREATE i18n_key:⟨connect.category.productivity⟩ CONTENT { namespace: i18n_namespace:connect, name: "category.productivity", full_key: "connect.category.productivity", description: "Catégorie de connecteurs", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.category.productivity", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.category.productivity", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.category.productivity⟩, locale: i18n_locale:⟨fr⟩, text: "Productivité", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Productivité"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.category.productivity", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.category.productivity", "en", "installation"] CONTENT { key: i18n_key:⟨connect.category.productivity⟩, locale: i18n_locale:⟨en⟩, text: "Productivity", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Productivité"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.github.name⟩) THEN (
    CREATE i18n_key:⟨connect.github.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "github.name", full_key: "connect.github.name", description: "Nom du connecteur github", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.github.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.github.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.github.name⟩, locale: i18n_locale:⟨fr⟩, text: "GitHub", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("GitHub"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.github.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.github.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.github.name⟩, locale: i18n_locale:⟨en⟩, text: "GitHub", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("GitHub"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.github.description⟩) THEN (
    CREATE i18n_key:⟨connect.github.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "github.description", full_key: "connect.github.description", description: "Description du connecteur github", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.github.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.github.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.github.description⟩, locale: i18n_locale:⟨fr⟩, text: "Développement logiciel GitHub : dépôts, tickets, demandes de fusion, actions, organisations", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Développement logiciel GitHub : dépôts, tickets, demandes de fusion, actions, organisations"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.github.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.github.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.github.description⟩, locale: i18n_locale:⟨en⟩, text: "GitHub software development: repositories, issues, pull requests, actions, organizations", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Développement logiciel GitHub : dépôts, tickets, demandes de fusion, actions, organisations"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.notion.name⟩) THEN (
    CREATE i18n_key:⟨connect.notion.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "notion.name", full_key: "connect.notion.name", description: "Nom du connecteur notion", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.notion.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.notion.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.notion.name⟩, locale: i18n_locale:⟨fr⟩, text: "Notion", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Notion"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.notion.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.notion.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.notion.name⟩, locale: i18n_locale:⟨en⟩, text: "Notion", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Notion"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.notion.description⟩) THEN (
    CREATE i18n_key:⟨connect.notion.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "notion.description", full_key: "connect.notion.description", description: "Description du connecteur notion", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.notion.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.notion.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.notion.description⟩, locale: i18n_locale:⟨fr⟩, text: "Espace de travail Notion : pages, bases et sources de données, blocs, commentaires, fichiers", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Espace de travail Notion : pages, bases et sources de données, blocs, commentaires, fichiers"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.notion.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.notion.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.notion.description⟩, locale: i18n_locale:⟨en⟩, text: "Notion workspace: pages, databases and data sources, blocks, comments, files", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Espace de travail Notion : pages, bases et sources de données, blocs, commentaires, fichiers"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.dropbox.name⟩) THEN (
    CREATE i18n_key:⟨connect.dropbox.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "dropbox.name", full_key: "connect.dropbox.name", description: "Nom du connecteur dropbox", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.dropbox.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.dropbox.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.dropbox.name⟩, locale: i18n_locale:⟨fr⟩, text: "Dropbox", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Dropbox"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.dropbox.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.dropbox.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.dropbox.name⟩, locale: i18n_locale:⟨en⟩, text: "Dropbox", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Dropbox"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.dropbox.description⟩) THEN (
    CREATE i18n_key:⟨connect.dropbox.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "dropbox.description", full_key: "connect.dropbox.description", description: "Description du connecteur dropbox", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.dropbox.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.dropbox.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.dropbox.description⟩, locale: i18n_locale:⟨fr⟩, text: "Stockage de fichiers Dropbox : fichiers et dossiers, partage, demandes de fichiers, équipes", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Stockage de fichiers Dropbox : fichiers et dossiers, partage, demandes de fichiers, équipes"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.dropbox.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.dropbox.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.dropbox.description⟩, locale: i18n_locale:⟨en⟩, text: "Dropbox file storage: files and folders, sharing, file requests, teams", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Stockage de fichiers Dropbox : fichiers et dossiers, partage, demandes de fichiers, équipes"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.github.repo_events⟩) THEN (
    CREATE i18n_key:⟨connect.github.repo_events⟩ CONTENT { namespace: i18n_namespace:connect, name: "github.repo_events", full_key: "connect.github.repo_events", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.github.repo_events", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.github.repo_events", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.github.repo_events⟩, locale: i18n_locale:⟨fr⟩, text: "Événement d'un dépôt GitHub", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement d'un dépôt GitHub"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.github.repo_events", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.github.repo_events", "en", "installation"] CONTENT { key: i18n_key:⟨connect.github.repo_events⟩, locale: i18n_locale:⟨en⟩, text: "GitHub repository event", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement d'un dépôt GitHub"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.github.org_events⟩) THEN (
    CREATE i18n_key:⟨connect.github.org_events⟩ CONTENT { namespace: i18n_namespace:connect, name: "github.org_events", full_key: "connect.github.org_events", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.github.org_events", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.github.org_events", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.github.org_events⟩, locale: i18n_locale:⟨fr⟩, text: "Événement d'une organisation GitHub", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement d'une organisation GitHub"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.github.org_events", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.github.org_events", "en", "installation"] CONTENT { key: i18n_key:⟨connect.github.org_events⟩, locale: i18n_locale:⟨en⟩, text: "GitHub organization event", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement d'une organisation GitHub"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.github.notifications⟩) THEN (
    CREATE i18n_key:⟨connect.github.notifications⟩ CONTENT { namespace: i18n_namespace:connect, name: "github.notifications", full_key: "connect.github.notifications", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.github.notifications", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.github.notifications", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.github.notifications⟩, locale: i18n_locale:⟨fr⟩, text: "Nouvelle notification GitHub", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Nouvelle notification GitHub"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.github.notifications", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.github.notifications", "en", "installation"] CONTENT { key: i18n_key:⟨connect.github.notifications⟩, locale: i18n_locale:⟨en⟩, text: "New GitHub notification", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Nouvelle notification GitHub"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.github.repo_events_polled⟩) THEN (
    CREATE i18n_key:⟨connect.github.repo_events_polled⟩ CONTENT { namespace: i18n_namespace:connect, name: "github.repo_events_polled", full_key: "connect.github.repo_events_polled", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.github.repo_events_polled", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.github.repo_events_polled", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.github.repo_events_polled⟩, locale: i18n_locale:⟨fr⟩, text: "Activité d'un dépôt GitHub (interrogation)", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Activité d'un dépôt GitHub (interrogation)"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.github.repo_events_polled", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.github.repo_events_polled", "en", "installation"] CONTENT { key: i18n_key:⟨connect.github.repo_events_polled⟩, locale: i18n_locale:⟨en⟩, text: "GitHub repository activity (polling)", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Activité d'un dépôt GitHub (interrogation)"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.notion.events⟩) THEN (
    CREATE i18n_key:⟨connect.notion.events⟩ CONTENT { namespace: i18n_namespace:connect, name: "notion.events", full_key: "connect.notion.events", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.notion.events", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.notion.events", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.notion.events⟩, locale: i18n_locale:⟨fr⟩, text: "Événement Notion", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement Notion"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.notion.events", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.notion.events", "en", "installation"] CONTENT { key: i18n_key:⟨connect.notion.events⟩, locale: i18n_locale:⟨en⟩, text: "Notion event", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement Notion"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.notion.pages⟩) THEN (
    CREATE i18n_key:⟨connect.notion.pages⟩ CONTENT { namespace: i18n_namespace:connect, name: "notion.pages", full_key: "connect.notion.pages", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.notion.pages", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.notion.pages", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.notion.pages⟩, locale: i18n_locale:⟨fr⟩, text: "Page Notion créée ou modifiée", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Page Notion créée ou modifiée"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.notion.pages", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.notion.pages", "en", "installation"] CONTENT { key: i18n_key:⟨connect.notion.pages⟩, locale: i18n_locale:⟨en⟩, text: "Notion page created or updated", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Page Notion créée ou modifiée"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.notion.entries⟩) THEN (
    CREATE i18n_key:⟨connect.notion.entries⟩ CONTENT { namespace: i18n_namespace:connect, name: "notion.entries", full_key: "connect.notion.entries", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.notion.entries", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.notion.entries", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.notion.entries⟩, locale: i18n_locale:⟨fr⟩, text: "Entrée d'une source de données Notion créée ou modifiée", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Entrée d'une source de données Notion créée ou modifiée"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.notion.entries", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.notion.entries", "en", "installation"] CONTENT { key: i18n_key:⟨connect.notion.entries⟩, locale: i18n_locale:⟨en⟩, text: "Notion data source entry created or updated", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Entrée d'une source de données Notion créée ou modifiée"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.dropbox.changes⟩) THEN (
    CREATE i18n_key:⟨connect.dropbox.changes⟩ CONTENT { namespace: i18n_namespace:connect, name: "dropbox.changes", full_key: "connect.dropbox.changes", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.dropbox.changes", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.dropbox.changes", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.dropbox.changes⟩, locale: i18n_locale:⟨fr⟩, text: "Changement dans un compte Dropbox", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Changement dans un compte Dropbox"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.dropbox.changes", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.dropbox.changes", "en", "installation"] CONTENT { key: i18n_key:⟨connect.dropbox.changes⟩, locale: i18n_locale:⟨en⟩, text: "Change in a Dropbox account", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Changement dans un compte Dropbox"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.dropbox.files⟩) THEN (
    CREATE i18n_key:⟨connect.dropbox.files⟩ CONTENT { namespace: i18n_namespace:connect, name: "dropbox.files", full_key: "connect.dropbox.files", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.dropbox.files", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.dropbox.files", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.dropbox.files⟩, locale: i18n_locale:⟨fr⟩, text: "Fichier ou dossier Dropbox créé, modifié ou supprimé", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Fichier ou dossier Dropbox créé, modifié ou supprimé"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.dropbox.files", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.dropbox.files", "en", "installation"] CONTENT { key: i18n_key:⟨connect.dropbox.files⟩, locale: i18n_locale:⟨en⟩, text: "Dropbox file or folder created, updated or deleted", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Fichier ou dossier Dropbox créé, modifié ou supprimé"), created_at: time::now(), updated_at: time::now() }
) END;

-- Connecteurs de la PR B2 (brevo, hubspot, whatsapp) : catégories, nom, description, déclencheurs

IF !record::exists(i18n_key:⟨connect.category.marketing⟩) THEN (
    CREATE i18n_key:⟨connect.category.marketing⟩ CONTENT { namespace: i18n_namespace:connect, name: "category.marketing", full_key: "connect.category.marketing", description: "Catégorie de connecteurs", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.category.marketing", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.category.marketing", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.category.marketing⟩, locale: i18n_locale:⟨fr⟩, text: "Marketing", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Marketing"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.category.marketing", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.category.marketing", "en", "installation"] CONTENT { key: i18n_key:⟨connect.category.marketing⟩, locale: i18n_locale:⟨en⟩, text: "Marketing", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Marketing"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.category.crm⟩) THEN (
    CREATE i18n_key:⟨connect.category.crm⟩ CONTENT { namespace: i18n_namespace:connect, name: "category.crm", full_key: "connect.category.crm", description: "Catégorie de connecteurs", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.category.crm", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.category.crm", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.category.crm⟩, locale: i18n_locale:⟨fr⟩, text: "Relation client (CRM)", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Relation client (CRM)"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.category.crm", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.category.crm", "en", "installation"] CONTENT { key: i18n_key:⟨connect.category.crm⟩, locale: i18n_locale:⟨en⟩, text: "Customer relationship management (CRM)", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Relation client (CRM)"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.brevo.name⟩) THEN (
    CREATE i18n_key:⟨connect.brevo.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "brevo.name", full_key: "connect.brevo.name", description: "Nom du connecteur brevo", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.brevo.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.brevo.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.brevo.name⟩, locale: i18n_locale:⟨fr⟩, text: "Brevo", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Brevo"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.brevo.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.brevo.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.brevo.name⟩, locale: i18n_locale:⟨en⟩, text: "Brevo", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Brevo"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.brevo.description⟩) THEN (
    CREATE i18n_key:⟨connect.brevo.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "brevo.description", full_key: "connect.brevo.description", description: "Description du connecteur brevo", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.brevo.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.brevo.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.brevo.description⟩, locale: i18n_locale:⟨fr⟩, text: "Brevo : courriels et SMS transactionnels, campagnes marketing, contacts et listes, CRM, commerce", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Brevo : courriels et SMS transactionnels, campagnes marketing, contacts et listes, CRM, commerce"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.brevo.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.brevo.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.brevo.description⟩, locale: i18n_locale:⟨en⟩, text: "Brevo: transactional emails and SMS, marketing campaigns, contacts and lists, CRM, e-commerce", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Brevo : courriels et SMS transactionnels, campagnes marketing, contacts et listes, CRM, commerce"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.brevo.transactional_events⟩) THEN (
    CREATE i18n_key:⟨connect.brevo.transactional_events⟩ CONTENT { namespace: i18n_namespace:connect, name: "brevo.transactional_events", full_key: "connect.brevo.transactional_events", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.brevo.transactional_events", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.brevo.transactional_events", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.brevo.transactional_events⟩, locale: i18n_locale:⟨fr⟩, text: "Événement d'un courriel transactionnel Brevo (webhook)", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement d'un courriel transactionnel Brevo (webhook)"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.brevo.transactional_events", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.brevo.transactional_events", "en", "installation"] CONTENT { key: i18n_key:⟨connect.brevo.transactional_events⟩, locale: i18n_locale:⟨en⟩, text: "Brevo transactional email event (webhook)", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement d'un courriel transactionnel Brevo (webhook)"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.brevo.marketing_events⟩) THEN (
    CREATE i18n_key:⟨connect.brevo.marketing_events⟩ CONTENT { namespace: i18n_namespace:connect, name: "brevo.marketing_events", full_key: "connect.brevo.marketing_events", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.brevo.marketing_events", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.brevo.marketing_events", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.brevo.marketing_events⟩, locale: i18n_locale:⟨fr⟩, text: "Événement d'une campagne marketing Brevo (webhook)", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement d'une campagne marketing Brevo (webhook)"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.brevo.marketing_events", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.brevo.marketing_events", "en", "installation"] CONTENT { key: i18n_key:⟨connect.brevo.marketing_events⟩, locale: i18n_locale:⟨en⟩, text: "Brevo marketing campaign event (webhook)", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement d'une campagne marketing Brevo (webhook)"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.brevo.email_events⟩) THEN (
    CREATE i18n_key:⟨connect.brevo.email_events⟩ CONTENT { namespace: i18n_namespace:connect, name: "brevo.email_events", full_key: "connect.brevo.email_events", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.brevo.email_events", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.brevo.email_events", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.brevo.email_events⟩, locale: i18n_locale:⟨fr⟩, text: "Événement d'un courriel transactionnel Brevo (interrogation)", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement d'un courriel transactionnel Brevo (interrogation)"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.brevo.email_events", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.brevo.email_events", "en", "installation"] CONTENT { key: i18n_key:⟨connect.brevo.email_events⟩, locale: i18n_locale:⟨en⟩, text: "Brevo transactional email event (polling)", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement d'un courriel transactionnel Brevo (interrogation)"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.hubspot.name⟩) THEN (
    CREATE i18n_key:⟨connect.hubspot.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "hubspot.name", full_key: "connect.hubspot.name", description: "Nom du connecteur hubspot", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.hubspot.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.hubspot.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.hubspot.name⟩, locale: i18n_locale:⟨fr⟩, text: "HubSpot", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("HubSpot"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.hubspot.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.hubspot.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.hubspot.name⟩, locale: i18n_locale:⟨en⟩, text: "HubSpot", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("HubSpot"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.hubspot.description⟩) THEN (
    CREATE i18n_key:⟨connect.hubspot.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "hubspot.description", full_key: "connect.hubspot.description", description: "Description du connecteur hubspot", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.hubspot.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.hubspot.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.hubspot.description⟩, locale: i18n_locale:⟨fr⟩, text: "HubSpot : objets du CRM, associations, listes, pipelines, marketing, CMS, commerce, conversations", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("HubSpot : objets du CRM, associations, listes, pipelines, marketing, CMS, commerce, conversations"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.hubspot.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.hubspot.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.hubspot.description⟩, locale: i18n_locale:⟨en⟩, text: "HubSpot: CRM objects, associations, lists, pipelines, marketing, CMS, commerce, conversations", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("HubSpot : objets du CRM, associations, listes, pipelines, marketing, CMS, commerce, conversations"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.hubspot.crm_objects⟩) THEN (
    CREATE i18n_key:⟨connect.hubspot.crm_objects⟩ CONTENT { namespace: i18n_namespace:connect, name: "hubspot.crm_objects", full_key: "connect.hubspot.crm_objects", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.hubspot.crm_objects", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.hubspot.crm_objects", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.hubspot.crm_objects⟩, locale: i18n_locale:⟨fr⟩, text: "Objet du CRM HubSpot créé ou modifié (interrogation)", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Objet du CRM HubSpot créé ou modifié (interrogation)"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.hubspot.crm_objects", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.hubspot.crm_objects", "en", "installation"] CONTENT { key: i18n_key:⟨connect.hubspot.crm_objects⟩, locale: i18n_locale:⟨en⟩, text: "HubSpot CRM object created or updated (polling)", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Objet du CRM HubSpot créé ou modifié (interrogation)"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.whatsapp.name⟩) THEN (
    CREATE i18n_key:⟨connect.whatsapp.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "whatsapp.name", full_key: "connect.whatsapp.name", description: "Nom du connecteur whatsapp", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.whatsapp.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.whatsapp.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.whatsapp.name⟩, locale: i18n_locale:⟨fr⟩, text: "WhatsApp Business", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("WhatsApp Business"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.whatsapp.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.whatsapp.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.whatsapp.name⟩, locale: i18n_locale:⟨en⟩, text: "WhatsApp Business", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("WhatsApp Business"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.whatsapp.description⟩) THEN (
    CREATE i18n_key:⟨connect.whatsapp.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "whatsapp.description", full_key: "connect.whatsapp.description", description: "Description du connecteur whatsapp", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.whatsapp.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.whatsapp.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.whatsapp.description⟩, locale: i18n_locale:⟨fr⟩, text: "WhatsApp Business (API Cloud de Meta) : messages, modèles, médias, numéros, flux", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("WhatsApp Business (API Cloud de Meta) : messages, modèles, médias, numéros, flux"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.whatsapp.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.whatsapp.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.whatsapp.description⟩, locale: i18n_locale:⟨en⟩, text: "WhatsApp Business (Meta Cloud API): messages, templates, media, phone numbers, flows", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("WhatsApp Business (API Cloud de Meta) : messages, modèles, médias, numéros, flux"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.whatsapp.events⟩) THEN (
    CREATE i18n_key:⟨connect.whatsapp.events⟩ CONTENT { namespace: i18n_namespace:connect, name: "whatsapp.events", full_key: "connect.whatsapp.events", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.whatsapp.events", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.whatsapp.events", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.whatsapp.events⟩, locale: i18n_locale:⟨fr⟩, text: "Événement WhatsApp Business : message reçu, statut d'un message, modèle (webhook)", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement WhatsApp Business : message reçu, statut d'un message, modèle (webhook)"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.whatsapp.events", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.whatsapp.events", "en", "installation"] CONTENT { key: i18n_key:⟨connect.whatsapp.events⟩, locale: i18n_locale:⟨en⟩, text: "WhatsApp Business event: message received, message status, template (webhook)", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement WhatsApp Business : message reçu, statut d'un message, modèle (webhook)"), created_at: time::now(), updated_at: time::now() }
) END;

-- Connecteurs de la PR B3 (qonto, pennylane, shopify) : catégories, nom, description, déclencheurs

IF !record::exists(i18n_key:⟨connect.category.banking⟩) THEN (
    CREATE i18n_key:⟨connect.category.banking⟩ CONTENT { namespace: i18n_namespace:connect, name: "category.banking", full_key: "connect.category.banking", description: "Catégorie de connecteurs", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.category.banking", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.category.banking", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.category.banking⟩, locale: i18n_locale:⟨fr⟩, text: "Banque", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Banque"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.category.banking", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.category.banking", "en", "installation"] CONTENT { key: i18n_key:⟨connect.category.banking⟩, locale: i18n_locale:⟨en⟩, text: "Banking", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Banque"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.category.accounting⟩) THEN (
    CREATE i18n_key:⟨connect.category.accounting⟩ CONTENT { namespace: i18n_namespace:connect, name: "category.accounting", full_key: "connect.category.accounting", description: "Catégorie de connecteurs", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.category.accounting", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.category.accounting", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.category.accounting⟩, locale: i18n_locale:⟨fr⟩, text: "Comptabilité", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Comptabilité"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.category.accounting", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.category.accounting", "en", "installation"] CONTENT { key: i18n_key:⟨connect.category.accounting⟩, locale: i18n_locale:⟨en⟩, text: "Accounting", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Comptabilité"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.category.ecommerce⟩) THEN (
    CREATE i18n_key:⟨connect.category.ecommerce⟩ CONTENT { namespace: i18n_namespace:connect, name: "category.ecommerce", full_key: "connect.category.ecommerce", description: "Catégorie de connecteurs", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.category.ecommerce", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.category.ecommerce", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.category.ecommerce⟩, locale: i18n_locale:⟨fr⟩, text: "Commerce en ligne", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Commerce en ligne"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.category.ecommerce", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.category.ecommerce", "en", "installation"] CONTENT { key: i18n_key:⟨connect.category.ecommerce⟩, locale: i18n_locale:⟨en⟩, text: "E-commerce", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Commerce en ligne"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.qonto.name⟩) THEN (
    CREATE i18n_key:⟨connect.qonto.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "qonto.name", full_key: "connect.qonto.name", description: "Nom du connecteur qonto", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.qonto.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.qonto.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.qonto.name⟩, locale: i18n_locale:⟨fr⟩, text: "Qonto", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Qonto"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.qonto.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.qonto.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.qonto.name⟩, locale: i18n_locale:⟨en⟩, text: "Qonto", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Qonto"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.qonto.description⟩) THEN (
    CREATE i18n_key:⟨connect.qonto.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "qonto.description", full_key: "connect.qonto.description", description: "Description du connecteur qonto", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.qonto.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.qonto.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.qonto.description⟩, locale: i18n_locale:⟨fr⟩, text: "Qonto : organisation et comptes, transactions et relevés, virements, cartes, dépenses, encaissements, facturation", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Qonto : organisation et comptes, transactions et relevés, virements, cartes, dépenses, encaissements, facturation"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.qonto.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.qonto.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.qonto.description⟩, locale: i18n_locale:⟨en⟩, text: "Qonto: organization and accounts, transactions and statements, transfers, cards, expenses, collections, invoicing", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Qonto : organisation et comptes, transactions et relevés, virements, cartes, dépenses, encaissements, facturation"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.qonto.events⟩) THEN (
    CREATE i18n_key:⟨connect.qonto.events⟩ CONTENT { namespace: i18n_namespace:connect, name: "qonto.events", full_key: "connect.qonto.events", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.qonto.events", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.qonto.events", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.qonto.events⟩, locale: i18n_locale:⟨fr⟩, text: "Événement Qonto : transaction, compte, carte, virement, facture (webhook)", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement Qonto : transaction, compte, carte, virement, facture (webhook)"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.qonto.events", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.qonto.events", "en", "installation"] CONTENT { key: i18n_key:⟨connect.qonto.events⟩, locale: i18n_locale:⟨en⟩, text: "Qonto event: transaction, account, card, transfer, invoice (webhook)", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement Qonto : transaction, compte, carte, virement, facture (webhook)"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.qonto.transactions⟩) THEN (
    CREATE i18n_key:⟨connect.qonto.transactions⟩ CONTENT { namespace: i18n_namespace:connect, name: "qonto.transactions", full_key: "connect.qonto.transactions", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.qonto.transactions", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.qonto.transactions", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.qonto.transactions⟩, locale: i18n_locale:⟨fr⟩, text: "Transaction Qonto créée ou modifiée (interrogation)", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Transaction Qonto créée ou modifiée (interrogation)"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.qonto.transactions", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.qonto.transactions", "en", "installation"] CONTENT { key: i18n_key:⟨connect.qonto.transactions⟩, locale: i18n_locale:⟨en⟩, text: "Qonto transaction created or updated (polling)", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Transaction Qonto créée ou modifiée (interrogation)"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.pennylane.name⟩) THEN (
    CREATE i18n_key:⟨connect.pennylane.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "pennylane.name", full_key: "connect.pennylane.name", description: "Nom du connecteur pennylane", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.pennylane.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.pennylane.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.pennylane.name⟩, locale: i18n_locale:⟨fr⟩, text: "Pennylane", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Pennylane"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.pennylane.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.pennylane.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.pennylane.name⟩, locale: i18n_locale:⟨en⟩, text: "Pennylane", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Pennylane"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.pennylane.description⟩) THEN (
    CREATE i18n_key:⟨connect.pennylane.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "pennylane.description", full_key: "connect.pennylane.description", description: "Description du connecteur pennylane", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.pennylane.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.pennylane.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.pennylane.description⟩, locale: i18n_locale:⟨fr⟩, text: "Pennylane : comptabilité, factures clientes et fournisseurs, clients et fournisseurs, banque, exports, facture électronique", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Pennylane : comptabilité, factures clientes et fournisseurs, clients et fournisseurs, banque, exports, facture électronique"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.pennylane.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.pennylane.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.pennylane.description⟩, locale: i18n_locale:⟨en⟩, text: "Pennylane: accounting, customer and supplier invoices, customers and suppliers, banking, exports, e-invoicing", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Pennylane : comptabilité, factures clientes et fournisseurs, clients et fournisseurs, banque, exports, facture électronique"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.pennylane.events⟩) THEN (
    CREATE i18n_key:⟨connect.pennylane.events⟩ CONTENT { namespace: i18n_namespace:connect, name: "pennylane.events", full_key: "connect.pennylane.events", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.pennylane.events", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.pennylane.events", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.pennylane.events⟩, locale: i18n_locale:⟨fr⟩, text: "Événement Pennylane : facture électronique, document reçu (webhook)", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement Pennylane : facture électronique, document reçu (webhook)"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.pennylane.events", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.pennylane.events", "en", "installation"] CONTENT { key: i18n_key:⟨connect.pennylane.events⟩, locale: i18n_locale:⟨en⟩, text: "Pennylane event: e-invoice, document received (webhook)", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement Pennylane : facture électronique, document reçu (webhook)"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.pennylane.changes⟩) THEN (
    CREATE i18n_key:⟨connect.pennylane.changes⟩ CONTENT { namespace: i18n_namespace:connect, name: "pennylane.changes", full_key: "connect.pennylane.changes", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.pennylane.changes", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.pennylane.changes", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.pennylane.changes⟩, locale: i18n_locale:⟨fr⟩, text: "Changement d'une ressource Pennylane : création, modification, suppression (interrogation)", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Changement d'une ressource Pennylane : création, modification, suppression (interrogation)"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.pennylane.changes", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.pennylane.changes", "en", "installation"] CONTENT { key: i18n_key:⟨connect.pennylane.changes⟩, locale: i18n_locale:⟨en⟩, text: "Pennylane resource change: insert, update, delete (polling)", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Changement d'une ressource Pennylane : création, modification, suppression (interrogation)"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.shopify.name⟩) THEN (
    CREATE i18n_key:⟨connect.shopify.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "shopify.name", full_key: "connect.shopify.name", description: "Nom du connecteur shopify", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.shopify.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.shopify.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.shopify.name⟩, locale: i18n_locale:⟨fr⟩, text: "Shopify", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Shopify"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.shopify.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.shopify.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.shopify.name⟩, locale: i18n_locale:⟨en⟩, text: "Shopify", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Shopify"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.shopify.description⟩) THEN (
    CREATE i18n_key:⟨connect.shopify.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "shopify.description", full_key: "connect.shopify.description", description: "Description du connecteur shopify", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.shopify.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.shopify.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.shopify.description⟩, locale: i18n_locale:⟨fr⟩, text: "Shopify (API GraphQL d'administration) : produits, collections, stocks, commandes, clients, réductions, traitement, marchés, boutique en ligne", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Shopify (API GraphQL d'administration) : produits, collections, stocks, commandes, clients, réductions, traitement, marchés, boutique en ligne"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.shopify.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.shopify.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.shopify.description⟩, locale: i18n_locale:⟨en⟩, text: "Shopify (Admin GraphQL API): products, collections, inventory, orders, customers, discounts, fulfillment, markets, online store", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Shopify (API GraphQL d'administration) : produits, collections, stocks, commandes, clients, réductions, traitement, marchés, boutique en ligne"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.shopify.events⟩) THEN (
    CREATE i18n_key:⟨connect.shopify.events⟩ CONTENT { namespace: i18n_namespace:connect, name: "shopify.events", full_key: "connect.shopify.events", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.shopify.events", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.shopify.events", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.shopify.events⟩, locale: i18n_locale:⟨fr⟩, text: "Événement d'une boutique Shopify, par sujet (webhook)", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement d'une boutique Shopify, par sujet (webhook)"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.shopify.events", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.shopify.events", "en", "installation"] CONTENT { key: i18n_key:⟨connect.shopify.events⟩, locale: i18n_locale:⟨en⟩, text: "Shopify shop event, by topic (webhook)", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement d'une boutique Shopify, par sujet (webhook)"), created_at: time::now(), updated_at: time::now() }
) END;

-- Connecteurs du lot C1 (payfit, lucca, yousign, dropcontact, insee_sirene) : catégories, nom, description
IF !record::exists(i18n_key:⟨connect.category.hr⟩) THEN (
    CREATE i18n_key:⟨connect.category.hr⟩ CONTENT { namespace: i18n_namespace:connect, name: "category.hr", full_key: "connect.category.hr", description: "Catégorie de connecteurs", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.category.hr", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.category.hr", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.category.hr⟩, locale: i18n_locale:⟨fr⟩, text: "Ressources humaines et paie", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Ressources humaines et paie"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.category.hr", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.category.hr", "en", "installation"] CONTENT { key: i18n_key:⟨connect.category.hr⟩, locale: i18n_locale:⟨en⟩, text: "Human resources and payroll", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Ressources humaines et paie"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_key:⟨connect.category.public_data⟩) THEN (
    CREATE i18n_key:⟨connect.category.public_data⟩ CONTENT { namespace: i18n_namespace:connect, name: "category.public_data", full_key: "connect.category.public_data", description: "Catégorie de connecteurs", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.category.public_data", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.category.public_data", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.category.public_data⟩, locale: i18n_locale:⟨fr⟩, text: "Données publiques", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Données publiques"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.category.public_data", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.category.public_data", "en", "installation"] CONTENT { key: i18n_key:⟨connect.category.public_data⟩, locale: i18n_locale:⟨en⟩, text: "Public data", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Données publiques"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.payfit.name⟩) THEN (
    CREATE i18n_key:⟨connect.payfit.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "payfit.name", full_key: "connect.payfit.name", description: "Nom du connecteur payfit", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.payfit.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.payfit.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.payfit.name⟩, locale: i18n_locale:⟨fr⟩, text: "PayFit", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("PayFit"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.payfit.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.payfit.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.payfit.name⟩, locale: i18n_locale:⟨en⟩, text: "PayFit", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("PayFit"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.payfit.description⟩) THEN (
    CREATE i18n_key:⟨connect.payfit.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "payfit.description", full_key: "connect.payfit.description", description: "Description du connecteur payfit", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.payfit.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.payfit.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.payfit.description⟩, locale: i18n_locale:⟨fr⟩, text: "PayFit (API Partner) : entreprise, collaborateurs, contrats, absences, bulletins de paie, comptabilité, mutuelle et prévoyance", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("PayFit (API Partner) : entreprise, collaborateurs, contrats, absences, bulletins de paie, comptabilité, mutuelle et prévoyance"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.payfit.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.payfit.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.payfit.description⟩, locale: i18n_locale:⟨en⟩, text: "PayFit (Partner API): company, collaborators, contracts, absences, payslips, accounting, health insurance and provident fund", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("PayFit (API Partner) : entreprise, collaborateurs, contrats, absences, bulletins de paie, comptabilité, mutuelle et prévoyance"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.payfit.events⟩) THEN (
    CREATE i18n_key:⟨connect.payfit.events⟩ CONTENT { namespace: i18n_namespace:connect, name: "payfit.events", full_key: "connect.payfit.events", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.payfit.events", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.payfit.events", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.payfit.events⟩, locale: i18n_locale:⟨fr⟩, text: "Événement PayFit", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement PayFit"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.payfit.events", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.payfit.events", "en", "installation"] CONTENT { key: i18n_key:⟨connect.payfit.events⟩, locale: i18n_locale:⟨en⟩, text: "PayFit event", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement PayFit"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.lucca.name⟩) THEN (
    CREATE i18n_key:⟨connect.lucca.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "lucca.name", full_key: "connect.lucca.name", description: "Nom du connecteur lucca", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.lucca.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.lucca.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.lucca.name⟩, locale: i18n_locale:⟨fr⟩, text: "Lucca", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Lucca"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.lucca.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.lucca.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.lucca.name⟩, locale: i18n_locale:⟨en⟩, text: "Lucca", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Lucca"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.lucca.description⟩) THEN (
    CREATE i18n_key:⟨connect.lucca.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "lucca.description", full_key: "connect.lucca.description", description: "Description du connecteur lucca", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.lucca.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.lucca.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.lucca.description⟩, locale: i18n_locale:⟨fr⟩, text: "Lucca (Lucca API) : entités juridiques, établissements, services, collaborateurs, contrats, postes, référentiels, taxonomies, webhooks", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Lucca (Lucca API) : entités juridiques, établissements, services, collaborateurs, contrats, postes, référentiels, taxonomies, webhooks"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.lucca.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.lucca.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.lucca.description⟩, locale: i18n_locale:⟨en⟩, text: "Lucca (Lucca API): legal entities, establishments, departments, employees, employments, job positions, referentials, taxonomies, webhooks", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Lucca (Lucca API) : entités juridiques, établissements, services, collaborateurs, contrats, postes, référentiels, taxonomies, webhooks"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.dropcontact.name⟩) THEN (
    CREATE i18n_key:⟨connect.dropcontact.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "dropcontact.name", full_key: "connect.dropcontact.name", description: "Nom du connecteur dropcontact", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.dropcontact.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.dropcontact.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.dropcontact.name⟩, locale: i18n_locale:⟨fr⟩, text: "Dropcontact", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Dropcontact"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.dropcontact.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.dropcontact.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.dropcontact.name⟩, locale: i18n_locale:⟨en⟩, text: "Dropcontact", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Dropcontact"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.dropcontact.description⟩) THEN (
    CREATE i18n_key:⟨connect.dropcontact.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "dropcontact.description", full_key: "connect.dropcontact.description", description: "Description du connecteur dropcontact", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.dropcontact.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.dropcontact.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.dropcontact.description⟩, locale: i18n_locale:⟨fr⟩, text: "Dropcontact : enrichissement et nettoyage de contacts professionnels (adresse électronique, entreprise, SIREN), crédits", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Dropcontact : enrichissement et nettoyage de contacts professionnels (adresse électronique, entreprise, SIREN), crédits"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.dropcontact.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.dropcontact.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.dropcontact.description⟩, locale: i18n_locale:⟨en⟩, text: "Dropcontact: B2B contact enrichment and cleaning (email address, company, SIREN), credits", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Dropcontact : enrichissement et nettoyage de contacts professionnels (adresse électronique, entreprise, SIREN), crédits"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.insee_sirene.name⟩) THEN (
    CREATE i18n_key:⟨connect.insee_sirene.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "insee_sirene.name", full_key: "connect.insee_sirene.name", description: "Nom du connecteur insee_sirene", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.insee_sirene.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.insee_sirene.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.insee_sirene.name⟩, locale: i18n_locale:⟨fr⟩, text: "INSEE Sirene", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("INSEE Sirene"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.insee_sirene.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.insee_sirene.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.insee_sirene.name⟩, locale: i18n_locale:⟨en⟩, text: "INSEE Sirene", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("INSEE Sirene"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.insee_sirene.description⟩) THEN (
    CREATE i18n_key:⟨connect.insee_sirene.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "insee_sirene.description", full_key: "connect.insee_sirene.description", description: "Description du connecteur insee_sirene", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.insee_sirene.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.insee_sirene.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.insee_sirene.description⟩, locale: i18n_locale:⟨fr⟩, text: "INSEE Sirene (API Sirene 3.11) : unités légales, établissements et liens de succession du répertoire Sirene", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("INSEE Sirene (API Sirene 3.11) : unités légales, établissements et liens de succession du répertoire Sirene"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.insee_sirene.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.insee_sirene.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.insee_sirene.description⟩, locale: i18n_locale:⟨en⟩, text: "INSEE Sirene (Sirene API 3.11): legal units, establishments and succession links of the Sirene register", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("INSEE Sirene (API Sirene 3.11) : unités légales, établissements et liens de succession du répertoire Sirene"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.category.signature⟩) THEN (
    CREATE i18n_key:⟨connect.category.signature⟩ CONTENT { namespace: i18n_namespace:connect, name: "category.signature", full_key: "connect.category.signature", description: "Catégorie de connecteurs", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.category.signature", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.category.signature", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.category.signature⟩, locale: i18n_locale:⟨fr⟩, text: "Signature électronique", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Signature électronique"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.category.signature", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.category.signature", "en", "installation"] CONTENT { key: i18n_key:⟨connect.category.signature⟩, locale: i18n_locale:⟨en⟩, text: "Electronic signature", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Signature électronique"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.yousign.name⟩) THEN (
    CREATE i18n_key:⟨connect.yousign.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "yousign.name", full_key: "connect.yousign.name", description: "Nom du connecteur yousign", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.yousign.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.yousign.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.yousign.name⟩, locale: i18n_locale:⟨fr⟩, text: "Yousign", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Yousign"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.yousign.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.yousign.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.yousign.name⟩, locale: i18n_locale:⟨en⟩, text: "Yousign", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Yousign"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.yousign.description⟩) THEN (
    CREATE i18n_key:⟨connect.yousign.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "yousign.description", full_key: "connect.yousign.description", description: "Description du connecteur yousign", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.yousign.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.yousign.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.yousign.description⟩, locale: i18n_locale:⟨fr⟩, text: "Yousign (API v3) : demandes de signature, signataires, documents, cachets électroniques, vérifications d'identité et d'entreprise, contacts, espaces de travail", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Yousign (API v3) : demandes de signature, signataires, documents, cachets électroniques, vérifications d'identité et d'entreprise, contacts, espaces de travail"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.yousign.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.yousign.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.yousign.description⟩, locale: i18n_locale:⟨en⟩, text: "Yousign (API v3): signature requests, signers, documents, electronic seals, identity and company verifications, contacts, workspaces", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Yousign (API v3) : demandes de signature, signataires, documents, cachets électroniques, vérifications d'identité et d'entreprise, contacts, espaces de travail"), created_at: time::now(), updated_at: time::now() }
) END;

-- Connecteurs du lot C2 (administrations ouvertes, sans compte) : nom, description
IF !record::exists(i18n_key:⟨connect.recherche_entreprises.name⟩) THEN (
    CREATE i18n_key:⟨connect.recherche_entreprises.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "recherche_entreprises.name", full_key: "connect.recherche_entreprises.name", description: "Nom du connecteur recherche_entreprises", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.recherche_entreprises.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.recherche_entreprises.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.recherche_entreprises.name⟩, locale: i18n_locale:⟨fr⟩, text: "Recherche d'entreprises", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Recherche d'entreprises"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.recherche_entreprises.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.recherche_entreprises.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.recherche_entreprises.name⟩, locale: i18n_locale:⟨en⟩, text: "Company search", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Recherche d'entreprises"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.recherche_entreprises.description⟩) THEN (
    CREATE i18n_key:⟨connect.recherche_entreprises.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "recherche_entreprises.description", full_key: "connect.recherche_entreprises.description", description: "Description du connecteur recherche_entreprises", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.recherche_entreprises.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.recherche_entreprises.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.recherche_entreprises.description⟩, locale: i18n_locale:⟨fr⟩, text: "Recherche d'entreprises (DINUM) : entreprises et établissements par nom, identifiant, activité, territoire ou dirigeant", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Recherche d'entreprises (DINUM) : entreprises et établissements par nom, identifiant, activité, territoire ou dirigeant"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.recherche_entreprises.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.recherche_entreprises.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.recherche_entreprises.description⟩, locale: i18n_locale:⟨en⟩, text: "Company search (DINUM): companies and establishments by name, identifier, activity, territory or officer", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Recherche d'entreprises (DINUM) : entreprises et établissements par nom, identifiant, activité, territoire ou dirigeant"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.api_geo.name⟩) THEN (
    CREATE i18n_key:⟨connect.api_geo.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "api_geo.name", full_key: "connect.api_geo.name", description: "Nom du connecteur api_geo", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.api_geo.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.api_geo.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.api_geo.name⟩, locale: i18n_locale:⟨fr⟩, text: "API Géo", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("API Géo"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.api_geo.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.api_geo.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.api_geo.name⟩, locale: i18n_locale:⟨en⟩, text: "API Géo", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("API Géo"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.api_geo.description⟩) THEN (
    CREATE i18n_key:⟨connect.api_geo.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "api_geo.description", full_key: "connect.api_geo.description", description: "Description du connecteur api_geo", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.api_geo.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.api_geo.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.api_geo.description⟩, locale: i18n_locale:⟨fr⟩, text: "API Géo (DINUM) : communes, intercommunalités, départements et régions, codes postaux et contours", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("API Géo (DINUM) : communes, intercommunalités, départements et régions, codes postaux et contours"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.api_geo.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.api_geo.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.api_geo.description⟩, locale: i18n_locale:⟨en⟩, text: "API Géo (DINUM): municipalities, inter-municipal bodies, departments and regions, postal codes and boundaries", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("API Géo (DINUM) : communes, intercommunalités, départements et régions, codes postaux et contours"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.geoplateforme.name⟩) THEN (
    CREATE i18n_key:⟨connect.geoplateforme.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "geoplateforme.name", full_key: "connect.geoplateforme.name", description: "Nom du connecteur geoplateforme", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.geoplateforme.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.geoplateforme.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.geoplateforme.name⟩, locale: i18n_locale:⟨fr⟩, text: "Géoplateforme (IGN)", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Géoplateforme (IGN)"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.geoplateforme.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.geoplateforme.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.geoplateforme.name⟩, locale: i18n_locale:⟨en⟩, text: "Géoplateforme (IGN)", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Géoplateforme (IGN)"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.geoplateforme.description⟩) THEN (
    CREATE i18n_key:⟨connect.geoplateforme.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "geoplateforme.description", full_key: "connect.geoplateforme.description", description: "Description du connecteur geoplateforme", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.geoplateforme.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.geoplateforme.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.geoplateforme.description⟩, locale: i18n_locale:⟨fr⟩, text: "Géoplateforme de l'IGN : géocodage de la Base adresse nationale et des parcelles, géocodage inverse, autocomplétion et recherche dans les index", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Géoplateforme de l'IGN : géocodage de la Base adresse nationale et des parcelles, géocodage inverse, autocomplétion et recherche dans les index"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.geoplateforme.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.geoplateforme.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.geoplateforme.description⟩, locale: i18n_locale:⟨en⟩, text: "IGN Géoplateforme: geocoding of the national address base and land parcels, reverse geocoding, autocompletion and index search", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Géoplateforme de l'IGN : géocodage de la Base adresse nationale et des parcelles, géocodage inverse, autocomplétion et recherche dans les index"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.api_carto.name⟩) THEN (
    CREATE i18n_key:⟨connect.api_carto.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "api_carto.name", full_key: "connect.api_carto.name", description: "Nom du connecteur api_carto", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.api_carto.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.api_carto.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.api_carto.name⟩, locale: i18n_locale:⟨fr⟩, text: "API Carto (IGN)", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("API Carto (IGN)"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.api_carto.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.api_carto.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.api_carto.name⟩, locale: i18n_locale:⟨en⟩, text: "API Carto (IGN)", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("API Carto (IGN)"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.api_carto.description⟩) THEN (
    CREATE i18n_key:⟨connect.api_carto.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "api_carto.description", full_key: "connect.api_carto.description", description: "Description du connecteur api_carto", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.api_carto.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.api_carto.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.api_carto.description⟩, locale: i18n_locale:⟨fr⟩, text: "API Carto de l'IGN : cadastre, codes postaux, urbanisme et servitudes, limites administratives, espaces naturels et registre parcellaire graphique", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("API Carto de l'IGN : cadastre, codes postaux, urbanisme et servitudes, limites administratives, espaces naturels et registre parcellaire graphique"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.api_carto.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.api_carto.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.api_carto.description⟩, locale: i18n_locale:⟨en⟩, text: "IGN API Carto: land registry, postal codes, urban planning and easements, administrative boundaries, natural areas and agricultural parcel register", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("API Carto de l'IGN : cadastre, codes postaux, urbanisme et servitudes, limites administratives, espaces naturels et registre parcellaire graphique"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.jours_feries.name⟩) THEN (
    CREATE i18n_key:⟨connect.jours_feries.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "jours_feries.name", full_key: "connect.jours_feries.name", description: "Nom du connecteur jours_feries", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.jours_feries.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.jours_feries.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.jours_feries.name⟩, locale: i18n_locale:⟨fr⟩, text: "Jours fériés", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Jours fériés"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.jours_feries.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.jours_feries.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.jours_feries.name⟩, locale: i18n_locale:⟨en⟩, text: "French public holidays", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Jours fériés"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.jours_feries.description⟩) THEN (
    CREATE i18n_key:⟨connect.jours_feries.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "jours_feries.description", full_key: "connect.jours_feries.description", description: "Description du connecteur jours_feries", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.jours_feries.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.jours_feries.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.jours_feries.description⟩, locale: i18n_locale:⟨fr⟩, text: "Jours fériés en France métropolitaine, en Alsace-Moselle et dans les outre-mer, par zone et par année", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Jours fériés en France métropolitaine, en Alsace-Moselle et dans les outre-mer, par zone et par année"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.jours_feries.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.jours_feries.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.jours_feries.description⟩, locale: i18n_locale:⟨en⟩, text: "Public holidays in metropolitan France, Alsace-Moselle and overseas territories, by zone and year", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Jours fériés en France métropolitaine, en Alsace-Moselle et dans les outre-mer, par zone et par année"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.bodacc.name⟩) THEN (
    CREATE i18n_key:⟨connect.bodacc.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "bodacc.name", full_key: "connect.bodacc.name", description: "Nom du connecteur bodacc", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.bodacc.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.bodacc.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.bodacc.name⟩, locale: i18n_locale:⟨fr⟩, text: "BODACC", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("BODACC"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.bodacc.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.bodacc.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.bodacc.name⟩, locale: i18n_locale:⟨en⟩, text: "BODACC", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("BODACC"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.bodacc.description⟩) THEN (
    CREATE i18n_key:⟨connect.bodacc.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "bodacc.description", full_key: "connect.bodacc.description", description: "Description du connecteur bodacc", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.bodacc.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.bodacc.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.bodacc.description⟩, locale: i18n_locale:⟨fr⟩, text: "BODACC (DILA) : annonces civiles et commerciales des entreprises (créations, ventes, procédures collectives, radiations)", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("BODACC (DILA) : annonces civiles et commerciales des entreprises (créations, ventes, procédures collectives, radiations)"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.bodacc.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.bodacc.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.bodacc.description⟩, locale: i18n_locale:⟨en⟩, text: "BODACC (DILA): civil and commercial notices of companies (creations, sales, insolvency proceedings, deregistrations)", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("BODACC (DILA) : annonces civiles et commerciales des entreprises (créations, ventes, procédures collectives, radiations)"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.boamp.name⟩) THEN (
    CREATE i18n_key:⟨connect.boamp.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "boamp.name", full_key: "connect.boamp.name", description: "Nom du connecteur boamp", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.boamp.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.boamp.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.boamp.name⟩, locale: i18n_locale:⟨fr⟩, text: "BOAMP", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("BOAMP"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.boamp.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.boamp.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.boamp.name⟩, locale: i18n_locale:⟨en⟩, text: "BOAMP", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("BOAMP"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.boamp.description⟩) THEN (
    CREATE i18n_key:⟨connect.boamp.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "boamp.description", full_key: "connect.boamp.description", description: "Description du connecteur boamp", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.boamp.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.boamp.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.boamp.description⟩, locale: i18n_locale:⟨fr⟩, text: "BOAMP (DILA) : avis de marchés publics et résultats", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("BOAMP (DILA) : avis de marchés publics et résultats"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.boamp.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.boamp.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.boamp.description⟩, locale: i18n_locale:⟨en⟩, text: "BOAMP (DILA): public procurement notices and awards", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("BOAMP (DILA) : avis de marchés publics et résultats"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.journal_officiel.name⟩) THEN (
    CREATE i18n_key:⟨connect.journal_officiel.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "journal_officiel.name", full_key: "connect.journal_officiel.name", description: "Nom du connecteur journal_officiel", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.journal_officiel.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.journal_officiel.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.journal_officiel.name⟩, locale: i18n_locale:⟨fr⟩, text: "Journal officiel (données)", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Journal officiel (données)"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.journal_officiel.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.journal_officiel.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.journal_officiel.name⟩, locale: i18n_locale:⟨en⟩, text: "Journal officiel (data)", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Journal officiel (données)"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.journal_officiel.description⟩) THEN (
    CREATE i18n_key:⟨connect.journal_officiel.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "journal_officiel.description", full_key: "connect.journal_officiel.description", description: "Description du connecteur journal_officiel", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.journal_officiel.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.journal_officiel.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.journal_officiel.description⟩, locale: i18n_locale:⟨fr⟩, text: "Données du Journal officiel (DILA) : annonces des associations et fondations, annonces légales obligatoires (BALO)", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Données du Journal officiel (DILA) : annonces des associations et fondations, annonces légales obligatoires (BALO)"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.journal_officiel.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.journal_officiel.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.journal_officiel.description⟩, locale: i18n_locale:⟨en⟩, text: "Journal officiel data (DILA): notices of associations and foundations, mandatory legal notices (BALO)", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Données du Journal officiel (DILA) : annonces des associations et fondations, annonces légales obligatoires (BALO)"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.annuaire_administration.name⟩) THEN (
    CREATE i18n_key:⟨connect.annuaire_administration.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "annuaire_administration.name", full_key: "connect.annuaire_administration.name", description: "Nom du connecteur annuaire_administration", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.annuaire_administration.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.annuaire_administration.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.annuaire_administration.name⟩, locale: i18n_locale:⟨fr⟩, text: "Annuaire de l'administration", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Annuaire de l'administration"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.annuaire_administration.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.annuaire_administration.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.annuaire_administration.name⟩, locale: i18n_locale:⟨en⟩, text: "French administration directory", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Annuaire de l'administration"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.annuaire_administration.description⟩) THEN (
    CREATE i18n_key:⟨connect.annuaire_administration.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "annuaire_administration.description", full_key: "connect.annuaire_administration.description", description: "Description du connecteur annuaire_administration", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.annuaire_administration.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.annuaire_administration.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.annuaire_administration.description⟩, locale: i18n_locale:⟨fr⟩, text: "Annuaire de l'administration (DILA, service-public.gouv.fr) : services publics, adresses, horaires et contacts", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Annuaire de l'administration (DILA, service-public.gouv.fr) : services publics, adresses, horaires et contacts"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.annuaire_administration.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.annuaire_administration.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.annuaire_administration.description⟩, locale: i18n_locale:⟨en⟩, text: "French administration directory (DILA, service-public.gouv.fr): public services, addresses, opening hours and contacts", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Annuaire de l'administration (DILA, service-public.gouv.fr) : services publics, adresses, horaires et contacts"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.open_urssaf.name⟩) THEN (
    CREATE i18n_key:⟨connect.open_urssaf.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "open_urssaf.name", full_key: "connect.open_urssaf.name", description: "Nom du connecteur open_urssaf", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.open_urssaf.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.open_urssaf.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.open_urssaf.name⟩, locale: i18n_locale:⟨fr⟩, text: "Open Urssaf", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Open Urssaf"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.open_urssaf.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.open_urssaf.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.open_urssaf.name⟩, locale: i18n_locale:⟨en⟩, text: "Open Urssaf", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Open Urssaf"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.open_urssaf.description⟩) THEN (
    CREATE i18n_key:⟨connect.open_urssaf.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "open_urssaf.description", full_key: "connect.open_urssaf.description", description: "Description du connecteur open_urssaf", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.open_urssaf.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.open_urssaf.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.open_urssaf.description⟩, locale: i18n_locale:⟨fr⟩, text: "Données ouvertes de l'Urssaf : effectifs salariés, masse salariale, cotisations et auto-entrepreneurs par secteur et territoire", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Données ouvertes de l'Urssaf : effectifs salariés, masse salariale, cotisations et auto-entrepreneurs par secteur et territoire"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.open_urssaf.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.open_urssaf.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.open_urssaf.description⟩, locale: i18n_locale:⟨en⟩, text: "Urssaf open data: employees, payroll, contributions and micro-entrepreneurs by sector and territory", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Données ouvertes de l'Urssaf : effectifs salariés, masse salariale, cotisations et auto-entrepreneurs par secteur et territoire"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.data_economie.name⟩) THEN (
    CREATE i18n_key:⟨connect.data_economie.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "data_economie.name", full_key: "connect.data_economie.name", description: "Nom du connecteur data_economie", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.data_economie.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.data_economie.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.data_economie.name⟩, locale: i18n_locale:⟨fr⟩, text: "data.economie.gouv.fr", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("data.economie.gouv.fr"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.data_economie.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.data_economie.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.data_economie.name⟩, locale: i18n_locale:⟨en⟩, text: "data.economie.gouv.fr", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("data.economie.gouv.fr"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.data_economie.description⟩) THEN (
    CREATE i18n_key:⟨connect.data_economie.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "data_economie.description", full_key: "connect.data_economie.description", description: "Description du connecteur data_economie", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.data_economie.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.data_economie.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.data_economie.description⟩, locale: i18n_locale:⟨fr⟩, text: "Données ouvertes du ministère de l'Économie : prix des carburants, Rappel Conso, commande publique, aides", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Données ouvertes du ministère de l'Économie : prix des carburants, Rappel Conso, commande publique, aides"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.data_economie.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.data_economie.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.data_economie.description⟩, locale: i18n_locale:⟨en⟩, text: "Open data of the French Ministry of the Economy: fuel prices, product recalls, public procurement, grants", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Données ouvertes du ministère de l'Économie : prix des carburants, Rappel Conso, commande publique, aides"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.info_financiere.name⟩) THEN (
    CREATE i18n_key:⟨connect.info_financiere.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "info_financiere.name", full_key: "connect.info_financiere.name", description: "Nom du connecteur info_financiere", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.info_financiere.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.info_financiere.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.info_financiere.name⟩, locale: i18n_locale:⟨fr⟩, text: "Info-financière", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Info-financière"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.info_financiere.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.info_financiere.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.info_financiere.name⟩, locale: i18n_locale:⟨en⟩, text: "Info-financière", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Info-financière"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.info_financiere.description⟩) THEN (
    CREATE i18n_key:⟨connect.info_financiere.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "info_financiere.description", full_key: "connect.info_financiere.description", description: "Description du connecteur info_financiere", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.info_financiere.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.info_financiere.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.info_financiere.description⟩, locale: i18n_locale:⟨fr⟩, text: "Information réglementée des sociétés cotées (info-financiere.gouv.fr)", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Information réglementée des sociétés cotées (info-financiere.gouv.fr)"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.info_financiere.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.info_financiere.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.info_financiere.description⟩, locale: i18n_locale:⟨en⟩, text: "Regulated information of listed companies (info-financiere.gouv.fr)", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Information réglementée des sociétés cotées (info-financiere.gouv.fr)"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.data_ademe.name⟩) THEN (
    CREATE i18n_key:⟨connect.data_ademe.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "data_ademe.name", full_key: "connect.data_ademe.name", description: "Nom du connecteur data_ademe", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.data_ademe.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.data_ademe.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.data_ademe.name⟩, locale: i18n_locale:⟨fr⟩, text: "Données de l'ADEME", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Données de l'ADEME"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.data_ademe.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.data_ademe.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.data_ademe.name⟩, locale: i18n_locale:⟨en⟩, text: "ADEME data", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Données de l'ADEME"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.data_ademe.description⟩) THEN (
    CREATE i18n_key:⟨connect.data_ademe.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "data_ademe.description", full_key: "connect.data_ademe.description", description: "Description du connecteur data_ademe", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.data_ademe.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.data_ademe.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.data_ademe.description⟩, locale: i18n_locale:⟨fr⟩, text: "Données de l'ADEME (data.ademe.fr) : entreprises RGE, diagnostics de performance énergétique (DPE), bases carbone et énergie", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Données de l'ADEME (data.ademe.fr) : entreprises RGE, diagnostics de performance énergétique (DPE), bases carbone et énergie"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.data_ademe.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.data_ademe.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.data_ademe.description⟩, locale: i18n_locale:⟨en⟩, text: "ADEME data (data.ademe.fr): RGE-certified companies, energy performance certificates (DPE), carbon and energy databases", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Données de l'ADEME (data.ademe.fr) : entreprises RGE, diagnostics de performance énergétique (DPE), bases carbone et énergie"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.data_laposte.name⟩) THEN (
    CREATE i18n_key:⟨connect.data_laposte.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "data_laposte.name", full_key: "connect.data_laposte.name", description: "Nom du connecteur data_laposte", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.data_laposte.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.data_laposte.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.data_laposte.name⟩, locale: i18n_locale:⟨fr⟩, text: "Données de La Poste", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Données de La Poste"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.data_laposte.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.data_laposte.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.data_laposte.name⟩, locale: i18n_locale:⟨en⟩, text: "La Poste data", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Données de La Poste"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.data_laposte.description⟩) THEN (
    CREATE i18n_key:⟨connect.data_laposte.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "data_laposte.description", full_key: "connect.data_laposte.description", description: "Description du connecteur data_laposte", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.data_laposte.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.data_laposte.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.data_laposte.description⟩, locale: i18n_locale:⟨fr⟩, text: "Données de La Poste (data.laposte.fr) : base officielle des codes postaux, points de contact", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Données de La Poste (data.laposte.fr) : base officielle des codes postaux, points de contact"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.data_laposte.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.data_laposte.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.data_laposte.description⟩, locale: i18n_locale:⟨en⟩, text: "La Poste data (data.laposte.fr): official postal code base, contact points", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Données de La Poste (data.laposte.fr) : base officielle des codes postaux, points de contact"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.mon_entreprise.name⟩) THEN (
    CREATE i18n_key:⟨connect.mon_entreprise.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "mon_entreprise.name", full_key: "connect.mon_entreprise.name", description: "Nom du connecteur mon_entreprise", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.mon_entreprise.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.mon_entreprise.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.mon_entreprise.name⟩, locale: i18n_locale:⟨fr⟩, text: "Mon entreprise (Urssaf)", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Mon entreprise (Urssaf)"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.mon_entreprise.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.mon_entreprise.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.mon_entreprise.name⟩, locale: i18n_locale:⟨en⟩, text: "Mon entreprise (Urssaf)", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Mon entreprise (Urssaf)"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.mon_entreprise.description⟩) THEN (
    CREATE i18n_key:⟨connect.mon_entreprise.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "mon_entreprise.description", full_key: "connect.mon_entreprise.description", description: "Description du connecteur mon_entreprise", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.mon_entreprise.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.mon_entreprise.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.mon_entreprise.description⟩, locale: i18n_locale:⟨fr⟩, text: "Mon entreprise (Urssaf) : simulations de coût d'un salarié, de cotisations et de revenus des indépendants par les règles publicodes", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Mon entreprise (Urssaf) : simulations de coût d'un salarié, de cotisations et de revenus des indépendants par les règles publicodes"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.mon_entreprise.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.mon_entreprise.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.mon_entreprise.description⟩, locale: i18n_locale:⟨en⟩, text: "Mon entreprise (Urssaf): simulations of employee cost, contributions and self-employed income with publicodes rules", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Mon entreprise (Urssaf) : simulations de coût d'un salarié, de cotisations et de revenus des indépendants par les règles publicodes"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.rnb.name⟩) THEN (
    CREATE i18n_key:⟨connect.rnb.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "rnb.name", full_key: "connect.rnb.name", description: "Nom du connecteur rnb", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.rnb.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.rnb.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.rnb.name⟩, locale: i18n_locale:⟨fr⟩, text: "Référentiel national des bâtiments (RNB)", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Référentiel national des bâtiments (RNB)"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.rnb.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.rnb.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.rnb.name⟩, locale: i18n_locale:⟨en⟩, text: "French national building register (RNB)", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Référentiel national des bâtiments (RNB)"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.rnb.description⟩) THEN (
    CREATE i18n_key:⟨connect.rnb.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "rnb.description", full_key: "connect.rnb.description", description: "Description du connecteur rnb", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.rnb.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.rnb.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.rnb.description⟩, locale: i18n_locale:⟨fr⟩, text: "Référentiel national des bâtiments (rnb-api.beta.gouv.fr) : bâtiments par identifiant RNB, adresse, parcelle, point ou forme, changements, OGC API Features", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Référentiel national des bâtiments (rnb-api.beta.gouv.fr) : bâtiments par identifiant RNB, adresse, parcelle, point ou forme, changements, OGC API Features"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.rnb.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.rnb.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.rnb.description⟩, locale: i18n_locale:⟨en⟩, text: "French national building register (rnb-api.beta.gouv.fr): buildings by RNB identifier, address, parcel, point or shape, changes, OGC API Features", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Référentiel national des bâtiments (rnb-api.beta.gouv.fr) : bâtiments par identifiant RNB, adresse, parcelle, point ou forme, changements, OGC API Features"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.la_bonne_alternance.name⟩) THEN (
    CREATE i18n_key:⟨connect.la_bonne_alternance.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "la_bonne_alternance.name", full_key: "connect.la_bonne_alternance.name", description: "Nom du connecteur la_bonne_alternance", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.la_bonne_alternance.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.la_bonne_alternance.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.la_bonne_alternance.name⟩, locale: i18n_locale:⟨fr⟩, text: "La bonne alternance (API Apprentissage)", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Référentiel national des bâtiments (RNB)"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.la_bonne_alternance.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.la_bonne_alternance.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.la_bonne_alternance.name⟩, locale: i18n_locale:⟨en⟩, text: "La bonne alternance (Apprenticeship API)", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Référentiel national des bâtiments (RNB)"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.la_bonne_alternance.description⟩) THEN (
    CREATE i18n_key:⟨connect.la_bonne_alternance.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "la_bonne_alternance.description", full_key: "connect.la_bonne_alternance.description", description: "Description du connecteur la_bonne_alternance", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.la_bonne_alternance.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.la_bonne_alternance.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.la_bonne_alternance.description⟩, locale: i18n_locale:⟨fr⟩, text: "Offres d'emploi et formations en alternance, candidatures, certifications professionnelles et organismes de formation de l'API Apprentissage.", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Référentiel national des bâtiments (rnb-api.beta.gouv.fr) : bâtiments par identifiant RNB, adresse, parcelle, point ou forme, changements, OGC API Features"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.la_bonne_alternance.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.la_bonne_alternance.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.la_bonne_alternance.description⟩, locale: i18n_locale:⟨en⟩, text: "Apprenticeship job offers and training courses, applications, professional certifications and training organizations of the French Apprenticeship API.", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Référentiel national des bâtiments (rnb-api.beta.gouv.fr) : bâtiments par identifiant RNB, adresse, parcelle, point ou forme, changements, OGC API Features"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.judilibre.name⟩) THEN (
    CREATE i18n_key:⟨connect.judilibre.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "judilibre.name", full_key: "connect.judilibre.name", description: "Nom du connecteur judilibre", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.judilibre.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.judilibre.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.judilibre.name⟩, locale: i18n_locale:⟨fr⟩, text: "Judilibre (Cour de cassation)", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Référentiel national des bâtiments (RNB)"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.judilibre.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.judilibre.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.judilibre.name⟩, locale: i18n_locale:⟨en⟩, text: "Judilibre (French Court of Cassation)", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Référentiel national des bâtiments (RNB)"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.judilibre.description⟩) THEN (
    CREATE i18n_key:⟨connect.judilibre.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "judilibre.description", full_key: "connect.judilibre.description", description: "Description du connecteur judilibre", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.judilibre.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.judilibre.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.judilibre.description⟩, locale: i18n_locale:⟨fr⟩, text: "Recherche et consultation des décisions de justice en accès ouvert (Cour de cassation, cours d'appel, tribunaux) par l'API Judilibre de PISTE.", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Référentiel national des bâtiments (rnb-api.beta.gouv.fr) : bâtiments par identifiant RNB, adresse, parcelle, point ou forme, changements, OGC API Features"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.judilibre.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.judilibre.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.judilibre.description⟩, locale: i18n_locale:⟨en⟩, text: "Search and retrieval of open-access French court decisions (Court of Cassation, courts of appeal, tribunals) through the Judilibre API on PISTE.", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Référentiel national des bâtiments (rnb-api.beta.gouv.fr) : bâtiments par identifiant RNB, adresse, parcelle, point ou forme, changements, OGC API Features"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.legifrance.name⟩) THEN (
    CREATE i18n_key:⟨connect.legifrance.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "legifrance.name", full_key: "connect.legifrance.name", description: "Nom du connecteur legifrance", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.legifrance.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.legifrance.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.legifrance.name⟩, locale: i18n_locale:⟨fr⟩, text: "Légifrance", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Référentiel national des bâtiments (RNB)"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.legifrance.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.legifrance.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.legifrance.name⟩, locale: i18n_locale:⟨en⟩, text: "Légifrance", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Référentiel national des bâtiments (RNB)"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.legifrance.description⟩) THEN (
    CREATE i18n_key:⟨connect.legifrance.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "legifrance.description", full_key: "connect.legifrance.description", description: "Description du connecteur legifrance", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.legifrance.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.legifrance.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.legifrance.description⟩, locale: i18n_locale:⟨fr⟩, text: "Consultation et recherche du droit français par l'API Légifrance de PISTE : codes, lois et décrets, Journal officiel, conventions collectives, jurisprudence.", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Référentiel national des bâtiments (rnb-api.beta.gouv.fr) : bâtiments par identifiant RNB, adresse, parcelle, point ou forme, changements, OGC API Features"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.legifrance.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.legifrance.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.legifrance.description⟩, locale: i18n_locale:⟨en⟩, text: "Lookup and search of French law through the Légifrance API on PISTE: codes, laws and decrees, Official Journal, collective agreements, case law.", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Référentiel national des bâtiments (rnb-api.beta.gouv.fr) : bâtiments par identifiant RNB, adresse, parcelle, point ou forme, changements, OGC API Features"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.insee_melodi.name⟩) THEN (
    CREATE i18n_key:⟨connect.insee_melodi.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "insee_melodi.name", full_key: "connect.insee_melodi.name", description: "Nom du connecteur insee_melodi", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.insee_melodi.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.insee_melodi.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.insee_melodi.name⟩, locale: i18n_locale:⟨fr⟩, text: "Insee Melodi", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Référentiel national des bâtiments (RNB)"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.insee_melodi.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.insee_melodi.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.insee_melodi.name⟩, locale: i18n_locale:⟨en⟩, text: "Insee Melodi", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Référentiel national des bâtiments (RNB)"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.insee_melodi.description⟩) THEN (
    CREATE i18n_key:⟨connect.insee_melodi.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "insee_melodi.description", full_key: "connect.insee_melodi.description", description: "Description du connecteur insee_melodi", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.insee_melodi.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.insee_melodi.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.insee_melodi.description⟩, locale: i18n_locale:⟨fr⟩, text: "Catalogue des jeux de données de l'Insee, données filtrées par territoire, séries par idBank et listes de codes (API Melodi, sans compte).", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Référentiel national des bâtiments (rnb-api.beta.gouv.fr) : bâtiments par identifiant RNB, adresse, parcelle, point ou forme, changements, OGC API Features"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.insee_melodi.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.insee_melodi.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.insee_melodi.description⟩, locale: i18n_locale:⟨en⟩, text: "Insee dataset catalogue, data filtered by territory, series by idBank and code lists (Melodi API, no account needed).", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Référentiel national des bâtiments (rnb-api.beta.gouv.fr) : bâtiments par identifiant RNB, adresse, parcelle, point ou forme, changements, OGC API Features"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.insee_series.name⟩) THEN (
    CREATE i18n_key:⟨connect.insee_series.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "insee_series.name", full_key: "connect.insee_series.name", description: "Nom du connecteur insee_series", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.insee_series.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.insee_series.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.insee_series.name⟩, locale: i18n_locale:⟨fr⟩, text: "Insee Séries chronologiques (BDM)", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Référentiel national des bâtiments (RNB)"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.insee_series.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.insee_series.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.insee_series.name⟩, locale: i18n_locale:⟨en⟩, text: "Insee Time series (BDM)", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Référentiel national des bâtiments (RNB)"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.insee_series.description⟩) THEN (
    CREATE i18n_key:⟨connect.insee_series.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "insee_series.description", full_key: "connect.insee_series.description", description: "Description du connecteur insee_series", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.insee_series.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.insee_series.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.insee_series.description⟩, locale: i18n_locale:⟨fr⟩, text: "Indices et séries chronologiques de la Banque de données macroéconomiques de l'Insee (index BT et TP du bâtiment, prix, emploi), par idBank ou par regroupement, en SDMX.", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Référentiel national des bâtiments (rnb-api.beta.gouv.fr) : bâtiments par identifiant RNB, adresse, parcelle, point ou forme, changements, OGC API Features"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.insee_series.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.insee_series.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.insee_series.description⟩, locale: i18n_locale:⟨en⟩, text: "Indices and time series of the Insee macroeconomic database (construction cost indices, prices, employment), by idBank or thematic group, in SDMX.", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Référentiel national des bâtiments (rnb-api.beta.gouv.fr) : bâtiments par identifiant RNB, adresse, parcelle, point ou forme, changements, OGC API Features"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.insee_metadonnees.name⟩) THEN (
    CREATE i18n_key:⟨connect.insee_metadonnees.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "insee_metadonnees.name", full_key: "connect.insee_metadonnees.name", description: "Nom du connecteur insee_metadonnees", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.insee_metadonnees.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.insee_metadonnees.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.insee_metadonnees.name⟩, locale: i18n_locale:⟨fr⟩, text: "Insee Métadonnées", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Référentiel national des bâtiments (RNB)"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.insee_metadonnees.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.insee_metadonnees.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.insee_metadonnees.name⟩, locale: i18n_locale:⟨en⟩, text: "Insee Metadata", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Référentiel national des bâtiments (RNB)"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.insee_metadonnees.description⟩) THEN (
    CREATE i18n_key:⟨connect.insee_metadonnees.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "insee_metadonnees.description", full_key: "connect.insee_metadonnees.description", description: "Description du connecteur insee_metadonnees", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.insee_metadonnees.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.insee_metadonnees.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.insee_metadonnees.description⟩, locale: i18n_locale:⟨fr⟩, text: "Code officiel géographique (communes, départements, régions, intercommunalités et leur historique), nomenclatures et définitions des concepts de l'Insee.", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Référentiel national des bâtiments (rnb-api.beta.gouv.fr) : bâtiments par identifiant RNB, adresse, parcelle, point ou forme, changements, OGC API Features"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.insee_metadonnees.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.insee_metadonnees.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.insee_metadonnees.description⟩, locale: i18n_locale:⟨en⟩, text: "French official geographic code (municipalities, departments, regions, intercommunalities and their history), classifications and concept definitions from Insee.", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Référentiel national des bâtiments (rnb-api.beta.gouv.fr) : bâtiments par identifiant RNB, adresse, parcelle, point ou forme, changements, OGC API Features"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.webstat.name⟩) THEN (
    CREATE i18n_key:⟨connect.webstat.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "webstat.name", full_key: "connect.webstat.name", description: "Nom du connecteur webstat", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.webstat.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.webstat.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.webstat.name⟩, locale: i18n_locale:⟨fr⟩, text: "Webstat (Banque de France)", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Référentiel national des bâtiments (RNB)"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.webstat.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.webstat.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.webstat.name⟩, locale: i18n_locale:⟨en⟩, text: "Webstat (Banque de France)", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Référentiel national des bâtiments (RNB)"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.webstat.description⟩) THEN (
    CREATE i18n_key:⟨connect.webstat.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "webstat.description", full_key: "connect.webstat.description", description: "Description du connecteur webstat", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.webstat.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.webstat.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.webstat.description⟩, locale: i18n_locale:⟨fr⟩, text: "Séries statistiques de la Banque de France (taux, monnaie, crédit, balance des paiements, entreprises) : jeux de données et enregistrements du portail Webstat.", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Référentiel national des bâtiments (rnb-api.beta.gouv.fr) : bâtiments par identifiant RNB, adresse, parcelle, point ou forme, changements, OGC API Features"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.webstat.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.webstat.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.webstat.description⟩, locale: i18n_locale:⟨en⟩, text: "Banque de France statistical series (rates, money, credit, balance of payments, companies): datasets and records of the Webstat portal.", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Référentiel national des bâtiments (rnb-api.beta.gouv.fr) : bâtiments par identifiant RNB, adresse, parcelle, point ou forme, changements, OGC API Features"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.bdnb.name⟩) THEN (
    CREATE i18n_key:⟨connect.bdnb.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "bdnb.name", full_key: "connect.bdnb.name", description: "Nom du connecteur bdnb", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.bdnb.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.bdnb.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.bdnb.name⟩, locale: i18n_locale:⟨fr⟩, text: "Base de données nationale des bâtiments (BDNB)", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Référentiel national des bâtiments (RNB)"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.bdnb.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.bdnb.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.bdnb.name⟩, locale: i18n_locale:⟨en⟩, text: "French national buildings database (BDNB)", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Référentiel national des bâtiments (RNB)"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.bdnb.description⟩) THEN (
    CREATE i18n_key:⟨connect.bdnb.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "bdnb.description", full_key: "connect.bdnb.description", description: "Description du connecteur bdnb", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.bdnb.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.bdnb.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.bdnb.description⟩, locale: i18n_locale:⟨fr⟩, text: "Données des bâtiments de France par groupe de bâtiments (DPE, fichiers fonciers, valeurs foncières, copropriétés, risques, urbanisme) de la BDNB du CSTB, API Open sans compte.", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Référentiel national des bâtiments (rnb-api.beta.gouv.fr) : bâtiments par identifiant RNB, adresse, parcelle, point ou forme, changements, OGC API Features"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.bdnb.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.bdnb.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.bdnb.description⟩, locale: i18n_locale:⟨en⟩, text: "French building data by building group (energy performance, land files, property values, co-ownerships, risks, urban planning) from the CSTB BDNB, Open API without an account.", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Référentiel national des bâtiments (rnb-api.beta.gouv.fr) : bâtiments par identifiant RNB, adresse, parcelle, point ou forme, changements, OGC API Features"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.axonaut.name⟩) THEN (
    CREATE i18n_key:⟨connect.axonaut.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "axonaut.name", full_key: "connect.axonaut.name", description: "Nom du connecteur axonaut", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.axonaut.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.axonaut.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.axonaut.name⟩, locale: i18n_locale:⟨fr⟩, text: "Axonaut", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Axonaut"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.axonaut.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.axonaut.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.axonaut.name⟩, locale: i18n_locale:⟨en⟩, text: "Axonaut", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Axonaut"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.axonaut.description⟩) THEN (
    CREATE i18n_key:⟨connect.axonaut.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "axonaut.description", full_key: "connect.axonaut.description", description: "Description du connecteur axonaut", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.axonaut.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.axonaut.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.axonaut.description⟩, locale: i18n_locale:⟨fr⟩, text: "Sociétés, contacts, opportunités, devis, commandes, factures, paiements, dépenses, fournisseurs, projets, tickets et temps passés du logiciel de gestion Axonaut.", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Sociétés, contacts, opportunités, devis, commandes, factures, paiements, dépenses, fournisseurs, projets, tickets et temps passés du logiciel de gestion Axonaut."), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.axonaut.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.axonaut.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.axonaut.description⟩, locale: i18n_locale:⟨en⟩, text: "Companies, contacts, opportunities, quotations, orders, invoices, payments, expenses, suppliers, projects, tickets and time tracking of the Axonaut business management software.", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Sociétés, contacts, opportunités, devis, commandes, factures, paiements, dépenses, fournisseurs, projets, tickets et temps passés du logiciel de gestion Axonaut."), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.sellsy.name⟩) THEN (
    CREATE i18n_key:⟨connect.sellsy.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "sellsy.name", full_key: "connect.sellsy.name", description: "Nom du connecteur sellsy", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.sellsy.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.sellsy.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.sellsy.name⟩, locale: i18n_locale:⟨fr⟩, text: "Sellsy", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Sellsy"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.sellsy.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.sellsy.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.sellsy.name⟩, locale: i18n_locale:⟨en⟩, text: "Sellsy", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Sellsy"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.sellsy.description⟩) THEN (
    CREATE i18n_key:⟨connect.sellsy.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "sellsy.description", full_key: "connect.sellsy.description", description: "Description du connecteur sellsy", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.sellsy.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.sellsy.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.sellsy.description⟩, locale: i18n_locale:⟨fr⟩, text: "Sociétés, contacts, opportunités, devis, commandes, factures, avoirs, acomptes, paiements, abonnements, articles et comptabilité du CRM et logiciel de facturation Sellsy.", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Sociétés, contacts, opportunités, devis, commandes, factures, avoirs, acomptes, paiements, abonnements, articles et comptabilité du CRM et logiciel de facturation Sellsy."), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.sellsy.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.sellsy.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.sellsy.description⟩, locale: i18n_locale:⟨en⟩, text: "Companies, contacts, opportunities, estimates, orders, invoices, credit notes, deposit invoices, payments, subscriptions, items and accounting of the Sellsy CRM and invoicing software.", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Sociétés, contacts, opportunités, devis, commandes, factures, avoirs, acomptes, paiements, abonnements, articles et comptabilité du CRM et logiciel de facturation Sellsy."), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.abby.name⟩) THEN (
    CREATE i18n_key:⟨connect.abby.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "abby.name", full_key: "connect.abby.name", description: "Nom du connecteur abby", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.abby.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.abby.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.abby.name⟩, locale: i18n_locale:⟨fr⟩, text: "Abby", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Abby"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.abby.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.abby.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.abby.name⟩, locale: i18n_locale:⟨en⟩, text: "Abby", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Abby"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.abby.description⟩) THEN (
    CREATE i18n_key:⟨connect.abby.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "abby.description", full_key: "connect.abby.description", description: "Description du connecteur abby", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.abby.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.abby.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.abby.description⟩, locale: i18n_locale:⟨fr⟩, text: "Devis, factures, acomptes, avoirs, catalogue, contacts, organisations, fournisseurs, livres des recettes et des achats et factures électroniques reçues du logiciel de facturation Abby.", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Devis, factures, acomptes, avoirs, catalogue, contacts, organisations, fournisseurs, livres des recettes et des achats et factures électroniques reçues du logiciel de facturation Abby."), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.abby.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.abby.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.abby.description⟩, locale: i18n_locale:⟨en⟩, text: "Estimates, invoices, advances, credit notes, catalog, contacts, organizations, suppliers, income book, purchase register and received e-invoices of the Abby invoicing software.", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Devis, factures, acomptes, avoirs, catalogue, contacts, organisations, fournisseurs, livres des recettes et des achats et factures électroniques reçues du logiciel de facturation Abby."), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.factorial.name⟩) THEN (
    CREATE i18n_key:⟨connect.factorial.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "factorial.name", full_key: "connect.factorial.name", description: "Nom du connecteur factorial", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.factorial.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.factorial.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.factorial.name⟩, locale: i18n_locale:⟨fr⟩, text: "Factorial", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Factorial"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.factorial.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.factorial.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.factorial.name⟩, locale: i18n_locale:⟨en⟩, text: "Factorial", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Factorial"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.factorial.description⟩) THEN (
    CREATE i18n_key:⟨connect.factorial.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "factorial.description", full_key: "connect.factorial.description", description: "Description du connecteur factorial", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.factorial.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.factorial.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.factorial.description⟩, locale: i18n_locale:⟨fr⟩, text: "Salariés, contrats, absences, temps de travail, plannings, paie, recrutement, formations, évaluations, dépenses, finance et projets du logiciel de ressources humaines Factorial.", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Salariés, contrats, absences, temps de travail, plannings, paie, recrutement, formations, évaluations, dépenses, finance et projets du logiciel de ressources humaines Factorial."), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.factorial.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.factorial.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.factorial.description⟩, locale: i18n_locale:⟨en⟩, text: "Employees, contracts, time off, attendance, shifts, payroll, recruiting, trainings, performance reviews, expenses, finance and projects of the Factorial HR software.", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Salariés, contrats, absences, temps de travail, plannings, paie, recrutement, formations, évaluations, dépenses, finance et projets du logiciel de ressources humaines Factorial."), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.taleez.name⟩) THEN (
    CREATE i18n_key:⟨connect.taleez.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "taleez.name", full_key: "connect.taleez.name", description: "Nom du connecteur taleez", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.taleez.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.taleez.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.taleez.name⟩, locale: i18n_locale:⟨fr⟩, text: "Taleez", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Taleez"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.taleez.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.taleez.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.taleez.name⟩, locale: i18n_locale:⟨en⟩, text: "Taleez", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Taleez"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.taleez.description⟩) THEN (
    CREATE i18n_key:⟨connect.taleez.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "taleez.description", full_key: "connect.taleez.description", description: "Description du connecteur taleez", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.taleez.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.taleez.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.taleez.description⟩, locale: i18n_locale:⟨fr⟩, text: "Offres d'emploi, candidats, candidatures, viviers, événements, recruteurs, unités et bureaux du logiciel de recrutement Taleez.", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Offres d'emploi, candidats, candidatures, viviers, événements, recruteurs, unités et bureaux du logiciel de recrutement Taleez."), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.taleez.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.taleez.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.taleez.description⟩, locale: i18n_locale:⟨en⟩, text: "Jobs, candidates, applications, pools, events, recruiters, units and offices of the Taleez recruiting software.", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Offres d'emploi, candidats, candidatures, viviers, événements, recruteurs, unités et bureaux du logiciel de recrutement Taleez."), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.urssaf_tiers_prestation.name⟩) THEN (
    CREATE i18n_key:⟨connect.urssaf_tiers_prestation.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "urssaf_tiers_prestation.name", full_key: "connect.urssaf_tiers_prestation.name", description: "Nom du connecteur urssaf_tiers_prestation", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.urssaf_tiers_prestation.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.urssaf_tiers_prestation.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.urssaf_tiers_prestation.name⟩, locale: i18n_locale:⟨fr⟩, text: "Urssaf — Tiers de prestation", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Urssaf — Tiers de prestation"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.urssaf_tiers_prestation.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.urssaf_tiers_prestation.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.urssaf_tiers_prestation.name⟩, locale: i18n_locale:⟨en⟩, text: "Urssaf — Tiers de prestation", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Urssaf — Tiers de prestation"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.urssaf_tiers_prestation.description⟩) THEN (
    CREATE i18n_key:⟨connect.urssaf_tiers_prestation.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "urssaf_tiers_prestation.description", full_key: "connect.urssaf_tiers_prestation.description", description: "Description du connecteur urssaf_tiers_prestation", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.urssaf_tiers_prestation.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.urssaf_tiers_prestation.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.urssaf_tiers_prestation.description⟩, locale: i18n_locale:⟨fr⟩, text: "Avance immédiate de crédit d'impôt des services à la personne : inscription des particuliers, demandes de paiement et suivi des demandes par l'API Tiers de prestation de l'Urssaf.", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Avance immédiate de crédit d'impôt des services à la personne : inscription des particuliers, demandes de paiement et suivi des demandes par l'API Tiers de prestation de l'Urssaf."), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.urssaf_tiers_prestation.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.urssaf_tiers_prestation.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.urssaf_tiers_prestation.description⟩, locale: i18n_locale:⟨en⟩, text: "Immediate tax credit advance for personal services: registration of individual clients, payment requests and their follow-up through the Urssaf Tiers de prestation API.", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Avance immédiate de crédit d'impôt des services à la personne : inscription des particuliers, demandes de paiement et suivi des demandes par l'API Tiers de prestation de l'Urssaf."), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.sumup.name⟩) THEN (
    CREATE i18n_key:⟨connect.sumup.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "sumup.name", full_key: "connect.sumup.name", description: "Nom du connecteur sumup", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.sumup.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.sumup.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.sumup.name⟩, locale: i18n_locale:⟨fr⟩, text: "SumUp", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("SumUp"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.sumup.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.sumup.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.sumup.name⟩, locale: i18n_locale:⟨en⟩, text: "SumUp", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("SumUp"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.sumup.description⟩) THEN (
    CREATE i18n_key:⟨connect.sumup.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "sumup.description", full_key: "connect.sumup.description", description: "Description du connecteur sumup", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.sumup.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.sumup.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.sumup.description⟩, locale: i18n_locale:⟨fr⟩, text: "Paiements en ligne, transactions et remboursements, versements, reçus, lecteurs de carte, clients, membres et rôles d'un compte marchand SumUp.", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Paiements en ligne, transactions et remboursements, versements, reçus, lecteurs de carte, clients, membres et rôles d'un compte marchand SumUp."), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.sumup.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.sumup.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.sumup.description⟩, locale: i18n_locale:⟨en⟩, text: "Online checkouts, transactions and refunds, payouts, receipts, card readers, customers, members and roles of a SumUp merchant account.", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Paiements en ligne, transactions et remboursements, versements, reçus, lecteurs de carte, clients, membres et rôles d'un compte marchand SumUp."), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.helloasso.name⟩) THEN (
    CREATE i18n_key:⟨connect.helloasso.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "helloasso.name", full_key: "connect.helloasso.name", description: "Nom du connecteur helloasso", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.helloasso.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.helloasso.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.helloasso.name⟩, locale: i18n_locale:⟨fr⟩, text: "HelloAsso", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("HelloAsso"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.helloasso.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.helloasso.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.helloasso.name⟩, locale: i18n_locale:⟨en⟩, text: "HelloAsso", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("HelloAsso"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.helloasso.description⟩) THEN (
    CREATE i18n_key:⟨connect.helloasso.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "helloasso.description", full_key: "connect.helloasso.description", description: "Description du connecteur helloasso", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.helloasso.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.helloasso.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.helloasso.description⟩, locale: i18n_locale:⟨fr⟩, text: "Formulaires, commandes, articles vendus, paiements, paiement Checkout et annuaire des associations de HelloAsso.", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Formulaires, commandes, articles vendus, paiements, paiement Checkout et annuaire des associations de HelloAsso."), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.helloasso.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.helloasso.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.helloasso.description⟩, locale: i18n_locale:⟨en⟩, text: "Forms, orders, sold items, payments, Checkout and the organization directory of HelloAsso.", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Formulaires, commandes, articles vendus, paiements, paiement Checkout et annuaire des associations de HelloAsso."), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.helloasso.notifications⟩) THEN (
    CREATE i18n_key:⟨connect.helloasso.notifications⟩ CONTENT { namespace: i18n_namespace:connect, name: "helloasso.notifications", full_key: "connect.helloasso.notifications", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.helloasso.notifications", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.helloasso.notifications", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.helloasso.notifications⟩, locale: i18n_locale:⟨fr⟩, text: "Notification HelloAsso", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Notification HelloAsso"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.helloasso.notifications", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.helloasso.notifications", "en", "installation"] CONTENT { key: i18n_key:⟨connect.helloasso.notifications⟩, locale: i18n_locale:⟨en⟩, text: "HelloAsso notification", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Notification HelloAsso"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.spendesk.name⟩) THEN (
    CREATE i18n_key:⟨connect.spendesk.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "spendesk.name", full_key: "connect.spendesk.name", description: "Nom du connecteur spendesk", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.spendesk.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.spendesk.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.spendesk.name⟩, locale: i18n_locale:⟨fr⟩, text: "Spendesk", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Spendesk"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.spendesk.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.spendesk.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.spendesk.name⟩, locale: i18n_locale:⟨en⟩, text: "Spendesk", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Spendesk"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.spendesk.description⟩) THEN (
    CREATE i18n_key:⟨connect.spendesk.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "spendesk.description", full_key: "connect.spendesk.description", description: "Description du connecteur spendesk", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.spendesk.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.spendesk.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.spendesk.description⟩, locale: i18n_locale:⟨fr⟩, text: "Pièces de dépense, règlements, fournisseurs, factures, bons de commande, contrats, cartes, plan comptable et utilisateurs de Spendesk.", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Pièces de dépense, règlements, fournisseurs, factures, bons de commande, contrats, cartes, plan comptable et utilisateurs de Spendesk."), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.spendesk.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.spendesk.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.spendesk.description⟩, locale: i18n_locale:⟨en⟩, text: "Payables, settlements, suppliers, invoices, purchase orders, contracts, cards, chart of accounts and users of Spendesk.", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Pièces de dépense, règlements, fournisseurs, factures, bons de commande, contrats, cartes, plan comptable et utilisateurs de Spendesk."), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.swan.name⟩) THEN (
    CREATE i18n_key:⟨connect.swan.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "swan.name", full_key: "connect.swan.name", description: "Nom du connecteur swan", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.swan.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.swan.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.swan.name⟩, locale: i18n_locale:⟨fr⟩, text: "Swan", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Swan"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.swan.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.swan.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.swan.name⟩, locale: i18n_locale:⟨en⟩, text: "Swan", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Swan"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.swan.description⟩) THEN (
    CREATE i18n_key:⟨connect.swan.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "swan.description", full_key: "connect.swan.description", description: "Description du connecteur swan", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.swan.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.swan.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.swan.description⟩, locale: i18n_locale:⟨fr⟩, text: "Banque Swan (API Partner) : comptes et IBAN, titulaires et entrées en relation, membres, cartes, virements et ordres permanents, prélèvements et mandats, encaissements, consentements, exports. Environnement de production ou bac à sable choisi par la connexion.", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Banque Swan (API Partner) : comptes et IBAN, titulaires et entrées en relation, membres, cartes, virements et ordres permanents, prélèvements et mandats, encaissements, consentements, exports. Environnement de production ou bac à sable choisi par la connexion."), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.swan.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.swan.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.swan.description⟩, locale: i18n_locale:⟨en⟩, text: "Swan banking (Partner API): accounts and IBANs, account holders and onboardings, memberships, cards, credit transfers and standing orders, direct debits and mandates, merchant payments, consents, exports. Live or sandbox environment chosen by the connection.", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Banque Swan (API Partner) : comptes et IBAN, titulaires et entrées en relation, membres, cartes, virements et ordres permanents, prélèvements et mandats, encaissements, consentements, exports. Environnement de production ou bac à sable choisi par la connexion."), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.swan.events⟩) THEN (
    CREATE i18n_key:⟨connect.swan.events⟩ CONTENT { namespace: i18n_namespace:connect, name: "swan.events", full_key: "connect.swan.events", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.swan.events", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.swan.events", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.swan.events⟩, locale: i18n_locale:⟨fr⟩, text: "Événement Swan", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement Swan"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.swan.events", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.swan.events", "en", "installation"] CONTENT { key: i18n_key:⟨connect.swan.events⟩, locale: i18n_locale:⟨en⟩, text: "Swan event", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement Swan"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.evoliz.name⟩) THEN (
    CREATE i18n_key:⟨connect.evoliz.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "evoliz.name", full_key: "connect.evoliz.name", description: "Nom du connecteur evoliz", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.evoliz.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.evoliz.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.evoliz.name⟩, locale: i18n_locale:⟨fr⟩, text: "Evoliz", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Evoliz"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.evoliz.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.evoliz.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.evoliz.name⟩, locale: i18n_locale:⟨en⟩, text: "Evoliz", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Evoliz"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.evoliz.description⟩) THEN (
    CREATE i18n_key:⟨connect.evoliz.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "evoliz.description", full_key: "connect.evoliz.description", description: "Description du connecteur evoliz", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.evoliz.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.evoliz.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.evoliz.description⟩, locale: i18n_locale:⟨fr⟩, text: "Facturation Evoliz : clients, devis, commandes, factures, avoirs, acomptes, paiements, achats, banque, caisses, journaux comptables et facturation électronique.", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Facturation Evoliz : clients, devis, commandes, factures, avoirs, acomptes, paiements, achats, banque, caisses, journaux comptables et facturation électronique."), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.evoliz.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.evoliz.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.evoliz.description⟩, locale: i18n_locale:⟨en⟩, text: "Evoliz invoicing: clients, quotes, orders, invoices, credit notes, advances, payments, purchases, banking, cash registers, accounting journals and electronic invoicing.", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Facturation Evoliz : clients, devis, commandes, factures, avoirs, acomptes, paiements, achats, banque, caisses, journaux comptables et facturation électronique."), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.alma.name⟩) THEN (
    CREATE i18n_key:⟨connect.alma.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "alma.name", full_key: "connect.alma.name", description: "Nom du connecteur alma", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.alma.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.alma.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.alma.name⟩, locale: i18n_locale:⟨fr⟩, text: "Alma", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Alma"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.alma.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.alma.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.alma.name⟩, locale: i18n_locale:⟨en⟩, text: "Alma", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Alma"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.alma.description⟩) THEN (
    CREATE i18n_key:⟨connect.alma.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "alma.description", full_key: "connect.alma.description", description: "Description du connecteur alma", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.alma.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.alma.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.alma.description⟩, locale: i18n_locale:⟨fr⟩, text: "Paiement en plusieurs fois et différé Alma : paiements, remboursements, éligibilité d'un achat, commandes et mouvements du solde.", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Paiement en plusieurs fois et différé Alma : paiements, remboursements, éligibilité d'un achat, commandes et mouvements du solde."), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.alma.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.alma.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.alma.description⟩, locale: i18n_locale:⟨en⟩, text: "Alma instalment and deferred payment: payments, refunds, purchase eligibility, orders and balance transactions.", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Paiement en plusieurs fois et différé Alma : paiements, remboursements, éligibilité d'un achat, commandes et mouvements du solde."), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.inpi_rne.name⟩) THEN (
    CREATE i18n_key:⟨connect.inpi_rne.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "inpi_rne.name", full_key: "connect.inpi_rne.name", description: "Nom du connecteur inpi_rne", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.inpi_rne.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.inpi_rne.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.inpi_rne.name⟩, locale: i18n_locale:⟨fr⟩, text: "INPI — Registre national des entreprises", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("INPI — Registre national des entreprises"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.inpi_rne.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.inpi_rne.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.inpi_rne.name⟩, locale: i18n_locale:⟨en⟩, text: "INPI — French national business register", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("INPI — Registre national des entreprises"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.inpi_rne.description⟩) THEN (
    CREATE i18n_key:⟨connect.inpi_rne.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "inpi_rne.description", full_key: "connect.inpi_rne.description", description: "Description du connecteur inpi_rne", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.inpi_rne.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.inpi_rne.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.inpi_rne.description⟩, locale: i18n_locale:⟨fr⟩, text: "Registre national des entreprises de l'INPI, en lecture : entreprises, modifications entre deux dates, actes et comptes annuels.", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Registre national des entreprises de l'INPI, en lecture : entreprises, modifications entre deux dates, actes et comptes annuels."), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.inpi_rne.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.inpi_rne.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.inpi_rne.description⟩, locale: i18n_locale:⟨en⟩, text: "French national business register of INPI, read only: companies, changes between two dates, deeds and annual accounts.", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Registre national des entreprises de l'INPI, en lecture : entreprises, modifications entre deux dates, actes et comptes annuels."), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.chorus_pro.name⟩) THEN (
    CREATE i18n_key:⟨connect.chorus_pro.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "chorus_pro.name", full_key: "connect.chorus_pro.name", description: "Nom du connecteur chorus_pro", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.chorus_pro.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.chorus_pro.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.chorus_pro.name⟩, locale: i18n_locale:⟨fr⟩, text: "Chorus Pro", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Chorus Pro"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.chorus_pro.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.chorus_pro.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.chorus_pro.name⟩, locale: i18n_locale:⟨en⟩, text: "Chorus Pro", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Chorus Pro"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.chorus_pro.description⟩) THEN (
    CREATE i18n_key:⟨connect.chorus_pro.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "chorus_pro.description", full_key: "connect.chorus_pro.description", description: "Description du connecteur chorus_pro", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.chorus_pro.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.chorus_pro.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.chorus_pro.description⟩, locale: i18n_locale:⟨fr⟩, text: "Factures adressées au secteur public par Chorus Pro (AIFE) : dépôt, soumission, recherche, consultation, téléchargement et traitement des factures.", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Factures adressées au secteur public par Chorus Pro (AIFE) : dépôt, soumission, recherche, consultation, téléchargement et traitement des factures."), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.chorus_pro.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.chorus_pro.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.chorus_pro.description⟩, locale: i18n_locale:⟨en⟩, text: "Invoices sent to the French public sector through Chorus Pro (AIFE): deposit, submission, search, consultation, download and processing of invoices.", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Factures adressées au secteur public par Chorus Pro (AIFE) : dépôt, soumission, recherche, consultation, téléchargement et traitement des factures."), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.bridge.name⟩) THEN (
    CREATE i18n_key:⟨connect.bridge.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "bridge.name", full_key: "connect.bridge.name", description: "Nom du connecteur bridge", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.bridge.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.bridge.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.bridge.name⟩, locale: i18n_locale:⟨fr⟩, text: "Bridge", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Bridge"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.bridge.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.bridge.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.bridge.name⟩, locale: i18n_locale:⟨en⟩, text: "Bridge", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Bridge"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.bridge.description⟩) THEN (
    CREATE i18n_key:⟨connect.bridge.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "bridge.description", full_key: "connect.bridge.description", description: "Description du connecteur bridge", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.bridge.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.bridge.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.bridge.description⟩, locale: i18n_locale:⟨fr⟩, text: "Agrégation bancaire et paiements par virement de Bridge : utilisateurs, connexions bancaires, comptes, transactions, liens et demandes de paiement, compte de paiement.", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Agrégation bancaire et paiements par virement de Bridge : utilisateurs, connexions bancaires, comptes, transactions, liens et demandes de paiement, compte de paiement."), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.bridge.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.bridge.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.bridge.description⟩, locale: i18n_locale:⟨en⟩, text: "Bridge bank aggregation and bank-transfer payments: users, bank connections, accounts, transactions, payment links and requests, payment account.", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Agrégation bancaire et paiements par virement de Bridge : utilisateurs, connexions bancaires, comptes, transactions, liens et demandes de paiement, compte de paiement."), created_at: time::now(), updated_at: time::now() }
) END;

-- Lot C7 (BTP et comptabilité) : catégorie « construction », procore, inqom

IF !record::exists(i18n_key:⟨connect.category.construction⟩) THEN (
    CREATE i18n_key:⟨connect.category.construction⟩ CONTENT { namespace: i18n_namespace:connect, name: "category.construction", full_key: "connect.category.construction", description: "Catégorie de connecteurs", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.category.construction", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.category.construction", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.category.construction⟩, locale: i18n_locale:⟨fr⟩, text: "BTP et gestion de chantier", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("BTP et gestion de chantier"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.category.construction", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.category.construction", "en", "installation"] CONTENT { key: i18n_key:⟨connect.category.construction⟩, locale: i18n_locale:⟨en⟩, text: "Construction", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("BTP et gestion de chantier"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.procore.name⟩) THEN (
    CREATE i18n_key:⟨connect.procore.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "procore.name", full_key: "connect.procore.name", description: "Nom du connecteur procore", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.procore.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.procore.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.procore.name⟩, locale: i18n_locale:⟨fr⟩, text: "Procore", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Procore"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.procore.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.procore.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.procore.name⟩, locale: i18n_locale:⟨en⟩, text: "Procore", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Procore"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.procore.description⟩) THEN (
    CREATE i18n_key:⟨connect.procore.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "procore.description", full_key: "connect.procore.description", description: "Description du connecteur procore", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.procore.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.procore.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.procore.description⟩, locale: i18n_locale:⟨fr⟩, text: "Gestion de chantier de Procore : projets, annuaire de l'entreprise et du projet, documents, demandes d'information (RFI), plans, observations, liste de réserves, journal de chantier, photos, tâches et budget.", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Gestion de chantier de Procore : projets, annuaire de l'entreprise et du projet, documents, demandes d'information (RFI), plans, observations, liste de réserves, journal de chantier, photos, tâches et budget."), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.procore.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.procore.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.procore.description⟩, locale: i18n_locale:⟨en⟩, text: "Procore construction management: projects, company and project directory, documents, RFIs, drawings, observations, punch list, daily log, photos, tasks and budget.", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Gestion de chantier de Procore : projets, annuaire de l'entreprise et du projet, documents, demandes d'information (RFI), plans, observations, liste de réserves, journal de chantier, photos, tâches et budget."), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.inqom.name⟩) THEN (
    CREATE i18n_key:⟨connect.inqom.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "inqom.name", full_key: "connect.inqom.name", description: "Nom du connecteur inqom", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.inqom.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.inqom.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.inqom.name⟩, locale: i18n_locale:⟨fr⟩, text: "Inqom", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Inqom"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.inqom.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.inqom.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.inqom.name⟩, locale: i18n_locale:⟨en⟩, text: "Inqom", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Inqom"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.inqom.description⟩) THEN (
    CREATE i18n_key:⟨connect.inqom.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "inqom.description", full_key: "connect.inqom.description", description: "Description du connecteur inqom", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.inqom.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.inqom.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.inqom.description⟩, locale: i18n_locale:⟨fr⟩, text: "Comptabilité d'Inqom : comptes, journaux, exercices, écritures, lignes d'écriture, balances et lettrages d'un dossier ; cabinets, dossiers comptables, dossier permanent, utilisateurs et affectations.", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Comptabilité d'Inqom : comptes, journaux, exercices, écritures, lignes d'écriture, balances et lettrages d'un dossier ; cabinets, dossiers comptables, dossier permanent, utilisateurs et affectations."), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.inqom.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.inqom.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.inqom.description⟩, locale: i18n_locale:⟨en⟩, text: "Inqom accounting: accounts, journals, accounting periods, entries, entry lines, balances and letterings of a dossier; accounting firms, accounting folders, permanent file, users and assignments.", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Comptabilité d'Inqom : comptes, journaux, exercices, écritures, lignes d'écriture, balances et lettrages d'un dossier ; cabinets, dossiers comptables, dossier permanent, utilisateurs et affectations."), created_at: time::now(), updated_at: time::now() }
) END;

-- Lot C7 bis (commerce et logistique) : catégories « logistics » et « events », sendcloud, boxtal,
-- weezevent

IF !record::exists(i18n_key:⟨connect.category.logistics⟩) THEN (
    CREATE i18n_key:⟨connect.category.logistics⟩ CONTENT { namespace: i18n_namespace:connect, name: "category.logistics", full_key: "connect.category.logistics", description: "Catégorie de connecteurs", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.category.logistics", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.category.logistics", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.category.logistics⟩, locale: i18n_locale:⟨fr⟩, text: "Logistique et expédition", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Logistique et expédition"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.category.logistics", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.category.logistics", "en", "installation"] CONTENT { key: i18n_key:⟨connect.category.logistics⟩, locale: i18n_locale:⟨en⟩, text: "Logistics and shipping", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Logistique et expédition"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.category.events⟩) THEN (
    CREATE i18n_key:⟨connect.category.events⟩ CONTENT { namespace: i18n_namespace:connect, name: "category.events", full_key: "connect.category.events", description: "Catégorie de connecteurs", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.category.events", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.category.events", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.category.events⟩, locale: i18n_locale:⟨fr⟩, text: "Événementiel et billetterie", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événementiel et billetterie"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.category.events", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.category.events", "en", "installation"] CONTENT { key: i18n_key:⟨connect.category.events⟩, locale: i18n_locale:⟨en⟩, text: "Events and ticketing", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événementiel et billetterie"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.sendcloud.name⟩) THEN (
    CREATE i18n_key:⟨connect.sendcloud.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "sendcloud.name", full_key: "connect.sendcloud.name", description: "Nom du connecteur sendcloud", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.sendcloud.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.sendcloud.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.sendcloud.name⟩, locale: i18n_locale:⟨fr⟩, text: "Sendcloud", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Sendcloud"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.sendcloud.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.sendcloud.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.sendcloud.name⟩, locale: i18n_locale:⟨en⟩, text: "Sendcloud", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Sendcloud"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.sendcloud.description⟩) THEN (
    CREATE i18n_key:⟨connect.sendcloud.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "sendcloud.description", full_key: "connect.sendcloud.description", description: "Description du connecteur sendcloud", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.sendcloud.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.sendcloud.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.sendcloud.description⟩, locale: i18n_locale:⟨fr⟩, text: "Expédition par Sendcloud : expéditions et étiquettes, retours, enlèvements, points relais, commandes, options et tarifs d'expédition, règles, contrats transporteurs, factures et tickets d'assistance.", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Expédition par Sendcloud : expéditions et étiquettes, retours, enlèvements, points relais, commandes, options et tarifs d'expédition, règles, contrats transporteurs, factures et tickets d'assistance."), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.sendcloud.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.sendcloud.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.sendcloud.description⟩, locale: i18n_locale:⟨en⟩, text: "Shipping with Sendcloud: shipments and labels, returns, pickups, service points, orders, shipping options and prices, rules, carrier contracts, invoices and support tickets.", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Expédition par Sendcloud : expéditions et étiquettes, retours, enlèvements, points relais, commandes, options et tarifs d'expédition, règles, contrats transporteurs, factures et tickets d'assistance."), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.sendcloud.events⟩) THEN (
    CREATE i18n_key:⟨connect.sendcloud.events⟩ CONTENT { namespace: i18n_namespace:connect, name: "sendcloud.events", full_key: "connect.sendcloud.events", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.sendcloud.events", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.sendcloud.events", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.sendcloud.events⟩, locale: i18n_locale:⟨fr⟩, text: "Événements de Sendcloud (webhook : colis, intégration, retours)", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événements de Sendcloud (webhook : colis, intégration, retours)"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.sendcloud.events", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.sendcloud.events", "en", "installation"] CONTENT { key: i18n_key:⟨connect.sendcloud.events⟩, locale: i18n_locale:⟨en⟩, text: "Sendcloud events (webhook: parcels, integration, returns)", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événements de Sendcloud (webhook : colis, intégration, retours)"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.boxtal.name⟩) THEN (
    CREATE i18n_key:⟨connect.boxtal.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "boxtal.name", full_key: "connect.boxtal.name", description: "Nom du connecteur boxtal", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.boxtal.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.boxtal.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.boxtal.name⟩, locale: i18n_locale:⟨fr⟩, text: "Boxtal", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Boxtal"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.boxtal.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.boxtal.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.boxtal.name⟩, locale: i18n_locale:⟨en⟩, text: "Boxtal", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Boxtal"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.boxtal.description⟩) THEN (
    CREATE i18n_key:⟨connect.boxtal.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "boxtal.description", full_key: "connect.boxtal.description", description: "Description du connecteur boxtal", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.boxtal.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.boxtal.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.boxtal.description⟩, locale: i18n_locale:⟨fr⟩, text: "Expédition par Boxtal (API v3) : points de proximité, commandes d'expédition, suivi des colis et documents d'expédition.", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Expédition par Boxtal (API v3) : points de proximité, commandes d'expédition, suivi des colis et documents d'expédition."), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.boxtal.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.boxtal.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.boxtal.description⟩, locale: i18n_locale:⟨en⟩, text: "Shipping with Boxtal (API v3): parcel points, shipping orders, parcel tracking and shipping documents.", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Expédition par Boxtal (API v3) : points de proximité, commandes d'expédition, suivi des colis et documents d'expédition."), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.weezevent.name⟩) THEN (
    CREATE i18n_key:⟨connect.weezevent.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "weezevent.name", full_key: "connect.weezevent.name", description: "Nom du connecteur weezevent", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.weezevent.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.weezevent.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.weezevent.name⟩, locale: i18n_locale:⟨fr⟩, text: "Weezevent", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Weezevent"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.weezevent.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.weezevent.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.weezevent.name⟩, locale: i18n_locale:⟨en⟩, text: "Weezevent", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Weezevent"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.weezevent.description⟩) THEN (
    CREATE i18n_key:⟨connect.weezevent.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "weezevent.description", full_key: "connect.weezevent.description", description: "Description du connecteur weezevent", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.weezevent.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.weezevent.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.weezevent.description⟩, locale: i18n_locale:⟨fr⟩, text: "Événements Weezevent : billetterie WeezTicket (événements, tarifs, participants, commandes, codes promotionnels), contrôle d'accès WeezAccess et paiement sans espèces WeezPay (produits, porte-monnaie, rechargements, transactions).", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événements Weezevent : billetterie WeezTicket (événements, tarifs, participants, commandes, codes promotionnels), contrôle d'accès WeezAccess et paiement sans espèces WeezPay (produits, porte-monnaie, rechargements, transactions)."), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.weezevent.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.weezevent.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.weezevent.description⟩, locale: i18n_locale:⟨en⟩, text: "Weezevent events: WeezTicket ticketing (events, rates, attendees, orders, promo codes), WeezAccess access control and WeezPay cashless payment (products, wallets, top-ups, transactions).", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événements Weezevent : billetterie WeezTicket (événements, tarifs, participants, commandes, codes promotionnels), contrôle d'accès WeezAccess et paiement sans espèces WeezPay (produits, porte-monnaie, rechargements, transactions)."), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.fintecture.name⟩) THEN (
    CREATE i18n_key:⟨connect.fintecture.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "fintecture.name", full_key: "connect.fintecture.name", description: "Nom du connecteur fintecture", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.fintecture.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.fintecture.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.fintecture.name⟩, locale: i18n_locale:⟨fr⟩, text: "Fintecture", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Fintecture"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.fintecture.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.fintecture.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.fintecture.name⟩, locale: i18n_locale:⟨en⟩, text: "Fintecture", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Fintecture"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.fintecture.description⟩) THEN (
    CREATE i18n_key:⟨connect.fintecture.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "fintecture.description", full_key: "connect.fintecture.description", description: "Description du connecteur fintecture", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.fintecture.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.fintecture.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.fintecture.description⟩, locale: i18n_locale:⟨fr⟩, text: "Paiement par virement Fintecture : sessions de paiement, demandes de paiement, remboursements, reversements et transactions.", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Paiement par virement Fintecture : sessions de paiement, demandes de paiement, remboursements, reversements et transactions."), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.fintecture.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.fintecture.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.fintecture.description⟩, locale: i18n_locale:⟨en⟩, text: "Fintecture pay-by-bank: payment sessions, requests to pay, refunds, settlements and transactions.", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Paiement par virement Fintecture : sessions de paiement, demandes de paiement, remboursements, reversements et transactions."), created_at: time::now(), updated_at: time::now() }
) END;

-- Lot C7 ter (téléphonie et messagerie conversationnelle) : catégorie « telephony », ringover, iadvize

IF !record::exists(i18n_key:⟨connect.category.telephony⟩) THEN (
    CREATE i18n_key:⟨connect.category.telephony⟩ CONTENT { namespace: i18n_namespace:connect, name: "category.telephony", full_key: "connect.category.telephony", description: "Catégorie de connecteurs", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.category.telephony", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.category.telephony", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.category.telephony⟩, locale: i18n_locale:⟨fr⟩, text: "Téléphonie", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Téléphonie"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.category.telephony", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.category.telephony", "en", "installation"] CONTENT { key: i18n_key:⟨connect.category.telephony⟩, locale: i18n_locale:⟨en⟩, text: "Telephony", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Téléphonie"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.ringover.name⟩) THEN (
    CREATE i18n_key:⟨connect.ringover.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "ringover.name", full_key: "connect.ringover.name", description: "Nom du connecteur ringover", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.ringover.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.ringover.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.ringover.name⟩, locale: i18n_locale:⟨fr⟩, text: "Ringover", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Ringover"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.ringover.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.ringover.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.ringover.name⟩, locale: i18n_locale:⟨en⟩, text: "Ringover", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Ringover"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.ringover.description⟩) THEN (
    CREATE i18n_key:⟨connect.ringover.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "ringover.description", full_key: "connect.ringover.description", description: "Description du connecteur ringover", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.ringover.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.ringover.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.ringover.description⟩, locale: i18n_locale:⟨fr⟩, text: "Téléphonie d'entreprise Ringover : équipe, utilisateurs, numéros, groupes et serveurs vocaux, journal et suivi des appels, campagnes d'appels, contacts, conversations et SMS, WhatsApp, analyses Empower des appels, réunions.", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Téléphonie d'entreprise Ringover : équipe, utilisateurs, numéros, groupes et serveurs vocaux, journal et suivi des appels, campagnes d'appels, contacts, conversations et SMS, WhatsApp, analyses Empower des appels, réunions."), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.ringover.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.ringover.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.ringover.description⟩, locale: i18n_locale:⟨en⟩, text: "Ringover business telephony: team, users, numbers, groups and IVRs, call logs and call follow-up, call campaigns, contacts, conversations and SMS, WhatsApp, Empower call analyses, meetings.", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Téléphonie d'entreprise Ringover : équipe, utilisateurs, numéros, groupes et serveurs vocaux, journal et suivi des appels, campagnes d'appels, contacts, conversations et SMS, WhatsApp, analyses Empower des appels, réunions."), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.iadvize.name⟩) THEN (
    CREATE i18n_key:⟨connect.iadvize.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "iadvize.name", full_key: "connect.iadvize.name", description: "Nom du connecteur iadvize", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.iadvize.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.iadvize.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.iadvize.name⟩, locale: i18n_locale:⟨fr⟩, text: "iAdvize", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("iAdvize"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.iadvize.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.iadvize.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.iadvize.name⟩, locale: i18n_locale:⟨en⟩, text: "iAdvize", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("iAdvize"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.iadvize.description⟩) THEN (
    CREATE i18n_key:⟨connect.iadvize.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "iadvize.description", full_key: "connect.iadvize.description", description: "Description du connecteur iadvize", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.iadvize.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.iadvize.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.iadvize.description⟩, locale: i18n_locale:⟨fr⟩, text: "Messagerie conversationnelle iAdvize (API GraphQL) : projets, conversations closes, étiquettes, conversions et visiteurs, utilisateurs et compétences, groupes et règles de distribution, campagnes d'engagement, bases de connaissances des assistants, messages sortants SMS et WhatsApp.", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Messagerie conversationnelle iAdvize (API GraphQL) : projets, conversations closes, étiquettes, conversions et visiteurs, utilisateurs et compétences, groupes et règles de distribution, campagnes d'engagement, bases de connaissances des assistants, messages sortants SMS et WhatsApp."), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.iadvize.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.iadvize.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.iadvize.description⟩, locale: i18n_locale:⟨en⟩, text: "iAdvize conversational messaging (GraphQL API): projects, closed conversations, tags, conversions and visitors, users and skills, routing groups and rules, engagement campaigns, assistant knowledge sources, outbound SMS and WhatsApp messages.", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Messagerie conversationnelle iAdvize (API GraphQL) : projets, conversations closes, étiquettes, conversions et visiteurs, utilisateurs et compétences, groupes et règles de distribution, campagnes d'engagement, bases de connaissances des assistants, messages sortants SMS et WhatsApp."), created_at: time::now(), updated_at: time::now() }
) END;

-- Lot C7 quater (hébergeurs français) : catégorie « hosting », scaleway, infomaniak, ovhcloud

IF !record::exists(i18n_key:⟨connect.category.hosting⟩) THEN (
    CREATE i18n_key:⟨connect.category.hosting⟩ CONTENT { namespace: i18n_namespace:connect, name: "category.hosting", full_key: "connect.category.hosting", description: "Catégorie de connecteurs", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.category.hosting", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.category.hosting", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.category.hosting⟩, locale: i18n_locale:⟨fr⟩, text: "Hébergement", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Hébergement"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.category.hosting", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.category.hosting", "en", "installation"] CONTENT { key: i18n_key:⟨connect.category.hosting⟩, locale: i18n_locale:⟨en⟩, text: "Hosting", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Hébergement"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.scaleway.name⟩) THEN (
    CREATE i18n_key:⟨connect.scaleway.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "scaleway.name", full_key: "connect.scaleway.name", description: "Nom du connecteur scaleway", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.scaleway.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.scaleway.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.scaleway.name⟩, locale: i18n_locale:⟨fr⟩, text: "Scaleway", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Scaleway"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.scaleway.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.scaleway.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.scaleway.name⟩, locale: i18n_locale:⟨en⟩, text: "Scaleway", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Scaleway"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.scaleway.description⟩) THEN (
    CREATE i18n_key:⟨connect.scaleway.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "scaleway.description", full_key: "connect.scaleway.description", description: "Description du connecteur scaleway", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.scaleway.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.scaleway.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.scaleway.description⟩, locale: i18n_locale:⟨fr⟩, text: "Hébergeur Scaleway : volumes et instantanés de stockage bloc, zones DNS, IAM, adresses IP privées (IPAM), clusters Kubernetes, répartiteurs de charge, bases de données gérées, catalogue d'images, passerelles publiques, registre de conteneurs, courriels transactionnels, VPC et facturation.", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Hébergeur Scaleway : volumes et instantanés de stockage bloc, zones DNS, IAM, adresses IP privées (IPAM), clusters Kubernetes, répartiteurs de charge, bases de données gérées, catalogue d'images, passerelles publiques, registre de conteneurs, courriels transactionnels, VPC et facturation."), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.scaleway.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.scaleway.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.scaleway.description⟩, locale: i18n_locale:⟨en⟩, text: "Scaleway cloud provider: block storage volumes and snapshots, DNS zones, IAM, private IP addresses (IPAM), Kubernetes clusters, load balancers, managed databases, image catalogue, public gateways, container registry, transactional email, VPC and billing.", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Hébergeur Scaleway : volumes et instantanés de stockage bloc, zones DNS, IAM, adresses IP privées (IPAM), clusters Kubernetes, répartiteurs de charge, bases de données gérées, catalogue d'images, passerelles publiques, registre de conteneurs, courriels transactionnels, VPC et facturation."), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.infomaniak.name⟩) THEN (
    CREATE i18n_key:⟨connect.infomaniak.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "infomaniak.name", full_key: "connect.infomaniak.name", description: "Nom du connecteur infomaniak", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.infomaniak.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.infomaniak.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.infomaniak.name⟩, locale: i18n_locale:⟨fr⟩, text: "Infomaniak", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Infomaniak"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.infomaniak.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.infomaniak.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.infomaniak.name⟩, locale: i18n_locale:⟨en⟩, text: "Infomaniak", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Infomaniak"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.infomaniak.description⟩) THEN (
    CREATE i18n_key:⟨connect.infomaniak.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "infomaniak.description", full_key: "connect.infomaniak.description", description: "Description du connecteur infomaniak", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.infomaniak.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.infomaniak.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.infomaniak.description⟩, locale: i18n_locale:⟨fr⟩, text: "Hébergeur Infomaniak : comptes, équipes et profil, noms de domaine, zones DNS, service de courrier (boîtes, alias, transferts, redirections, listes de diffusion), hébergement web, Public Cloud (projets, bases de données, Kubernetes, stockage objet) et Swiss Backup.", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Hébergeur Infomaniak : comptes, équipes et profil, noms de domaine, zones DNS, service de courrier (boîtes, alias, transferts, redirections, listes de diffusion), hébergement web, Public Cloud (projets, bases de données, Kubernetes, stockage objet) et Swiss Backup."), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.infomaniak.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.infomaniak.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.infomaniak.description⟩, locale: i18n_locale:⟨en⟩, text: "Infomaniak hosting provider: accounts, teams and profile, domain names, DNS zones, mail service (mailboxes, aliases, forwarding, redirections, mailing lists), web hosting, Public Cloud (projects, databases, Kubernetes, object storage) and Swiss Backup.", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Hébergeur Infomaniak : comptes, équipes et profil, noms de domaine, zones DNS, service de courrier (boîtes, alias, transferts, redirections, listes de diffusion), hébergement web, Public Cloud (projets, bases de données, Kubernetes, stockage objet) et Swiss Backup."), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.ovhcloud.name⟩) THEN (
    CREATE i18n_key:⟨connect.ovhcloud.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "ovhcloud.name", full_key: "connect.ovhcloud.name", description: "Nom du connecteur ovhcloud", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.ovhcloud.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.ovhcloud.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.ovhcloud.name⟩, locale: i18n_locale:⟨fr⟩, text: "OVHcloud", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("OVHcloud"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.ovhcloud.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.ovhcloud.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.ovhcloud.name⟩, locale: i18n_locale:⟨en⟩, text: "OVHcloud", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("OVHcloud"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.ovhcloud.description⟩) THEN (
    CREATE i18n_key:⟨connect.ovhcloud.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "ovhcloud.description", full_key: "connect.ovhcloud.description", description: "Description du connecteur ovhcloud", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.ovhcloud.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.ovhcloud.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.ovhcloud.description⟩, locale: i18n_locale:⟨fr⟩, text: "Hébergeur OVHcloud (API v1, Europe) : noms de domaine, contacts et serveurs de noms, zones DNS (enregistrements, redirections, DynHost, DNSSEC, historique) et serveurs privés virtuels (VPS : disques, adresses IP, instantanés, sauvegardes).", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Hébergeur OVHcloud (API v1, Europe) : noms de domaine, contacts et serveurs de noms, zones DNS (enregistrements, redirections, DynHost, DNSSEC, historique) et serveurs privés virtuels (VPS : disques, adresses IP, instantanés, sauvegardes)."), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.ovhcloud.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.ovhcloud.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.ovhcloud.description⟩, locale: i18n_locale:⟨en⟩, text: "OVHcloud hosting provider (API v1, Europe): domain names, contacts and name servers, DNS zones (records, redirections, DynHost, DNSSEC, history) and virtual private servers (VPS: disks, IP addresses, snapshots, backups).", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Hébergeur OVHcloud (API v1, Europe) : noms de domaine, contacts et serveurs de noms, zones DNS (enregistrements, redirections, DynHost, DNSSEC, historique) et serveurs privés virtuels (VPS : disques, adresses IP, instantanés, sauvegardes)."), created_at: time::now(), updated_at: time::now() }
) END;

-- Lot C7 quinquies (relation client et communication) : agorapulse, mailjet, front

IF !record::exists(i18n_key:⟨connect.agorapulse.name⟩) THEN (
    CREATE i18n_key:⟨connect.agorapulse.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "agorapulse.name", full_key: "connect.agorapulse.name", description: "Nom du connecteur agorapulse", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.agorapulse.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.agorapulse.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.agorapulse.name⟩, locale: i18n_locale:⟨fr⟩, text: "Agorapulse", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Agorapulse"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.agorapulse.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.agorapulse.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.agorapulse.name⟩, locale: i18n_locale:⟨en⟩, text: "Agorapulse", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Agorapulse"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.agorapulse.description⟩) THEN (
    CREATE i18n_key:⟨connect.agorapulse.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "agorapulse.description", full_key: "connect.agorapulse.description", description: "Description du connecteur agorapulse", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.agorapulse.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.agorapulse.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.agorapulse.description⟩, locale: i18n_locale:⟨fr⟩, text: "Gestion des réseaux sociaux Agorapulse : organisations, espaces de travail et profils, rapports d'audience et de contenu, publications programmées, boîte de réception (commentaires, messages, règles de modération) et veille.", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Gestion des réseaux sociaux Agorapulse : organisations, espaces de travail et profils, rapports d'audience et de contenu, publications programmées, boîte de réception (commentaires, messages, règles de modération) et veille."), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.agorapulse.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.agorapulse.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.agorapulse.description⟩, locale: i18n_locale:⟨en⟩, text: "Agorapulse social media management: organizations, workspaces and profiles, audience and content reports, scheduled publishing, inbox (comments, messages, moderation rules) and listening.", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Gestion des réseaux sociaux Agorapulse : organisations, espaces de travail et profils, rapports d'audience et de contenu, publications programmées, boîte de réception (commentaires, messages, règles de modération) et veille."), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.mailjet.name⟩) THEN (
    CREATE i18n_key:⟨connect.mailjet.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "mailjet.name", full_key: "connect.mailjet.name", description: "Nom du connecteur mailjet", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.mailjet.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.mailjet.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.mailjet.name⟩, locale: i18n_locale:⟨fr⟩, text: "Mailjet", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Mailjet"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.mailjet.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.mailjet.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.mailjet.name⟩, locale: i18n_locale:⟨en⟩, text: "Mailjet", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Mailjet"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.mailjet.description⟩) THEN (
    CREATE i18n_key:⟨connect.mailjet.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "mailjet.description", full_key: "connect.mailjet.description", description: "Description du connecteur mailjet", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.mailjet.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.mailjet.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.mailjet.description⟩, locale: i18n_locale:⟨fr⟩, text: "Courriel Mailjet : envoi (Send API), messages envoyés et événements, statistiques, contacts, listes, propriétés et segments, gabarits, campagnes, expéditeurs et domaines.", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Courriel Mailjet : envoi (Send API), messages envoyés et événements, statistiques, contacts, listes, propriétés et segments, gabarits, campagnes, expéditeurs et domaines."), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.mailjet.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.mailjet.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.mailjet.description⟩, locale: i18n_locale:⟨en⟩, text: "Mailjet email: sending (Send API), sent messages and events, statistics, contacts, lists, properties and segments, templates, campaigns, senders and domains.", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Courriel Mailjet : envoi (Send API), messages envoyés et événements, statistiques, contacts, listes, propriétés et segments, gabarits, campagnes, expéditeurs et domaines."), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.front.name⟩) THEN (
    CREATE i18n_key:⟨connect.front.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "front.name", full_key: "connect.front.name", description: "Nom du connecteur front", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.front.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.front.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.front.name⟩, locale: i18n_locale:⟨fr⟩, text: "Front", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Front"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.front.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.front.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.front.name⟩, locale: i18n_locale:⟨en⟩, text: "Front", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Front"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.front.description⟩) THEN (
    CREATE i18n_key:⟨connect.front.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "front.description", full_key: "connect.front.description", description: "Description du connecteur front", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.front.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.front.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.front.description⟩, locale: i18n_locale:⟨fr⟩, text: "Boîte de réception partagée Front : conversations, messages, brouillons et commentaires, contacts et comptes, boîtes et canaux, base de connaissances, gabarits et signatures, équipe, étiquettes, règles et rapports d'activité.", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Boîte de réception partagée Front : conversations, messages, brouillons et commentaires, contacts et comptes, boîtes et canaux, base de connaissances, gabarits et signatures, équipe, étiquettes, règles et rapports d'activité."), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.front.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.front.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.front.description⟩, locale: i18n_locale:⟨en⟩, text: "Front shared inbox: conversations, messages, drafts and comments, contacts and accounts, inboxes and channels, knowledge base, templates and signatures, team, tags, rules and analytics reports.", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Boîte de réception partagée Front : conversations, messages, brouillons et commentaires, contacts et comptes, boîtes et canaux, base de connaissances, gabarits et signatures, équipe, étiquettes, règles et rapports d'activité."), created_at: time::now(), updated_at: time::now() }
) END;

-- Lot C7 sexies (prospection et recherche) : lemlist, algolia

IF !record::exists(i18n_key:⟨connect.lemlist.name⟩) THEN (
    CREATE i18n_key:⟨connect.lemlist.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "lemlist.name", full_key: "connect.lemlist.name", description: "Nom du connecteur lemlist", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.lemlist.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.lemlist.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.lemlist.name⟩, locale: i18n_locale:⟨fr⟩, text: "lemlist", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("lemlist"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.lemlist.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.lemlist.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.lemlist.name⟩, locale: i18n_locale:⟨en⟩, text: "lemlist", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("lemlist"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.lemlist.description⟩) THEN (
    CREATE i18n_key:⟨connect.lemlist.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "lemlist.description", full_key: "connect.lemlist.description", description: "Description du connecteur lemlist", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.lemlist.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.lemlist.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.lemlist.description⟩, locale: i18n_locale:⟨fr⟩, text: "Prospection multicanale lemlist : campagnes, séquences et leurs étapes, prospects, contacts et entreprises, boîte de réception (courriel, LinkedIn, WhatsApp, SMS), tâches, désabonnements, enrichissement, agents de signaux, base de prospection et délivrabilité.", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Prospection multicanale lemlist : campagnes, séquences et leurs étapes, prospects, contacts et entreprises, boîte de réception (courriel, LinkedIn, WhatsApp, SMS), tâches, désabonnements, enrichissement, agents de signaux, base de prospection et délivrabilité."), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.lemlist.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.lemlist.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.lemlist.description⟩, locale: i18n_locale:⟨en⟩, text: "lemlist multichannel outreach: campaigns, sequences and their steps, leads, contacts and companies, inbox (email, LinkedIn, WhatsApp, SMS), tasks, unsubscribes, enrichment, signal agents, people database and deliverability.", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Prospection multicanale lemlist : campagnes, séquences et leurs étapes, prospects, contacts et entreprises, boîte de réception (courriel, LinkedIn, WhatsApp, SMS), tâches, désabonnements, enrichissement, agents de signaux, base de prospection et délivrabilité."), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.algolia.name⟩) THEN (
    CREATE i18n_key:⟨connect.algolia.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "algolia.name", full_key: "connect.algolia.name", description: "Nom du connecteur algolia", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.algolia.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.algolia.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.algolia.name⟩, locale: i18n_locale:⟨fr⟩, text: "Algolia", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Algolia"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.algolia.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.algolia.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.algolia.name⟩, locale: i18n_locale:⟨en⟩, text: "Algolia", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Algolia"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.algolia.description⟩) THEN (
    CREATE i18n_key:⟨connect.algolia.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "algolia.description", full_key: "connect.algolia.description", description: "Description du connecteur algolia", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.algolia.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.algolia.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.algolia.description⟩, locale: i18n_locale:⟨fr⟩, text: "Recherche hébergée Algolia (API Search et Recommend) : recherche dans les index, enregistrements, index et leurs réglages, synonymes, règles, dictionnaires et recommandations.", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Recherche hébergée Algolia (API Search et Recommend) : recherche dans les index, enregistrements, index et leurs réglages, synonymes, règles, dictionnaires et recommandations."), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.algolia.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.algolia.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.algolia.description⟩, locale: i18n_locale:⟨en⟩, text: "Algolia hosted search (Search and Recommend APIs): index search, records, indices and their settings, synonyms, rules, dictionaries and recommendations.", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Recherche hébergée Algolia (API Search et Recommend) : recherche dans les index, enregistrements, index et leurs réglages, synonymes, règles, dictionnaires et recommandations."), created_at: time::now(), updated_at: time::now() }
) END;

-- Lot C7 septies (webinaires et commerce de gros) : livestorm, ankorstore

IF !record::exists(i18n_key:⟨connect.livestorm.name⟩) THEN (
    CREATE i18n_key:⟨connect.livestorm.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "livestorm.name", full_key: "connect.livestorm.name", description: "Nom du connecteur livestorm", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.livestorm.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.livestorm.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.livestorm.name⟩, locale: i18n_locale:⟨fr⟩, text: "Livestorm", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Livestorm"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.livestorm.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.livestorm.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.livestorm.name⟩, locale: i18n_locale:⟨en⟩, text: "Livestorm", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Livestorm"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.livestorm.description⟩) THEN (
    CREATE i18n_key:⟨connect.livestorm.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "livestorm.description", full_key: "connect.livestorm.description", description: "Description du connecteur livestorm", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.livestorm.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.livestorm.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.livestorm.description⟩, locale: i18n_locale:⟨fr⟩, text: "Webinaires et réunions en ligne Livestorm : événements, sessions, participants et inscriptions, messages, questions, enregistrements et membres de l'équipe.", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Webinaires et réunions en ligne Livestorm : événements, sessions, participants et inscriptions, messages, questions, enregistrements et membres de l'équipe."), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.livestorm.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.livestorm.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.livestorm.description⟩, locale: i18n_locale:⟨en⟩, text: "Livestorm webinars and online meetings: events, sessions, participants and registrations, chat messages, questions, recordings and team members.", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Webinaires et réunions en ligne Livestorm : événements, sessions, participants et inscriptions, messages, questions, enregistrements et membres de l'équipe."), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.ankorstore.name⟩) THEN (
    CREATE i18n_key:⟨connect.ankorstore.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "ankorstore.name", full_key: "connect.ankorstore.name", description: "Nom du connecteur ankorstore", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.ankorstore.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.ankorstore.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.ankorstore.name⟩, locale: i18n_locale:⟨fr⟩, text: "Ankorstore", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Ankorstore"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.ankorstore.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.ankorstore.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.ankorstore.name⟩, locale: i18n_locale:⟨en⟩, text: "Ankorstore", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Ankorstore"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.ankorstore.description⟩) THEN (
    CREATE i18n_key:⟨connect.ankorstore.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "ankorstore.description", full_key: "connect.ankorstore.description", description: "Description du connecteur ankorstore", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.ankorstore.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.ankorstore.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.ankorstore.description⟩, locale: i18n_locale:⟨fr⟩, text: "Place de marché de gros Ankorstore, côté marque : produits et variantes, prix, stocks, imports, commandes, expéditions, codes promotionnels et versements.", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Place de marché de gros Ankorstore, côté marque : produits et variantes, prix, stocks, imports, commandes, expéditions, codes promotionnels et versements."), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.ankorstore.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.ankorstore.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.ankorstore.description⟩, locale: i18n_locale:⟨en⟩, text: "Ankorstore wholesale marketplace, brand side: products and variants, prices, stock, imports, orders, shipping, promo codes and payouts.", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Place de marché de gros Ankorstore, côté marque : produits et variantes, prix, stocks, imports, commandes, expéditions, codes promotionnels et versements."), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.ankorstore.events⟩) THEN (
    CREATE i18n_key:⟨connect.ankorstore.events⟩ CONTENT { namespace: i18n_namespace:connect, name: "ankorstore.events", full_key: "connect.ankorstore.events", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.ankorstore.events", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.ankorstore.events", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.ankorstore.events⟩, locale: i18n_locale:⟨fr⟩, text: "Événement Ankorstore", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement Ankorstore"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.ankorstore.events", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.ankorstore.events", "en", "installation"] CONTENT { key: i18n_key:⟨connect.ankorstore.events⟩, locale: i18n_locale:⟨en⟩, text: "Ankorstore event", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement Ankorstore"), created_at: time::now(), updated_at: time::now() }
) END;

-- Lot C8 a (gestion du travail et prise de rendez-vous) : asana, clickup, calendly, todoist, trello

IF !record::exists(i18n_key:⟨connect.asana.name⟩) THEN (
    CREATE i18n_key:⟨connect.asana.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "asana.name", full_key: "connect.asana.name", description: "Nom du connecteur asana", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.asana.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.asana.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.asana.name⟩, locale: i18n_locale:⟨fr⟩, text: "Asana", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Asana"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.asana.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.asana.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.asana.name⟩, locale: i18n_locale:⟨en⟩, text: "Asana", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Asana"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.asana.description⟩) THEN (
    CREATE i18n_key:⟨connect.asana.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "asana.description", full_key: "connect.asana.description", description: "Description du connecteur asana", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.asana.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.asana.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.asana.description⟩, locale: i18n_locale:⟨fr⟩, text: "Gestion du travail en équipe Asana : tâches, projets, portefeuilles, objectifs, champs personnalisés, modèles, temps passé, équipes et espaces de travail.", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Gestion du travail en équipe Asana : tâches, projets, portefeuilles, objectifs, champs personnalisés, modèles, temps passé, équipes et espaces de travail."), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.asana.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.asana.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.asana.description⟩, locale: i18n_locale:⟨en⟩, text: "Asana work management: tasks, projects, portfolios, goals, custom fields, templates, time tracking, teams and workspaces.", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Gestion du travail en équipe Asana : tâches, projets, portefeuilles, objectifs, champs personnalisés, modèles, temps passé, équipes et espaces de travail."), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.asana.events⟩) THEN (
    CREATE i18n_key:⟨connect.asana.events⟩ CONTENT { namespace: i18n_namespace:connect, name: "asana.events", full_key: "connect.asana.events", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.asana.events", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.asana.events", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.asana.events⟩, locale: i18n_locale:⟨fr⟩, text: "Événement Asana", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement Asana"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.asana.events", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.asana.events", "en", "installation"] CONTENT { key: i18n_key:⟨connect.asana.events⟩, locale: i18n_locale:⟨en⟩, text: "Asana event", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement Asana"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.clickup.name⟩) THEN (
    CREATE i18n_key:⟨connect.clickup.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "clickup.name", full_key: "connect.clickup.name", description: "Nom du connecteur clickup", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.clickup.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.clickup.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.clickup.name⟩, locale: i18n_locale:⟨fr⟩, text: "ClickUp", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("ClickUp"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.clickup.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.clickup.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.clickup.name⟩, locale: i18n_locale:⟨en⟩, text: "ClickUp", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("ClickUp"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.clickup.description⟩) THEN (
    CREATE i18n_key:⟨connect.clickup.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "clickup.description", full_key: "connect.clickup.description", description: "Description du connecteur clickup", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.clickup.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.clickup.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.clickup.description⟩, locale: i18n_locale:⟨fr⟩, text: "Gestion du travail en équipe ClickUp : espaces, dossiers, listes, tâches, commentaires, champs personnalisés, objectifs, temps passé, vues et invités.", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Gestion du travail en équipe ClickUp : espaces, dossiers, listes, tâches, commentaires, champs personnalisés, objectifs, temps passé, vues et invités."), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.clickup.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.clickup.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.clickup.description⟩, locale: i18n_locale:⟨en⟩, text: "ClickUp work management: spaces, folders, lists, tasks, comments, custom fields, goals, time tracking, views and guests.", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Gestion du travail en équipe ClickUp : espaces, dossiers, listes, tâches, commentaires, champs personnalisés, objectifs, temps passé, vues et invités."), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.clickup.events⟩) THEN (
    CREATE i18n_key:⟨connect.clickup.events⟩ CONTENT { namespace: i18n_namespace:connect, name: "clickup.events", full_key: "connect.clickup.events", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.clickup.events", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.clickup.events", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.clickup.events⟩, locale: i18n_locale:⟨fr⟩, text: "Événement ClickUp", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement ClickUp"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.clickup.events", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.clickup.events", "en", "installation"] CONTENT { key: i18n_key:⟨connect.clickup.events⟩, locale: i18n_locale:⟨en⟩, text: "ClickUp event", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement ClickUp"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.calendly.name⟩) THEN (
    CREATE i18n_key:⟨connect.calendly.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "calendly.name", full_key: "connect.calendly.name", description: "Nom du connecteur calendly", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.calendly.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.calendly.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.calendly.name⟩, locale: i18n_locale:⟨fr⟩, text: "Calendly", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Calendly"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.calendly.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.calendly.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.calendly.name⟩, locale: i18n_locale:⟨en⟩, text: "Calendly", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Calendly"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.calendly.description⟩) THEN (
    CREATE i18n_key:⟨connect.calendly.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "calendly.description", full_key: "connect.calendly.description", description: "Description du connecteur calendly", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.calendly.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.calendly.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.calendly.description⟩, locale: i18n_locale:⟨fr⟩, text: "Prise de rendez-vous Calendly : types de rendez-vous, disponibilités, rendez-vous et invités, contacts, liens de réservation et membres de l'organisation.", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Prise de rendez-vous Calendly : types de rendez-vous, disponibilités, rendez-vous et invités, contacts, liens de réservation et membres de l'organisation."), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.calendly.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.calendly.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.calendly.description⟩, locale: i18n_locale:⟨en⟩, text: "Calendly scheduling: event types, availability, scheduled events and invitees, contacts, booking links and organization members.", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Prise de rendez-vous Calendly : types de rendez-vous, disponibilités, rendez-vous et invités, contacts, liens de réservation et membres de l'organisation."), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.calendly.events⟩) THEN (
    CREATE i18n_key:⟨connect.calendly.events⟩ CONTENT { namespace: i18n_namespace:connect, name: "calendly.events", full_key: "connect.calendly.events", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.calendly.events", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.calendly.events", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.calendly.events⟩, locale: i18n_locale:⟨fr⟩, text: "Événement Calendly", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement Calendly"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.calendly.events", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.calendly.events", "en", "installation"] CONTENT { key: i18n_key:⟨connect.calendly.events⟩, locale: i18n_locale:⟨en⟩, text: "Calendly event", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement Calendly"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.todoist.name⟩) THEN (
    CREATE i18n_key:⟨connect.todoist.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "todoist.name", full_key: "connect.todoist.name", description: "Nom du connecteur todoist", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.todoist.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.todoist.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.todoist.name⟩, locale: i18n_locale:⟨fr⟩, text: "Todoist", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Todoist"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.todoist.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.todoist.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.todoist.name⟩, locale: i18n_locale:⟨en⟩, text: "Todoist", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Todoist"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.todoist.description⟩) THEN (
    CREATE i18n_key:⟨connect.todoist.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "todoist.description", full_key: "connect.todoist.description", description: "Description du connecteur todoist", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.todoist.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.todoist.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.todoist.description⟩, locale: i18n_locale:⟨fr⟩, text: "Listes de tâches Todoist : tâches, projets, sections, commentaires, étiquettes, rappels, modèles et espaces de travail.", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Listes de tâches Todoist : tâches, projets, sections, commentaires, étiquettes, rappels, modèles et espaces de travail."), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.todoist.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.todoist.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.todoist.description⟩, locale: i18n_locale:⟨en⟩, text: "Todoist to-do lists: tasks, projects, sections, comments, labels, reminders, templates and workspaces.", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Listes de tâches Todoist : tâches, projets, sections, commentaires, étiquettes, rappels, modèles et espaces de travail."), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.todoist.events⟩) THEN (
    CREATE i18n_key:⟨connect.todoist.events⟩ CONTENT { namespace: i18n_namespace:connect, name: "todoist.events", full_key: "connect.todoist.events", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.todoist.events", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.todoist.events", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.todoist.events⟩, locale: i18n_locale:⟨fr⟩, text: "Événement Todoist", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement Todoist"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.todoist.events", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.todoist.events", "en", "installation"] CONTENT { key: i18n_key:⟨connect.todoist.events⟩, locale: i18n_locale:⟨en⟩, text: "Todoist event", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement Todoist"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.trello.name⟩) THEN (
    CREATE i18n_key:⟨connect.trello.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "trello.name", full_key: "connect.trello.name", description: "Nom du connecteur trello", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.trello.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.trello.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.trello.name⟩, locale: i18n_locale:⟨fr⟩, text: "Trello", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Trello"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.trello.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.trello.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.trello.name⟩, locale: i18n_locale:⟨en⟩, text: "Trello", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Trello"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.trello.description⟩) THEN (
    CREATE i18n_key:⟨connect.trello.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "trello.description", full_key: "connect.trello.description", description: "Description du connecteur trello", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.trello.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.trello.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.trello.description⟩, locale: i18n_locale:⟨fr⟩, text: "Tableaux Trello : listes, cartes, checklists, étiquettes, champs personnalisés, commentaires, membres et espaces de travail.", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Tableaux Trello : listes, cartes, checklists, étiquettes, champs personnalisés, commentaires, membres et espaces de travail."), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.trello.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.trello.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.trello.description⟩, locale: i18n_locale:⟨en⟩, text: "Trello boards: lists, cards, checklists, labels, custom fields, comments, members and workspaces.", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Tableaux Trello : listes, cartes, checklists, étiquettes, champs personnalisés, commentaires, membres et espaces de travail."), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.discord.name⟩) THEN (
    CREATE i18n_key:⟨connect.discord.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "discord.name", full_key: "connect.discord.name", description: "Nom du connecteur discord", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.discord.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.discord.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.discord.name⟩, locale: i18n_locale:⟨fr⟩, text: "Discord", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Discord"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.discord.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.discord.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.discord.name⟩, locale: i18n_locale:⟨en⟩, text: "Discord", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Discord"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.discord.description⟩) THEN (
    CREATE i18n_key:⟨connect.discord.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "discord.description", full_key: "connect.discord.description", description: "Description du connecteur discord", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.discord.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.discord.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.discord.description⟩, locale: i18n_locale:⟨fr⟩, text: "Serveurs Discord d'un robot : salons, messages, fils, membres, rôles, modération, événements programmés, emojis et commandes.", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Serveurs Discord d'un robot : salons, messages, fils, membres, rôles, modération, événements programmés, emojis et commandes."), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.discord.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.discord.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.discord.description⟩, locale: i18n_locale:⟨en⟩, text: "Discord servers of a bot: channels, messages, threads, members, roles, moderation, scheduled events, emojis and commands.", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Serveurs Discord d'un robot : salons, messages, fils, membres, rôles, modération, événements programmés, emojis et commandes."), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.mailchimp.name⟩) THEN (
    CREATE i18n_key:⟨connect.mailchimp.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "mailchimp.name", full_key: "connect.mailchimp.name", description: "Nom du connecteur mailchimp", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.mailchimp.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.mailchimp.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.mailchimp.name⟩, locale: i18n_locale:⟨fr⟩, text: "Mailchimp", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Mailchimp"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.mailchimp.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.mailchimp.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.mailchimp.name⟩, locale: i18n_locale:⟨en⟩, text: "Mailchimp", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Mailchimp"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.mailchimp.description⟩) THEN (
    CREATE i18n_key:⟨connect.mailchimp.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "mailchimp.description", full_key: "connect.mailchimp.description", description: "Description du connecteur mailchimp", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.mailchimp.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.mailchimp.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.mailchimp.description⟩, locale: i18n_locale:⟨fr⟩, text: "Marketing par courriel Mailchimp : audiences et contacts, campagnes, automatisations, modèles, fichiers, pages d'accueil, enquêtes, boutiques et rapports.", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Marketing par courriel Mailchimp : audiences et contacts, campagnes, automatisations, modèles, fichiers, pages d'accueil, enquêtes, boutiques et rapports."), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.mailchimp.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.mailchimp.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.mailchimp.description⟩, locale: i18n_locale:⟨en⟩, text: "Mailchimp email marketing: audiences and contacts, campaigns, automations, templates, files, landing pages, surveys, stores and reports.", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Marketing par courriel Mailchimp : audiences et contacts, campagnes, automatisations, modèles, fichiers, pages d'accueil, enquêtes, boutiques et rapports."), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.mailchimp.events⟩) THEN (
    CREATE i18n_key:⟨connect.mailchimp.events⟩ CONTENT { namespace: i18n_namespace:connect, name: "mailchimp.events", full_key: "connect.mailchimp.events", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.mailchimp.events", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.mailchimp.events", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.mailchimp.events⟩, locale: i18n_locale:⟨fr⟩, text: "Événement Mailchimp", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement Mailchimp"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.mailchimp.events", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.mailchimp.events", "en", "installation"] CONTENT { key: i18n_key:⟨connect.mailchimp.events⟩, locale: i18n_locale:⟨en⟩, text: "Mailchimp event", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement Mailchimp"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.webflow.name⟩) THEN (
    CREATE i18n_key:⟨connect.webflow.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "webflow.name", full_key: "connect.webflow.name", description: "Nom du connecteur webflow", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.webflow.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.webflow.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.webflow.name⟩, locale: i18n_locale:⟨fr⟩, text: "Webflow", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Webflow"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.webflow.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.webflow.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.webflow.name⟩, locale: i18n_locale:⟨en⟩, text: "Webflow", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Webflow"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.webflow.description⟩) THEN (
    CREATE i18n_key:⟨connect.webflow.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "webflow.description", full_key: "connect.webflow.description", description: "Description du connecteur webflow", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.webflow.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.webflow.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.webflow.description⟩, locale: i18n_locale:⟨fr⟩, text: "Sites Webflow : pages, collections et articles du CMS, formulaires, fichiers, code personnalisé, boutique, commentaires et mesures d'audience.", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Sites Webflow : pages, collections et articles du CMS, formulaires, fichiers, code personnalisé, boutique, commentaires et mesures d'audience."), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.webflow.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.webflow.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.webflow.description⟩, locale: i18n_locale:⟨en⟩, text: "Webflow sites: pages, CMS collections and items, forms, assets, custom code, store, comments and analytics.", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Sites Webflow : pages, collections et articles du CMS, formulaires, fichiers, code personnalisé, boutique, commentaires et mesures d'audience."), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.zoom.name⟩) THEN (
    CREATE i18n_key:⟨connect.zoom.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "zoom.name", full_key: "connect.zoom.name", description: "Nom du connecteur zoom", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.zoom.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.zoom.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.zoom.name⟩, locale: i18n_locale:⟨fr⟩, text: "Zoom", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Zoom"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.zoom.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.zoom.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.zoom.name⟩, locale: i18n_locale:⟨en⟩, text: "Zoom", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Zoom"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.zoom.description⟩) THEN (
    CREATE i18n_key:⟨connect.zoom.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "zoom.description", full_key: "connect.zoom.description", description: "Description du connecteur zoom", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.zoom.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.zoom.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.zoom.description⟩, locale: i18n_locale:⟨fr⟩, text: "Réunions et webinaires Zoom : inscrits, enregistrements, rapports, utilisateurs, groupes et téléphonie Zoom Phone.", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Réunions et webinaires Zoom : inscrits, enregistrements, rapports, utilisateurs, groupes et téléphonie Zoom Phone."), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.zoom.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.zoom.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.zoom.description⟩, locale: i18n_locale:⟨en⟩, text: "Zoom meetings and webinars: registrants, recordings, reports, users, groups and Zoom Phone.", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Réunions et webinaires Zoom : inscrits, enregistrements, rapports, utilisateurs, groupes et téléphonie Zoom Phone."), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.monday.name⟩) THEN (
    CREATE i18n_key:⟨connect.monday.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "monday.name", full_key: "connect.monday.name", description: "Nom du connecteur monday", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.monday.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.monday.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.monday.name⟩, locale: i18n_locale:⟨fr⟩, text: "monday.com", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("monday.com"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.monday.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.monday.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.monday.name⟩, locale: i18n_locale:⟨en⟩, text: "monday.com", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("monday.com"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.monday.description⟩) THEN (
    CREATE i18n_key:⟨connect.monday.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "monday.description", full_key: "connect.monday.description", description: "Description du connecteur monday", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.monday.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.monday.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.monday.description⟩, locale: i18n_locale:⟨fr⟩, text: "Tableaux monday.com : espaces de travail, groupes, colonnes, éléments, mises à jour, documents, équipes et absences.", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Tableaux monday.com : espaces de travail, groupes, colonnes, éléments, mises à jour, documents, équipes et absences."), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.monday.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.monday.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.monday.description⟩, locale: i18n_locale:⟨en⟩, text: "monday.com boards: workspaces, groups, columns, items, updates, docs, teams and time off.", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Tableaux monday.com : espaces de travail, groupes, colonnes, éléments, mises à jour, documents, équipes et absences."), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.category.forms⟩) THEN (
    CREATE i18n_key:⟨connect.category.forms⟩ CONTENT { namespace: i18n_namespace:connect, name: "category.forms", full_key: "connect.category.forms", description: "Catégorie de connecteurs", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.category.forms", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.category.forms", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.category.forms⟩, locale: i18n_locale:⟨fr⟩, text: "Formulaires et enquêtes", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Formulaires et enquêtes"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.category.forms", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.category.forms", "en", "installation"] CONTENT { key: i18n_key:⟨connect.category.forms⟩, locale: i18n_locale:⟨en⟩, text: "Forms and surveys", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Formulaires et enquêtes"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.typeform.name⟩) THEN (
    CREATE i18n_key:⟨connect.typeform.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "typeform.name", full_key: "connect.typeform.name", description: "Nom du connecteur typeform", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.typeform.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.typeform.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.typeform.name⟩, locale: i18n_locale:⟨fr⟩, text: "Typeform", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Typeform"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.typeform.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.typeform.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.typeform.name⟩, locale: i18n_locale:⟨en⟩, text: "Typeform", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Typeform"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.typeform.description⟩) THEN (
    CREATE i18n_key:⟨connect.typeform.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "typeform.description", full_key: "connect.typeform.description", description: "Description du connecteur typeform", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.typeform.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.typeform.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.typeform.description⟩, locale: i18n_locale:⟨fr⟩, text: "Formulaires Typeform : création, traductions, thèmes, images, espaces de travail, réponses et webhooks.", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Formulaires Typeform : création, traductions, thèmes, images, espaces de travail, réponses et webhooks."), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.typeform.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.typeform.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.typeform.description⟩, locale: i18n_locale:⟨en⟩, text: "Typeform forms: creation, translations, themes, images, workspaces, responses and webhooks.", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Formulaires Typeform : création, traductions, thèmes, images, espaces de travail, réponses et webhooks."), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.typeform.events⟩) THEN (
    CREATE i18n_key:⟨connect.typeform.events⟩ CONTENT { namespace: i18n_namespace:connect, name: "typeform.events", full_key: "connect.typeform.events", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.typeform.events", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.typeform.events", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.typeform.events⟩, locale: i18n_locale:⟨fr⟩, text: "Réponse à un formulaire Typeform", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Réponse à un formulaire Typeform"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.typeform.events", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.typeform.events", "en", "installation"] CONTENT { key: i18n_key:⟨connect.typeform.events⟩, locale: i18n_locale:⟨en⟩, text: "Typeform form response", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Réponse à un formulaire Typeform"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.airtable.name⟩) THEN (
    CREATE i18n_key:⟨connect.airtable.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "airtable.name", full_key: "connect.airtable.name", description: "Nom du connecteur airtable", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.airtable.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.airtable.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.airtable.name⟩, locale: i18n_locale:⟨fr⟩, text: "Airtable", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Airtable"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.airtable.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.airtable.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.airtable.name⟩, locale: i18n_locale:⟨en⟩, text: "Airtable", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Airtable"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.airtable.description⟩) THEN (
    CREATE i18n_key:⟨connect.airtable.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "airtable.description", full_key: "connect.airtable.description", description: "Description du connecteur airtable", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.airtable.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.airtable.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.airtable.description⟩, locale: i18n_locale:⟨fr⟩, text: "Bases Airtable : enregistrements, commentaires, tables, champs, vues, accès et webhooks.", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Bases Airtable : enregistrements, commentaires, tables, champs, vues, accès et webhooks."), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.airtable.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.airtable.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.airtable.description⟩, locale: i18n_locale:⟨en⟩, text: "Airtable bases: records, comments, tables, fields, views, access and webhooks.", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Bases Airtable : enregistrements, commentaires, tables, champs, vues, accès et webhooks."), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.jotform.name⟩) THEN (
    CREATE i18n_key:⟨connect.jotform.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "jotform.name", full_key: "connect.jotform.name", description: "Nom du connecteur jotform", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.jotform.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.jotform.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.jotform.name⟩, locale: i18n_locale:⟨fr⟩, text: "Jotform", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Jotform"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.jotform.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.jotform.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.jotform.name⟩, locale: i18n_locale:⟨en⟩, text: "Jotform", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Jotform"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.jotform.description⟩) THEN (
    CREATE i18n_key:⟨connect.jotform.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "jotform.description", full_key: "connect.jotform.description", description: "Description du connecteur jotform", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.jotform.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.jotform.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.jotform.description⟩, locale: i18n_locale:⟨fr⟩, text: "Formulaires Jotform : questions, réglages, réponses, étiquettes et rapports.", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Formulaires Jotform : questions, réglages, réponses, libellés et rapports."), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.jotform.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.jotform.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.jotform.description⟩, locale: i18n_locale:⟨en⟩, text: "Jotform forms: questions, settings, submissions, labels and reports.", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Formulaires Jotform : questions, réglages, réponses, étiquettes et rapports."), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.activecampaign.name⟩) THEN (
    CREATE i18n_key:⟨connect.activecampaign.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "activecampaign.name", full_key: "connect.activecampaign.name", description: "Nom du connecteur activecampaign", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.activecampaign.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.activecampaign.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.activecampaign.name⟩, locale: i18n_locale:⟨fr⟩, text: "ActiveCampaign", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("ActiveCampaign"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.activecampaign.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.activecampaign.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.activecampaign.name⟩, locale: i18n_locale:⟨en⟩, text: "ActiveCampaign", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("ActiveCampaign"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.activecampaign.description⟩) THEN (
    CREATE i18n_key:⟨connect.activecampaign.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "activecampaign.description", full_key: "connect.activecampaign.description", description: "Description du connecteur activecampaign", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.activecampaign.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.activecampaign.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.activecampaign.description⟩, locale: i18n_locale:⟨fr⟩, text: "Marketing et ventes ActiveCampaign : contacts, listes, campagnes, automatisations, affaires, comptes, tâches, boutiques et objets personnalisés.", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Marketing et ventes ActiveCampaign : contacts, listes, campagnes, automatisations, affaires, comptes, tâches, boutiques et objets personnalisés."), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.activecampaign.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.activecampaign.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.activecampaign.description⟩, locale: i18n_locale:⟨en⟩, text: "ActiveCampaign marketing and sales: contacts, lists, campaigns, automations, deals, accounts, tasks, stores and custom objects.", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Marketing et ventes ActiveCampaign : contacts, listes, campagnes, automatisations, affaires, comptes, tâches, boutiques et objets personnalisés."), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.quickbooks.name⟩) THEN (
    CREATE i18n_key:⟨connect.quickbooks.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "quickbooks.name", full_key: "connect.quickbooks.name", description: "Nom du connecteur quickbooks", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.quickbooks.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.quickbooks.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.quickbooks.name⟩, locale: i18n_locale:⟨fr⟩, text: "QuickBooks Online", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("QuickBooks Online"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.quickbooks.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.quickbooks.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.quickbooks.name⟩, locale: i18n_locale:⟨en⟩, text: "QuickBooks Online", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("QuickBooks Online"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.quickbooks.description⟩) THEN (
    CREATE i18n_key:⟨connect.quickbooks.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "quickbooks.description", full_key: "connect.quickbooks.description", description: "Description du connecteur quickbooks", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.quickbooks.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.quickbooks.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.quickbooks.description⟩, locale: i18n_locale:⟨fr⟩, text: "Comptabilité QuickBooks Online : clients, fournisseurs, articles, factures, devis, paiements, achats, dépôts et comptes.", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Comptabilité QuickBooks Online : clients, fournisseurs, articles, factures, devis, paiements, achats, dépôts et comptes."), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.quickbooks.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.quickbooks.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.quickbooks.description⟩, locale: i18n_locale:⟨en⟩, text: "QuickBooks Online accounting: customers, vendors, items, invoices, estimates, payments, purchases, deposits and accounts.", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Comptabilité QuickBooks Online : clients, fournisseurs, articles, factures, devis, paiements, achats, dépôts et comptes."), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.quickbooks.events⟩) THEN (
    CREATE i18n_key:⟨connect.quickbooks.events⟩ CONTENT { namespace: i18n_namespace:connect, name: "quickbooks.events", full_key: "connect.quickbooks.events", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.quickbooks.events", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.quickbooks.events", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.quickbooks.events⟩, locale: i18n_locale:⟨fr⟩, text: "Événement QuickBooks", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement QuickBooks"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.quickbooks.events", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.quickbooks.events", "en", "installation"] CONTENT { key: i18n_key:⟨connect.quickbooks.events⟩, locale: i18n_locale:⟨en⟩, text: "QuickBooks event", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement QuickBooks"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.category.support⟩) THEN (
    CREATE i18n_key:⟨connect.category.support⟩ CONTENT { namespace: i18n_namespace:connect, name: "category.support", full_key: "connect.category.support", description: "Catégorie de connecteurs", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.category.support", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.category.support", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.category.support⟩, locale: i18n_locale:⟨fr⟩, text: "Support client", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Support client"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.category.support", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.category.support", "en", "installation"] CONTENT { key: i18n_key:⟨connect.category.support⟩, locale: i18n_locale:⟨en⟩, text: "Customer support", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Support client"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.zendesk.name⟩) THEN (
    CREATE i18n_key:⟨connect.zendesk.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "zendesk.name", full_key: "connect.zendesk.name", description: "Nom du connecteur zendesk", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.zendesk.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.zendesk.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.zendesk.name⟩, locale: i18n_locale:⟨fr⟩, text: "Zendesk", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Zendesk"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.zendesk.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.zendesk.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.zendesk.name⟩, locale: i18n_locale:⟨en⟩, text: "Zendesk", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Zendesk"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.zendesk.description⟩) THEN (
    CREATE i18n_key:⟨connect.zendesk.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "zendesk.description", full_key: "connect.zendesk.description", description: "Description du connecteur zendesk", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.zendesk.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.zendesk.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.zendesk.description⟩, locale: i18n_locale:⟨fr⟩, text: "Support client Zendesk : tickets, personnes, organisations, groupes, champs, règles et recherche.", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Support client Zendesk : tickets, personnes, organisations, groupes, champs, règles et recherche."), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.zendesk.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.zendesk.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.zendesk.description⟩, locale: i18n_locale:⟨en⟩, text: "Zendesk customer support: tickets, users, organizations, groups, fields, rules and search.", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Support client Zendesk : tickets, personnes, organisations, groupes, champs, règles et recherche."), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.twilio.name⟩) THEN (
    CREATE i18n_key:⟨connect.twilio.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "twilio.name", full_key: "connect.twilio.name", description: "Nom du connecteur twilio", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.twilio.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.twilio.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.twilio.name⟩, locale: i18n_locale:⟨fr⟩, text: "Twilio", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Twilio"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.twilio.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.twilio.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.twilio.name⟩, locale: i18n_locale:⟨en⟩, text: "Twilio", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Twilio"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.twilio.description⟩) THEN (
    CREATE i18n_key:⟨connect.twilio.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "twilio.description", full_key: "connect.twilio.description", description: "Description du connecteur twilio", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.twilio.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.twilio.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.twilio.description⟩, locale: i18n_locale:⟨fr⟩, text: "Communications Twilio : messages, appels, conférences, enregistrements, numéros, vérification d'une personne et recherche d'un numéro.", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Communications Twilio : messages, appels, conférences, enregistrements, numéros, vérification d'une personne et recherche d'un numéro."), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.twilio.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.twilio.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.twilio.description⟩, locale: i18n_locale:⟨en⟩, text: "Twilio communications: messages, calls, conferences, recordings, numbers, user verification and number lookup.", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Communications Twilio : messages, appels, conférences, enregistrements, numéros, vérification d'une personne et recherche d'un numéro."), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.twilio.events⟩) THEN (
    CREATE i18n_key:⟨connect.twilio.events⟩ CONTENT { namespace: i18n_namespace:connect, name: "twilio.events", full_key: "connect.twilio.events", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.twilio.events", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.twilio.events", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.twilio.events⟩, locale: i18n_locale:⟨fr⟩, text: "Appel de Twilio", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Appel de Twilio"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.twilio.events", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.twilio.events", "en", "installation"] CONTENT { key: i18n_key:⟨connect.twilio.events⟩, locale: i18n_locale:⟨en⟩, text: "Twilio callback", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Appel de Twilio"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.mailerlite.name⟩) THEN (
    CREATE i18n_key:⟨connect.mailerlite.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "mailerlite.name", full_key: "connect.mailerlite.name", description: "Nom du connecteur mailerlite", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.mailerlite.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.mailerlite.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.mailerlite.name⟩, locale: i18n_locale:⟨fr⟩, text: "MailerLite", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("MailerLite"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.mailerlite.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.mailerlite.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.mailerlite.name⟩, locale: i18n_locale:⟨en⟩, text: "MailerLite", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("MailerLite"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.mailerlite.description⟩) THEN (
    CREATE i18n_key:⟨connect.mailerlite.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "mailerlite.description", full_key: "connect.mailerlite.description", description: "Description du connecteur mailerlite", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.mailerlite.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.mailerlite.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.mailerlite.description⟩, locale: i18n_locale:⟨fr⟩, text: "Marketing par courriel MailerLite : abonnés, groupes, segments, formulaires, campagnes et automatisations.", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Marketing par courriel MailerLite : abonnés, groupes, segments, formulaires, campagnes et automatisations."), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.mailerlite.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.mailerlite.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.mailerlite.description⟩, locale: i18n_locale:⟨en⟩, text: "MailerLite email marketing: subscribers, groups, segments, forms, campaigns and automations.", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Marketing par courriel MailerLite : abonnés, groupes, segments, formulaires, campagnes et automatisations."), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.mailerlite.events⟩) THEN (
    CREATE i18n_key:⟨connect.mailerlite.events⟩ CONTENT { namespace: i18n_namespace:connect, name: "mailerlite.events", full_key: "connect.mailerlite.events", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.mailerlite.events", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.mailerlite.events", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.mailerlite.events⟩, locale: i18n_locale:⟨fr⟩, text: "Événement MailerLite", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement MailerLite"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.mailerlite.events", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.mailerlite.events", "en", "installation"] CONTENT { key: i18n_key:⟨connect.mailerlite.events⟩, locale: i18n_locale:⟨en⟩, text: "MailerLite event", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement MailerLite"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.woocommerce.name⟩) THEN (
    CREATE i18n_key:⟨connect.woocommerce.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "woocommerce.name", full_key: "connect.woocommerce.name", description: "Nom du connecteur woocommerce", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.woocommerce.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.woocommerce.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.woocommerce.name⟩, locale: i18n_locale:⟨fr⟩, text: "WooCommerce", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("WooCommerce"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.woocommerce.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.woocommerce.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.woocommerce.name⟩, locale: i18n_locale:⟨en⟩, text: "WooCommerce", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("WooCommerce"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.woocommerce.description⟩) THEN (
    CREATE i18n_key:⟨connect.woocommerce.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "woocommerce.description", full_key: "connect.woocommerce.description", description: "Description du connecteur woocommerce", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.woocommerce.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.woocommerce.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.woocommerce.description⟩, locale: i18n_locale:⟨fr⟩, text: "Boutique WooCommerce : commandes, remboursements, clients, codes promo, produits, taxes, expédition et rapports.", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Boutique WooCommerce : commandes, remboursements, clients, codes promo, produits, taxes, expédition et rapports."), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.woocommerce.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.woocommerce.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.woocommerce.description⟩, locale: i18n_locale:⟨en⟩, text: "WooCommerce store: orders, refunds, customers, coupons, products, taxes, shipping and reports.", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Boutique WooCommerce : commandes, remboursements, clients, codes promo, produits, taxes, expédition et rapports."), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.woocommerce.events⟩) THEN (
    CREATE i18n_key:⟨connect.woocommerce.events⟩ CONTENT { namespace: i18n_namespace:connect, name: "woocommerce.events", full_key: "connect.woocommerce.events", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.woocommerce.events", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.woocommerce.events", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.woocommerce.events⟩, locale: i18n_locale:⟨fr⟩, text: "Événement WooCommerce", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement WooCommerce"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.woocommerce.events", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.woocommerce.events", "en", "installation"] CONTENT { key: i18n_key:⟨connect.woocommerce.events⟩, locale: i18n_locale:⟨en⟩, text: "WooCommerce event", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement WooCommerce"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.freshdesk.name⟩) THEN (
    CREATE i18n_key:⟨connect.freshdesk.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "freshdesk.name", full_key: "connect.freshdesk.name", description: "Nom du connecteur freshdesk", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.freshdesk.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.freshdesk.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.freshdesk.name⟩, locale: i18n_locale:⟨fr⟩, text: "Freshdesk", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Freshdesk"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.freshdesk.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.freshdesk.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.freshdesk.name⟩, locale: i18n_locale:⟨en⟩, text: "Freshdesk", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Freshdesk"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.freshdesk.description⟩) THEN (
    CREATE i18n_key:⟨connect.freshdesk.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "freshdesk.description", full_key: "connect.freshdesk.description", description: "Description du connecteur freshdesk", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.freshdesk.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.freshdesk.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.freshdesk.description⟩, locale: i18n_locale:⟨fr⟩, text: "Support client Freshdesk : tickets, réponses, contacts, entreprises, agents, temps passés et base de connaissances.", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Support client Freshdesk : tickets, réponses, contacts, entreprises, agents, temps passés et base de connaissances."), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.freshdesk.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.freshdesk.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.freshdesk.description⟩, locale: i18n_locale:⟨en⟩, text: "Freshdesk customer support: tickets, replies, contacts, companies, agents, time entries and knowledge base.", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Support client Freshdesk : tickets, réponses, contacts, entreprises, agents, temps passés et base de connaissances."), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.acuity.name⟩) THEN (
    CREATE i18n_key:⟨connect.acuity.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "acuity.name", full_key: "connect.acuity.name", description: "Nom du connecteur acuity", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.acuity.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.acuity.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.acuity.name⟩, locale: i18n_locale:⟨fr⟩, text: "Acuity Scheduling", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Acuity Scheduling"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.acuity.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.acuity.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.acuity.name⟩, locale: i18n_locale:⟨en⟩, text: "Acuity Scheduling", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Acuity Scheduling"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.acuity.description⟩) THEN (
    CREATE i18n_key:⟨connect.acuity.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "acuity.description", full_key: "connect.acuity.description", description: "Description du connecteur acuity", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.acuity.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.acuity.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.acuity.description⟩, locale: i18n_locale:⟨fr⟩, text: "Rendez-vous Acuity Scheduling : rendez-vous, disponibilités, clients, calendriers, absences, codes et forfaits.", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Rendez-vous Acuity Scheduling : rendez-vous, disponibilités, clients, calendriers, absences, codes et forfaits."), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.acuity.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.acuity.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.acuity.description⟩, locale: i18n_locale:⟨en⟩, text: "Acuity Scheduling appointments: appointments, availability, clients, calendars, time off, certificates and packages.", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Rendez-vous Acuity Scheduling : rendez-vous, disponibilités, clients, calendriers, absences, codes et forfaits."), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.acuity.events⟩) THEN (
    CREATE i18n_key:⟨connect.acuity.events⟩ CONTENT { namespace: i18n_namespace:connect, name: "acuity.events", full_key: "connect.acuity.events", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.acuity.events", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.acuity.events", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.acuity.events⟩, locale: i18n_locale:⟨fr⟩, text: "Événement Acuity Scheduling", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement Acuity Scheduling"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.acuity.events", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.acuity.events", "en", "installation"] CONTENT { key: i18n_key:⟨connect.acuity.events⟩, locale: i18n_locale:⟨en⟩, text: "Acuity Scheduling event", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement Acuity Scheduling"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.linear.name⟩) THEN (
    CREATE i18n_key:⟨connect.linear.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "linear.name", full_key: "connect.linear.name", description: "Nom du connecteur linear", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.linear.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.linear.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.linear.name⟩, locale: i18n_locale:⟨fr⟩, text: "Linear", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Linear"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.linear.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.linear.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.linear.name⟩, locale: i18n_locale:⟨en⟩, text: "Linear", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Linear"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.linear.description⟩) THEN (
    CREATE i18n_key:⟨connect.linear.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "linear.description", full_key: "connect.linear.description", description: "Description du connecteur linear", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.linear.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.linear.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.linear.description⟩, locale: i18n_locale:⟨fr⟩, text: "Suivi de projet Linear : tickets, projets, cycles, initiatives, documents, équipes et demandes de clients.", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Suivi de projet Linear : tickets, projets, cycles, initiatives, documents, équipes et demandes de clients."), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.linear.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.linear.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.linear.description⟩, locale: i18n_locale:⟨en⟩, text: "Linear project tracking: issues, projects, cycles, initiatives, documents, teams and customer requests.", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Suivi de projet Linear : tickets, projets, cycles, initiatives, documents, équipes et demandes de clients."), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.linear.events⟩) THEN (
    CREATE i18n_key:⟨connect.linear.events⟩ CONTENT { namespace: i18n_namespace:connect, name: "linear.events", full_key: "connect.linear.events", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.linear.events", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.linear.events", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.linear.events⟩, locale: i18n_locale:⟨fr⟩, text: "Événement Linear", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement Linear"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.linear.events", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.linear.events", "en", "installation"] CONTENT { key: i18n_key:⟨connect.linear.events⟩, locale: i18n_locale:⟨en⟩, text: "Linear event", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement Linear"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.intercom.name⟩) THEN (
    CREATE i18n_key:⟨connect.intercom.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "intercom.name", full_key: "connect.intercom.name", description: "Nom du connecteur intercom", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.intercom.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.intercom.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.intercom.name⟩, locale: i18n_locale:⟨fr⟩, text: "Intercom", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Intercom"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.intercom.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.intercom.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.intercom.name⟩, locale: i18n_locale:⟨en⟩, text: "Intercom", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Intercom"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.intercom.description⟩) THEN (
    CREATE i18n_key:⟨connect.intercom.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "intercom.description", full_key: "connect.intercom.description", description: "Description du connecteur intercom", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.intercom.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.intercom.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.intercom.description⟩, locale: i18n_locale:⟨fr⟩, text: "Support client Intercom : conversations, tickets, contacts, entreprises, articles et centre d'aide.", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Support client Intercom : conversations, tickets, contacts, entreprises, articles et centre d'aide."), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.intercom.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.intercom.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.intercom.description⟩, locale: i18n_locale:⟨en⟩, text: "Intercom customer support: conversations, tickets, contacts, companies, articles and help center.", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Support client Intercom : conversations, tickets, contacts, entreprises, articles et centre d'aide."), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.sendgrid.name⟩) THEN (
    CREATE i18n_key:⟨connect.sendgrid.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "sendgrid.name", full_key: "connect.sendgrid.name", description: "Nom du connecteur sendgrid", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.sendgrid.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.sendgrid.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.sendgrid.name⟩, locale: i18n_locale:⟨fr⟩, text: "SendGrid", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("SendGrid"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.sendgrid.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.sendgrid.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.sendgrid.name⟩, locale: i18n_locale:⟨en⟩, text: "SendGrid", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("SendGrid"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.sendgrid.description⟩) THEN (
    CREATE i18n_key:⟨connect.sendgrid.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "sendgrid.description", full_key: "connect.sendgrid.description", description: "Description du connecteur sendgrid", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.sendgrid.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.sendgrid.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.sendgrid.description⟩, locale: i18n_locale:⟨fr⟩, text: "Courriel Twilio SendGrid : envois, modèles, contacts, campagnes, adresses écartées, domaines et statistiques.", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Courriel Twilio SendGrid : envois, modèles, contacts, campagnes, adresses écartées, domaines et statistiques."), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.sendgrid.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.sendgrid.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.sendgrid.description⟩, locale: i18n_locale:⟨en⟩, text: "Twilio SendGrid email: sending, templates, contacts, campaigns, suppressions, domains and statistics.", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Courriel Twilio SendGrid : envois, modèles, contacts, campagnes, adresses écartées, domaines et statistiques."), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.box.name⟩) THEN (
    CREATE i18n_key:⟨connect.box.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "box.name", full_key: "connect.box.name", description: "Nom du connecteur box", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.box.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.box.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.box.name⟩, locale: i18n_locale:⟨fr⟩, text: "Box", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Box"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.box.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.box.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.box.name⟩, locale: i18n_locale:⟨en⟩, text: "Box", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Box"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.box.description⟩) THEN (
    CREATE i18n_key:⟨connect.box.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "box.description", full_key: "connect.box.description", description: "Description du connecteur box", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.box.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.box.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.box.description⟩, locale: i18n_locale:⟨fr⟩, text: "Stockage Box : fichiers et dossiers, collaborations, métadonnées, recherche, utilisateurs, signatures et Box AI.", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Stockage Box : fichiers et dossiers, collaborations, métadonnées, recherche, utilisateurs, signatures et Box AI."), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.box.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.box.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.box.description⟩, locale: i18n_locale:⟨en⟩, text: "Box storage: files and folders, collaborations, metadata, search, users, signatures and Box AI.", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Stockage Box : fichiers et dossiers, collaborations, métadonnées, recherche, utilisateurs, signatures et Box AI."), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.mailgun.name⟩) THEN (
    CREATE i18n_key:⟨connect.mailgun.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "mailgun.name", full_key: "connect.mailgun.name", description: "Nom du connecteur mailgun", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.mailgun.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.mailgun.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.mailgun.name⟩, locale: i18n_locale:⟨fr⟩, text: "Mailgun", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Mailgun"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.mailgun.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.mailgun.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.mailgun.name⟩, locale: i18n_locale:⟨en⟩, text: "Mailgun", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Mailgun"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.mailgun.description⟩) THEN (
    CREATE i18n_key:⟨connect.mailgun.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "mailgun.description", full_key: "connect.mailgun.description", description: "Description du connecteur mailgun", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.mailgun.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.mailgun.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.mailgun.description⟩, locale: i18n_locale:⟨fr⟩, text: "Courriel Mailgun : envois, modèles, listes de diffusion, adresses écartées, domaines, événements et statistiques.", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Courriel Mailgun : envois, modèles, listes de diffusion, adresses écartées, domaines, événements et statistiques."), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.mailgun.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.mailgun.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.mailgun.description⟩, locale: i18n_locale:⟨en⟩, text: "Mailgun email: sending, templates, mailing lists, suppressions, domains, events and statistics.", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Courriel Mailgun : envois, modèles, listes de diffusion, adresses écartées, domaines, événements et statistiques."), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.chargebee.name⟩) THEN (
    CREATE i18n_key:⟨connect.chargebee.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "chargebee.name", full_key: "connect.chargebee.name", description: "Nom du connecteur chargebee", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.chargebee.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.chargebee.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.chargebee.name⟩, locale: i18n_locale:⟨fr⟩, text: "Chargebee", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Chargebee"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.chargebee.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.chargebee.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.chargebee.name⟩, locale: i18n_locale:⟨en⟩, text: "Chargebee", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Chargebee"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.chargebee.description⟩) THEN (
    CREATE i18n_key:⟨connect.chargebee.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "chargebee.description", full_key: "connect.chargebee.description", description: "Description du connecteur chargebee", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.chargebee.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.chargebee.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.chargebee.description⟩, locale: i18n_locale:⟨fr⟩, text: "Abonnements et facturation Chargebee : abonnements, clients, factures, avoirs, devis, catalogue, bons de réduction et droits.", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Abonnements et facturation Chargebee : abonnements, clients, factures, avoirs, devis, catalogue, bons de réduction et droits."), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.chargebee.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.chargebee.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.chargebee.description⟩, locale: i18n_locale:⟨en⟩, text: "Chargebee subscriptions and billing: subscriptions, customers, invoices, credit notes, quotes, catalog, coupons and entitlements.", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Abonnements et facturation Chargebee : abonnements, clients, factures, avoirs, devis, catalogue, bons de réduction et droits."), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.zoho_crm.name⟩) THEN (
    CREATE i18n_key:⟨connect.zoho_crm.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "zoho_crm.name", full_key: "connect.zoho_crm.name", description: "Nom du connecteur zoho_crm", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.zoho_crm.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.zoho_crm.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.zoho_crm.name⟩, locale: i18n_locale:⟨fr⟩, text: "Zoho CRM", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Zoho CRM"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.zoho_crm.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.zoho_crm.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.zoho_crm.name⟩, locale: i18n_locale:⟨en⟩, text: "Zoho CRM", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Zoho CRM"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.zoho_crm.description⟩) THEN (
    CREATE i18n_key:⟨connect.zoho_crm.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "zoho_crm.description", full_key: "connect.zoho_crm.description", description: "Description du connecteur zoho_crm", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.zoho_crm.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.zoho_crm.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.zoho_crm.description⟩, locale: i18n_locale:⟨fr⟩, text: "Relation client Zoho CRM : enregistrements de tous les modules, notes, étiquettes, contacts d'affaire, conversion, courriels, utilisateurs et description des modules.", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Relation client Zoho CRM : enregistrements de tous les modules, notes, étiquettes, contacts d'affaire, conversion, courriels, utilisateurs et description des modules."), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.zoho_crm.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.zoho_crm.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.zoho_crm.description⟩, locale: i18n_locale:⟨en⟩, text: "Zoho CRM: records of every module, notes, tags, deal contacts, conversion, emails, users and module metadata.", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Relation client Zoho CRM : enregistrements de tous les modules, notes, étiquettes, contacts d'affaire, conversion, courriels, utilisateurs et description des modules."), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.category.analytics⟩) THEN (
    CREATE i18n_key:⟨connect.category.analytics⟩ CONTENT { namespace: i18n_namespace:connect, name: "category.analytics", full_key: "connect.category.analytics", description: "Catégorie de connecteurs", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.category.analytics", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.category.analytics", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.category.analytics⟩, locale: i18n_locale:⟨fr⟩, text: "Analyse d'audience et de produit", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Analyse d'audience et de produit"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.category.analytics", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.category.analytics", "en", "installation"] CONTENT { key: i18n_key:⟨connect.category.analytics⟩, locale: i18n_locale:⟨en⟩, text: "Product and audience analytics", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Analyse d'audience et de produit"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.pipedrive.name⟩) THEN (
    CREATE i18n_key:⟨connect.pipedrive.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "pipedrive.name", full_key: "connect.pipedrive.name", description: "Nom du connecteur pipedrive", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.pipedrive.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.pipedrive.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.pipedrive.name⟩, locale: i18n_locale:⟨fr⟩, text: "Pipedrive", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Pipedrive"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.pipedrive.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.pipedrive.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.pipedrive.name⟩, locale: i18n_locale:⟨en⟩, text: "Pipedrive", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Pipedrive"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.pipedrive.description⟩) THEN (
    CREATE i18n_key:⟨connect.pipedrive.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "pipedrive.description", full_key: "connect.pipedrive.description", description: "Description du connecteur pipedrive", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.pipedrive.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.pipedrive.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.pipedrive.description⟩, locale: i18n_locale:⟨fr⟩, text: "Relation client Pipedrive : affaires, pistes, personnes, organisations, produits, activités, projets, notes, courriels et recherche.", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Relation client Pipedrive : affaires, pistes, personnes, organisations, produits, activités, projets, notes, courriels et recherche."), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.pipedrive.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.pipedrive.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.pipedrive.description⟩, locale: i18n_locale:⟨en⟩, text: "Pipedrive CRM: deals, leads, persons, organizations, products, activities, projects, notes, mail and search.", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Relation client Pipedrive : affaires, pistes, personnes, organisations, produits, activités, projets, notes, courriels et recherche."), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.klaviyo.name⟩) THEN (
    CREATE i18n_key:⟨connect.klaviyo.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "klaviyo.name", full_key: "connect.klaviyo.name", description: "Nom du connecteur klaviyo", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.klaviyo.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.klaviyo.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.klaviyo.name⟩, locale: i18n_locale:⟨fr⟩, text: "Klaviyo", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Klaviyo"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.klaviyo.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.klaviyo.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.klaviyo.name⟩, locale: i18n_locale:⟨en⟩, text: "Klaviyo", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Klaviyo"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.klaviyo.description⟩) THEN (
    CREATE i18n_key:⟨connect.klaviyo.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "klaviyo.description", full_key: "connect.klaviyo.description", description: "Description du connecteur klaviyo", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.klaviyo.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.klaviyo.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.klaviyo.description⟩, locale: i18n_locale:⟨fr⟩, text: "Marketing Klaviyo : profils, listes, segments, campagnes, scénarios, modèles, événements, catalogue, coupons et rapports.", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Marketing Klaviyo : profils, listes, segments, campagnes, scénarios, modèles, événements, catalogue, coupons et rapports."), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.klaviyo.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.klaviyo.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.klaviyo.description⟩, locale: i18n_locale:⟨en⟩, text: "Klaviyo marketing: profiles, lists, segments, campaigns, flows, templates, events, catalog, coupons and reports.", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Marketing Klaviyo : profils, listes, segments, campagnes, scénarios, modèles, événements, catalogue, coupons et rapports."), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.figma.name⟩) THEN (
    CREATE i18n_key:⟨connect.figma.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "figma.name", full_key: "connect.figma.name", description: "Nom du connecteur figma", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.figma.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.figma.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.figma.name⟩, locale: i18n_locale:⟨fr⟩, text: "Figma", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Figma"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.figma.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.figma.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.figma.name⟩, locale: i18n_locale:⟨en⟩, text: "Figma", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Figma"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.figma.description⟩) THEN (
    CREATE i18n_key:⟨connect.figma.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "figma.description", full_key: "connect.figma.description", description: "Description du connecteur figma", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.figma.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.figma.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.figma.description⟩, locale: i18n_locale:⟨fr⟩, text: "Conception Figma : fichiers, commentaires, projets, bibliothèques, variables, ressources de développement et statistiques.", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Conception Figma : fichiers, commentaires, projets, bibliothèques, variables, ressources de développement et statistiques."), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.figma.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.figma.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.figma.description⟩, locale: i18n_locale:⟨en⟩, text: "Figma design: files, comments, projects, libraries, variables, dev resources and analytics.", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Conception Figma : fichiers, commentaires, projets, bibliothèques, variables, ressources de développement et statistiques."), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.grist.name⟩) THEN (
    CREATE i18n_key:⟨connect.grist.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "grist.name", full_key: "connect.grist.name", description: "Nom du connecteur grist", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.grist.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.grist.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.grist.name⟩, locale: i18n_locale:⟨fr⟩, text: "Grist", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Grist"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.grist.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.grist.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.grist.name⟩, locale: i18n_locale:⟨en⟩, text: "Grist", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Grist"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.grist.description⟩) THEN (
    CREATE i18n_key:⟨connect.grist.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "grist.description", full_key: "connect.grist.description", description: "Description du connecteur grist", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.grist.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.grist.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.grist.description⟩, locale: i18n_locale:⟨fr⟩, text: "Tableur et base de données Grist : espaces de travail, documents, tables, colonnes, lignes, pièces jointes et requêtes SQL en lecture.", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Tableur et base de données Grist : espaces de travail, documents, tables, colonnes, lignes, pièces jointes et requêtes SQL en lecture."), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.grist.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.grist.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.grist.description⟩, locale: i18n_locale:⟨en⟩, text: "Grist spreadsheet-database: workspaces, documents, tables, columns, records, attachments and read-only SQL queries.", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Tableur et base de données Grist : espaces de travail, documents, tables, colonnes, lignes, pièces jointes et requêtes SQL en lecture."), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.posthog.name⟩) THEN (
    CREATE i18n_key:⟨connect.posthog.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "posthog.name", full_key: "connect.posthog.name", description: "Nom du connecteur posthog", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.posthog.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.posthog.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.posthog.name⟩, locale: i18n_locale:⟨fr⟩, text: "PostHog", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("PostHog"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.posthog.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.posthog.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.posthog.name⟩, locale: i18n_locale:⟨en⟩, text: "PostHog", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("PostHog"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.posthog.description⟩) THEN (
    CREATE i18n_key:⟨connect.posthog.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "posthog.description", full_key: "connect.posthog.description", description: "Description du connecteur posthog", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.posthog.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.posthog.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.posthog.description⟩, locale: i18n_locale:⟨fr⟩, text: "Analyse de produit PostHog : analyses, tableaux de bord, personnes, cohortes, drapeaux de fonctionnalité, expériences, enquêtes et erreurs.", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Analyse de produit PostHog : analyses, tableaux de bord, personnes, cohortes, drapeaux de fonctionnalité, expériences, enquêtes et erreurs."), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.posthog.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.posthog.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.posthog.description⟩, locale: i18n_locale:⟨en⟩, text: "PostHog product analytics: insights, dashboards, persons, cohorts, feature flags, experiments, surveys and errors.", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Analyse de produit PostHog : analyses, tableaux de bord, personnes, cohortes, drapeaux de fonctionnalité, expériences, enquêtes et erreurs."), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.figma.events⟩) THEN (
    CREATE i18n_key:⟨connect.figma.events⟩ CONTENT { namespace: i18n_namespace:connect, name: "figma.events", full_key: "connect.figma.events", description: "Déclencheur events de figma", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.figma.events", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.figma.events", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.figma.events⟩, locale: i18n_locale:⟨fr⟩, text: "Événements d'une équipe, d'un projet ou d'un fichier Figma", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événements d'une équipe, d'un projet ou d'un fichier Figma"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.figma.events", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.figma.events", "en", "installation"] CONTENT { key: i18n_key:⟨connect.figma.events⟩, locale: i18n_locale:⟨en⟩, text: "Events of a Figma team, project or file", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événements d'une équipe, d'un projet ou d'un fichier Figma"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.pipedrive.events⟩) THEN (
    CREATE i18n_key:⟨connect.pipedrive.events⟩ CONTENT { namespace: i18n_namespace:connect, name: "pipedrive.events", full_key: "connect.pipedrive.events", description: "Déclencheur events de pipedrive", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.pipedrive.events", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.pipedrive.events", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.pipedrive.events⟩, locale: i18n_locale:⟨fr⟩, text: "Créations, modifications et suppressions dans Pipedrive", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Créations, modifications et suppressions dans Pipedrive"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.pipedrive.events", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.pipedrive.events", "en", "installation"] CONTENT { key: i18n_key:⟨connect.pipedrive.events⟩, locale: i18n_locale:⟨en⟩, text: "Creations, changes and deletions in Pipedrive", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Créations, modifications et suppressions dans Pipedrive"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.hunter.name⟩) THEN (
    CREATE i18n_key:⟨connect.hunter.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "hunter.name", full_key: "connect.hunter.name", description: "Nom du connecteur hunter", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.hunter.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.hunter.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.hunter.name⟩, locale: i18n_locale:⟨fr⟩, text: "Hunter", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Hunter"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.hunter.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.hunter.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.hunter.name⟩, locale: i18n_locale:⟨en⟩, text: "Hunter", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Hunter"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.hunter.description⟩) THEN (
    CREATE i18n_key:⟨connect.hunter.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "hunter.description", full_key: "connect.hunter.description", description: "Description du connecteur hunter", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.hunter.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.hunter.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.hunter.description⟩, locale: i18n_locale:⟨fr⟩, text: "Prospection Hunter : recherche et vérification d'adresses professionnelles, contacts, listes, entreprises, séquences et messages.", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Prospection Hunter : recherche et vérification d'adresses professionnelles, contacts, listes, entreprises, séquences et messages."), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.hunter.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.hunter.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.hunter.description⟩, locale: i18n_locale:⟨en⟩, text: "Hunter prospecting: professional email search and verification, leads, lists, companies, sequences and messages.", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Prospection Hunter : recherche et vérification d'adresses professionnelles, contacts, listes, entreprises, séquences et messages."), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.freshservice.name⟩) THEN (
    CREATE i18n_key:⟨connect.freshservice.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "freshservice.name", full_key: "connect.freshservice.name", description: "Nom du connecteur freshservice", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.freshservice.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.freshservice.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.freshservice.name⟩, locale: i18n_locale:⟨fr⟩, text: "Freshservice", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Freshservice"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.freshservice.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.freshservice.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.freshservice.name⟩, locale: i18n_locale:⟨en⟩, text: "Freshservice", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Freshservice"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.freshservice.description⟩) THEN (
    CREATE i18n_key:⟨connect.freshservice.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "freshservice.description", full_key: "connect.freshservice.description", description: "Description du connecteur freshservice", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.freshservice.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.freshservice.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.freshservice.description⟩, locale: i18n_locale:⟨fr⟩, text: "Support interne Freshservice : tickets, demandes de service, problèmes, changements, demandeurs, équipements et base de connaissances.", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Support interne Freshservice : tickets, demandes de service, problèmes, changements, demandeurs, équipements et base de connaissances."), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.freshservice.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.freshservice.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.freshservice.description⟩, locale: i18n_locale:⟨en⟩, text: "Freshservice IT support: tickets, service requests, problems, changes, requesters, assets and knowledge base.", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Support interne Freshservice : tickets, demandes de service, problèmes, changements, demandeurs, équipements et base de connaissances."), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.baserow.name⟩) THEN (
    CREATE i18n_key:⟨connect.baserow.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "baserow.name", full_key: "connect.baserow.name", description: "Nom du connecteur baserow", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.baserow.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.baserow.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.baserow.name⟩, locale: i18n_locale:⟨fr⟩, text: "Baserow", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Baserow"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.baserow.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.baserow.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.baserow.name⟩, locale: i18n_locale:⟨en⟩, text: "Baserow", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Baserow"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.baserow.description⟩) THEN (
    CREATE i18n_key:⟨connect.baserow.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "baserow.description", full_key: "connect.baserow.description", description: "Description du connecteur baserow", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.baserow.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.baserow.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.baserow.description⟩, locale: i18n_locale:⟨fr⟩, text: "Base de données en ligne Baserow : tables, champs et lignes.", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Base de données en ligne Baserow : tables, champs et lignes."), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.baserow.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.baserow.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.baserow.description⟩, locale: i18n_locale:⟨en⟩, text: "Baserow online database: tables, fields and rows.", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Base de données en ligne Baserow : tables, champs et lignes."), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.tally.name⟩) THEN (
    CREATE i18n_key:⟨connect.tally.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "tally.name", full_key: "connect.tally.name", description: "Nom du connecteur tally", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.tally.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.tally.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.tally.name⟩, locale: i18n_locale:⟨fr⟩, text: "Tally", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Tally"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.tally.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.tally.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.tally.name⟩, locale: i18n_locale:⟨en⟩, text: "Tally", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Tally"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.tally.description⟩) THEN (
    CREATE i18n_key:⟨connect.tally.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "tally.description", full_key: "connect.tally.description", description: "Description du connecteur tally", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.tally.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.tally.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.tally.description⟩, locale: i18n_locale:⟨fr⟩, text: "Formulaires Tally : formulaires, questions, réponses, statistiques et espaces de travail.", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Formulaires Tally : formulaires, questions, réponses, statistiques et espaces de travail."), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.tally.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.tally.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.tally.description⟩, locale: i18n_locale:⟨en⟩, text: "Tally forms: forms, questions, submissions, analytics and workspaces.", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Formulaires Tally : formulaires, questions, réponses, statistiques et espaces de travail."), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.fathom.name⟩) THEN (
    CREATE i18n_key:⟨connect.fathom.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "fathom.name", full_key: "connect.fathom.name", description: "Nom du connecteur fathom", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.fathom.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.fathom.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.fathom.name⟩, locale: i18n_locale:⟨fr⟩, text: "Fathom", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Fathom"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.fathom.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.fathom.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.fathom.name⟩, locale: i18n_locale:⟨en⟩, text: "Fathom", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Fathom"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.fathom.description⟩) THEN (
    CREATE i18n_key:⟨connect.fathom.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "fathom.description", full_key: "connect.fathom.description", description: "Description du connecteur fathom", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.fathom.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.fathom.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.fathom.description⟩, locale: i18n_locale:⟨fr⟩, text: "Comptes rendus de réunions Fathom : réunions, résumés, transcriptions et équipes.", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Comptes rendus de réunions Fathom : réunions, résumés, transcriptions et équipes."), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.fathom.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.fathom.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.fathom.description⟩, locale: i18n_locale:⟨en⟩, text: "Fathom meeting notes: meetings, summaries, transcripts and teams.", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Comptes rendus de réunions Fathom : réunions, résumés, transcriptions et équipes."), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.bamboohr.name⟩) THEN (
    CREATE i18n_key:⟨connect.bamboohr.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "bamboohr.name", full_key: "connect.bamboohr.name", description: "Nom du connecteur bamboohr", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.bamboohr.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.bamboohr.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.bamboohr.name⟩, locale: i18n_locale:⟨fr⟩, text: "BambooHR", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("BambooHR"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.bamboohr.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.bamboohr.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.bamboohr.name⟩, locale: i18n_locale:⟨en⟩, text: "BambooHR", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("BambooHR"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.bamboohr.description⟩) THEN (
    CREATE i18n_key:⟨connect.bamboohr.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "bamboohr.description", full_key: "connect.bamboohr.description", description: "Description du connecteur bamboohr", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.bamboohr.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.bamboohr.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.bamboohr.description⟩, locale: i18n_locale:⟨fr⟩, text: "Ressources humaines BambooHR : fiches professionnelles, absences, temps passé, objectifs et recrutement.", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Ressources humaines BambooHR : fiches professionnelles, absences, temps passé, objectifs et recrutement."), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.bamboohr.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.bamboohr.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.bamboohr.description⟩, locale: i18n_locale:⟨en⟩, text: "BambooHR human resources: work profiles, time off, time tracking, goals and recruiting.", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Ressources humaines BambooHR : fiches professionnelles, absences, temps passé, objectifs et recrutement."), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.fathom.events⟩) THEN (
    CREATE i18n_key:⟨connect.fathom.events⟩ CONTENT { namespace: i18n_namespace:connect, name: "fathom.events", full_key: "connect.fathom.events", description: "Déclencheur events de fathom", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.fathom.events", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.fathom.events", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.fathom.events⟩, locale: i18n_locale:⟨fr⟩, text: "Comptes rendus de réunions Fathom prêts", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Comptes rendus de réunions Fathom prêts"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.fathom.events", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.fathom.events", "en", "installation"] CONTENT { key: i18n_key:⟨connect.fathom.events⟩, locale: i18n_locale:⟨en⟩, text: "Fathom meeting notes ready", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Comptes rendus de réunions Fathom prêts"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.tally.events⟩) THEN (
    CREATE i18n_key:⟨connect.tally.events⟩ CONTENT { namespace: i18n_namespace:connect, name: "tally.events", full_key: "connect.tally.events", description: "Déclencheur events de tally", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.tally.events", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.tally.events", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.tally.events⟩, locale: i18n_locale:⟨fr⟩, text: "Nouvelles réponses à un formulaire Tally", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Nouvelles réponses à un formulaire Tally"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.tally.events", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.tally.events", "en", "installation"] CONTENT { key: i18n_key:⟨connect.tally.events⟩, locale: i18n_locale:⟨en⟩, text: "New submissions to a Tally form", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Nouvelles réponses à un formulaire Tally"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.bitly.name⟩) THEN (
    CREATE i18n_key:⟨connect.bitly.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "bitly.name", full_key: "connect.bitly.name", description: "Nom du connecteur bitly", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.bitly.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.bitly.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.bitly.name⟩, locale: i18n_locale:⟨fr⟩, text: "Bitly", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Bitly"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.bitly.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.bitly.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.bitly.name⟩, locale: i18n_locale:⟨en⟩, text: "Bitly", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Bitly"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.bitly.description⟩) THEN (
    CREATE i18n_key:⟨connect.bitly.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "bitly.description", full_key: "connect.bitly.description", description: "Description du connecteur bitly", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.bitly.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.bitly.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.bitly.description⟩, locale: i18n_locale:⟨fr⟩, text: "Liens courts Bitly : liens, domaines, campagnes, codes QR, pages et statistiques.", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Liens courts Bitly : liens, domaines, campagnes, codes QR, pages et statistiques."), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.bitly.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.bitly.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.bitly.description⟩, locale: i18n_locale:⟨en⟩, text: "Bitly short links: links, domains, campaigns, QR codes, pages and analytics.", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Liens courts Bitly : liens, domaines, campagnes, codes QR, pages et statistiques."), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.attio.name⟩) THEN (
    CREATE i18n_key:⟨connect.attio.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "attio.name", full_key: "connect.attio.name", description: "Nom du connecteur attio", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.attio.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.attio.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.attio.name⟩, locale: i18n_locale:⟨fr⟩, text: "Attio", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Attio"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.attio.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.attio.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.attio.name⟩, locale: i18n_locale:⟨en⟩, text: "Attio", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Attio"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.attio.description⟩) THEN (
    CREATE i18n_key:⟨connect.attio.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "attio.description", full_key: "connect.attio.description", description: "Description du connecteur attio", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.attio.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.attio.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.attio.description⟩, locale: i18n_locale:⟨fr⟩, text: "Relation client Attio : objets, listes, notes, tâches, réunions et séquences.", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Relation client Attio : objets, listes, notes, tâches, réunions et séquences."), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.attio.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.attio.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.attio.description⟩, locale: i18n_locale:⟨en⟩, text: "Attio CRM: objects, lists, notes, tasks, meetings and sequences.", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Relation client Attio : objets, listes, notes, tâches, réunions et séquences."), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.pandadoc.name⟩) THEN (
    CREATE i18n_key:⟨connect.pandadoc.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "pandadoc.name", full_key: "connect.pandadoc.name", description: "Nom du connecteur pandadoc", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.pandadoc.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.pandadoc.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.pandadoc.name⟩, locale: i18n_locale:⟨fr⟩, text: "PandaDoc", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("PandaDoc"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.pandadoc.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.pandadoc.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.pandadoc.name⟩, locale: i18n_locale:⟨en⟩, text: "PandaDoc", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("PandaDoc"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.pandadoc.description⟩) THEN (
    CREATE i18n_key:⟨connect.pandadoc.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "pandadoc.description", full_key: "connect.pandadoc.description", description: "Description du connecteur pandadoc", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.pandadoc.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.pandadoc.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.pandadoc.description⟩, locale: i18n_locale:⟨fr⟩, text: "Documents PandaDoc à signer : documents, modèles, destinataires, contacts et catalogue.", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Documents PandaDoc à signer : documents, modèles, destinataires, contacts et catalogue."), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.pandadoc.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.pandadoc.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.pandadoc.description⟩, locale: i18n_locale:⟨en⟩, text: "PandaDoc documents to sign: documents, templates, recipients, contacts and catalog.", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Documents PandaDoc à signer : documents, modèles, destinataires, contacts et catalogue."), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.cal_com.name⟩) THEN (
    CREATE i18n_key:⟨connect.cal_com.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "cal_com.name", full_key: "connect.cal_com.name", description: "Nom du connecteur cal_com", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.cal_com.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.cal_com.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.cal_com.name⟩, locale: i18n_locale:⟨fr⟩, text: "Cal.com", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Cal.com"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.cal_com.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.cal_com.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.cal_com.name⟩, locale: i18n_locale:⟨en⟩, text: "Cal.com", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Cal.com"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.cal_com.description⟩) THEN (
    CREATE i18n_key:⟨connect.cal_com.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "cal_com.description", full_key: "connect.cal_com.description", description: "Description du connecteur cal_com", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.cal_com.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.cal_com.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.cal_com.description⟩, locale: i18n_locale:⟨fr⟩, text: "Prise de rendez-vous Cal.com : réservations, types de rendez-vous, disponibilités et équipes.", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Prise de rendez-vous Cal.com : réservations, types de rendez-vous, disponibilités et équipes."), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.cal_com.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.cal_com.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.cal_com.description⟩, locale: i18n_locale:⟨en⟩, text: "Cal.com scheduling: bookings, event types, availability and teams.", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Prise de rendez-vous Cal.com : réservations, types de rendez-vous, disponibilités et équipes."), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.surveymonkey.name⟩) THEN (
    CREATE i18n_key:⟨connect.surveymonkey.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "surveymonkey.name", full_key: "connect.surveymonkey.name", description: "Nom du connecteur surveymonkey", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.surveymonkey.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.surveymonkey.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.surveymonkey.name⟩, locale: i18n_locale:⟨fr⟩, text: "SurveyMonkey", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("SurveyMonkey"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.surveymonkey.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.surveymonkey.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.surveymonkey.name⟩, locale: i18n_locale:⟨en⟩, text: "SurveyMonkey", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("SurveyMonkey"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.surveymonkey.description⟩) THEN (
    CREATE i18n_key:⟨connect.surveymonkey.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "surveymonkey.description", full_key: "connect.surveymonkey.description", description: "Description du connecteur surveymonkey", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.surveymonkey.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.surveymonkey.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.surveymonkey.description⟩, locale: i18n_locale:⟨fr⟩, text: "Enquêtes SurveyMonkey : enquêtes, questions, collecteurs, invitations, contacts et réponses.", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Enquêtes SurveyMonkey : enquêtes, questions, collecteurs, invitations, contacts et réponses."), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.surveymonkey.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.surveymonkey.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.surveymonkey.description⟩, locale: i18n_locale:⟨en⟩, text: "SurveyMonkey surveys: surveys, questions, collectors, invitations, contacts and responses.", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Enquêtes SurveyMonkey : enquêtes, questions, collecteurs, invitations, contacts et réponses."), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.attio.events⟩) THEN (
    CREATE i18n_key:⟨connect.attio.events⟩ CONTENT { namespace: i18n_namespace:connect, name: "attio.events", full_key: "connect.attio.events", description: "Déclencheur events de attio", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.attio.events", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.attio.events", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.attio.events⟩, locale: i18n_locale:⟨fr⟩, text: "Événement Attio", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement Attio"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.attio.events", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.attio.events", "en", "installation"] CONTENT { key: i18n_key:⟨connect.attio.events⟩, locale: i18n_locale:⟨en⟩, text: "Attio event", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement Attio"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.cal_com.events⟩) THEN (
    CREATE i18n_key:⟨connect.cal_com.events⟩ CONTENT { namespace: i18n_namespace:connect, name: "cal_com.events", full_key: "connect.cal_com.events", description: "Déclencheur events de cal_com", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.cal_com.events", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.cal_com.events", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.cal_com.events⟩, locale: i18n_locale:⟨fr⟩, text: "Événement Cal.com", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement Cal.com"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.cal_com.events", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.cal_com.events", "en", "installation"] CONTENT { key: i18n_key:⟨connect.cal_com.events⟩, locale: i18n_locale:⟨en⟩, text: "Cal.com event", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement Cal.com"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.quickbooks.events_legacy⟩) THEN (
    CREATE i18n_key:⟨connect.quickbooks.events_legacy⟩ CONTENT { namespace: i18n_namespace:connect, name: "quickbooks.events_legacy", full_key: "connect.quickbooks.events_legacy", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.quickbooks.events_legacy", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.quickbooks.events_legacy", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.quickbooks.events_legacy⟩, locale: i18n_locale:⟨fr⟩, text: "Événement QuickBooks (ancien format)", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement QuickBooks (ancien format)"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.quickbooks.events_legacy", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.quickbooks.events_legacy", "en", "installation"] CONTENT { key: i18n_key:⟨connect.quickbooks.events_legacy⟩, locale: i18n_locale:⟨en⟩, text: "QuickBooks event (legacy format)", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement QuickBooks (ancien format)"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.trello.events⟩) THEN (
    CREATE i18n_key:⟨connect.trello.events⟩ CONTENT { namespace: i18n_namespace:connect, name: "trello.events", full_key: "connect.trello.events", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.trello.events", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.trello.events", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.trello.events⟩, locale: i18n_locale:⟨fr⟩, text: "Événement Trello", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement Trello"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.trello.events", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.trello.events", "en", "installation"] CONTENT { key: i18n_key:⟨connect.trello.events⟩, locale: i18n_locale:⟨en⟩, text: "Trello event", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement Trello"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.intercom.events⟩) THEN (
    CREATE i18n_key:⟨connect.intercom.events⟩ CONTENT { namespace: i18n_namespace:connect, name: "intercom.events", full_key: "connect.intercom.events", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.intercom.events", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.intercom.events", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.intercom.events⟩, locale: i18n_locale:⟨fr⟩, text: "Événement Intercom", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement Intercom"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.intercom.events", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.intercom.events", "en", "installation"] CONTENT { key: i18n_key:⟨connect.intercom.events⟩, locale: i18n_locale:⟨en⟩, text: "Intercom event", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement Intercom"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.webflow.events⟩) THEN (
    CREATE i18n_key:⟨connect.webflow.events⟩ CONTENT { namespace: i18n_namespace:connect, name: "webflow.events", full_key: "connect.webflow.events", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.webflow.events", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.webflow.events", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.webflow.events⟩, locale: i18n_locale:⟨fr⟩, text: "Événement Webflow", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement Webflow"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.webflow.events", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.webflow.events", "en", "installation"] CONTENT { key: i18n_key:⟨connect.webflow.events⟩, locale: i18n_locale:⟨en⟩, text: "Webflow event", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement Webflow"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.box.events⟩) THEN (
    CREATE i18n_key:⟨connect.box.events⟩ CONTENT { namespace: i18n_namespace:connect, name: "box.events", full_key: "connect.box.events", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.box.events", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.box.events", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.box.events⟩, locale: i18n_locale:⟨fr⟩, text: "Événement Box", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement Box"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.box.events", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.box.events", "en", "installation"] CONTENT { key: i18n_key:⟨connect.box.events⟩, locale: i18n_locale:⟨en⟩, text: "Box event", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement Box"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.zendesk.events⟩) THEN (
    CREATE i18n_key:⟨connect.zendesk.events⟩ CONTENT { namespace: i18n_namespace:connect, name: "zendesk.events", full_key: "connect.zendesk.events", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.zendesk.events", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.zendesk.events", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.zendesk.events⟩, locale: i18n_locale:⟨fr⟩, text: "Événement Zendesk", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement Zendesk"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.zendesk.events", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.zendesk.events", "en", "installation"] CONTENT { key: i18n_key:⟨connect.zendesk.events⟩, locale: i18n_locale:⟨en⟩, text: "Zendesk event", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement Zendesk"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.hubspot.events⟩) THEN (
    CREATE i18n_key:⟨connect.hubspot.events⟩ CONTENT { namespace: i18n_namespace:connect, name: "hubspot.events", full_key: "connect.hubspot.events", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.hubspot.events", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.hubspot.events", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.hubspot.events⟩, locale: i18n_locale:⟨fr⟩, text: "Événement HubSpot", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement HubSpot"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.hubspot.events", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.hubspot.events", "en", "installation"] CONTENT { key: i18n_key:⟨connect.hubspot.events⟩, locale: i18n_locale:⟨en⟩, text: "HubSpot event", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement HubSpot"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.opendatasoft.name⟩) THEN (
    CREATE i18n_key:⟨connect.opendatasoft.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "opendatasoft.name", full_key: "connect.opendatasoft.name", description: "Nom du connecteur opendatasoft", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.opendatasoft.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.opendatasoft.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.opendatasoft.name⟩, locale: i18n_locale:⟨fr⟩, text: "Opendatasoft", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Opendatasoft"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.opendatasoft.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.opendatasoft.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.opendatasoft.name⟩, locale: i18n_locale:⟨en⟩, text: "Opendatasoft", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Opendatasoft"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.opendatasoft.description⟩) THEN (
    CREATE i18n_key:⟨connect.opendatasoft.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "opendatasoft.description", full_key: "connect.opendatasoft.description", description: "Description du connecteur opendatasoft", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.opendatasoft.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.opendatasoft.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.opendatasoft.description⟩, locale: i18n_locale:⟨fr⟩, text: "Portail de données Opendatasoft (Huwise) à l'adresse saisie : jeux de données, enregistrements et facettes, en lecture.", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Portail de données Opendatasoft (Huwise) à l'adresse saisie : jeux de données, enregistrements et facettes, en lecture."), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.opendatasoft.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.opendatasoft.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.opendatasoft.description⟩, locale: i18n_locale:⟨en⟩, text: "Opendatasoft (Huwise) data portal at the address entered: datasets, records and facets, read only.", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Portail de données Opendatasoft (Huwise) à l'adresse saisie : jeux de données, enregistrements et facettes, en lecture."), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.data_fair.name⟩) THEN (
    CREATE i18n_key:⟨connect.data_fair.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "data_fair.name", full_key: "connect.data_fair.name", description: "Nom du connecteur data_fair", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.data_fair.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.data_fair.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.data_fair.name⟩, locale: i18n_locale:⟨fr⟩, text: "Data Fair", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Data Fair"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.data_fair.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.data_fair.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.data_fair.name⟩, locale: i18n_locale:⟨en⟩, text: "Data Fair", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Data Fair"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.data_fair.description⟩) THEN (
    CREATE i18n_key:⟨connect.data_fair.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "data_fair.description", full_key: "connect.data_fair.description", description: "Description du connecteur data_fair", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.data_fair.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.data_fair.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.data_fair.description⟩, locale: i18n_locale:⟨fr⟩, text: "Instance Data Fair (Koumoul) à l'adresse saisie : jeux de données, lignes et agrégations, en lecture.", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Instance Data Fair (Koumoul) à l'adresse saisie : jeux de données, lignes et agrégations, en lecture."), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.data_fair.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.data_fair.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.data_fair.description⟩, locale: i18n_locale:⟨en⟩, text: "Data Fair (Koumoul) instance at the address entered: datasets, lines and aggregations, read only.", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Instance Data Fair (Koumoul) à l'adresse saisie : jeux de données, lignes et agrégations, en lecture."), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.odoo.name⟩) THEN (
    CREATE i18n_key:⟨connect.odoo.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "odoo.name", full_key: "connect.odoo.name", description: "Nom du connecteur odoo", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.odoo.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.odoo.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.odoo.name⟩, locale: i18n_locale:⟨fr⟩, text: "Odoo", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Odoo"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.odoo.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.odoo.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.odoo.name⟩, locale: i18n_locale:⟨en⟩, text: "Odoo", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Odoo"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.odoo.description⟩) THEN (
    CREATE i18n_key:⟨connect.odoo.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "odoo.description", full_key: "connect.odoo.description", description: "Description du connecteur odoo", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.odoo.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.odoo.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.odoo.description⟩, locale: i18n_locale:⟨fr⟩, text: "Contacts, devis, factures, stocks et fiches d'un serveur Odoo, à l'adresse de votre entreprise", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Contacts, devis, factures, stocks et fiches d'un serveur Odoo, à l'adresse de votre entreprise"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.odoo.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.odoo.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.odoo.description⟩, locale: i18n_locale:⟨en⟩, text: "Contacts, quotations, invoices, stock and records of an Odoo server, at your company's address", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Contacts, devis, factures, stocks et fiches d'un serveur Odoo, à l'adresse de votre entreprise"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.prestashop.name⟩) THEN (
    CREATE i18n_key:⟨connect.prestashop.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "prestashop.name", full_key: "connect.prestashop.name", description: "Nom du connecteur prestashop", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.prestashop.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.prestashop.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.prestashop.name⟩, locale: i18n_locale:⟨fr⟩, text: "PrestaShop", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("PrestaShop"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.prestashop.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.prestashop.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.prestashop.name⟩, locale: i18n_locale:⟨en⟩, text: "PrestaShop", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("PrestaShop"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.prestashop.description⟩) THEN (
    CREATE i18n_key:⟨connect.prestashop.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "prestashop.description", full_key: "connect.prestashop.description", description: "Description du connecteur prestashop", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.prestashop.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.prestashop.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.prestashop.description⟩, locale: i18n_locale:⟨fr⟩, text: "Produits, stocks, clients et commandes d'une boutique PrestaShop 9, à son adresse", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Produits, stocks, clients et commandes d'une boutique PrestaShop 9, à son adresse"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.prestashop.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.prestashop.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.prestashop.description⟩, locale: i18n_locale:⟨en⟩, text: "Products, stock, customers and orders of a PrestaShop 9 store, at its own address", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Produits, stocks, clients et commandes d'une boutique PrestaShop 9, à son adresse"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.dolibarr.name⟩) THEN (
    CREATE i18n_key:⟨connect.dolibarr.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "dolibarr.name", full_key: "connect.dolibarr.name", description: "Nom du connecteur dolibarr", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.dolibarr.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.dolibarr.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.dolibarr.name⟩, locale: i18n_locale:⟨fr⟩, text: "Dolibarr", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Dolibarr"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.dolibarr.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.dolibarr.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.dolibarr.name⟩, locale: i18n_locale:⟨en⟩, text: "Dolibarr", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Dolibarr"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.dolibarr.description⟩) THEN (
    CREATE i18n_key:⟨connect.dolibarr.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "dolibarr.description", full_key: "connect.dolibarr.description", description: "Description du connecteur dolibarr", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.dolibarr.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.dolibarr.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.dolibarr.description⟩, locale: i18n_locale:⟨fr⟩, text: "Tiers, devis, commandes, factures, stock et interventions d'une instance Dolibarr, à son adresse", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Tiers, devis, commandes, factures, stock et interventions d'une instance Dolibarr, à son adresse"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.dolibarr.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.dolibarr.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.dolibarr.description⟩, locale: i18n_locale:⟨en⟩, text: "Third parties, proposals, orders, invoices, stock and interventions of a Dolibarr instance, at its own address", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Tiers, devis, commandes, factures, stock et interventions d'une instance Dolibarr, à son adresse"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.wordpress.name⟩) THEN (
    CREATE i18n_key:⟨connect.wordpress.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "wordpress.name", full_key: "connect.wordpress.name", description: "Nom du connecteur wordpress", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.wordpress.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.wordpress.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.wordpress.name⟩, locale: i18n_locale:⟨fr⟩, text: "WordPress", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("WordPress"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.wordpress.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.wordpress.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.wordpress.name⟩, locale: i18n_locale:⟨en⟩, text: "WordPress", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("WordPress"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.wordpress.description⟩) THEN (
    CREATE i18n_key:⟨connect.wordpress.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "wordpress.description", full_key: "connect.wordpress.description", description: "Description du connecteur wordpress", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.wordpress.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.wordpress.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.wordpress.description⟩, locale: i18n_locale:⟨fr⟩, text: "Articles, pages, commentaires et médias d'un site WordPress, à son adresse", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Articles, pages, commentaires et médias d'un site WordPress, à son adresse"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.wordpress.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.wordpress.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.wordpress.description⟩, locale: i18n_locale:⟨en⟩, text: "Posts, pages, comments and media of a WordPress site, at its own address", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Articles, pages, commentaires et médias d'un site WordPress, à son adresse"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.magento.name⟩) THEN (
    CREATE i18n_key:⟨connect.magento.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "magento.name", full_key: "connect.magento.name", description: "Nom du connecteur magento", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.magento.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.magento.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.magento.name⟩, locale: i18n_locale:⟨fr⟩, text: "Magento", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Magento"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.magento.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.magento.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.magento.name⟩, locale: i18n_locale:⟨en⟩, text: "Magento", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Magento"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.magento.description⟩) THEN (
    CREATE i18n_key:⟨connect.magento.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "magento.description", full_key: "connect.magento.description", description: "Description du connecteur magento", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.magento.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.magento.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.magento.description⟩, locale: i18n_locale:⟨fr⟩, text: "Commandes, produits, stock et clients d'une boutique Magento 2, à son adresse", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Commandes, produits, stock et clients d'une boutique Magento 2, à son adresse"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.magento.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.magento.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.magento.description⟩, locale: i18n_locale:⟨en⟩, text: "Orders, products, stock and customers of a Magento 2 store, at its own address", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Commandes, produits, stock et clients d'une boutique Magento 2, à son adresse"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.close.name⟩) THEN (
    CREATE i18n_key:⟨connect.close.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "close.name", full_key: "connect.close.name", description: "Nom du connecteur close", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.close.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.close.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.close.name⟩, locale: i18n_locale:⟨fr⟩, text: "Close", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Close"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.close.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.close.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.close.name⟩, locale: i18n_locale:⟨en⟩, text: "Close", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Close"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.close.description⟩) THEN (
    CREATE i18n_key:⟨connect.close.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "close.description", full_key: "connect.close.description", description: "Description du connecteur close", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.close.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.close.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.close.description⟩, locale: i18n_locale:⟨fr⟩, text: "CRM commercial Close : pistes, contacts, affaires, activités, tâches, séquences et rapports.", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("CRM commercial Close : pistes, contacts, affaires, activités, tâches, séquences et rapports."), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.close.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.close.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.close.description⟩, locale: i18n_locale:⟨en⟩, text: "Close sales CRM: leads, contacts, opportunities, activities, tasks, sequences and reports.", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("CRM commercial Close : pistes, contacts, affaires, activités, tâches, séquences et rapports."), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.folk.name⟩) THEN (
    CREATE i18n_key:⟨connect.folk.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "folk.name", full_key: "connect.folk.name", description: "Nom du connecteur folk", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.folk.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.folk.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.folk.name⟩, locale: i18n_locale:⟨fr⟩, text: "folk", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("folk"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.folk.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.folk.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.folk.name⟩, locale: i18n_locale:⟨en⟩, text: "folk", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("folk"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.folk.description⟩) THEN (
    CREATE i18n_key:⟨connect.folk.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "folk.description", full_key: "connect.folk.description", description: "Description du connecteur folk", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.folk.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.folk.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.folk.description⟩, locale: i18n_locale:⟨fr⟩, text: "CRM folk : personnes, entreprises, groupes, affaires, notes, tâches, campagnes et tableaux de bord (clé d'API)", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("CRM folk : personnes, entreprises, groupes, affaires, notes, tâches, campagnes et tableaux de bord (clé d'API)"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.folk.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.folk.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.folk.description⟩, locale: i18n_locale:⟨en⟩, text: "folk CRM: people, companies, groups, deals, notes, tasks, campaigns and dashboards (API key)", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("CRM folk : personnes, entreprises, groupes, affaires, notes, tâches, campagnes et tableaux de bord (clé d'API)"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.folk.events⟩) THEN (
    CREATE i18n_key:⟨connect.folk.events⟩ CONTENT { namespace: i18n_namespace:connect, name: "folk.events", full_key: "connect.folk.events", description: "Déclencheur events de folk", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.folk.events", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.folk.events", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.folk.events⟩, locale: i18n_locale:⟨fr⟩, text: "Événement de folk", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement de folk"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.folk.events", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.folk.events", "en", "installation"] CONTENT { key: i18n_key:⟨connect.folk.events⟩, locale: i18n_locale:⟨en⟩, text: "folk event", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement de folk"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.aircall.name⟩) THEN (
    CREATE i18n_key:⟨connect.aircall.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "aircall.name", full_key: "connect.aircall.name", description: "Nom du connecteur aircall", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.aircall.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.aircall.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.aircall.name⟩, locale: i18n_locale:⟨fr⟩, text: "Aircall", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Aircall"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.aircall.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.aircall.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.aircall.name⟩, locale: i18n_locale:⟨en⟩, text: "Aircall", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Aircall"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.aircall.description⟩) THEN (
    CREATE i18n_key:⟨connect.aircall.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "aircall.description", full_key: "connect.aircall.description", description: "Description du connecteur aircall", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.aircall.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.aircall.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.aircall.description⟩, locale: i18n_locale:⟨fr⟩, text: "Téléphonie Aircall : appels, transcriptions, campagnes, messages, numéros, contacts et équipes (clé d'API ou OAuth 2.0)", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Téléphonie Aircall : appels, transcriptions, campagnes, messages, numéros, contacts et équipes (clé d'API ou OAuth 2.0)"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.aircall.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.aircall.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.aircall.description⟩, locale: i18n_locale:⟨en⟩, text: "Aircall phone system: calls, transcripts, campaigns, messages, numbers, contacts and teams (API key or OAuth 2.0)", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Téléphonie Aircall : appels, transcriptions, campagnes, messages, numéros, contacts et équipes (clé d'API ou OAuth 2.0)"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.aircall.events⟩) THEN (
    CREATE i18n_key:⟨connect.aircall.events⟩ CONTENT { namespace: i18n_namespace:connect, name: "aircall.events", full_key: "connect.aircall.events", description: "Déclencheur events de aircall", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.aircall.events", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.aircall.events", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.aircall.events⟩, locale: i18n_locale:⟨fr⟩, text: "Événement d'Aircall", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement d'Aircall"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.aircall.events", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.aircall.events", "en", "installation"] CONTENT { key: i18n_key:⟨connect.aircall.events⟩, locale: i18n_locale:⟨en⟩, text: "Aircall event", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement d'Aircall"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.crisp.name⟩) THEN (
    CREATE i18n_key:⟨connect.crisp.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "crisp.name", full_key: "connect.crisp.name", description: "Nom du connecteur crisp", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.crisp.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.crisp.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.crisp.name⟩, locale: i18n_locale:⟨fr⟩, text: "Crisp", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Crisp"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.crisp.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.crisp.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.crisp.name⟩, locale: i18n_locale:⟨en⟩, text: "Crisp", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Crisp"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.crisp.description⟩) THEN (
    CREATE i18n_key:⟨connect.crisp.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "crisp.description", full_key: "connect.crisp.description", description: "Description du connecteur crisp", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.crisp.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.crisp.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.crisp.description⟩, locale: i18n_locale:⟨fr⟩, text: "Messagerie et support Crisp : conversations, messages, profils, visiteurs, centre d'aide et modèles de campagne (jeton de l'espace de travail)", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Messagerie et support Crisp : conversations, messages, profils, visiteurs, centre d'aide et modèles de campagne (jeton de l'espace de travail)"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.crisp.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.crisp.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.crisp.description⟩, locale: i18n_locale:⟨en⟩, text: "Crisp messaging and support: conversations, messages, people profiles, visitors, helpdesk and campaign templates (workspace token)", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Messagerie et support Crisp : conversations, messages, profils, visiteurs, centre d'aide et modèles de campagne (jeton de l'espace de travail)"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.nocrm.name⟩) THEN (
    CREATE i18n_key:⟨connect.nocrm.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "nocrm.name", full_key: "connect.nocrm.name", description: "Nom du connecteur nocrm", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.nocrm.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.nocrm.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.nocrm.name⟩, locale: i18n_locale:⟨fr⟩, text: "noCRM.io", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("noCRM.io"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.nocrm.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.nocrm.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.nocrm.name⟩, locale: i18n_locale:⟨en⟩, text: "noCRM.io", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("noCRM.io"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.nocrm.description⟩) THEN (
    CREATE i18n_key:⟨connect.nocrm.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "nocrm.description", full_key: "connect.nocrm.description", description: "Description du connecteur nocrm", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.nocrm.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.nocrm.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.nocrm.description⟩, locale: i18n_locale:⟨fr⟩, text: "CRM de prospection noCRM.io : leads, commentaires, fichiers de prospection, suivis après-vente, dossiers clients, personnes et équipes.", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("CRM de prospection noCRM.io : leads, commentaires, fichiers de prospection, suivis après-vente, dossiers clients, personnes et équipes."), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.nocrm.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.nocrm.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.nocrm.description⟩, locale: i18n_locale:⟨en⟩, text: "noCRM.io prospecting CRM: leads, comments, prospecting lists, post-sales, client folders, users and teams.", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("CRM de prospection noCRM.io : leads, commentaires, fichiers de prospection, suivis après-vente, dossiers clients, personnes et équipes."), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.salesforce.name⟩) THEN (
    CREATE i18n_key:⟨connect.salesforce.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "salesforce.name", full_key: "connect.salesforce.name", description: "Nom du connecteur salesforce", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.salesforce.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.salesforce.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.salesforce.name⟩, locale: i18n_locale:⟨fr⟩, text: "Salesforce", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Salesforce"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.salesforce.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.salesforce.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.salesforce.name⟩, locale: i18n_locale:⟨en⟩, text: "Salesforce", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Salesforce"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.salesforce.description⟩) THEN (
    CREATE i18n_key:⟨connect.salesforce.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "salesforce.description", full_key: "connect.salesforce.description", description: "Description du connecteur salesforce", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.salesforce.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.salesforce.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.salesforce.description⟩, locale: i18n_locale:⟨fr⟩, text: "CRM Salesforce : fiches, requêtes, recherche, approbations et fichiers", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("CRM Salesforce : fiches, requêtes, recherche, approbations et fichiers"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.salesforce.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.salesforce.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.salesforce.description⟩, locale: i18n_locale:⟨en⟩, text: "Salesforce CRM: records, queries, search, approvals and files", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("CRM Salesforce : fiches, requêtes, recherche, approbations et fichiers"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.gocardless.name⟩) THEN (
    CREATE i18n_key:⟨connect.gocardless.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "gocardless.name", full_key: "connect.gocardless.name", description: "Nom du connecteur gocardless", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.gocardless.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.gocardless.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.gocardless.name⟩, locale: i18n_locale:⟨fr⟩, text: "GoCardless", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("GoCardless"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.gocardless.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.gocardless.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.gocardless.name⟩, locale: i18n_locale:⟨en⟩, text: "GoCardless", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("GoCardless"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.gocardless.description⟩) THEN (
    CREATE i18n_key:⟨connect.gocardless.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "gocardless.description", full_key: "connect.gocardless.description", description: "Description du connecteur gocardless", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.gocardless.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.gocardless.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.gocardless.description⟩, locale: i18n_locale:⟨fr⟩, text: "Prélèvements GoCardless : mandats, clients, paiements, abonnements, échéanciers, remboursements et virements reçus", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Prélèvements GoCardless : mandats, clients, paiements, abonnements, échéanciers, remboursements et virements reçus"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.gocardless.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.gocardless.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.gocardless.description⟩, locale: i18n_locale:⟨en⟩, text: "GoCardless bank debits: mandates, customers, payments, subscriptions, instalments, refunds and payouts", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Prélèvements GoCardless : mandats, clients, paiements, abonnements, échéanciers, remboursements et virements reçus"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.gocardless.events⟩) THEN (
    CREATE i18n_key:⟨connect.gocardless.events⟩ CONTENT { namespace: i18n_namespace:connect, name: "gocardless.events", full_key: "connect.gocardless.events", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.gocardless.events", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.gocardless.events", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.gocardless.events⟩, locale: i18n_locale:⟨fr⟩, text: "Événement GoCardless (paiement, mandat, abonnement, virement)", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement GoCardless (paiement, mandat, abonnement, virement)"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.gocardless.events", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.gocardless.events", "en", "installation"] CONTENT { key: i18n_key:⟨connect.gocardless.events⟩, locale: i18n_locale:⟨en⟩, text: "GoCardless event (payment, mandate, subscription, payout)", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement GoCardless (paiement, mandat, abonnement, virement)"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.mollie.name⟩) THEN (
    CREATE i18n_key:⟨connect.mollie.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "mollie.name", full_key: "connect.mollie.name", description: "Nom du connecteur mollie", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.mollie.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.mollie.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.mollie.name⟩, locale: i18n_locale:⟨fr⟩, text: "Mollie", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Mollie"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.mollie.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.mollie.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.mollie.name⟩, locale: i18n_locale:⟨en⟩, text: "Mollie", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Mollie"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.mollie.description⟩) THEN (
    CREATE i18n_key:⟨connect.mollie.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "mollie.description", full_key: "connect.mollie.description", description: "Description du connecteur mollie", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.mollie.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.mollie.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.mollie.description⟩, locale: i18n_locale:⟨fr⟩, text: "Paiements Mollie : paiements, liens de paiement, remboursements, clients, mandats, abonnements, soldes et factures", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Paiements Mollie : paiements, liens de paiement, remboursements, clients, mandats, abonnements, soldes et factures"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.mollie.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.mollie.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.mollie.description⟩, locale: i18n_locale:⟨en⟩, text: "Mollie payments: payments, payment links, refunds, customers, mandates, subscriptions, balances and invoices", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Paiements Mollie : paiements, liens de paiement, remboursements, clients, mandats, abonnements, soldes et factures"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.mollie.events⟩) THEN (
    CREATE i18n_key:⟨connect.mollie.events⟩ CONTENT { namespace: i18n_namespace:connect, name: "mollie.events", full_key: "connect.mollie.events", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.mollie.events", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.mollie.events", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.mollie.events⟩, locale: i18n_locale:⟨fr⟩, text: "Événement Mollie (paiement, lien, facture, virement)", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement Mollie (paiement, lien, facture, virement)"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.mollie.events", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.mollie.events", "en", "installation"] CONTENT { key: i18n_key:⟨connect.mollie.events⟩, locale: i18n_locale:⟨en⟩, text: "Mollie event (payment, link, invoice, transfer)", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement Mollie (paiement, lien, facture, virement)"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.stancer.name⟩) THEN (
    CREATE i18n_key:⟨connect.stancer.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "stancer.name", full_key: "connect.stancer.name", description: "Nom du connecteur stancer", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.stancer.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.stancer.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.stancer.name⟩, locale: i18n_locale:⟨fr⟩, text: "Stancer", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Stancer"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.stancer.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.stancer.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.stancer.name⟩, locale: i18n_locale:⟨en⟩, text: "Stancer", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Stancer"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.stancer.description⟩) THEN (
    CREATE i18n_key:⟨connect.stancer.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "stancer.description", full_key: "connect.stancer.description", description: "Description du connecteur stancer", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.stancer.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.stancer.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.stancer.description⟩, locale: i18n_locale:⟨fr⟩, text: "Paiements Stancer : intentions de paiement, paiements, remboursements, clients, mandats SEPA et versements", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Paiements Stancer : intentions de paiement, paiements, remboursements, clients, mandats SEPA et versements"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.stancer.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.stancer.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.stancer.description⟩, locale: i18n_locale:⟨en⟩, text: "Stancer payments: payment intents, payments, refunds, customers, SEPA mandates and payouts", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Paiements Stancer : intentions de paiement, paiements, remboursements, clients, mandats SEPA et versements"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.stancer.payments_polled⟩) THEN (
    CREATE i18n_key:⟨connect.stancer.payments_polled⟩ CONTENT { namespace: i18n_namespace:connect, name: "stancer.payments_polled", full_key: "connect.stancer.payments_polled", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.stancer.payments_polled", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.stancer.payments_polled", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.stancer.payments_polled⟩, locale: i18n_locale:⟨fr⟩, text: "Nouveau paiement Stancer", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Nouveau paiement Stancer"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.stancer.payments_polled", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.stancer.payments_polled", "en", "installation"] CONTENT { key: i18n_key:⟨connect.stancer.payments_polled⟩, locale: i18n_locale:⟨en⟩, text: "New Stancer payment", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Nouveau paiement Stancer"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.square.name⟩) THEN (
    CREATE i18n_key:⟨connect.square.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "square.name", full_key: "connect.square.name", description: "Nom du connecteur square", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.square.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.square.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.square.name⟩, locale: i18n_locale:⟨fr⟩, text: "Square", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Square"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.square.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.square.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.square.name⟩, locale: i18n_locale:⟨en⟩, text: "Square", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Square"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.square.description⟩) THEN (
    CREATE i18n_key:⟨connect.square.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "square.description", full_key: "connect.square.description", description: "Description du connecteur square", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.square.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.square.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.square.description⟩, locale: i18n_locale:⟨fr⟩, text: "Commerce Square : paiements, remboursements, commandes, catalogue, clients, factures, stocks et équipe", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Commerce Square : paiements, remboursements, commandes, catalogue, clients, factures, stocks et équipe"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.square.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.square.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.square.description⟩, locale: i18n_locale:⟨en⟩, text: "Square commerce: payments, refunds, orders, catalog, customers, invoices, inventory and team", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Commerce Square : paiements, remboursements, commandes, catalogue, clients, factures, stocks et équipe"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.square.events⟩) THEN (
    CREATE i18n_key:⟨connect.square.events⟩ CONTENT { namespace: i18n_namespace:connect, name: "square.events", full_key: "connect.square.events", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.square.events", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.square.events", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.square.events⟩, locale: i18n_locale:⟨fr⟩, text: "Événement Square (alerte signée)", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement Square (alerte signée)"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.square.events", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.square.events", "en", "installation"] CONTENT { key: i18n_key:⟨connect.square.events⟩, locale: i18n_locale:⟨en⟩, text: "Square event (signed webhook)", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement Square (alerte signée)"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.paypal.name⟩) THEN (
    CREATE i18n_key:⟨connect.paypal.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "paypal.name", full_key: "connect.paypal.name", description: "Nom du connecteur paypal", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.paypal.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.paypal.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.paypal.name⟩, locale: i18n_locale:⟨fr⟩, text: "PayPal", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("PayPal"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.paypal.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.paypal.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.paypal.name⟩, locale: i18n_locale:⟨en⟩, text: "PayPal", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("PayPal"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.paypal.description⟩) THEN (
    CREATE i18n_key:⟨connect.paypal.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "paypal.description", full_key: "connect.paypal.description", description: "Description du connecteur paypal", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.paypal.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.paypal.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.paypal.description⟩, locale: i18n_locale:⟨fr⟩, text: "Encaissement PayPal : commandes, paiements, remboursements, factures, abonnements, virements groupés et litiges", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Encaissement PayPal : commandes, paiements, remboursements, factures, abonnements, virements groupés et litiges"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.paypal.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.paypal.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.paypal.description⟩, locale: i18n_locale:⟨en⟩, text: "PayPal checkout: orders, payments, refunds, invoices, subscriptions, payouts and disputes", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Encaissement PayPal : commandes, paiements, remboursements, factures, abonnements, virements groupés et litiges"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.paypal.transactions_polled⟩) THEN (
    CREATE i18n_key:⟨connect.paypal.transactions_polled⟩ CONTENT { namespace: i18n_namespace:connect, name: "paypal.transactions_polled", full_key: "connect.paypal.transactions_polled", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.paypal.transactions_polled", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.paypal.transactions_polled", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.paypal.transactions_polled⟩, locale: i18n_locale:⟨fr⟩, text: "Nouvelle transaction PayPal", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Nouvelle transaction PayPal"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.paypal.transactions_polled", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.paypal.transactions_polled", "en", "installation"] CONTENT { key: i18n_key:⟨connect.paypal.transactions_polled⟩, locale: i18n_locale:⟨en⟩, text: "New PayPal transaction", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Nouvelle transaction PayPal"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.payplug.name⟩) THEN (
    CREATE i18n_key:⟨connect.payplug.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "payplug.name", full_key: "connect.payplug.name", description: "Nom du connecteur payplug", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.payplug.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.payplug.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.payplug.name⟩, locale: i18n_locale:⟨fr⟩, text: "PayPlug", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("PayPlug"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.payplug.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.payplug.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.payplug.name⟩, locale: i18n_locale:⟨en⟩, text: "PayPlug", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("PayPlug"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.payplug.description⟩) THEN (
    CREATE i18n_key:⟨connect.payplug.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "payplug.description", full_key: "connect.payplug.description", description: "Description du connecteur payplug", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.payplug.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.payplug.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.payplug.description⟩, locale: i18n_locale:⟨fr⟩, text: "Encaissement PayPlug : paiements par carte, paiements différés, remboursements et paiement en plusieurs fois", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Encaissement PayPlug : paiements par carte, paiements différés, remboursements et paiement en plusieurs fois"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.payplug.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.payplug.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.payplug.description⟩, locale: i18n_locale:⟨en⟩, text: "PayPlug payments: card payments, deferred payments, refunds and installment plans", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Encaissement PayPlug : paiements par carte, paiements différés, remboursements et paiement en plusieurs fois"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.payplug.payments_polled⟩) THEN (
    CREATE i18n_key:⟨connect.payplug.payments_polled⟩ CONTENT { namespace: i18n_namespace:connect, name: "payplug.payments_polled", full_key: "connect.payplug.payments_polled", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.payplug.payments_polled", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.payplug.payments_polled", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.payplug.payments_polled⟩, locale: i18n_locale:⟨fr⟩, text: "Paiement encaissé avec PayPlug", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Paiement encaissé avec PayPlug"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.payplug.payments_polled", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.payplug.payments_polled", "en", "installation"] CONTENT { key: i18n_key:⟨connect.payplug.payments_polled⟩, locale: i18n_locale:⟨en⟩, text: "PayPlug payment received", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Paiement encaissé avec PayPlug"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.chift.name⟩) THEN (
    CREATE i18n_key:⟨connect.chift.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "chift.name", full_key: "connect.chift.name", description: "Nom du connecteur chift", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.chift.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.chift.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.chift.name⟩, locale: i18n_locale:⟨fr⟩, text: "Chift", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Chift"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.chift.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.chift.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.chift.name⟩, locale: i18n_locale:⟨en⟩, text: "Chift", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Chift"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.chift.description⟩) THEN (
    CREATE i18n_key:⟨connect.chift.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "chift.description", full_key: "connect.chift.description", description: "Description du connecteur chift", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.chift.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.chift.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.chift.description⟩, locale: i18n_locale:⟨fr⟩, text: "API unifiée de Chift : comptabilité, facturation, caisse, commerce, banque, paiements, hôtellerie et dépenses des logiciels de vos clients", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("API unifiée de Chift : comptabilité, facturation, caisse, commerce, banque, paiements, hôtellerie et dépenses des logiciels de vos clients"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.chift.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.chift.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.chift.description⟩, locale: i18n_locale:⟨en⟩, text: "Chift unified API: accounting, invoicing, point of sale, commerce, banking, payments, hospitality and spend of your clients' software", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("API unifiée de Chift : comptabilité, facturation, caisse, commerce, banque, paiements, hôtellerie et dépenses des logiciels de vos clients"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.chift.events⟩) THEN (
    CREATE i18n_key:⟨connect.chift.events⟩ CONTENT { namespace: i18n_namespace:connect, name: "chift.events", full_key: "connect.chift.events", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.chift.events", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.chift.events", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.chift.events⟩, locale: i18n_locale:⟨fr⟩, text: "Événement Chift (alerte signée)", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement Chift (alerte signée)"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.chift.events", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.chift.events", "en", "installation"] CONTENT { key: i18n_key:⟨connect.chift.events⟩, locale: i18n_locale:⟨en⟩, text: "Chift event (signed webhook)", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement Chift (alerte signée)"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.xero.name⟩) THEN (
    CREATE i18n_key:⟨connect.xero.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "xero.name", full_key: "connect.xero.name", description: "Nom du connecteur xero", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.xero.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.xero.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.xero.name⟩, locale: i18n_locale:⟨fr⟩, text: "Xero", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Xero"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.xero.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.xero.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.xero.name⟩, locale: i18n_locale:⟨en⟩, text: "Xero", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Xero"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.xero.description⟩) THEN (
    CREATE i18n_key:⟨connect.xero.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "xero.description", full_key: "connect.xero.description", description: "Description du connecteur xero", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.xero.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.xero.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.xero.description⟩, locale: i18n_locale:⟨fr⟩, text: "Comptabilité en ligne Xero : factures, avoirs, contacts, paiements, banque, écritures, rapports, fichiers, immobilisations et projets", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Comptabilité en ligne Xero : factures, avoirs, contacts, paiements, banque, écritures, rapports, fichiers, immobilisations et projets"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.xero.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.xero.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.xero.description⟩, locale: i18n_locale:⟨en⟩, text: "Xero online accounting: invoices, credit notes, contacts, payments, banking, journals, reports, files, fixed assets and projects", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Comptabilité en ligne Xero : factures, avoirs, contacts, paiements, banque, écritures, rapports, fichiers, immobilisations et projets"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.xero.events⟩) THEN (
    CREATE i18n_key:⟨connect.xero.events⟩ CONTENT { namespace: i18n_namespace:connect, name: "xero.events", full_key: "connect.xero.events", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.xero.events", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.xero.events", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.xero.events⟩, locale: i18n_locale:⟨fr⟩, text: "Événement Xero (alerte signée)", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement Xero (alerte signée)"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.xero.events", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.xero.events", "en", "installation"] CONTENT { key: i18n_key:⟨connect.xero.events⟩, locale: i18n_locale:⟨en⟩, text: "Xero event (signed webhook)", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement Xero (alerte signée)"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.sage_accounting.name⟩) THEN (
    CREATE i18n_key:⟨connect.sage_accounting.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "sage_accounting.name", full_key: "connect.sage_accounting.name", description: "Nom du connecteur sage_accounting", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.sage_accounting.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.sage_accounting.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.sage_accounting.name⟩, locale: i18n_locale:⟨fr⟩, text: "Sage Accounting", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Sage Accounting"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.sage_accounting.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.sage_accounting.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.sage_accounting.name⟩, locale: i18n_locale:⟨en⟩, text: "Sage Accounting", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Sage Accounting"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.sage_accounting.description⟩) THEN (
    CREATE i18n_key:⟨connect.sage_accounting.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "sage_accounting.description", full_key: "connect.sage_accounting.description", description: "Description du connecteur sage_accounting", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.sage_accounting.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.sage_accounting.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.sage_accounting.description⟩, locale: i18n_locale:⟨fr⟩, text: "Comptabilité en ligne Sage Accounting (Canada, Royaume-Uni et Irlande) : ventes, achats, paiements, banque, contacts, articles, plan de comptes, écritures et taxes", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Comptabilité en ligne Sage Accounting (Canada, Royaume-Uni et Irlande) : ventes, achats, paiements, banque, contacts, articles, plan de comptes, écritures et taxes"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.sage_accounting.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.sage_accounting.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.sage_accounting.description⟩, locale: i18n_locale:⟨en⟩, text: "Sage Accounting online accounting (Canada, United Kingdom and Ireland): sales, purchases, payments, banking, contacts, items, chart of accounts, journals and taxes", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Comptabilité en ligne Sage Accounting (Canada, Royaume-Uni et Irlande) : ventes, achats, paiements, banque, contacts, articles, plan de comptes, écritures et taxes"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.sage_accounting.documents_polled⟩) THEN (
    CREATE i18n_key:⟨connect.sage_accounting.documents_polled⟩ CONTENT { namespace: i18n_namespace:connect, name: "sage_accounting.documents_polled", full_key: "connect.sage_accounting.documents_polled", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.sage_accounting.documents_polled", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.sage_accounting.documents_polled", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.sage_accounting.documents_polled⟩, locale: i18n_locale:⟨fr⟩, text: "Document nouveau ou modifié dans Sage Accounting", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Document nouveau ou modifié dans Sage Accounting"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.sage_accounting.documents_polled", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.sage_accounting.documents_polled", "en", "installation"] CONTENT { key: i18n_key:⟨connect.sage_accounting.documents_polled⟩, locale: i18n_locale:⟨en⟩, text: "New or updated document in Sage Accounting", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Document nouveau ou modifié dans Sage Accounting"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.vosfactures.name⟩) THEN (
    CREATE i18n_key:⟨connect.vosfactures.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "vosfactures.name", full_key: "connect.vosfactures.name", description: "Nom du connecteur vosfactures", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.vosfactures.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.vosfactures.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.vosfactures.name⟩, locale: i18n_locale:⟨fr⟩, text: "VosFactures", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("VosFactures"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.vosfactures.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.vosfactures.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.vosfactures.name⟩, locale: i18n_locale:⟨en⟩, text: "VosFactures", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("VosFactures"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.vosfactures.description⟩) THEN (
    CREATE i18n_key:⟨connect.vosfactures.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "vosfactures.description", full_key: "connect.vosfactures.description", description: "Description du connecteur vosfactures", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.vosfactures.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.vosfactures.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.vosfactures.description⟩, locale: i18n_locale:⟨fr⟩, text: "Facturation en ligne VosFactures : factures, devis, avoirs, récurrences, contacts, produits, stock et paiements", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Facturation en ligne VosFactures : factures, devis, avoirs, récurrences, contacts, produits, stock et paiements"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.vosfactures.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.vosfactures.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.vosfactures.description⟩, locale: i18n_locale:⟨en⟩, text: "VosFactures online invoicing: invoices, quotes, credit notes, recurring documents, contacts, products, stock and payments", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Facturation en ligne VosFactures : factures, devis, avoirs, récurrences, contacts, produits, stock et paiements"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.vosfactures.documents_polled⟩) THEN (
    CREATE i18n_key:⟨connect.vosfactures.documents_polled⟩ CONTENT { namespace: i18n_namespace:connect, name: "vosfactures.documents_polled", full_key: "connect.vosfactures.documents_polled", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.vosfactures.documents_polled", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.vosfactures.documents_polled", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.vosfactures.documents_polled⟩, locale: i18n_locale:⟨fr⟩, text: "Document nouveau ou modifié dans VosFactures", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Document nouveau ou modifié dans VosFactures"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.vosfactures.documents_polled", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.vosfactures.documents_polled", "en", "installation"] CONTENT { key: i18n_key:⟨connect.vosfactures.documents_polled⟩, locale: i18n_locale:⟨en⟩, text: "New or updated document in VosFactures", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Document nouveau ou modifié dans VosFactures"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.myunisoft.name⟩) THEN (
    CREATE i18n_key:⟨connect.myunisoft.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "myunisoft.name", full_key: "connect.myunisoft.name", description: "Nom du connecteur myunisoft", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.myunisoft.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.myunisoft.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.myunisoft.name⟩, locale: i18n_locale:⟨fr⟩, text: "MyUnisoft", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("MyUnisoft"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.myunisoft.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.myunisoft.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.myunisoft.name⟩, locale: i18n_locale:⟨en⟩, text: "MyUnisoft", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("MyUnisoft"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.myunisoft.description⟩) THEN (
    CREATE i18n_key:⟨connect.myunisoft.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "myunisoft.description", full_key: "connect.myunisoft.description", description: "Description du connecteur myunisoft", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.myunisoft.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.myunisoft.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.myunisoft.description⟩, locale: i18n_locale:⟨fr⟩, text: "Production comptable MyUnisoft : écritures, plan comptable, balance, analytique, dossiers, révision, documents et exports", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Production comptable MyUnisoft : écritures, plan comptable, balance, analytique, dossiers, révision, documents et exports"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.myunisoft.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.myunisoft.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.myunisoft.description⟩, locale: i18n_locale:⟨en⟩, text: "MyUnisoft accounting production: entries, chart of accounts, balance, analytics, folders, review, documents and exports", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Production comptable MyUnisoft : écritures, plan comptable, balance, analytique, dossiers, révision, documents et exports"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.myunisoft.events⟩) THEN (
    CREATE i18n_key:⟨connect.myunisoft.events⟩ CONTENT { namespace: i18n_namespace:connect, name: "myunisoft.events", full_key: "connect.myunisoft.events", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.myunisoft.events", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.myunisoft.events", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.myunisoft.events⟩, locale: i18n_locale:⟨fr⟩, text: "Événement MyUnisoft (alerte signée)", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement MyUnisoft (alerte signée)"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.myunisoft.events", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.myunisoft.events", "en", "installation"] CONTENT { key: i18n_key:⟨connect.myunisoft.events⟩, locale: i18n_locale:⟨en⟩, text: "MyUnisoft event (signed webhook)", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement MyUnisoft (alerte signée)"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.myunisoft.entries_polled⟩) THEN (
    CREATE i18n_key:⟨connect.myunisoft.entries_polled⟩ CONTENT { namespace: i18n_namespace:connect, name: "myunisoft.entries_polled", full_key: "connect.myunisoft.entries_polled", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.myunisoft.entries_polled", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.myunisoft.entries_polled", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.myunisoft.entries_polled⟩, locale: i18n_locale:⟨fr⟩, text: "Écriture enregistrée dans MyUnisoft", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Écriture enregistrée dans MyUnisoft"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.myunisoft.entries_polled", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.myunisoft.entries_polled", "en", "installation"] CONTENT { key: i18n_key:⟨connect.myunisoft.entries_polled⟩, locale: i18n_locale:⟨en⟩, text: "Entry recorded in MyUnisoft", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Écriture enregistrée dans MyUnisoft"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.sage_active.name⟩) THEN (
    CREATE i18n_key:⟨connect.sage_active.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "sage_active.name", full_key: "connect.sage_active.name", description: "Nom du connecteur sage_active", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.sage_active.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.sage_active.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.sage_active.name⟩, locale: i18n_locale:⟨fr⟩, text: "Sage Active", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Sage Active"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.sage_active.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.sage_active.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.sage_active.name⟩, locale: i18n_locale:⟨en⟩, text: "Sage Active", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Sage Active"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.sage_active.description⟩) THEN (
    CREATE i18n_key:⟨connect.sage_active.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "sage_active.description", full_key: "connect.sage_active.description", description: "Description du connecteur sage_active", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.sage_active.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.sage_active.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.sage_active.description⟩, locale: i18n_locale:⟨fr⟩, text: "Gestion en ligne Sage Active : comptabilité, clients et fournisseurs, articles, ventes, achats, banque et remises SEPA", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Gestion en ligne Sage Active : comptabilité, clients et fournisseurs, articles, ventes, achats, banque et remises SEPA"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.sage_active.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.sage_active.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.sage_active.description⟩, locale: i18n_locale:⟨en⟩, text: "Sage Active online management: accounting, customers and suppliers, products, sales, purchases, banking and SEPA batches", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Gestion en ligne Sage Active : comptabilité, clients et fournisseurs, articles, ventes, achats, banque et remises SEPA"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.sage_active.records_polled⟩) THEN (
    CREATE i18n_key:⟨connect.sage_active.records_polled⟩ CONTENT { namespace: i18n_namespace:connect, name: "sage_active.records_polled", full_key: "connect.sage_active.records_polled", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.sage_active.records_polled", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.sage_active.records_polled", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.sage_active.records_polled⟩, locale: i18n_locale:⟨fr⟩, text: "Fiche ou document créé ou modifié dans Sage Active", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Fiche ou document créé ou modifié dans Sage Active"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.sage_active.records_polled", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.sage_active.records_polled", "en", "installation"] CONTENT { key: i18n_key:⟨connect.sage_active.records_polled⟩, locale: i18n_locale:⟨en⟩, text: "Record created or updated in Sage Active", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Fiche ou document créé ou modifié dans Sage Active"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.jira.name⟩) THEN (
    CREATE i18n_key:⟨connect.jira.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "jira.name", full_key: "connect.jira.name", description: "Nom du connecteur jira", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.jira.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.jira.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.jira.name⟩, locale: i18n_locale:⟨fr⟩, text: "Jira", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Jira"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.jira.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.jira.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.jira.name⟩, locale: i18n_locale:⟨en⟩, text: "Jira", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Jira"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.jira.description⟩) THEN (
    CREATE i18n_key:⟨connect.jira.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "jira.description", full_key: "connect.jira.description", description: "Description du connecteur jira", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.jira.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.jira.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.jira.description⟩, locale: i18n_locale:⟨fr⟩, text: "Suivi de tickets Jira : tickets, commentaires, pièces jointes, temps passé, projets, versions, composants, filtres, tableaux de bord et recherche", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Suivi de tickets Jira : tickets, commentaires, pièces jointes, temps passé, projets, versions, composants, filtres, tableaux de bord et recherche"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.jira.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.jira.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.jira.description⟩, locale: i18n_locale:⟨en⟩, text: "Jira issue tracking: issues, comments, attachments, worklogs, projects, versions, components, filters, dashboards and search", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Suivi de tickets Jira : tickets, commentaires, pièces jointes, temps passé, projets, versions, composants, filtres, tableaux de bord et recherche"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.jira.events⟩) THEN (
    CREATE i18n_key:⟨connect.jira.events⟩ CONTENT { namespace: i18n_namespace:connect, name: "jira.events", full_key: "connect.jira.events", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.jira.events", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.jira.events", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.jira.events⟩, locale: i18n_locale:⟨fr⟩, text: "Événement Jira (alerte signée)", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement Jira (alerte signée)"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.jira.events", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.jira.events", "en", "installation"] CONTENT { key: i18n_key:⟨connect.jira.events⟩, locale: i18n_locale:⟨en⟩, text: "Jira event (signed webhook)", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement Jira (alerte signée)"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.jira.issues_polled⟩) THEN (
    CREATE i18n_key:⟨connect.jira.issues_polled⟩ CONTENT { namespace: i18n_namespace:connect, name: "jira.issues_polled", full_key: "connect.jira.issues_polled", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.jira.issues_polled", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.jira.issues_polled", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.jira.issues_polled⟩, locale: i18n_locale:⟨fr⟩, text: "Ticket Jira créé ou modifié", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Ticket Jira créé ou modifié"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.jira.issues_polled", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.jira.issues_polled", "en", "installation"] CONTENT { key: i18n_key:⟨connect.jira.issues_polled⟩, locale: i18n_locale:⟨en⟩, text: "Jira issue created or updated", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Ticket Jira créé ou modifié"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.confluence.name⟩) THEN (
    CREATE i18n_key:⟨connect.confluence.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "confluence.name", full_key: "connect.confluence.name", description: "Nom du connecteur confluence", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.confluence.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.confluence.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.confluence.name⟩, locale: i18n_locale:⟨fr⟩, text: "Confluence", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Confluence"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.confluence.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.confluence.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.confluence.name⟩, locale: i18n_locale:⟨en⟩, text: "Confluence", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Confluence"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.confluence.description⟩) THEN (
    CREATE i18n_key:⟨connect.confluence.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "confluence.description", full_key: "connect.confluence.description", description: "Description du connecteur confluence", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.confluence.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.confluence.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.confluence.description⟩, locale: i18n_locale:⟨fr⟩, text: "Documentation d'équipe Confluence : espaces, pages, articles de blog, commentaires, pièces jointes, étiquettes, tâches et recherche", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Documentation d'équipe Confluence : espaces, pages, articles de blog, commentaires, pièces jointes, étiquettes, tâches et recherche"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.confluence.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.confluence.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.confluence.description⟩, locale: i18n_locale:⟨en⟩, text: "Confluence team documentation: spaces, pages, blog posts, comments, attachments, labels, tasks and search", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Documentation d'équipe Confluence : espaces, pages, articles de blog, commentaires, pièces jointes, étiquettes, tâches et recherche"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.confluence.pages_polled⟩) THEN (
    CREATE i18n_key:⟨connect.confluence.pages_polled⟩ CONTENT { namespace: i18n_namespace:connect, name: "confluence.pages_polled", full_key: "connect.confluence.pages_polled", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.confluence.pages_polled", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.confluence.pages_polled", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.confluence.pages_polled⟩, locale: i18n_locale:⟨fr⟩, text: "Page Confluence créée ou modifiée", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Page Confluence créée ou modifiée"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.confluence.pages_polled", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.confluence.pages_polled", "en", "installation"] CONTENT { key: i18n_key:⟨connect.confluence.pages_polled⟩, locale: i18n_locale:⟨en⟩, text: "Confluence page created or updated", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Page Confluence créée ou modifiée"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.gitlab.name⟩) THEN (
    CREATE i18n_key:⟨connect.gitlab.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "gitlab.name", full_key: "connect.gitlab.name", description: "Nom du connecteur gitlab", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.gitlab.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.gitlab.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.gitlab.name⟩, locale: i18n_locale:⟨fr⟩, text: "GitLab", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("GitLab"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.gitlab.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.gitlab.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.gitlab.name⟩, locale: i18n_locale:⟨en⟩, text: "GitLab", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("GitLab"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.gitlab.description⟩) THEN (
    CREATE i18n_key:⟨connect.gitlab.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "gitlab.description", full_key: "connect.gitlab.description", description: "Description du connecteur gitlab", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.gitlab.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.gitlab.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.gitlab.description⟩, locale: i18n_locale:⟨fr⟩, text: "Développement logiciel avec GitLab, en ligne ou installé chez vous : projets, tickets, demandes de fusion, dépôt, pipelines, versions et déploiements", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Développement logiciel avec GitLab, en ligne ou installé chez vous : projets, tickets, demandes de fusion, dépôt, pipelines, versions et déploiements"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.gitlab.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.gitlab.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.gitlab.description⟩, locale: i18n_locale:⟨en⟩, text: "Software development with GitLab, hosted or self-managed: projects, issues, merge requests, repository, pipelines, releases and deployments", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Développement logiciel avec GitLab, en ligne ou installé chez vous : projets, tickets, demandes de fusion, dépôt, pipelines, versions et déploiements"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.gitlab.events⟩) THEN (
    CREATE i18n_key:⟨connect.gitlab.events⟩ CONTENT { namespace: i18n_namespace:connect, name: "gitlab.events", full_key: "connect.gitlab.events", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.gitlab.events", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.gitlab.events", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.gitlab.events⟩, locale: i18n_locale:⟨fr⟩, text: "Événement GitLab (alerte signée)", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement GitLab (alerte signée)"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.gitlab.events", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.gitlab.events", "en", "installation"] CONTENT { key: i18n_key:⟨connect.gitlab.events⟩, locale: i18n_locale:⟨en⟩, text: "GitLab event (signed webhook)", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement GitLab (alerte signée)"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.gitlab.events_token⟩) THEN (
    CREATE i18n_key:⟨connect.gitlab.events_token⟩ CONTENT { namespace: i18n_namespace:connect, name: "gitlab.events_token", full_key: "connect.gitlab.events_token", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.gitlab.events_token", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.gitlab.events_token", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.gitlab.events_token⟩, locale: i18n_locale:⟨fr⟩, text: "Événement GitLab (jeton secret, anciennes installations)", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement GitLab (jeton secret, anciennes installations)"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.gitlab.events_token", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.gitlab.events_token", "en", "installation"] CONTENT { key: i18n_key:⟨connect.gitlab.events_token⟩, locale: i18n_locale:⟨en⟩, text: "GitLab event (secret token, older installations)", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement GitLab (jeton secret, anciennes installations)"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.gitlab.issues_polled⟩) THEN (
    CREATE i18n_key:⟨connect.gitlab.issues_polled⟩ CONTENT { namespace: i18n_namespace:connect, name: "gitlab.issues_polled", full_key: "connect.gitlab.issues_polled", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.gitlab.issues_polled", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.gitlab.issues_polled", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.gitlab.issues_polled⟩, locale: i18n_locale:⟨fr⟩, text: "Ticket GitLab créé ou modifié", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Ticket GitLab créé ou modifié"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.gitlab.issues_polled", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.gitlab.issues_polled", "en", "installation"] CONTENT { key: i18n_key:⟨connect.gitlab.issues_polled⟩, locale: i18n_locale:⟨en⟩, text: "GitLab issue created or updated", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Ticket GitLab créé ou modifié"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.gitlab.merge_requests_polled⟩) THEN (
    CREATE i18n_key:⟨connect.gitlab.merge_requests_polled⟩ CONTENT { namespace: i18n_namespace:connect, name: "gitlab.merge_requests_polled", full_key: "connect.gitlab.merge_requests_polled", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.gitlab.merge_requests_polled", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.gitlab.merge_requests_polled", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.gitlab.merge_requests_polled⟩, locale: i18n_locale:⟨fr⟩, text: "Demande de fusion GitLab créée ou modifiée", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Demande de fusion GitLab créée ou modifiée"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.gitlab.merge_requests_polled", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.gitlab.merge_requests_polled", "en", "installation"] CONTENT { key: i18n_key:⟨connect.gitlab.merge_requests_polled⟩, locale: i18n_locale:⟨en⟩, text: "GitLab merge request created or updated", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Demande de fusion GitLab créée ou modifiée"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.bitbucket.name⟩) THEN (
    CREATE i18n_key:⟨connect.bitbucket.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "bitbucket.name", full_key: "connect.bitbucket.name", description: "Nom du connecteur bitbucket", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.bitbucket.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.bitbucket.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.bitbucket.name⟩, locale: i18n_locale:⟨fr⟩, text: "Bitbucket", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Bitbucket"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.bitbucket.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.bitbucket.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.bitbucket.name⟩, locale: i18n_locale:⟨en⟩, text: "Bitbucket", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Bitbucket"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.bitbucket.description⟩) THEN (
    CREATE i18n_key:⟨connect.bitbucket.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "bitbucket.description", full_key: "connect.bitbucket.description", description: "Description du connecteur bitbucket", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.bitbucket.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.bitbucket.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.bitbucket.description⟩, locale: i18n_locale:⟨fr⟩, text: "Dépôts de code Bitbucket : dépôts, branches, commits, demandes de fusion, pipelines et extraits de code", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Dépôts de code Bitbucket : dépôts, branches, commits, demandes de fusion, pipelines et extraits de code"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.bitbucket.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.bitbucket.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.bitbucket.description⟩, locale: i18n_locale:⟨en⟩, text: "Bitbucket code repositories: repositories, branches, commits, pull requests, pipelines and snippets", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Dépôts de code Bitbucket : dépôts, branches, commits, demandes de fusion, pipelines et extraits de code"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.bitbucket.events⟩) THEN (
    CREATE i18n_key:⟨connect.bitbucket.events⟩ CONTENT { namespace: i18n_namespace:connect, name: "bitbucket.events", full_key: "connect.bitbucket.events", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.bitbucket.events", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.bitbucket.events", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.bitbucket.events⟩, locale: i18n_locale:⟨fr⟩, text: "Événement Bitbucket (alerte signée)", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement Bitbucket (alerte signée)"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.bitbucket.events", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.bitbucket.events", "en", "installation"] CONTENT { key: i18n_key:⟨connect.bitbucket.events⟩, locale: i18n_locale:⟨en⟩, text: "Bitbucket event (signed webhook)", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement Bitbucket (alerte signée)"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.miro.name⟩) THEN (
    CREATE i18n_key:⟨connect.miro.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "miro.name", full_key: "connect.miro.name", description: "Nom du connecteur miro", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.miro.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.miro.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.miro.name⟩, locale: i18n_locale:⟨fr⟩, text: "Miro", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Miro"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.miro.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.miro.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.miro.name⟩, locale: i18n_locale:⟨en⟩, text: "Miro", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Miro"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.miro.description⟩) THEN (
    CREATE i18n_key:⟨connect.miro.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "miro.description", full_key: "connect.miro.description", description: "Description du connecteur miro", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.miro.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.miro.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.miro.description⟩, locale: i18n_locale:⟨fr⟩, text: "Tableaux blancs partagés Miro : tableaux, éléments, cadres, liens, groupes, étiquettes et membres", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Tableaux blancs partagés Miro : tableaux, éléments, cadres, liens, groupes, étiquettes et membres"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.miro.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.miro.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.miro.description⟩, locale: i18n_locale:⟨en⟩, text: "Miro shared whiteboards: boards, items, frames, connectors, groups, tags and members", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Tableaux blancs partagés Miro : tableaux, éléments, cadres, liens, groupes, étiquettes et membres"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.miro.boards_polled⟩) THEN (
    CREATE i18n_key:⟨connect.miro.boards_polled⟩ CONTENT { namespace: i18n_namespace:connect, name: "miro.boards_polled", full_key: "connect.miro.boards_polled", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.miro.boards_polled", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.miro.boards_polled", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.miro.boards_polled⟩, locale: i18n_locale:⟨fr⟩, text: "Tableau Miro créé ou modifié", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Tableau Miro créé ou modifié"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.miro.boards_polled", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.miro.boards_polled", "en", "installation"] CONTENT { key: i18n_key:⟨connect.miro.boards_polled⟩, locale: i18n_locale:⟨en⟩, text: "Miro board created or updated", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Tableau Miro créé ou modifié"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.smartsheet.name⟩) THEN (
    CREATE i18n_key:⟨connect.smartsheet.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "smartsheet.name", full_key: "connect.smartsheet.name", description: "Nom du connecteur smartsheet", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.smartsheet.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.smartsheet.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.smartsheet.name⟩, locale: i18n_locale:⟨fr⟩, text: "Smartsheet", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Smartsheet"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.smartsheet.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.smartsheet.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.smartsheet.name⟩, locale: i18n_locale:⟨en⟩, text: "Smartsheet", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Smartsheet"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.smartsheet.description⟩) THEN (
    CREATE i18n_key:⟨connect.smartsheet.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "smartsheet.description", full_key: "connect.smartsheet.description", description: "Description du connecteur smartsheet", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.smartsheet.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.smartsheet.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.smartsheet.description⟩, locale: i18n_locale:⟨fr⟩, text: "Feuilles de suivi Smartsheet : feuilles, lignes, colonnes, commentaires, pièces jointes, rapports, tableaux de bord et espaces de travail", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Feuilles de suivi Smartsheet : feuilles, lignes, colonnes, commentaires, pièces jointes, rapports, tableaux de bord et espaces de travail"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.smartsheet.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.smartsheet.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.smartsheet.description⟩, locale: i18n_locale:⟨en⟩, text: "Smartsheet work management: sheets, rows, columns, comments, attachments, reports, dashboards and workspaces", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Feuilles de suivi Smartsheet : feuilles, lignes, colonnes, commentaires, pièces jointes, rapports, tableaux de bord et espaces de travail"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.smartsheet.row_changes⟩) THEN (
    CREATE i18n_key:⟨connect.smartsheet.row_changes⟩ CONTENT { namespace: i18n_namespace:connect, name: "smartsheet.row_changes", full_key: "connect.smartsheet.row_changes", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.smartsheet.row_changes", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.smartsheet.row_changes", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.smartsheet.row_changes⟩, locale: i18n_locale:⟨fr⟩, text: "Ligne Smartsheet créée ou modifiée", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Ligne Smartsheet créée ou modifiée"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.smartsheet.row_changes", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.smartsheet.row_changes", "en", "installation"] CONTENT { key: i18n_key:⟨connect.smartsheet.row_changes⟩, locale: i18n_locale:⟨en⟩, text: "Smartsheet row created or updated", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Ligne Smartsheet créée ou modifiée"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.kizeo_forms.name⟩) THEN (
    CREATE i18n_key:⟨connect.kizeo_forms.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "kizeo_forms.name", full_key: "connect.kizeo_forms.name", description: "Nom du connecteur kizeo_forms", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.kizeo_forms.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.kizeo_forms.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.kizeo_forms.name⟩, locale: i18n_locale:⟨fr⟩, text: "Kizeo Forms", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Kizeo Forms"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.kizeo_forms.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.kizeo_forms.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.kizeo_forms.name⟩, locale: i18n_locale:⟨en⟩, text: "Kizeo Forms", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Kizeo Forms"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.kizeo_forms.description⟩) THEN (
    CREATE i18n_key:⟨connect.kizeo_forms.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "kizeo_forms.description", full_key: "connect.kizeo_forms.description", description: "Description du connecteur kizeo_forms", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.kizeo_forms.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.kizeo_forms.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.kizeo_forms.description⟩, locale: i18n_locale:⟨fr⟩, text: "Formulaires de terrain Kizeo Forms : formulaires, saisies, exports, listes externes, utilisateurs et groupes", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Formulaires de terrain Kizeo Forms : formulaires, saisies, exports, listes externes, utilisateurs et groupes"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.kizeo_forms.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.kizeo_forms.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.kizeo_forms.description⟩, locale: i18n_locale:⟨en⟩, text: "Kizeo Forms field forms: forms, entries, exports, external lists, users and groups", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Formulaires de terrain Kizeo Forms : formulaires, saisies, exports, listes externes, utilisateurs et groupes"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.kizeo_forms.form_data_polled⟩) THEN (
    CREATE i18n_key:⟨connect.kizeo_forms.form_data_polled⟩ CONTENT { namespace: i18n_namespace:connect, name: "kizeo_forms.form_data_polled", full_key: "connect.kizeo_forms.form_data_polled", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.kizeo_forms.form_data_polled", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.kizeo_forms.form_data_polled", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.kizeo_forms.form_data_polled⟩, locale: i18n_locale:⟨fr⟩, text: "Saisie Kizeo Forms créée ou modifiée", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Saisie Kizeo Forms créée ou modifiée"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.kizeo_forms.form_data_polled", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.kizeo_forms.form_data_polled", "en", "installation"] CONTENT { key: i18n_key:⟨connect.kizeo_forms.form_data_polled⟩, locale: i18n_locale:⟨en⟩, text: "Kizeo Forms entry created or updated", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Saisie Kizeo Forms créée ou modifiée"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.yuman.name⟩) THEN (
    CREATE i18n_key:⟨connect.yuman.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "yuman.name", full_key: "connect.yuman.name", description: "Nom du connecteur yuman", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.yuman.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.yuman.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.yuman.name⟩, locale: i18n_locale:⟨fr⟩, text: "Yuman", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Yuman"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.yuman.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.yuman.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.yuman.name⟩, locale: i18n_locale:⟨en⟩, text: "Yuman", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Yuman"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.yuman.description⟩) THEN (
    CREATE i18n_key:⟨connect.yuman.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "yuman.description", full_key: "connect.yuman.description", description: "Description du connecteur yuman", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.yuman.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.yuman.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.yuman.description⟩, locale: i18n_locale:⟨fr⟩, text: "Gestion d'interventions Yuman : clients, sites, équipements, contrats, interventions, devis, factures, stock et achats", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Gestion d'interventions Yuman : clients, sites, équipements, contrats, interventions, devis, factures, stock et achats"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.yuman.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.yuman.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.yuman.description⟩, locale: i18n_locale:⟨en⟩, text: "Yuman field service management: clients, sites, equipment, contracts, work orders, quotes, invoices, stock and purchases", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Gestion d'interventions Yuman : clients, sites, équipements, contrats, interventions, devis, factures, stock et achats"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.yuman.workorders_polled⟩) THEN (
    CREATE i18n_key:⟨connect.yuman.workorders_polled⟩ CONTENT { namespace: i18n_namespace:connect, name: "yuman.workorders_polled", full_key: "connect.yuman.workorders_polled", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.yuman.workorders_polled", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.yuman.workorders_polled", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.yuman.workorders_polled⟩, locale: i18n_locale:⟨fr⟩, text: "Intervention Yuman créée ou modifiée", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Intervention Yuman créée ou modifiée"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.yuman.workorders_polled", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.yuman.workorders_polled", "en", "installation"] CONTENT { key: i18n_key:⟨connect.yuman.workorders_polled⟩, locale: i18n_locale:⟨en⟩, text: "Yuman work order created or updated", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Intervention Yuman créée ou modifiée"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.synchroteam.name⟩) THEN (
    CREATE i18n_key:⟨connect.synchroteam.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "synchroteam.name", full_key: "connect.synchroteam.name", description: "Nom du connecteur synchroteam", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.synchroteam.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.synchroteam.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.synchroteam.name⟩, locale: i18n_locale:⟨fr⟩, text: "Synchroteam", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Synchroteam"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.synchroteam.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.synchroteam.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.synchroteam.name⟩, locale: i18n_locale:⟨en⟩, text: "Synchroteam", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Synchroteam"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.synchroteam.description⟩) THEN (
    CREATE i18n_key:⟨connect.synchroteam.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "synchroteam.description", full_key: "connect.synchroteam.description", description: "Description du connecteur synchroteam", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.synchroteam.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.synchroteam.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.synchroteam.description⟩, locale: i18n_locale:⟨fr⟩, text: "Gestion d'interventions Synchroteam : clients, sites, équipements, interventions, rapports, contrats, pièces, stock et factures", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Gestion d'interventions Synchroteam : clients, sites, équipements, interventions, rapports, contrats, pièces, stock et factures"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.synchroteam.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.synchroteam.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.synchroteam.description⟩, locale: i18n_locale:⟨en⟩, text: "Synchroteam field service management: customers, sites, equipment, jobs, reports, contracts, parts, stock and invoices", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Gestion d'interventions Synchroteam : clients, sites, équipements, interventions, rapports, contrats, pièces, stock et factures"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.synchroteam.jobs_polled⟩) THEN (
    CREATE i18n_key:⟨connect.synchroteam.jobs_polled⟩ CONTENT { namespace: i18n_namespace:connect, name: "synchroteam.jobs_polled", full_key: "connect.synchroteam.jobs_polled", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.synchroteam.jobs_polled", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.synchroteam.jobs_polled", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.synchroteam.jobs_polled⟩, locale: i18n_locale:⟨fr⟩, text: "Intervention Synchroteam créée ou modifiée", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Intervention Synchroteam créée ou modifiée"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.synchroteam.jobs_polled", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.synchroteam.jobs_polled", "en", "installation"] CONTENT { key: i18n_key:⟨connect.synchroteam.jobs_polled⟩, locale: i18n_locale:⟨en⟩, text: "Synchroteam job created or updated", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Intervention Synchroteam créée ou modifiée"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.dashdoc.name⟩) THEN (
    CREATE i18n_key:⟨connect.dashdoc.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "dashdoc.name", full_key: "connect.dashdoc.name", description: "Nom du connecteur dashdoc", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.dashdoc.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.dashdoc.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.dashdoc.name⟩, locale: i18n_locale:⟨fr⟩, text: "Dashdoc", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Dashdoc"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.dashdoc.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.dashdoc.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.dashdoc.name⟩, locale: i18n_locale:⟨en⟩, text: "Dashdoc", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Dashdoc"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.dashdoc.description⟩) THEN (
    CREATE i18n_key:⟨connect.dashdoc.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "dashdoc.description", full_key: "connect.dashdoc.description", description: "Description du connecteur dashdoc", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.dashdoc.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.dashdoc.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.dashdoc.description⟩, locale: i18n_locale:⟨fr⟩, text: "Gestion du transport routier Dashdoc : transports, documents, partenaires, flotte, planning, factures, quais et déchets", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Gestion du transport routier Dashdoc : transports, documents, partenaires, flotte, planning, factures, quais et déchets"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.dashdoc.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.dashdoc.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.dashdoc.description⟩, locale: i18n_locale:⟨en⟩, text: "Dashdoc road transport management: transports, documents, partners, fleet, planning, invoices, docks and waste", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Gestion du transport routier Dashdoc : transports, documents, partenaires, flotte, planning, factures, quais et déchets"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.dashdoc.events⟩) THEN (
    CREATE i18n_key:⟨connect.dashdoc.events⟩ CONTENT { namespace: i18n_namespace:connect, name: "dashdoc.events", full_key: "connect.dashdoc.events", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.dashdoc.events", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.dashdoc.events", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.dashdoc.events⟩, locale: i18n_locale:⟨fr⟩, text: "Événement Dashdoc (webhook)", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement Dashdoc (webhook)"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.dashdoc.events", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.dashdoc.events", "en", "installation"] CONTENT { key: i18n_key:⟨connect.dashdoc.events⟩, locale: i18n_locale:⟨en⟩, text: "Dashdoc event (webhook)", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement Dashdoc (webhook)"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.mapotempo.name⟩) THEN (
    CREATE i18n_key:⟨connect.mapotempo.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "mapotempo.name", full_key: "connect.mapotempo.name", description: "Nom du connecteur mapotempo", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.mapotempo.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.mapotempo.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.mapotempo.name⟩, locale: i18n_locale:⟨fr⟩, text: "Mapotempo", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Mapotempo"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.mapotempo.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.mapotempo.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.mapotempo.name⟩, locale: i18n_locale:⟨en⟩, text: "Mapotempo", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Mapotempo"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.mapotempo.description⟩) THEN (
    CREATE i18n_key:⟨connect.mapotempo.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "mapotempo.description", full_key: "connect.mapotempo.description", description: "Description du connecteur mapotempo", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.mapotempo.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.mapotempo.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.mapotempo.description⟩, locale: i18n_locale:⟨fr⟩, text: "Optimisation de tournées Mapotempo : destinations, visites, tournées, véhicules, dépôts, zonages et équipements embarqués", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Optimisation de tournées Mapotempo : destinations, visites, tournées, véhicules, dépôts, zonages et équipements embarqués"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.mapotempo.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.mapotempo.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.mapotempo.description⟩, locale: i18n_locale:⟨en⟩, text: "Mapotempo route optimisation: destinations, visits, routes, vehicles, stores, zonings and on-board devices", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Optimisation de tournées Mapotempo : destinations, visites, tournées, véhicules, dépôts, zonages et équipements embarqués"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.samsara.name⟩) THEN (
    CREATE i18n_key:⟨connect.samsara.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "samsara.name", full_key: "connect.samsara.name", description: "Nom du connecteur samsara", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.samsara.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.samsara.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.samsara.name⟩, locale: i18n_locale:⟨fr⟩, text: "Samsara", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Samsara"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.samsara.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.samsara.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.samsara.name⟩, locale: i18n_locale:⟨en⟩, text: "Samsara", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Samsara"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.samsara.description⟩) THEN (
    CREATE i18n_key:⟨connect.samsara.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "samsara.description", full_key: "connect.samsara.description", description: "Description du connecteur samsara", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.samsara.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.samsara.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.samsara.description⟩, locale: i18n_locale:⟨fr⟩, text: "Suivi de flotte Samsara : véhicules, conducteurs, itinéraires, documents, entretien, sécurité, carburant et capteurs", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Suivi de flotte Samsara : véhicules, conducteurs, itinéraires, documents, entretien, sécurité, carburant et capteurs"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.samsara.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.samsara.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.samsara.description⟩, locale: i18n_locale:⟨en⟩, text: "Samsara fleet tracking: vehicles, drivers, routes, documents, maintenance, safety, fuel and sensors", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Suivi de flotte Samsara : véhicules, conducteurs, itinéraires, documents, entretien, sécurité, carburant et capteurs"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.samsara.routes_polled⟩) THEN (
    CREATE i18n_key:⟨connect.samsara.routes_polled⟩ CONTENT { namespace: i18n_namespace:connect, name: "samsara.routes_polled", full_key: "connect.samsara.routes_polled", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.samsara.routes_polled", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.samsara.routes_polled", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.samsara.routes_polled⟩, locale: i18n_locale:⟨fr⟩, text: "Étape ou itinéraire Samsara modifié", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Étape ou itinéraire Samsara modifié"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.samsara.routes_polled", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.samsara.routes_polled", "en", "installation"] CONTENT { key: i18n_key:⟨connect.samsara.routes_polled⟩, locale: i18n_locale:⟨en⟩, text: "Samsara route or stop updated", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Étape ou itinéraire Samsara modifié"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.samsara.form_submissions_polled⟩) THEN (
    CREATE i18n_key:⟨connect.samsara.form_submissions_polled⟩ CONTENT { namespace: i18n_namespace:connect, name: "samsara.form_submissions_polled", full_key: "connect.samsara.form_submissions_polled", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.samsara.form_submissions_polled", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.samsara.form_submissions_polled", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.samsara.form_submissions_polled⟩, locale: i18n_locale:⟨fr⟩, text: "Formulaire Samsara envoyé ou modifié", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Formulaire Samsara envoyé ou modifié"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.samsara.form_submissions_polled", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.samsara.form_submissions_polled", "en", "installation"] CONTENT { key: i18n_key:⟨connect.samsara.form_submissions_polled⟩, locale: i18n_locale:⟨en⟩, text: "Samsara form submitted or updated", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Formulaire Samsara envoyé ou modifié"), created_at: time::now(), updated_at: time::now() }
) END;

-- Lot P7 (formation) : catégorie « training », learning360, edusign, wedof, dendreo, moodle

IF !record::exists(i18n_key:⟨connect.category.training⟩) THEN (
    CREATE i18n_key:⟨connect.category.training⟩ CONTENT { namespace: i18n_namespace:connect, name: "category.training", full_key: "connect.category.training", description: "Catégorie de connecteurs", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.category.training", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.category.training", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.category.training⟩, locale: i18n_locale:⟨fr⟩, text: "Formation", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Formation"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.category.training", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.category.training", "en", "installation"] CONTENT { key: i18n_key:⟨connect.category.training⟩, locale: i18n_locale:⟨en⟩, text: "Training", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Formation"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.learning360.name⟩) THEN (
    CREATE i18n_key:⟨connect.learning360.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "learning360.name", full_key: "connect.learning360.name", description: "Nom du connecteur learning360", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.learning360.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.learning360.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.learning360.name⟩, locale: i18n_locale:⟨fr⟩, text: "360Learning", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("360Learning"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.learning360.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.learning360.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.learning360.name⟩, locale: i18n_locale:⟨en⟩, text: "360Learning", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("360Learning"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.learning360.description⟩) THEN (
    CREATE i18n_key:⟨connect.learning360.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "learning360.description", full_key: "connect.learning360.description", description: "Description du connecteur learning360", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.learning360.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.learning360.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.learning360.description⟩, locale: i18n_locale:⟨fr⟩, text: "Formation en ligne 360Learning : utilisateurs, groupes, parcours, cours, sessions, inscriptions, résultats, compétences et certificats", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Formation en ligne 360Learning : utilisateurs, groupes, parcours, cours, sessions, inscriptions, résultats, compétences et certificats"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.learning360.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.learning360.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.learning360.description⟩, locale: i18n_locale:⟨en⟩, text: "360Learning online training: users, groups, paths, courses, sessions, enrollments, results, skills and certificates", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Formation en ligne 360Learning : utilisateurs, groupes, parcours, cours, sessions, inscriptions, résultats, compétences et certificats"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.learning360.events⟩) THEN (
    CREATE i18n_key:⟨connect.learning360.events⟩ CONTENT { namespace: i18n_namespace:connect, name: "learning360.events", full_key: "connect.learning360.events", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.learning360.events", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.learning360.events", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.learning360.events⟩, locale: i18n_locale:⟨fr⟩, text: "Événement 360Learning reçu", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement 360Learning reçu"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.learning360.events", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.learning360.events", "en", "installation"] CONTENT { key: i18n_key:⟨connect.learning360.events⟩, locale: i18n_locale:⟨en⟩, text: "360Learning event received", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement 360Learning reçu"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.edusign.name⟩) THEN (
    CREATE i18n_key:⟨connect.edusign.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "edusign.name", full_key: "connect.edusign.name", description: "Nom du connecteur edusign", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.edusign.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.edusign.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.edusign.name⟩, locale: i18n_locale:⟨fr⟩, text: "Edusign", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Edusign"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.edusign.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.edusign.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.edusign.name⟩, locale: i18n_locale:⟨en⟩, text: "Edusign", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Edusign"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.edusign.description⟩) THEN (
    CREATE i18n_key:⟨connect.edusign.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "edusign.description", full_key: "connect.edusign.description", description: "Description du connecteur edusign", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.edusign.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.edusign.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.edusign.description⟩, locale: i18n_locale:⟨fr⟩, text: "Émargement électronique Edusign : cours, étudiants, intervenants, groupes, présences, documents à signer et enquêtes", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Émargement électronique Edusign : cours, étudiants, intervenants, groupes, présences, documents à signer et enquêtes"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.edusign.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.edusign.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.edusign.description⟩, locale: i18n_locale:⟨en⟩, text: "Edusign electronic attendance: courses, students, teachers, groups, attendance, documents to sign and surveys", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Émargement électronique Edusign : cours, étudiants, intervenants, groupes, présences, documents à signer et enquêtes"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.edusign.events⟩) THEN (
    CREATE i18n_key:⟨connect.edusign.events⟩ CONTENT { namespace: i18n_namespace:connect, name: "edusign.events", full_key: "connect.edusign.events", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.edusign.events", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.edusign.events", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.edusign.events⟩, locale: i18n_locale:⟨fr⟩, text: "Événement Edusign reçu", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement Edusign reçu"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.edusign.events", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.edusign.events", "en", "installation"] CONTENT { key: i18n_key:⟨connect.edusign.events⟩, locale: i18n_locale:⟨en⟩, text: "Edusign event received", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement Edusign reçu"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.wedof.name⟩) THEN (
    CREATE i18n_key:⟨connect.wedof.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "wedof.name", full_key: "connect.wedof.name", description: "Nom du connecteur wedof", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.wedof.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.wedof.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.wedof.name⟩, locale: i18n_locale:⟨fr⟩, text: "Wedof", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Wedof"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.wedof.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.wedof.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.wedof.name⟩, locale: i18n_locale:⟨en⟩, text: "Wedof", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Wedof"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.wedof.description⟩) THEN (
    CREATE i18n_key:⟨connect.wedof.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "wedof.description", full_key: "connect.wedof.description", description: "Description du connecteur wedof", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.wedof.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.wedof.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.wedof.description⟩, locale: i18n_locale:⟨fr⟩, text: "Gestion des dossiers CPF et des certifications Wedof : dossiers de formation et de certification, apprenants, jurys, factures et partenaires", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Gestion des dossiers CPF et des certifications Wedof : dossiers de formation et de certification, apprenants, jurys, factures et partenaires"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.wedof.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.wedof.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.wedof.description⟩, locale: i18n_locale:⟨en⟩, text: "Wedof CPF folders and certifications: registration and certification folders, attendees, juries, invoices and partners", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Gestion des dossiers CPF et des certifications Wedof : dossiers de formation et de certification, apprenants, jurys, factures et partenaires"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.wedof.registration_folders_polled⟩) THEN (
    CREATE i18n_key:⟨connect.wedof.registration_folders_polled⟩ CONTENT { namespace: i18n_namespace:connect, name: "wedof.registration_folders_polled", full_key: "connect.wedof.registration_folders_polled", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.wedof.registration_folders_polled", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.wedof.registration_folders_polled", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.wedof.registration_folders_polled⟩, locale: i18n_locale:⟨fr⟩, text: "Dossier de formation Wedof modifié", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Dossier de formation Wedof modifié"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.wedof.registration_folders_polled", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.wedof.registration_folders_polled", "en", "installation"] CONTENT { key: i18n_key:⟨connect.wedof.registration_folders_polled⟩, locale: i18n_locale:⟨en⟩, text: "Wedof registration folder updated", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Dossier de formation Wedof modifié"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.wedof.certification_folders_polled⟩) THEN (
    CREATE i18n_key:⟨connect.wedof.certification_folders_polled⟩ CONTENT { namespace: i18n_namespace:connect, name: "wedof.certification_folders_polled", full_key: "connect.wedof.certification_folders_polled", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.wedof.certification_folders_polled", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.wedof.certification_folders_polled", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.wedof.certification_folders_polled⟩, locale: i18n_locale:⟨fr⟩, text: "État d'un dossier de certification Wedof changé", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("État d'un dossier de certification Wedof changé"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.wedof.certification_folders_polled", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.wedof.certification_folders_polled", "en", "installation"] CONTENT { key: i18n_key:⟨connect.wedof.certification_folders_polled⟩, locale: i18n_locale:⟨en⟩, text: "Wedof certification folder state changed", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("État d'un dossier de certification Wedof changé"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.dendreo.name⟩) THEN (
    CREATE i18n_key:⟨connect.dendreo.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "dendreo.name", full_key: "connect.dendreo.name", description: "Nom du connecteur dendreo", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.dendreo.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.dendreo.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.dendreo.name⟩, locale: i18n_locale:⟨fr⟩, text: "Dendreo", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Dendreo"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.dendreo.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.dendreo.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.dendreo.name⟩, locale: i18n_locale:⟨en⟩, text: "Dendreo", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Dendreo"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.dendreo.description⟩) THEN (
    CREATE i18n_key:⟨connect.dendreo.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "dendreo.description", full_key: "connect.dendreo.description", description: "Description du connecteur dendreo", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.dendreo.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.dendreo.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.dendreo.description⟩, locale: i18n_locale:⟨fr⟩, text: "Gestion d'un organisme de formation Dendreo : actions de formation, modules, participants, salles, entreprises, factures et financeurs", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Gestion d'un organisme de formation Dendreo : actions de formation, modules, participants, salles, entreprises, factures et financeurs"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.dendreo.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.dendreo.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.dendreo.description⟩, locale: i18n_locale:⟨en⟩, text: "Dendreo training center management: training actions, courses, participants, rooms, companies, invoices and funders", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Gestion d'un organisme de formation Dendreo : actions de formation, modules, participants, salles, entreprises, factures et financeurs"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.dendreo.actions_de_formation_polled⟩) THEN (
    CREATE i18n_key:⟨connect.dendreo.actions_de_formation_polled⟩ CONTENT { namespace: i18n_namespace:connect, name: "dendreo.actions_de_formation_polled", full_key: "connect.dendreo.actions_de_formation_polled", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.dendreo.actions_de_formation_polled", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.dendreo.actions_de_formation_polled", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.dendreo.actions_de_formation_polled⟩, locale: i18n_locale:⟨fr⟩, text: "Action de formation Dendreo créée ou modifiée", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Action de formation Dendreo créée ou modifiée"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.dendreo.actions_de_formation_polled", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.dendreo.actions_de_formation_polled", "en", "installation"] CONTENT { key: i18n_key:⟨connect.dendreo.actions_de_formation_polled⟩, locale: i18n_locale:⟨en⟩, text: "Dendreo training action created or updated", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Action de formation Dendreo créée ou modifiée"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.dendreo.participants_polled⟩) THEN (
    CREATE i18n_key:⟨connect.dendreo.participants_polled⟩ CONTENT { namespace: i18n_namespace:connect, name: "dendreo.participants_polled", full_key: "connect.dendreo.participants_polled", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.dendreo.participants_polled", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.dendreo.participants_polled", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.dendreo.participants_polled⟩, locale: i18n_locale:⟨fr⟩, text: "Participant Dendreo créé ou modifié", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Participant Dendreo créé ou modifié"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.dendreo.participants_polled", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.dendreo.participants_polled", "en", "installation"] CONTENT { key: i18n_key:⟨connect.dendreo.participants_polled⟩, locale: i18n_locale:⟨en⟩, text: "Dendreo participant created or updated", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Participant Dendreo créé ou modifié"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.moodle.name⟩) THEN (
    CREATE i18n_key:⟨connect.moodle.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "moodle.name", full_key: "connect.moodle.name", description: "Nom du connecteur moodle", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.moodle.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.moodle.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.moodle.name⟩, locale: i18n_locale:⟨fr⟩, text: "Moodle", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Moodle"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.moodle.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.moodle.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.moodle.name⟩, locale: i18n_locale:⟨en⟩, text: "Moodle", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Moodle"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.moodle.description⟩) THEN (
    CREATE i18n_key:⟨connect.moodle.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "moodle.description", full_key: "connect.moodle.description", description: "Description du connecteur moodle", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.moodle.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.moodle.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.moodle.description⟩, locale: i18n_locale:⟨fr⟩, text: "Plateforme d'enseignement Moodle : personnes, cours, inscriptions, rôles, groupes, cohortes, devoirs, tests, notes et messages", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Plateforme d'enseignement Moodle : personnes, cours, inscriptions, rôles, groupes, cohortes, devoirs, tests, notes et messages"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.moodle.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.moodle.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.moodle.description⟩, locale: i18n_locale:⟨en⟩, text: "Moodle learning platform: users, courses, enrolments, roles, groups, cohorts, assignments, quizzes, grades and messages", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Plateforme d'enseignement Moodle : personnes, cours, inscriptions, rôles, groupes, cohortes, devoirs, tests, notes et messages"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.moodle.submissions_polled⟩) THEN (
    CREATE i18n_key:⟨connect.moodle.submissions_polled⟩ CONTENT { namespace: i18n_namespace:connect, name: "moodle.submissions_polled", full_key: "connect.moodle.submissions_polled", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.moodle.submissions_polled", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.moodle.submissions_polled", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.moodle.submissions_polled⟩, locale: i18n_locale:⟨fr⟩, text: "Devoir Moodle remis ou modifié", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Devoir Moodle remis ou modifié"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.moodle.submissions_polled", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.moodle.submissions_polled", "en", "installation"] CONTENT { key: i18n_key:⟨connect.moodle.submissions_polled⟩, locale: i18n_locale:⟨en⟩, text: "Moodle assignment submitted or updated", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Devoir Moodle remis ou modifié"), created_at: time::now(), updated_at: time::now() }
) END;

-- Lot P8 (RH et recrutement) : welcome_to_the_jungle, teamtailor, personio, hibob, recruitee, workable

IF !record::exists(i18n_key:⟨connect.welcome_to_the_jungle.name⟩) THEN (
    CREATE i18n_key:⟨connect.welcome_to_the_jungle.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "welcome_to_the_jungle.name", full_key: "connect.welcome_to_the_jungle.name", description: "Nom du connecteur welcome_to_the_jungle", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.welcome_to_the_jungle.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.welcome_to_the_jungle.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.welcome_to_the_jungle.name⟩, locale: i18n_locale:⟨fr⟩, text: "Welcome to the Jungle", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Welcome to the Jungle"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.welcome_to_the_jungle.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.welcome_to_the_jungle.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.welcome_to_the_jungle.name⟩, locale: i18n_locale:⟨en⟩, text: "Welcome to the Jungle", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Welcome to the Jungle"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.welcome_to_the_jungle.description⟩) THEN (
    CREATE i18n_key:⟨connect.welcome_to_the_jungle.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "welcome_to_the_jungle.description", full_key: "connect.welcome_to_the_jungle.description", description: "Description du connecteur welcome_to_the_jungle", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.welcome_to_the_jungle.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.welcome_to_the_jungle.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.welcome_to_the_jungle.description⟩, locale: i18n_locale:⟨fr⟩, text: "Recrutement Welcome to the Jungle (Welcome Kit) : offres, candidats, étapes, commentaires, messages, entretiens et entreprise", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Recrutement Welcome to the Jungle (Welcome Kit) : offres, candidats, étapes, commentaires, messages, entretiens et entreprise"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.welcome_to_the_jungle.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.welcome_to_the_jungle.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.welcome_to_the_jungle.description⟩, locale: i18n_locale:⟨en⟩, text: "Welcome to the Jungle recruiting (Welcome Kit): jobs, candidates, stages, comments, messages, interviews and company", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Recrutement Welcome to the Jungle (Welcome Kit) : offres, candidats, étapes, commentaires, messages, entretiens et entreprise"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.welcome_to_the_jungle.candidates_polled⟩) THEN (
    CREATE i18n_key:⟨connect.welcome_to_the_jungle.candidates_polled⟩ CONTENT { namespace: i18n_namespace:connect, name: "welcome_to_the_jungle.candidates_polled", full_key: "connect.welcome_to_the_jungle.candidates_polled", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.welcome_to_the_jungle.candidates_polled", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.welcome_to_the_jungle.candidates_polled", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.welcome_to_the_jungle.candidates_polled⟩, locale: i18n_locale:⟨fr⟩, text: "Candidat Welcome to the Jungle nouveau ou modifié", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Candidat Welcome to the Jungle nouveau ou modifié"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.welcome_to_the_jungle.candidates_polled", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.welcome_to_the_jungle.candidates_polled", "en", "installation"] CONTENT { key: i18n_key:⟨connect.welcome_to_the_jungle.candidates_polled⟩, locale: i18n_locale:⟨en⟩, text: "Welcome to the Jungle candidate created or updated", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Candidat Welcome to the Jungle nouveau ou modifié"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.teamtailor.name⟩) THEN (
    CREATE i18n_key:⟨connect.teamtailor.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "teamtailor.name", full_key: "connect.teamtailor.name", description: "Nom du connecteur teamtailor", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.teamtailor.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.teamtailor.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.teamtailor.name⟩, locale: i18n_locale:⟨fr⟩, text: "Teamtailor", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Teamtailor"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.teamtailor.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.teamtailor.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.teamtailor.name⟩, locale: i18n_locale:⟨en⟩, text: "Teamtailor", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Teamtailor"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.teamtailor.description⟩) THEN (
    CREATE i18n_key:⟨connect.teamtailor.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "teamtailor.description", full_key: "connect.teamtailor.description", description: "Description du connecteur teamtailor", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.teamtailor.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.teamtailor.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.teamtailor.description⟩, locale: i18n_locale:⟨fr⟩, text: "Recrutement Teamtailor : offres, candidats, candidatures, entretiens, propositions d'embauche, demandes de recrutement et intégration", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Recrutement Teamtailor : offres, candidats, candidatures, entretiens, propositions d'embauche, demandes de recrutement et intégration"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.teamtailor.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.teamtailor.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.teamtailor.description⟩, locale: i18n_locale:⟨en⟩, text: "Teamtailor recruiting: jobs, candidates, job applications, interviews, job offers, requisitions and onboarding", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Recrutement Teamtailor : offres, candidats, candidatures, entretiens, propositions d'embauche, demandes de recrutement et intégration"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.teamtailor.job_applications_polled⟩) THEN (
    CREATE i18n_key:⟨connect.teamtailor.job_applications_polled⟩ CONTENT { namespace: i18n_namespace:connect, name: "teamtailor.job_applications_polled", full_key: "connect.teamtailor.job_applications_polled", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.teamtailor.job_applications_polled", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.teamtailor.job_applications_polled", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.teamtailor.job_applications_polled⟩, locale: i18n_locale:⟨fr⟩, text: "Candidature Teamtailor nouvelle ou modifiée", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Candidature Teamtailor nouvelle ou modifiée"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.teamtailor.job_applications_polled", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.teamtailor.job_applications_polled", "en", "installation"] CONTENT { key: i18n_key:⟨connect.teamtailor.job_applications_polled⟩, locale: i18n_locale:⟨en⟩, text: "Teamtailor job application created or updated", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Candidature Teamtailor nouvelle ou modifiée"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.personio.name⟩) THEN (
    CREATE i18n_key:⟨connect.personio.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "personio.name", full_key: "connect.personio.name", description: "Nom du connecteur personio", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.personio.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.personio.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.personio.name⟩, locale: i18n_locale:⟨fr⟩, text: "Personio", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Personio"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.personio.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.personio.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.personio.name⟩, locale: i18n_locale:⟨en⟩, text: "Personio", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Personio"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.personio.description⟩) THEN (
    CREATE i18n_key:⟨connect.personio.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "personio.description", full_key: "connect.personio.description", description: "Description du connecteur personio", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.personio.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.personio.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.personio.description⟩, locale: i18n_locale:⟨fr⟩, text: "Gestion du personnel Personio : personnes, contrats, absences, temps de travail, projets, rémunérations, documents et recrutement", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Gestion du personnel Personio : personnes, contrats, absences, temps de travail, projets, rémunérations, documents et recrutement"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.personio.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.personio.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.personio.description⟩, locale: i18n_locale:⟨en⟩, text: "Personio HR: people, employments, absences, attendance, projects, compensations, documents and recruiting", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Gestion du personnel Personio : personnes, contrats, absences, temps de travail, projets, rémunérations, documents et recrutement"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.personio.events⟩) THEN (
    CREATE i18n_key:⟨connect.personio.events⟩ CONTENT { namespace: i18n_namespace:connect, name: "personio.events", full_key: "connect.personio.events", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.personio.events", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.personio.events", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.personio.events⟩, locale: i18n_locale:⟨fr⟩, text: "Événement Personio reçu", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement Personio reçu"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.personio.events", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.personio.events", "en", "installation"] CONTENT { key: i18n_key:⟨connect.personio.events⟩, locale: i18n_locale:⟨en⟩, text: "Personio event received", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement Personio reçu"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.hibob.name⟩) THEN (
    CREATE i18n_key:⟨connect.hibob.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "hibob.name", full_key: "connect.hibob.name", description: "Nom du connecteur hibob", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.hibob.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.hibob.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.hibob.name⟩, locale: i18n_locale:⟨fr⟩, text: "Hibob", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Hibob"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.hibob.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.hibob.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.hibob.name⟩, locale: i18n_locale:⟨en⟩, text: "Hibob", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Hibob"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.hibob.description⟩) THEN (
    CREATE i18n_key:⟨connect.hibob.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "hibob.description", full_key: "connect.hibob.description", description: "Description du connecteur hibob", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.hibob.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.hibob.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.hibob.description⟩, locale: i18n_locale:⟨fr⟩, text: "Gestion du personnel Hibob : personnes, historiques, congés, temps de travail, documents, objectifs, recrutement et effectifs", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Gestion du personnel Hibob : personnes, historiques, congés, temps de travail, documents, objectifs, recrutement et effectifs"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.hibob.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.hibob.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.hibob.description⟩, locale: i18n_locale:⟨en⟩, text: "HiBob HR: people, history tables, time off, attendance, documents, goals, hiring and workforce planning", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Gestion du personnel Hibob : personnes, historiques, congés, temps de travail, documents, objectifs, recrutement et effectifs"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.hibob.time_off_requests_polled⟩) THEN (
    CREATE i18n_key:⟨connect.hibob.time_off_requests_polled⟩ CONTENT { namespace: i18n_namespace:connect, name: "hibob.time_off_requests_polled", full_key: "connect.hibob.time_off_requests_polled", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.hibob.time_off_requests_polled", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.hibob.time_off_requests_polled", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.hibob.time_off_requests_polled⟩, locale: i18n_locale:⟨fr⟩, text: "Demande de congé Hibob nouvelle ou modifiée", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Demande de congé Hibob nouvelle ou modifiée"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.hibob.time_off_requests_polled", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.hibob.time_off_requests_polled", "en", "installation"] CONTENT { key: i18n_key:⟨connect.hibob.time_off_requests_polled⟩, locale: i18n_locale:⟨en⟩, text: "HiBob time off request created or updated", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Demande de congé Hibob nouvelle ou modifiée"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.recruitee.name⟩) THEN (
    CREATE i18n_key:⟨connect.recruitee.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "recruitee.name", full_key: "connect.recruitee.name", description: "Nom du connecteur recruitee", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.recruitee.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.recruitee.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.recruitee.name⟩, locale: i18n_locale:⟨fr⟩, text: "Recruitee", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Recruitee"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.recruitee.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.recruitee.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.recruitee.name⟩, locale: i18n_locale:⟨en⟩, text: "Recruitee", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Recruitee"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.recruitee.description⟩) THEN (
    CREATE i18n_key:⟨connect.recruitee.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "recruitee.description", full_key: "connect.recruitee.description", description: "Description du connecteur recruitee", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.recruitee.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.recruitee.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.recruitee.description⟩, locale: i18n_locale:⟨fr⟩, text: "Recrutement Recruitee : candidats, offres, étapes, entretiens, lettres d'offre, demandes de recrutement et équipe", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Recrutement Recruitee : candidats, offres, étapes, entretiens, lettres d'offre, demandes de recrutement et équipe"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.recruitee.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.recruitee.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.recruitee.description⟩, locale: i18n_locale:⟨en⟩, text: "Recruitee recruiting: candidates, jobs, pipelines, interviews, offer letters, requisitions and team", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Recrutement Recruitee : candidats, offres, étapes, entretiens, lettres d'offre, demandes de recrutement et équipe"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.recruitee.events⟩) THEN (
    CREATE i18n_key:⟨connect.recruitee.events⟩ CONTENT { namespace: i18n_namespace:connect, name: "recruitee.events", full_key: "connect.recruitee.events", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.recruitee.events", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.recruitee.events", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.recruitee.events⟩, locale: i18n_locale:⟨fr⟩, text: "Événement Recruitee reçu", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement Recruitee reçu"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.recruitee.events", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.recruitee.events", "en", "installation"] CONTENT { key: i18n_key:⟨connect.recruitee.events⟩, locale: i18n_locale:⟨en⟩, text: "Recruitee event received", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement Recruitee reçu"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.workable.name⟩) THEN (
    CREATE i18n_key:⟨connect.workable.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "workable.name", full_key: "connect.workable.name", description: "Nom du connecteur workable", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.workable.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.workable.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.workable.name⟩, locale: i18n_locale:⟨fr⟩, text: "Workable", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Workable"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.workable.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.workable.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.workable.name⟩, locale: i18n_locale:⟨en⟩, text: "Workable", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Workable"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.workable.description⟩) THEN (
    CREATE i18n_key:⟨connect.workable.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "workable.description", full_key: "connect.workable.description", description: "Description du connecteur workable", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.workable.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.workable.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.workable.description⟩, locale: i18n_locale:⟨fr⟩, text: "Recrutement et personnel Workable : offres, candidats, demandes de recrutement, événements, employés, absences et évaluations", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Recrutement et personnel Workable : offres, candidats, demandes de recrutement, événements, employés, absences et évaluations"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.workable.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.workable.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.workable.description⟩, locale: i18n_locale:⟨en⟩, text: "Workable recruiting and HR: jobs, candidates, requisitions, events, employees, time off and reviews", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Recrutement et personnel Workable : offres, candidats, demandes de recrutement, événements, employés, absences et évaluations"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.workable.candidates_polled⟩) THEN (
    CREATE i18n_key:⟨connect.workable.candidates_polled⟩ CONTENT { namespace: i18n_namespace:connect, name: "workable.candidates_polled", full_key: "connect.workable.candidates_polled", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.workable.candidates_polled", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.workable.candidates_polled", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.workable.candidates_polled⟩, locale: i18n_locale:⟨fr⟩, text: "Candidat Workable nouveau ou modifié", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Candidat Workable nouveau ou modifié"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.workable.candidates_polled", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.workable.candidates_polled", "en", "installation"] CONTENT { key: i18n_key:⟨connect.workable.candidates_polled⟩, locale: i18n_locale:⟨en⟩, text: "Workable candidate created or updated", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Candidat Workable nouveau ou modifié"), created_at: time::now(), updated_at: time::now() }
) END;

-- Lot P9 (hôtellerie et location saisonnière) : mews, cloudbeds, guesty, hostaway, beds24

IF !record::exists(i18n_key:⟨connect.category.hospitality⟩) THEN (
    CREATE i18n_key:⟨connect.category.hospitality⟩ CONTENT { namespace: i18n_namespace:connect, name: "category.hospitality", full_key: "connect.category.hospitality", description: "Catégorie de connecteurs", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.category.hospitality", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.category.hospitality", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.category.hospitality⟩, locale: i18n_locale:⟨fr⟩, text: "Hôtellerie et location saisonnière", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Hôtellerie et location saisonnière"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.category.hospitality", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.category.hospitality", "en", "installation"] CONTENT { key: i18n_key:⟨connect.category.hospitality⟩, locale: i18n_locale:⟨en⟩, text: "Hospitality and vacation rentals", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Hôtellerie et location saisonnière"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.mews.name⟩) THEN (
    CREATE i18n_key:⟨connect.mews.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "mews.name", full_key: "connect.mews.name", description: "Nom du connecteur mews", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.mews.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.mews.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.mews.name⟩, locale: i18n_locale:⟨fr⟩, text: "Mews", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Mews"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.mews.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.mews.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.mews.name⟩, locale: i18n_locale:⟨en⟩, text: "Mews", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Mews"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.mews.description⟩) THEN (
    CREATE i18n_key:⟨connect.mews.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "mews.description", full_key: "connect.mews.description", description: "Description du connecteur mews", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.mews.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.mews.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.mews.description⟩, locale: i18n_locale:⟨fr⟩, text: "Gestion hôtelière Mews : réservations, clients, sociétés, chambres, tarifs, disponibilités, produits, factures et paiements", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Gestion hôtelière Mews : réservations, clients, sociétés, chambres, tarifs, disponibilités, produits, factures et paiements"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.mews.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.mews.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.mews.description⟩, locale: i18n_locale:⟨en⟩, text: "Mews hotel management: reservations, customers, companies, rooms, rates, availability, products, bills and payments", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Gestion hôtelière Mews : réservations, clients, sociétés, chambres, tarifs, disponibilités, produits, factures et paiements"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.mews.reservations_polled⟩) THEN (
    CREATE i18n_key:⟨connect.mews.reservations_polled⟩ CONTENT { namespace: i18n_namespace:connect, name: "mews.reservations_polled", full_key: "connect.mews.reservations_polled", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.mews.reservations_polled", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.mews.reservations_polled", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.mews.reservations_polled⟩, locale: i18n_locale:⟨fr⟩, text: "Réservation Mews nouvelle ou modifiée", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Réservation Mews nouvelle ou modifiée"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.mews.reservations_polled", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.mews.reservations_polled", "en", "installation"] CONTENT { key: i18n_key:⟨connect.mews.reservations_polled⟩, locale: i18n_locale:⟨en⟩, text: "Mews reservation created or updated", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Réservation Mews nouvelle ou modifiée"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.cloudbeds.name⟩) THEN (
    CREATE i18n_key:⟨connect.cloudbeds.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "cloudbeds.name", full_key: "connect.cloudbeds.name", description: "Nom du connecteur cloudbeds", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.cloudbeds.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.cloudbeds.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.cloudbeds.name⟩, locale: i18n_locale:⟨fr⟩, text: "Cloudbeds", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Cloudbeds"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.cloudbeds.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.cloudbeds.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.cloudbeds.name⟩, locale: i18n_locale:⟨en⟩, text: "Cloudbeds", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Cloudbeds"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.cloudbeds.description⟩) THEN (
    CREATE i18n_key:⟨connect.cloudbeds.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "cloudbeds.description", full_key: "connect.cloudbeds.description", description: "Description du connecteur cloudbeds", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.cloudbeds.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.cloudbeds.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.cloudbeds.description⟩, locale: i18n_locale:⟨fr⟩, text: "Gestion hôtelière Cloudbeds : réservations, clients, chambres, ménage, tarifs, groupes, paiements, comptabilité et factures", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Gestion hôtelière Cloudbeds : réservations, clients, chambres, ménage, tarifs, groupes, paiements, comptabilité et factures"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.cloudbeds.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.cloudbeds.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.cloudbeds.description⟩, locale: i18n_locale:⟨en⟩, text: "Cloudbeds hotel management: reservations, guests, rooms, housekeeping, rates, groups, payments, accounting and invoices", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Gestion hôtelière Cloudbeds : réservations, clients, chambres, ménage, tarifs, groupes, paiements, comptabilité et factures"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.cloudbeds.events⟩) THEN (
    CREATE i18n_key:⟨connect.cloudbeds.events⟩ CONTENT { namespace: i18n_namespace:connect, name: "cloudbeds.events", full_key: "connect.cloudbeds.events", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.cloudbeds.events", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.cloudbeds.events", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.cloudbeds.events⟩, locale: i18n_locale:⟨fr⟩, text: "Événement Cloudbeds reçu", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement Cloudbeds reçu"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.cloudbeds.events", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.cloudbeds.events", "en", "installation"] CONTENT { key: i18n_key:⟨connect.cloudbeds.events⟩, locale: i18n_locale:⟨en⟩, text: "Cloudbeds event received", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement Cloudbeds reçu"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.cloudbeds.reservations_polled⟩) THEN (
    CREATE i18n_key:⟨connect.cloudbeds.reservations_polled⟩ CONTENT { namespace: i18n_namespace:connect, name: "cloudbeds.reservations_polled", full_key: "connect.cloudbeds.reservations_polled", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.cloudbeds.reservations_polled", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.cloudbeds.reservations_polled", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.cloudbeds.reservations_polled⟩, locale: i18n_locale:⟨fr⟩, text: "Réservation Cloudbeds nouvelle ou modifiée", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Réservation Cloudbeds nouvelle ou modifiée"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.cloudbeds.reservations_polled", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.cloudbeds.reservations_polled", "en", "installation"] CONTENT { key: i18n_key:⟨connect.cloudbeds.reservations_polled⟩, locale: i18n_locale:⟨en⟩, text: "Cloudbeds reservation created or updated", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Réservation Cloudbeds nouvelle ou modifiée"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.guesty.name⟩) THEN (
    CREATE i18n_key:⟨connect.guesty.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "guesty.name", full_key: "connect.guesty.name", description: "Nom du connecteur guesty", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.guesty.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.guesty.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.guesty.name⟩, locale: i18n_locale:⟨fr⟩, text: "Guesty", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Guesty"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.guesty.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.guesty.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.guesty.name⟩, locale: i18n_locale:⟨en⟩, text: "Guesty", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Guesty"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.guesty.description⟩) THEN (
    CREATE i18n_key:⟨connect.guesty.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "guesty.description", full_key: "connect.guesty.description", description: "Description du connecteur guesty", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.guesty.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.guesty.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.guesty.description⟩, locale: i18n_locale:⟨fr⟩, text: "Location saisonnière Guesty : logements, réservations, voyageurs, calendrier, messages, tâches, propriétaires, paiements et comptabilité", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Location saisonnière Guesty : logements, réservations, voyageurs, calendrier, messages, tâches, propriétaires, paiements et comptabilité"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.guesty.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.guesty.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.guesty.description⟩, locale: i18n_locale:⟨en⟩, text: "Guesty short-term rentals: listings, reservations, guests, calendar, inbox, tasks, owners, payments and accounting", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Location saisonnière Guesty : logements, réservations, voyageurs, calendrier, messages, tâches, propriétaires, paiements et comptabilité"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.guesty.events⟩) THEN (
    CREATE i18n_key:⟨connect.guesty.events⟩ CONTENT { namespace: i18n_namespace:connect, name: "guesty.events", full_key: "connect.guesty.events", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.guesty.events", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.guesty.events", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.guesty.events⟩, locale: i18n_locale:⟨fr⟩, text: "Événement Guesty reçu", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement Guesty reçu"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.guesty.events", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.guesty.events", "en", "installation"] CONTENT { key: i18n_key:⟨connect.guesty.events⟩, locale: i18n_locale:⟨en⟩, text: "Guesty event received", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement Guesty reçu"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.guesty.reservations_polled⟩) THEN (
    CREATE i18n_key:⟨connect.guesty.reservations_polled⟩ CONTENT { namespace: i18n_namespace:connect, name: "guesty.reservations_polled", full_key: "connect.guesty.reservations_polled", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.guesty.reservations_polled", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.guesty.reservations_polled", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.guesty.reservations_polled⟩, locale: i18n_locale:⟨fr⟩, text: "Réservation Guesty nouvelle ou modifiée", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Réservation Guesty nouvelle ou modifiée"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.guesty.reservations_polled", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.guesty.reservations_polled", "en", "installation"] CONTENT { key: i18n_key:⟨connect.guesty.reservations_polled⟩, locale: i18n_locale:⟨en⟩, text: "Guesty reservation created or updated", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Réservation Guesty nouvelle ou modifiée"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.hostaway.name⟩) THEN (
    CREATE i18n_key:⟨connect.hostaway.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "hostaway.name", full_key: "connect.hostaway.name", description: "Nom du connecteur hostaway", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.hostaway.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.hostaway.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.hostaway.name⟩, locale: i18n_locale:⟨fr⟩, text: "Hostaway", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Hostaway"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.hostaway.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.hostaway.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.hostaway.name⟩, locale: i18n_locale:⟨en⟩, text: "Hostaway", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Hostaway"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.hostaway.description⟩) THEN (
    CREATE i18n_key:⟨connect.hostaway.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "hostaway.description", full_key: "connect.hostaway.description", description: "Description du connecteur hostaway", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.hostaway.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.hostaway.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.hostaway.description⟩, locale: i18n_locale:⟨fr⟩, text: "Location saisonnière Hostaway : logements, réservations, calendrier, messages, tâches, dépenses, propriétaires et rapports", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Location saisonnière Hostaway : logements, réservations, calendrier, messages, tâches, dépenses, propriétaires et rapports"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.hostaway.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.hostaway.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.hostaway.description⟩, locale: i18n_locale:⟨en⟩, text: "Hostaway short-term rentals: listings, reservations, calendar, messages, tasks, expenses, owners and reports", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Location saisonnière Hostaway : logements, réservations, calendrier, messages, tâches, dépenses, propriétaires et rapports"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.hostaway.reservations_polled⟩) THEN (
    CREATE i18n_key:⟨connect.hostaway.reservations_polled⟩ CONTENT { namespace: i18n_namespace:connect, name: "hostaway.reservations_polled", full_key: "connect.hostaway.reservations_polled", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.hostaway.reservations_polled", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.hostaway.reservations_polled", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.hostaway.reservations_polled⟩, locale: i18n_locale:⟨fr⟩, text: "Réservation Hostaway nouvelle ou modifiée", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Réservation Hostaway nouvelle ou modifiée"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.hostaway.reservations_polled", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.hostaway.reservations_polled", "en", "installation"] CONTENT { key: i18n_key:⟨connect.hostaway.reservations_polled⟩, locale: i18n_locale:⟨en⟩, text: "Hostaway reservation created or updated", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Réservation Hostaway nouvelle ou modifiée"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.beds24.name⟩) THEN (
    CREATE i18n_key:⟨connect.beds24.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "beds24.name", full_key: "connect.beds24.name", description: "Nom du connecteur beds24", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.beds24.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.beds24.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.beds24.name⟩, locale: i18n_locale:⟨fr⟩, text: "Beds24", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Beds24"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.beds24.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.beds24.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.beds24.name⟩, locale: i18n_locale:⟨en⟩, text: "Beds24", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Beds24"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.beds24.description⟩) THEN (
    CREATE i18n_key:⟨connect.beds24.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "beds24.description", full_key: "connect.beds24.description", description: "Description du connecteur beds24", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.beds24.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.beds24.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.beds24.description⟩, locale: i18n_locale:⟨fr⟩, text: "Location saisonnière et hôtels Beds24 : réservations, messages, factures, disponibilités, prix, logements et canaux de vente", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Location saisonnière et hôtels Beds24 : réservations, messages, factures, disponibilités, prix, logements et canaux de vente"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.beds24.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.beds24.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.beds24.description⟩, locale: i18n_locale:⟨en⟩, text: "Beds24 short-term rentals and hotels: bookings, messages, invoices, availability, prices, properties and sales channels", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Location saisonnière et hôtels Beds24 : réservations, messages, factures, disponibilités, prix, logements et canaux de vente"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.beds24.bookings_polled⟩) THEN (
    CREATE i18n_key:⟨connect.beds24.bookings_polled⟩ CONTENT { namespace: i18n_namespace:connect, name: "beds24.bookings_polled", full_key: "connect.beds24.bookings_polled", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.beds24.bookings_polled", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.beds24.bookings_polled", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.beds24.bookings_polled⟩, locale: i18n_locale:⟨fr⟩, text: "Réservation Beds24 nouvelle ou modifiée", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Réservation Beds24 nouvelle ou modifiée"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.beds24.bookings_polled", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.beds24.bookings_polled", "en", "installation"] CONTENT { key: i18n_key:⟨connect.beds24.bookings_polled⟩, locale: i18n_locale:⟨en⟩, text: "Beds24 booking created or updated", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Réservation Beds24 nouvelle ou modifiée"), created_at: time::now(), updated_at: time::now() }
) END;

-- Lot P10 (caisse et restauration) : lightspeed_retail, lightspeed_restaurant, thefork, innovorder, hubrise

IF !record::exists(i18n_key:⟨connect.category.point_of_sale⟩) THEN (
    CREATE i18n_key:⟨connect.category.point_of_sale⟩ CONTENT { namespace: i18n_namespace:connect, name: "category.point_of_sale", full_key: "connect.category.point_of_sale", description: "Catégorie de connecteurs", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.category.point_of_sale", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.category.point_of_sale", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.category.point_of_sale⟩, locale: i18n_locale:⟨fr⟩, text: "Caisse et restauration", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Caisse et restauration"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.category.point_of_sale", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.category.point_of_sale", "en", "installation"] CONTENT { key: i18n_key:⟨connect.category.point_of_sale⟩, locale: i18n_locale:⟨en⟩, text: "Point of sale and restaurants", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Caisse et restauration"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.lightspeed_retail.name⟩) THEN (
    CREATE i18n_key:⟨connect.lightspeed_retail.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "lightspeed_retail.name", full_key: "connect.lightspeed_retail.name", description: "Nom du connecteur lightspeed_retail", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.lightspeed_retail.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.lightspeed_retail.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.lightspeed_retail.name⟩, locale: i18n_locale:⟨fr⟩, text: "Lightspeed Retail (X-Series)", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Lightspeed Retail (X-Series)"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.lightspeed_retail.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.lightspeed_retail.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.lightspeed_retail.name⟩, locale: i18n_locale:⟨en⟩, text: "Lightspeed Retail (X-Series)", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Lightspeed Retail (X-Series)"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.lightspeed_retail.description⟩) THEN (
    CREATE i18n_key:⟨connect.lightspeed_retail.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "lightspeed_retail.description", full_key: "connect.lightspeed_retail.description", description: "Description du connecteur lightspeed_retail", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.lightspeed_retail.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.lightspeed_retail.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.lightspeed_retail.description⟩, locale: i18n_locale:⟨fr⟩, text: "Caisse de magasin Lightspeed Retail X-Series : ventes, clients, produits, stocks, caisses, promotions et cartes-cadeaux", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Caisse de magasin Lightspeed Retail X-Series : ventes, clients, produits, stocks, caisses, promotions et cartes-cadeaux"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.lightspeed_retail.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.lightspeed_retail.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.lightspeed_retail.description⟩, locale: i18n_locale:⟨en⟩, text: "Lightspeed Retail X-Series point of sale: sales, customers, products, inventory, registers, promotions and gift cards", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Caisse de magasin Lightspeed Retail X-Series : ventes, clients, produits, stocks, caisses, promotions et cartes-cadeaux"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.lightspeed_retail.sales_polled⟩) THEN (
    CREATE i18n_key:⟨connect.lightspeed_retail.sales_polled⟩ CONTENT { namespace: i18n_namespace:connect, name: "lightspeed_retail.sales_polled", full_key: "connect.lightspeed_retail.sales_polled", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.lightspeed_retail.sales_polled", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.lightspeed_retail.sales_polled", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.lightspeed_retail.sales_polled⟩, locale: i18n_locale:⟨fr⟩, text: "Vente Lightspeed Retail nouvelle ou modifiée", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Vente Lightspeed Retail nouvelle ou modifiée"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.lightspeed_retail.sales_polled", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.lightspeed_retail.sales_polled", "en", "installation"] CONTENT { key: i18n_key:⟨connect.lightspeed_retail.sales_polled⟩, locale: i18n_locale:⟨en⟩, text: "Lightspeed Retail sale created or updated", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Vente Lightspeed Retail nouvelle ou modifiée"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.lightspeed_restaurant.name⟩) THEN (
    CREATE i18n_key:⟨connect.lightspeed_restaurant.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "lightspeed_restaurant.name", full_key: "connect.lightspeed_restaurant.name", description: "Nom du connecteur lightspeed_restaurant", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.lightspeed_restaurant.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.lightspeed_restaurant.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.lightspeed_restaurant.name⟩, locale: i18n_locale:⟨fr⟩, text: "Lightspeed Restaurant (K-Series)", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Lightspeed Restaurant (K-Series)"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.lightspeed_restaurant.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.lightspeed_restaurant.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.lightspeed_restaurant.name⟩, locale: i18n_locale:⟨en⟩, text: "Lightspeed Restaurant (K-Series)", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Lightspeed Restaurant (K-Series)"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.lightspeed_restaurant.description⟩) THEN (
    CREATE i18n_key:⟨connect.lightspeed_restaurant.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "lightspeed_restaurant.description", full_key: "connect.lightspeed_restaurant.description", description: "Description du connecteur lightspeed_restaurant", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.lightspeed_restaurant.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.lightspeed_restaurant.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.lightspeed_restaurant.description⟩, locale: i18n_locale:⟨fr⟩, text: "Caisse de restaurant Lightspeed Restaurant K-Series : commandes, additions, ventes, articles, cartes, plans de salle et équipe", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Caisse de restaurant Lightspeed Restaurant K-Series : commandes, additions, ventes, articles, cartes, plans de salle et équipe"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.lightspeed_restaurant.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.lightspeed_restaurant.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.lightspeed_restaurant.description⟩, locale: i18n_locale:⟨en⟩, text: "Lightspeed Restaurant K-Series point of sale: orders, checks, sales, items, menus, floorplans and staff", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Caisse de restaurant Lightspeed Restaurant K-Series : commandes, additions, ventes, articles, cartes, plans de salle et équipe"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.lightspeed_restaurant.sales_polled⟩) THEN (
    CREATE i18n_key:⟨connect.lightspeed_restaurant.sales_polled⟩ CONTENT { namespace: i18n_namespace:connect, name: "lightspeed_restaurant.sales_polled", full_key: "connect.lightspeed_restaurant.sales_polled", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.lightspeed_restaurant.sales_polled", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.lightspeed_restaurant.sales_polled", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.lightspeed_restaurant.sales_polled⟩, locale: i18n_locale:⟨fr⟩, text: "Vente Lightspeed Restaurant terminée", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Vente Lightspeed Restaurant terminée"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.lightspeed_restaurant.sales_polled", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.lightspeed_restaurant.sales_polled", "en", "installation"] CONTENT { key: i18n_key:⟨connect.lightspeed_restaurant.sales_polled⟩, locale: i18n_locale:⟨en⟩, text: "Lightspeed Restaurant sale closed", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Vente Lightspeed Restaurant terminée"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.thefork.name⟩) THEN (
    CREATE i18n_key:⟨connect.thefork.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "thefork.name", full_key: "connect.thefork.name", description: "Nom du connecteur thefork", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.thefork.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.thefork.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.thefork.name⟩, locale: i18n_locale:⟨fr⟩, text: "TheFork", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("TheFork"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.thefork.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.thefork.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.thefork.name⟩, locale: i18n_locale:⟨en⟩, text: "TheFork", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("TheFork"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.thefork.description⟩) THEN (
    CREATE i18n_key:⟨connect.thefork.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "thefork.description", full_key: "connect.thefork.description", description: "Description du connecteur thefork", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.thefork.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.thefork.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.thefork.description⟩, locale: i18n_locale:⟨fr⟩, text: "Réservations de restaurant TheFork : réservations, disponibilités, clients et avis", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Réservations de restaurant TheFork : réservations, disponibilités, clients et avis"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.thefork.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.thefork.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.thefork.description⟩, locale: i18n_locale:⟨en⟩, text: "TheFork restaurant bookings: reservations, availability, customers and reviews", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Réservations de restaurant TheFork : réservations, disponibilités, clients et avis"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.thefork.reservations_polled⟩) THEN (
    CREATE i18n_key:⟨connect.thefork.reservations_polled⟩ CONTENT { namespace: i18n_namespace:connect, name: "thefork.reservations_polled", full_key: "connect.thefork.reservations_polled", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.thefork.reservations_polled", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.thefork.reservations_polled", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.thefork.reservations_polled⟩, locale: i18n_locale:⟨fr⟩, text: "Réservation TheFork nouvelle ou modifiée", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Réservation TheFork nouvelle ou modifiée"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.thefork.reservations_polled", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.thefork.reservations_polled", "en", "installation"] CONTENT { key: i18n_key:⟨connect.thefork.reservations_polled⟩, locale: i18n_locale:⟨en⟩, text: "TheFork reservation created or updated", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Réservation TheFork nouvelle ou modifiée"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.innovorder.name⟩) THEN (
    CREATE i18n_key:⟨connect.innovorder.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "innovorder.name", full_key: "connect.innovorder.name", description: "Nom du connecteur innovorder", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.innovorder.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.innovorder.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.innovorder.name⟩, locale: i18n_locale:⟨fr⟩, text: "Innovorder", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Innovorder"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.innovorder.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.innovorder.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.innovorder.name⟩, locale: i18n_locale:⟨en⟩, text: "Innovorder", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Innovorder"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.innovorder.description⟩) THEN (
    CREATE i18n_key:⟨connect.innovorder.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "innovorder.description", full_key: "connect.innovorder.description", description: "Description du connecteur innovorder", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.innovorder.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.innovorder.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.innovorder.description⟩, locale: i18n_locale:⟨fr⟩, text: "Caisse et commande en ligne Innovorder : commandes, cartes, produits, stocks, clients, fidélité et restaurants", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Caisse et commande en ligne Innovorder : commandes, cartes, produits, stocks, clients, fidélité et restaurants"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.innovorder.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.innovorder.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.innovorder.description⟩, locale: i18n_locale:⟨en⟩, text: "Innovorder point of sale and online ordering: orders, menus, products, stock, customers, loyalty and restaurants", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Caisse et commande en ligne Innovorder : commandes, cartes, produits, stocks, clients, fidélité et restaurants"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.innovorder.orders_polled⟩) THEN (
    CREATE i18n_key:⟨connect.innovorder.orders_polled⟩ CONTENT { namespace: i18n_namespace:connect, name: "innovorder.orders_polled", full_key: "connect.innovorder.orders_polled", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.innovorder.orders_polled", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.innovorder.orders_polled", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.innovorder.orders_polled⟩, locale: i18n_locale:⟨fr⟩, text: "Commande Innovorder nouvelle ou modifiée", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Commande Innovorder nouvelle ou modifiée"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.innovorder.orders_polled", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.innovorder.orders_polled", "en", "installation"] CONTENT { key: i18n_key:⟨connect.innovorder.orders_polled⟩, locale: i18n_locale:⟨en⟩, text: "Innovorder order created or updated", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Commande Innovorder nouvelle ou modifiée"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.hubrise.name⟩) THEN (
    CREATE i18n_key:⟨connect.hubrise.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "hubrise.name", full_key: "connect.hubrise.name", description: "Nom du connecteur hubrise", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.hubrise.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.hubrise.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.hubrise.name⟩, locale: i18n_locale:⟨fr⟩, text: "HubRise", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("HubRise"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.hubrise.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.hubrise.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.hubrise.name⟩, locale: i18n_locale:⟨en⟩, text: "HubRise", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("HubRise"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.hubrise.description⟩) THEN (
    CREATE i18n_key:⟨connect.hubrise.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "hubrise.description", full_key: "connect.hubrise.description", description: "Description du connecteur hubrise", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.hubrise.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.hubrise.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.hubrise.description⟩, locale: i18n_locale:⟨fr⟩, text: "Liaison HubRise entre caisse, site et plateformes de livraison : commandes, livraisons, clients, fidélité, catalogues et stocks", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Liaison HubRise entre caisse, site et plateformes de livraison : commandes, livraisons, clients, fidélité, catalogues et stocks"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.hubrise.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.hubrise.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.hubrise.description⟩, locale: i18n_locale:⟨en⟩, text: "HubRise link between point of sale, website and delivery platforms: orders, deliveries, customers, loyalty, catalogs and inventory", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Liaison HubRise entre caisse, site et plateformes de livraison : commandes, livraisons, clients, fidélité, catalogues et stocks"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.hubrise.orders_polled⟩) THEN (
    CREATE i18n_key:⟨connect.hubrise.orders_polled⟩ CONTENT { namespace: i18n_namespace:connect, name: "hubrise.orders_polled", full_key: "connect.hubrise.orders_polled", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.hubrise.orders_polled", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.hubrise.orders_polled", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.hubrise.orders_polled⟩, locale: i18n_locale:⟨fr⟩, text: "Commande HubRise nouvelle", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Commande HubRise nouvelle"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.hubrise.orders_polled", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.hubrise.orders_polled", "en", "installation"] CONTENT { key: i18n_key:⟨connect.hubrise.orders_polled⟩, locale: i18n_locale:⟨en⟩, text: "HubRise order created", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Commande HubRise nouvelle"), created_at: time::now(), updated_at: time::now() }
) END;

-- Lot P11 (expédition et places de marché)

IF !record::exists(i18n_key:⟨connect.shippo.name⟩) THEN (
    CREATE i18n_key:⟨connect.shippo.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "shippo.name", full_key: "connect.shippo.name", description: "Nom du connecteur shippo", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.shippo.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.shippo.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.shippo.name⟩, locale: i18n_locale:⟨fr⟩, text: "Shippo", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Shippo"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.shippo.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.shippo.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.shippo.name⟩, locale: i18n_locale:⟨en⟩, text: "Shippo", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Shippo"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.shippo.description⟩) THEN (
    CREATE i18n_key:⟨connect.shippo.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "shippo.description", full_key: "connect.shippo.description", description: "Description du connecteur shippo", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.shippo.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.shippo.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.shippo.description⟩, locale: i18n_locale:⟨fr⟩, text: "Expédition Shippo : adresses, tarifs, étiquettes, enlèvements, suivi et douane chez plusieurs transporteurs", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Expédition Shippo : adresses, tarifs, étiquettes, enlèvements, suivi et douane chez plusieurs transporteurs"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.shippo.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.shippo.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.shippo.description⟩, locale: i18n_locale:⟨en⟩, text: "Shippo shipping: addresses, rates, labels, pickups, tracking and customs across carriers", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Expédition Shippo : adresses, tarifs, étiquettes, enlèvements, suivi et douane chez plusieurs transporteurs"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.shippo.labels_polled⟩) THEN (
    CREATE i18n_key:⟨connect.shippo.labels_polled⟩ CONTENT { namespace: i18n_namespace:connect, name: "shippo.labels_polled", full_key: "connect.shippo.labels_polled", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.shippo.labels_polled", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.shippo.labels_polled", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.shippo.labels_polled⟩, locale: i18n_locale:⟨fr⟩, text: "Étiquette Shippo achetée ou changée d'état", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Étiquette Shippo achetée ou changée d'état"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.shippo.labels_polled", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.shippo.labels_polled", "en", "installation"] CONTENT { key: i18n_key:⟨connect.shippo.labels_polled⟩, locale: i18n_locale:⟨en⟩, text: "Shippo label purchased or updated", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Étiquette Shippo achetée ou changée d'état"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.back_market.name⟩) THEN (
    CREATE i18n_key:⟨connect.back_market.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "back_market.name", full_key: "connect.back_market.name", description: "Nom du connecteur back_market", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.back_market.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.back_market.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.back_market.name⟩, locale: i18n_locale:⟨fr⟩, text: "Back Market", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Back Market"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.back_market.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.back_market.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.back_market.name⟩, locale: i18n_locale:⟨en⟩, text: "Back Market", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Back Market"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.back_market.description⟩) THEN (
    CREATE i18n_key:⟨connect.back_market.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "back_market.description", full_key: "connect.back_market.description", description: "Description du connecteur back_market", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.back_market.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.back_market.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.back_market.description⟩, locale: i18n_locale:⟨fr⟩, text: "Place de marché Back Market : annonces, commandes, livraisons, retours, après-vente et rachats", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Place de marché Back Market : annonces, commandes, livraisons, retours, après-vente et rachats"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.back_market.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.back_market.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.back_market.description⟩, locale: i18n_locale:⟨en⟩, text: "Back Market marketplace: listings, orders, deliveries, returns, after-sales care and buyback", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Place de marché Back Market : annonces, commandes, livraisons, retours, après-vente et rachats"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.back_market.orders_polled⟩) THEN (
    CREATE i18n_key:⟨connect.back_market.orders_polled⟩ CONTENT { namespace: i18n_namespace:connect, name: "back_market.orders_polled", full_key: "connect.back_market.orders_polled", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.back_market.orders_polled", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.back_market.orders_polled", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.back_market.orders_polled⟩, locale: i18n_locale:⟨fr⟩, text: "Commande Back Market nouvelle ou modifiée", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Commande Back Market nouvelle ou modifiée"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.back_market.orders_polled", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.back_market.orders_polled", "en", "installation"] CONTENT { key: i18n_key:⟨connect.back_market.orders_polled⟩, locale: i18n_locale:⟨en⟩, text: "Back Market order created or updated", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Commande Back Market nouvelle ou modifiée"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.lengow.name⟩) THEN (
    CREATE i18n_key:⟨connect.lengow.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "lengow.name", full_key: "connect.lengow.name", description: "Nom du connecteur lengow", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.lengow.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.lengow.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.lengow.name⟩, locale: i18n_locale:⟨fr⟩, text: "Lengow", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Lengow"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.lengow.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.lengow.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.lengow.name⟩, locale: i18n_locale:⟨en⟩, text: "Lengow", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Lengow"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.lengow.description⟩) THEN (
    CREATE i18n_key:⟨connect.lengow.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "lengow.description", full_key: "connect.lengow.description", description: "Description du connecteur lengow", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.lengow.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.lengow.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.lengow.description⟩, locale: i18n_locale:⟨fr⟩, text: "Places de marché par Lengow : commandes de toutes les places de marché, actions sur les commandes, catalogues, documents et logistique Zalando", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Places de marché par Lengow : commandes de toutes les places de marché, actions sur les commandes, catalogues, documents et logistique Zalando"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.lengow.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.lengow.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.lengow.description⟩, locale: i18n_locale:⟨en⟩, text: "Marketplaces through Lengow: orders from every marketplace, order actions, catalogues, documents and Zalando logistics", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Places de marché par Lengow : commandes de toutes les places de marché, actions sur les commandes, catalogues, documents et logistique Zalando"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.lengow.orders_polled⟩) THEN (
    CREATE i18n_key:⟨connect.lengow.orders_polled⟩ CONTENT { namespace: i18n_namespace:connect, name: "lengow.orders_polled", full_key: "connect.lengow.orders_polled", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.lengow.orders_polled", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.lengow.orders_polled", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.lengow.orders_polled⟩, locale: i18n_locale:⟨fr⟩, text: "Commande Lengow nouvelle ou modifiée", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Commande Lengow nouvelle ou modifiée"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.lengow.orders_polled", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.lengow.orders_polled", "en", "installation"] CONTENT { key: i18n_key:⟨connect.lengow.orders_polled⟩, locale: i18n_locale:⟨en⟩, text: "Lengow order created or updated", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Commande Lengow nouvelle ou modifiée"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.ups.name⟩) THEN (
    CREATE i18n_key:⟨connect.ups.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "ups.name", full_key: "connect.ups.name", description: "Nom du connecteur ups", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.ups.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.ups.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.ups.name⟩, locale: i18n_locale:⟨fr⟩, text: "UPS", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("UPS"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.ups.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.ups.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.ups.name⟩, locale: i18n_locale:⟨en⟩, text: "UPS", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("UPS"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.ups.description⟩) THEN (
    CREATE i18n_key:⟨connect.ups.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "ups.description", full_key: "connect.ups.description", description: "Description du connecteur ups", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.ups.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.ups.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.ups.description⟩, locale: i18n_locale:⟨fr⟩, text: "Expédition par UPS : étiquettes, tarifs et délais, suivi, enlèvements, points de retrait, documents douaniers et interception", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Expédition par UPS : étiquettes, tarifs et délais, suivi, enlèvements, points de retrait, documents douaniers et interception"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.ups.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.ups.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.ups.description⟩, locale: i18n_locale:⟨en⟩, text: "Shipping through UPS: labels, rates and transit times, tracking, pickups, access points, customs documents and intercept", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Expédition par UPS : étiquettes, tarifs et délais, suivi, enlèvements, points de retrait, documents douaniers et interception"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.ebay.name⟩) THEN (
    CREATE i18n_key:⟨connect.ebay.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "ebay.name", full_key: "connect.ebay.name", description: "Nom du connecteur ebay", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.ebay.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.ebay.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.ebay.name⟩, locale: i18n_locale:⟨fr⟩, text: "eBay", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("eBay"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.ebay.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.ebay.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.ebay.name⟩, locale: i18n_locale:⟨en⟩, text: "eBay", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("eBay"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.ebay.description⟩) THEN (
    CREATE i18n_key:⟨connect.ebay.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "ebay.description", full_key: "connect.ebay.description", description: "Description du connecteur ebay", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.ebay.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.ebay.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.ebay.description⟩, locale: i18n_locale:⟨fr⟩, text: "Place de marché eBay : commandes et expéditions, stock et offres, règles de vente, litiges de paiement, messages, évaluations, catégories et recherche d'annonces", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Place de marché eBay : commandes et expéditions, stock et offres, règles de vente, litiges de paiement, messages, évaluations, catégories et recherche d'annonces"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.ebay.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.ebay.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.ebay.description⟩, locale: i18n_locale:⟨en⟩, text: "eBay marketplace: orders and shipments, inventory and offers, selling policies, payment disputes, messages, feedback, categories and listing search", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Place de marché eBay : commandes et expéditions, stock et offres, règles de vente, litiges de paiement, messages, évaluations, catégories et recherche d'annonces"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.ebay.orders_polled⟩) THEN (
    CREATE i18n_key:⟨connect.ebay.orders_polled⟩ CONTENT { namespace: i18n_namespace:connect, name: "ebay.orders_polled", full_key: "connect.ebay.orders_polled", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.ebay.orders_polled", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.ebay.orders_polled", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.ebay.orders_polled⟩, locale: i18n_locale:⟨fr⟩, text: "Commande créée ou modifiée", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Commande créée ou modifiée"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.ebay.orders_polled", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.ebay.orders_polled", "en", "installation"] CONTENT { key: i18n_key:⟨connect.ebay.orders_polled⟩, locale: i18n_locale:⟨en⟩, text: "Order created or updated", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Commande créée ou modifiée"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.colissimo.name⟩) THEN (
    CREATE i18n_key:⟨connect.colissimo.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "colissimo.name", full_key: "connect.colissimo.name", description: "Nom du connecteur colissimo", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.colissimo.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.colissimo.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.colissimo.name⟩, locale: i18n_locale:⟨fr⟩, text: "Colissimo", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Colissimo"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.colissimo.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.colissimo.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.colissimo.name⟩, locale: i18n_locale:⟨en⟩, text: "Colissimo", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Colissimo"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.colissimo.description⟩) THEN (
    CREATE i18n_key:⟨connect.colissimo.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "colissimo.description", full_key: "connect.colissimo.description", description: "Description du connecteur colissimo", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.colissimo.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.colissimo.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.colissimo.description⟩, locale: i18n_locale:⟨fr⟩, text: "Étiquettes de transport, déclarations douanières, bordereaux de dépôt et retours en boîte aux lettres", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Étiquettes de transport, déclarations douanières, bordereaux de dépôt et retours en boîte aux lettres"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.colissimo.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.colissimo.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.colissimo.description⟩, locale: i18n_locale:⟨en⟩, text: "Shipping labels, customs declarations, handover sheets and mailbox returns", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Étiquettes de transport, déclarations douanières, bordereaux de dépôt et retours en boîte aux lettres"), created_at: time::now(), updated_at: time::now() }
) END;

-- Lot P12 (marketing et messages)

IF !record::exists(i18n_key:⟨connect.smsmode.name⟩) THEN (
    CREATE i18n_key:⟨connect.smsmode.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "smsmode.name", full_key: "connect.smsmode.name", description: "Nom du connecteur smsmode", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.smsmode.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.smsmode.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.smsmode.name⟩, locale: i18n_locale:⟨fr⟩, text: "smsmode", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("smsmode"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.smsmode.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.smsmode.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.smsmode.name⟩, locale: i18n_locale:⟨en⟩, text: "smsmode", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("smsmode"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.smsmode.description⟩) THEN (
    CREATE i18n_key:⟨connect.smsmode.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "smsmode.description", full_key: "connect.smsmode.description", description: "Description du connecteur smsmode", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.smsmode.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.smsmode.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.smsmode.description⟩, locale: i18n_locale:⟨fr⟩, text: "Envoyer des SMS et des messages RCS, suivre leur remise et recevoir les réponses.", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Envoyer des SMS et des messages RCS, suivre leur remise et recevoir les réponses."), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.smsmode.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.smsmode.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.smsmode.description⟩, locale: i18n_locale:⟨en⟩, text: "Send SMS and RCS messages, track their delivery and receive replies.", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Envoyer des SMS et des messages RCS, suivre leur remise et recevoir les réponses."), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.smsmode.replies_polled⟩) THEN (
    CREATE i18n_key:⟨connect.smsmode.replies_polled⟩ CONTENT { namespace: i18n_namespace:connect, name: "smsmode.replies_polled", full_key: "connect.smsmode.replies_polled", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.smsmode.replies_polled", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.smsmode.replies_polled", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.smsmode.replies_polled⟩, locale: i18n_locale:⟨fr⟩, text: "Réponse reçue par SMS", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Réponse reçue par SMS"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.smsmode.replies_polled", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.smsmode.replies_polled", "en", "installation"] CONTENT { key: i18n_key:⟨connect.smsmode.replies_polled⟩, locale: i18n_locale:⟨en⟩, text: "SMS reply received", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Réponse reçue par SMS"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.la_growth_machine.name⟩) THEN (
    CREATE i18n_key:⟨connect.la_growth_machine.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "la_growth_machine.name", full_key: "connect.la_growth_machine.name", description: "Nom du connecteur la_growth_machine", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.la_growth_machine.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.la_growth_machine.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.la_growth_machine.name⟩, locale: i18n_locale:⟨fr⟩, text: "La Growth Machine", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("La Growth Machine"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.la_growth_machine.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.la_growth_machine.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.la_growth_machine.name⟩, locale: i18n_locale:⟨en⟩, text: "La Growth Machine", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("La Growth Machine"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.la_growth_machine.description⟩) THEN (
    CREATE i18n_key:⟨connect.la_growth_machine.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "la_growth_machine.description", full_key: "connect.la_growth_machine.description", description: "Description du connecteur la_growth_machine", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.la_growth_machine.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.la_growth_machine.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.la_growth_machine.description⟩, locale: i18n_locale:⟨fr⟩, text: "Gérer les prospects, les audiences et les campagnes de prospection, et suivre les réponses.", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Gérer les prospects, les audiences et les campagnes de prospection, et suivre les réponses."), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.la_growth_machine.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.la_growth_machine.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.la_growth_machine.description⟩, locale: i18n_locale:⟨en⟩, text: "Manage leads, audiences and outreach campaigns, and follow replies.", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Gérer les prospects, les audiences et les campagnes de prospection, et suivre les réponses."), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.la_growth_machine.replies_polled⟩) THEN (
    CREATE i18n_key:⟨connect.la_growth_machine.replies_polled⟩ CONTENT { namespace: i18n_namespace:connect, name: "la_growth_machine.replies_polled", full_key: "connect.la_growth_machine.replies_polled", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.la_growth_machine.replies_polled", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.la_growth_machine.replies_polled", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.la_growth_machine.replies_polled⟩, locale: i18n_locale:⟨fr⟩, text: "Réponse d’un prospect reçue", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Réponse d’un prospect reçue"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.la_growth_machine.replies_polled", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.la_growth_machine.replies_polled", "en", "installation"] CONTENT { key: i18n_key:⟨connect.la_growth_machine.replies_polled⟩, locale: i18n_locale:⟨en⟩, text: "Lead reply received", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Réponse d’un prospect reçue"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.octopush.name⟩) THEN (
    CREATE i18n_key:⟨connect.octopush.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "octopush.name", full_key: "connect.octopush.name", description: "Nom du connecteur octopush", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.octopush.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.octopush.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.octopush.name⟩, locale: i18n_locale:⟨fr⟩, text: "Octopush", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Octopush"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.octopush.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.octopush.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.octopush.name⟩, locale: i18n_locale:⟨en⟩, text: "Octopush", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Octopush"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.octopush.description⟩) THEN (
    CREATE i18n_key:⟨connect.octopush.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "octopush.description", full_key: "connect.octopush.description", description: "Description du connecteur octopush", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.octopush.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.octopush.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.octopush.description⟩, locale: i18n_locale:⟨fr⟩, text: "Envoyer des SMS et des messages vocaux, gérer les contacts et suivre les campagnes.", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Envoyer des SMS et des messages vocaux, gérer les contacts et suivre les campagnes."), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.octopush.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.octopush.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.octopush.description⟩, locale: i18n_locale:⟨en⟩, text: "Send SMS and voice messages, manage contacts and track campaigns.", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Envoyer des SMS et des messages vocaux, gérer les contacts et suivre les campagnes."), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.octopush.events⟩) THEN (
    CREATE i18n_key:⟨connect.octopush.events⟩ CONTENT { namespace: i18n_namespace:connect, name: "octopush.events", full_key: "connect.octopush.events", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.octopush.events", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.octopush.events", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.octopush.events⟩, locale: i18n_locale:⟨fr⟩, text: "État d’un message ou réponse reçus", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("État d’un message ou réponse reçus"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.octopush.events", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.octopush.events", "en", "installation"] CONTENT { key: i18n_key:⟨connect.octopush.events⟩, locale: i18n_locale:⟨en⟩, text: "Message status or reply received", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("État d’un message ou réponse reçus"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.batch.name⟩) THEN (
    CREATE i18n_key:⟨connect.batch.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "batch.name", full_key: "connect.batch.name", description: "Nom du connecteur batch", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.batch.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.batch.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.batch.name⟩, locale: i18n_locale:⟨fr⟩, text: "Batch", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Batch"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.batch.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.batch.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.batch.name⟩, locale: i18n_locale:⟨en⟩, text: "Batch", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Batch"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.batch.description⟩) THEN (
    CREATE i18n_key:⟨connect.batch.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "batch.description", full_key: "connect.batch.description", description: "Description du connecteur batch", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.batch.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.batch.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.batch.description⟩, locale: i18n_locale:⟨fr⟩, text: "Gérer les profils, les audiences, les campagnes et les catalogues de Batch.", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Gérer les profils, les audiences, les campagnes et les catalogues de Batch."), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.batch.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.batch.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.batch.description⟩, locale: i18n_locale:⟨en⟩, text: "Manage Batch profiles, audiences, campaigns and catalogs.", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Gérer les profils, les audiences, les campagnes et les catalogues de Batch."), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.batch.events⟩) THEN (
    CREATE i18n_key:⟨connect.batch.events⟩ CONTENT { namespace: i18n_namespace:connect, name: "batch.events", full_key: "connect.batch.events", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.batch.events", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.batch.events", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.batch.events⟩, locale: i18n_locale:⟨fr⟩, text: "Événement de message reçu", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement de message reçu"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.batch.events", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.batch.events", "en", "installation"] CONTENT { key: i18n_key:⟨connect.batch.events⟩, locale: i18n_locale:⟨en⟩, text: "Message event received", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement de message reçu"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.batch.event_batches⟩) THEN (
    CREATE i18n_key:⟨connect.batch.event_batches⟩ CONTENT { namespace: i18n_namespace:connect, name: "batch.event_batches", full_key: "connect.batch.event_batches", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.batch.event_batches", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.batch.event_batches", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.batch.event_batches⟩, locale: i18n_locale:⟨fr⟩, text: "Lot d’événements de messages reçu", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Lot d’événements de messages reçu"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.batch.event_batches", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.batch.event_batches", "en", "installation"] CONTENT { key: i18n_key:⟨connect.batch.event_batches⟩, locale: i18n_locale:⟨en⟩, text: "Batch of message events received", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Lot d’événements de messages reçu"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.systeme_io.name⟩) THEN (
    CREATE i18n_key:⟨connect.systeme_io.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "systeme_io.name", full_key: "connect.systeme_io.name", description: "Nom du connecteur systeme_io", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.systeme_io.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.systeme_io.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.systeme_io.name⟩, locale: i18n_locale:⟨fr⟩, text: "systeme.io", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("systeme.io"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.systeme_io.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.systeme_io.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.systeme_io.name⟩, locale: i18n_locale:⟨en⟩, text: "systeme.io", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("systeme.io"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.systeme_io.description⟩) THEN (
    CREATE i18n_key:⟨connect.systeme_io.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "systeme_io.description", full_key: "connect.systeme_io.description", description: "Description du connecteur systeme_io", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.systeme_io.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.systeme_io.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.systeme_io.description⟩, locale: i18n_locale:⟨fr⟩, text: "Gérer les contacts, les étiquettes, les formations, les communautés et les abonnements.", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Gérer les contacts, les étiquettes, les formations, les communautés et les abonnements."), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.systeme_io.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.systeme_io.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.systeme_io.description⟩, locale: i18n_locale:⟨en⟩, text: "Manage contacts, tags, courses, communities and subscriptions.", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Gérer les contacts, les étiquettes, les formations, les communautés et les abonnements."), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.systeme_io.events⟩) THEN (
    CREATE i18n_key:⟨connect.systeme_io.events⟩ CONTENT { namespace: i18n_namespace:connect, name: "systeme_io.events", full_key: "connect.systeme_io.events", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.systeme_io.events", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.systeme_io.events", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.systeme_io.events⟩, locale: i18n_locale:⟨fr⟩, text: "Événement de systeme.io reçu", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement de systeme.io reçu"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.systeme_io.events", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.systeme_io.events", "en", "installation"] CONTENT { key: i18n_key:⟨connect.systeme_io.events⟩, locale: i18n_locale:⟨en⟩, text: "systeme.io event received", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement de systeme.io reçu"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.customer_io.name⟩) THEN (
    CREATE i18n_key:⟨connect.customer_io.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "customer_io.name", full_key: "connect.customer_io.name", description: "Nom du connecteur customer_io", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.customer_io.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.customer_io.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.customer_io.name⟩, locale: i18n_locale:⟨fr⟩, text: "Customer.io", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Customer.io"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.customer_io.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.customer_io.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.customer_io.name⟩, locale: i18n_locale:⟨en⟩, text: "Customer.io", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Customer.io"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.customer_io.description⟩) THEN (
    CREATE i18n_key:⟨connect.customer_io.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "customer_io.description", full_key: "connect.customer_io.description", description: "Description du connecteur customer_io", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.customer_io.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.customer_io.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.customer_io.description⟩, locale: i18n_locale:⟨fr⟩, text: "Tenir à jour les personnes et leurs événements, envoyer des messages et lire leurs résultats.", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Tenir à jour les personnes et leurs événements, envoyer des messages et lire leurs résultats."), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.customer_io.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.customer_io.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.customer_io.description⟩, locale: i18n_locale:⟨en⟩, text: "Keep people and their events up to date, send messages and read their results.", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Tenir à jour les personnes et leurs événements, envoyer des messages et lire leurs résultats."), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.customer_io.events⟩) THEN (
    CREATE i18n_key:⟨connect.customer_io.events⟩ CONTENT { namespace: i18n_namespace:connect, name: "customer_io.events", full_key: "connect.customer_io.events", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.customer_io.events", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.customer_io.events", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.customer_io.events⟩, locale: i18n_locale:⟨fr⟩, text: "Événement de message ou d’abonnement reçu", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement de message ou d’abonnement reçu"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.customer_io.events", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.customer_io.events", "en", "installation"] CONTENT { key: i18n_key:⟨connect.customer_io.events⟩, locale: i18n_locale:⟨en⟩, text: "Message or subscription event received", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement de message ou d’abonnement reçu"), created_at: time::now(), updated_at: time::now() }
) END;

-- Lot P13 (avis et réseaux sociaux)

IF !record::exists(i18n_key:⟨connect.avis_verifies.name⟩) THEN (
    CREATE i18n_key:⟨connect.avis_verifies.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "avis_verifies.name", full_key: "connect.avis_verifies.name", description: "Nom du connecteur avis_verifies", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.avis_verifies.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.avis_verifies.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.avis_verifies.name⟩, locale: i18n_locale:⟨fr⟩, text: "Avis Vérifiés", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Avis Vérifiés"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.avis_verifies.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.avis_verifies.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.avis_verifies.name⟩, locale: i18n_locale:⟨en⟩, text: "Avis Vérifiés", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Avis Vérifiés"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.avis_verifies.description⟩) THEN (
    CREATE i18n_key:⟨connect.avis_verifies.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "avis_verifies.description", full_key: "connect.avis_verifies.description", description: "Description du connecteur avis_verifies", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.avis_verifies.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.avis_verifies.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.avis_verifies.description⟩, locale: i18n_locale:⟨fr⟩, text: "Lire les avis clients et les notes de produits et de marque, et envoyer des demandes d’avis.", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Lire les avis clients et les notes de produits et de marque, et envoyer des demandes d’avis."), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.avis_verifies.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.avis_verifies.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.avis_verifies.description⟩, locale: i18n_locale:⟨en⟩, text: "Read customer reviews and product and brand ratings, and send review requests.", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Lire les avis clients et les notes de produits et de marque, et envoyer des demandes d’avis."), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.avis_verifies.product_reviews_polled⟩) THEN (
    CREATE i18n_key:⟨connect.avis_verifies.product_reviews_polled⟩ CONTENT { namespace: i18n_namespace:connect, name: "avis_verifies.product_reviews_polled", full_key: "connect.avis_verifies.product_reviews_polled", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.avis_verifies.product_reviews_polled", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.avis_verifies.product_reviews_polled", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.avis_verifies.product_reviews_polled⟩, locale: i18n_locale:⟨fr⟩, text: "Avis sur un produit reçu", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Avis sur un produit reçu"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.avis_verifies.product_reviews_polled", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.avis_verifies.product_reviews_polled", "en", "installation"] CONTENT { key: i18n_key:⟨connect.avis_verifies.product_reviews_polled⟩, locale: i18n_locale:⟨en⟩, text: "Product review received", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Avis sur un produit reçu"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.avis_verifies.brand_reviews_polled⟩) THEN (
    CREATE i18n_key:⟨connect.avis_verifies.brand_reviews_polled⟩ CONTENT { namespace: i18n_namespace:connect, name: "avis_verifies.brand_reviews_polled", full_key: "connect.avis_verifies.brand_reviews_polled", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.avis_verifies.brand_reviews_polled", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.avis_verifies.brand_reviews_polled", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.avis_verifies.brand_reviews_polled⟩, locale: i18n_locale:⟨fr⟩, text: "Avis sur la marque reçu", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Avis sur la marque reçu"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.avis_verifies.brand_reviews_polled", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.avis_verifies.brand_reviews_polled", "en", "installation"] CONTENT { key: i18n_key:⟨connect.avis_verifies.brand_reviews_polled⟩, locale: i18n_locale:⟨en⟩, text: "Brand review received", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Avis sur la marque reçu"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.partoo.name⟩) THEN (
    CREATE i18n_key:⟨connect.partoo.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "partoo.name", full_key: "connect.partoo.name", description: "Nom du connecteur partoo", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.partoo.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.partoo.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.partoo.name⟩, locale: i18n_locale:⟨fr⟩, text: "Partoo", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Partoo"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.partoo.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.partoo.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.partoo.name⟩, locale: i18n_locale:⟨en⟩, text: "Partoo", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Partoo"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.partoo.description⟩) THEN (
    CREATE i18n_key:⟨connect.partoo.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "partoo.description", full_key: "connect.partoo.description", description: "Description du connecteur partoo", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.partoo.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.partoo.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.partoo.description⟩, locale: i18n_locale:⟨fr⟩, text: "Tenir à jour les fiches des établissements, répondre aux avis et aux messages et suivre la visibilité locale.", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Tenir à jour les fiches des établissements, répondre aux avis et aux messages et suivre la visibilité locale."), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.partoo.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.partoo.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.partoo.description⟩, locale: i18n_locale:⟨en⟩, text: "Keep business listings up to date, answer reviews and messages and follow local visibility.", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Tenir à jour les fiches des établissements, répondre aux avis et aux messages et suivre la visibilité locale."), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.partoo.events⟩) THEN (
    CREATE i18n_key:⟨connect.partoo.events⟩ CONTENT { namespace: i18n_namespace:connect, name: "partoo.events", full_key: "connect.partoo.events", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.partoo.events", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.partoo.events", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.partoo.events⟩, locale: i18n_locale:⟨fr⟩, text: "Événement de Partoo reçu", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement de Partoo reçu"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.partoo.events", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.partoo.events", "en", "installation"] CONTENT { key: i18n_key:⟨connect.partoo.events⟩, locale: i18n_locale:⟨en⟩, text: "Partoo event received", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement de Partoo reçu"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.partoo.reviews_polled⟩) THEN (
    CREATE i18n_key:⟨connect.partoo.reviews_polled⟩ CONTENT { namespace: i18n_namespace:connect, name: "partoo.reviews_polled", full_key: "connect.partoo.reviews_polled", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.partoo.reviews_polled", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.partoo.reviews_polled", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.partoo.reviews_polled⟩, locale: i18n_locale:⟨fr⟩, text: "Avis reçu ou modifié", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Avis reçu ou modifié"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.partoo.reviews_polled", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.partoo.reviews_polled", "en", "installation"] CONTENT { key: i18n_key:⟨connect.partoo.reviews_polled⟩, locale: i18n_locale:⟨en⟩, text: "Review received or changed", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Avis reçu ou modifié"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.trustpilot.name⟩) THEN (
    CREATE i18n_key:⟨connect.trustpilot.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "trustpilot.name", full_key: "connect.trustpilot.name", description: "Nom du connecteur trustpilot", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.trustpilot.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.trustpilot.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.trustpilot.name⟩, locale: i18n_locale:⟨fr⟩, text: "Trustpilot", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Trustpilot"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.trustpilot.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.trustpilot.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.trustpilot.name⟩, locale: i18n_locale:⟨en⟩, text: "Trustpilot", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Trustpilot"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.trustpilot.description⟩) THEN (
    CREATE i18n_key:⟨connect.trustpilot.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "trustpilot.description", full_key: "connect.trustpilot.description", description: "Description du connecteur trustpilot", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.trustpilot.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.trustpilot.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.trustpilot.description⟩, locale: i18n_locale:⟨fr⟩, text: "Lire les avis et les notes, répondre aux clients et envoyer des invitations à donner un avis.", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Lire les avis et les notes, répondre aux clients et envoyer des invitations à donner un avis."), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.trustpilot.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.trustpilot.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.trustpilot.description⟩, locale: i18n_locale:⟨en⟩, text: "Read reviews and ratings, reply to customers and send review invitations.", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Lire les avis et les notes, répondre aux clients et envoyer des invitations à donner un avis."), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.trustpilot.reviews_polled⟩) THEN (
    CREATE i18n_key:⟨connect.trustpilot.reviews_polled⟩ CONTENT { namespace: i18n_namespace:connect, name: "trustpilot.reviews_polled", full_key: "connect.trustpilot.reviews_polled", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.trustpilot.reviews_polled", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.trustpilot.reviews_polled", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.trustpilot.reviews_polled⟩, locale: i18n_locale:⟨fr⟩, text: "Avis client reçu", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Avis client reçu"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.trustpilot.reviews_polled", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.trustpilot.reviews_polled", "en", "installation"] CONTENT { key: i18n_key:⟨connect.trustpilot.reviews_polled⟩, locale: i18n_locale:⟨en⟩, text: "Customer review received", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Avis client reçu"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.mention.name⟩) THEN (
    CREATE i18n_key:⟨connect.mention.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "mention.name", full_key: "connect.mention.name", description: "Nom du connecteur mention", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.mention.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.mention.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.mention.name⟩, locale: i18n_locale:⟨fr⟩, text: "Mention", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Mention"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.mention.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.mention.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.mention.name⟩, locale: i18n_locale:⟨en⟩, text: "Mention", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Mention"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.mention.description⟩) THEN (
    CREATE i18n_key:⟨connect.mention.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "mention.description", full_key: "connect.mention.description", description: "Description du connecteur mention", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.mention.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.mention.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.mention.description⟩, locale: i18n_locale:⟨fr⟩, text: "Suivre ce qui se dit d’une marque sur le web et les réseaux sociaux, trier les mentions et confier des tâches.", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Suivre ce qui se dit d’une marque sur le web et les réseaux sociaux, trier les mentions et confier des tâches."), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.mention.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.mention.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.mention.description⟩, locale: i18n_locale:⟨en⟩, text: "Follow what is said about a brand on the web and social networks, sort mentions and assign tasks.", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Suivre ce qui se dit d’une marque sur le web et les réseaux sociaux, trier les mentions et confier des tâches."), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.mention.mentions_polled⟩) THEN (
    CREATE i18n_key:⟨connect.mention.mentions_polled⟩ CONTENT { namespace: i18n_namespace:connect, name: "mention.mentions_polled", full_key: "connect.mention.mentions_polled", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.mention.mentions_polled", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.mention.mentions_polled", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.mention.mentions_polled⟩, locale: i18n_locale:⟨fr⟩, text: "Mention trouvée", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Mention trouvée"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.mention.mentions_polled", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.mention.mentions_polled", "en", "installation"] CONTENT { key: i18n_key:⟨connect.mention.mentions_polled⟩, locale: i18n_locale:⟨en⟩, text: "Mention found", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Mention trouvée"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.buffer.name⟩) THEN (
    CREATE i18n_key:⟨connect.buffer.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "buffer.name", full_key: "connect.buffer.name", description: "Nom du connecteur buffer", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.buffer.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.buffer.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.buffer.name⟩, locale: i18n_locale:⟨fr⟩, text: "Buffer", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Buffer"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.buffer.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.buffer.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.buffer.name⟩, locale: i18n_locale:⟨en⟩, text: "Buffer", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Buffer"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.buffer.description⟩) THEN (
    CREATE i18n_key:⟨connect.buffer.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "buffer.description", full_key: "connect.buffer.description", description: "Description du connecteur buffer", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.buffer.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.buffer.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.buffer.description⟩, locale: i18n_locale:⟨fr⟩, text: "Préparer, programmer et publier sur plusieurs réseaux sociaux, et répondre aux commentaires.", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Préparer, programmer et publier sur plusieurs réseaux sociaux, et répondre aux commentaires."), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.buffer.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.buffer.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.buffer.description⟩, locale: i18n_locale:⟨en⟩, text: "Prepare, schedule and publish to several social networks, and answer comments.", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Préparer, programmer et publier sur plusieurs réseaux sociaux, et répondre aux commentaires."), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.buffer.posts_polled⟩) THEN (
    CREATE i18n_key:⟨connect.buffer.posts_polled⟩ CONTENT { namespace: i18n_namespace:connect, name: "buffer.posts_polled", full_key: "connect.buffer.posts_polled", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.buffer.posts_polled", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.buffer.posts_polled", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.buffer.posts_polled⟩, locale: i18n_locale:⟨fr⟩, text: "Publication créée", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Publication créée"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.buffer.posts_polled", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.buffer.posts_polled", "en", "installation"] CONTENT { key: i18n_key:⟨connect.buffer.posts_polled⟩, locale: i18n_locale:⟨en⟩, text: "Post created", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Publication créée"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.pinterest.name⟩) THEN (
    CREATE i18n_key:⟨connect.pinterest.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "pinterest.name", full_key: "connect.pinterest.name", description: "Nom du connecteur pinterest", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.pinterest.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.pinterest.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.pinterest.name⟩, locale: i18n_locale:⟨fr⟩, text: "Pinterest", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Pinterest"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.pinterest.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.pinterest.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.pinterest.name⟩, locale: i18n_locale:⟨en⟩, text: "Pinterest", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Pinterest"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.pinterest.description⟩) THEN (
    CREATE i18n_key:⟨connect.pinterest.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "pinterest.description", full_key: "connect.pinterest.description", description: "Description du connecteur pinterest", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.pinterest.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.pinterest.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.pinterest.description⟩, locale: i18n_locale:⟨fr⟩, text: "Publier des épingles, tenir les tableaux et les catalogues de produits et lire les statistiques.", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Publier des épingles, tenir les tableaux et les catalogues de produits et lire les statistiques."), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.pinterest.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.pinterest.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.pinterest.description⟩, locale: i18n_locale:⟨en⟩, text: "Publish Pins, manage boards and product catalogs and read statistics.", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Publier des épingles, tenir les tableaux et les catalogues de produits et lire les statistiques."), created_at: time::now(), updated_at: time::now() }
) END;

-- Lot P14 (signature et documents)

IF !record::exists(i18n_key:⟨connect.docusign.name⟩) THEN (
    CREATE i18n_key:⟨connect.docusign.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "docusign.name", full_key: "connect.docusign.name", description: "Nom du connecteur docusign", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.docusign.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.docusign.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.docusign.name⟩, locale: i18n_locale:⟨fr⟩, text: "Docusign", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Docusign"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.docusign.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.docusign.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.docusign.name⟩, locale: i18n_locale:⟨en⟩, text: "Docusign", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Docusign"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.docusign.description⟩) THEN (
    CREATE i18n_key:⟨connect.docusign.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "docusign.description", full_key: "connect.docusign.description", description: "Description du connecteur docusign", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.docusign.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.docusign.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.docusign.description⟩, locale: i18n_locale:⟨fr⟩, text: "Envoyer des documents à signer, suivre, relancer ou annuler les demandes, et récupérer les documents signés.", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Envoyer des documents à signer, suivre, relancer ou annuler les demandes, et récupérer les documents signés."), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.docusign.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.docusign.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.docusign.description⟩, locale: i18n_locale:⟨en⟩, text: "Send documents for signature, follow, remind or void requests, and get the signed documents.", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Envoyer des documents à signer, suivre, relancer ou annuler les demandes, et récupérer les documents signés."), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.docusign.events⟩) THEN (
    CREATE i18n_key:⟨connect.docusign.events⟩ CONTENT { namespace: i18n_namespace:connect, name: "docusign.events", full_key: "connect.docusign.events", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.docusign.events", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.docusign.events", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.docusign.events⟩, locale: i18n_locale:⟨fr⟩, text: "Événement de Docusign reçu", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement de Docusign reçu"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.docusign.events", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.docusign.events", "en", "installation"] CONTENT { key: i18n_key:⟨connect.docusign.events⟩, locale: i18n_locale:⟨en⟩, text: "Docusign event received", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement de Docusign reçu"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.docusign.envelopes_polled⟩) THEN (
    CREATE i18n_key:⟨connect.docusign.envelopes_polled⟩ CONTENT { namespace: i18n_namespace:connect, name: "docusign.envelopes_polled", full_key: "connect.docusign.envelopes_polled", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.docusign.envelopes_polled", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.docusign.envelopes_polled", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.docusign.envelopes_polled⟩, locale: i18n_locale:⟨fr⟩, text: "État d’une enveloppe changé", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("État d’une enveloppe changé"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.docusign.envelopes_polled", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.docusign.envelopes_polled", "en", "installation"] CONTENT { key: i18n_key:⟨connect.docusign.envelopes_polled⟩, locale: i18n_locale:⟨en⟩, text: "Envelope status changed", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("État d’une enveloppe changé"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.dropbox_sign.name⟩) THEN (
    CREATE i18n_key:⟨connect.dropbox_sign.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "dropbox_sign.name", full_key: "connect.dropbox_sign.name", description: "Nom du connecteur dropbox_sign", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.dropbox_sign.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.dropbox_sign.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.dropbox_sign.name⟩, locale: i18n_locale:⟨fr⟩, text: "Dropbox Sign", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Dropbox Sign"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.dropbox_sign.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.dropbox_sign.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.dropbox_sign.name⟩, locale: i18n_locale:⟨en⟩, text: "Dropbox Sign", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Dropbox Sign"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.dropbox_sign.description⟩) THEN (
    CREATE i18n_key:⟨connect.dropbox_sign.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "dropbox_sign.description", full_key: "connect.dropbox_sign.description", description: "Description du connecteur dropbox_sign", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.dropbox_sign.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.dropbox_sign.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.dropbox_sign.description⟩, locale: i18n_locale:⟨fr⟩, text: "Envoyer des documents à signer, suivre, relancer ou annuler les demandes, tenir les modèles et l’équipe.", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Envoyer des documents à signer, suivre, relancer ou annuler les demandes, tenir les modèles et l’équipe."), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.dropbox_sign.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.dropbox_sign.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.dropbox_sign.description⟩, locale: i18n_locale:⟨en⟩, text: "Send documents for signature, follow, remind or cancel requests, and manage templates and the team.", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Envoyer des documents à signer, suivre, relancer ou annuler les demandes, tenir les modèles et l’équipe."), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.goodflag.name⟩) THEN (
    CREATE i18n_key:⟨connect.goodflag.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "goodflag.name", full_key: "connect.goodflag.name", description: "Nom du connecteur goodflag", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.goodflag.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.goodflag.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.goodflag.name⟩, locale: i18n_locale:⟨fr⟩, text: "Goodflag", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Goodflag"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.goodflag.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.goodflag.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.goodflag.name⟩, locale: i18n_locale:⟨en⟩, text: "Goodflag", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Goodflag"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.goodflag.description⟩) THEN (
    CREATE i18n_key:⟨connect.goodflag.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "goodflag.description", full_key: "connect.goodflag.description", description: "Description du connecteur goodflag", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.goodflag.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.goodflag.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.goodflag.description⟩, locale: i18n_locale:⟨fr⟩, text: "Préparer et envoyer des parapheurs, suivre les signatures et récupérer les documents signés.", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Préparer et envoyer des parapheurs, suivre les signatures et récupérer les documents signés."), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.goodflag.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.goodflag.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.goodflag.description⟩, locale: i18n_locale:⟨en⟩, text: "Prepare and send signature workflows, follow signatures and get the signed documents.", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Préparer et envoyer des parapheurs, suivre les signatures et récupérer les documents signés."), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.goodflag.events⟩) THEN (
    CREATE i18n_key:⟨connect.goodflag.events⟩ CONTENT { namespace: i18n_namespace:connect, name: "goodflag.events", full_key: "connect.goodflag.events", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.goodflag.events", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.goodflag.events", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.goodflag.events⟩, locale: i18n_locale:⟨fr⟩, text: "Événement de Goodflag reçu", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement de Goodflag reçu"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.goodflag.events", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.goodflag.events", "en", "installation"] CONTENT { key: i18n_key:⟨connect.goodflag.events⟩, locale: i18n_locale:⟨en⟩, text: "Goodflag event received", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Événement de Goodflag reçu"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.universign.name⟩) THEN (
    CREATE i18n_key:⟨connect.universign.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "universign.name", full_key: "connect.universign.name", description: "Nom du connecteur universign", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.universign.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.universign.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.universign.name⟩, locale: i18n_locale:⟨fr⟩, text: "Universign", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Universign"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.universign.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.universign.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.universign.name⟩, locale: i18n_locale:⟨en⟩, text: "Universign", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Universign"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.universign.description⟩) THEN (
    CREATE i18n_key:⟨connect.universign.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "universign.description", full_key: "connect.universign.description", description: "Description du connecteur universign", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.universign.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.universign.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.universign.description⟩, locale: i18n_locale:⟨fr⟩, text: "Créer et envoyer des transactions de signature, les relancer ou les annuler, et récupérer les documents signés.", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Créer et envoyer des transactions de signature, les relancer ou les annuler, et récupérer les documents signés."), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.universign.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.universign.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.universign.description⟩, locale: i18n_locale:⟨en⟩, text: "Create and send signature transactions, remind or cancel them, and get the signed documents.", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Créer et envoyer des transactions de signature, les relancer ou les annuler, et récupérer les documents signés."), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.universign.transactions_closed⟩) THEN (
    CREATE i18n_key:⟨connect.universign.transactions_closed⟩ CONTENT { namespace: i18n_namespace:connect, name: "universign.transactions_closed", full_key: "connect.universign.transactions_closed", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.universign.transactions_closed", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.universign.transactions_closed", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.universign.transactions_closed⟩, locale: i18n_locale:⟨fr⟩, text: "Transaction terminée", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Transaction terminée"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.universign.transactions_closed", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.universign.transactions_closed", "en", "installation"] CONTENT { key: i18n_key:⟨connect.universign.transactions_closed⟩, locale: i18n_locale:⟨en⟩, text: "Transaction closed", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Transaction terminée"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.docuseal.name⟩) THEN (
    CREATE i18n_key:⟨connect.docuseal.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "docuseal.name", full_key: "connect.docuseal.name", description: "Nom du connecteur docuseal", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.docuseal.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.docuseal.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.docuseal.name⟩, locale: i18n_locale:⟨fr⟩, text: "DocuSeal", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("DocuSeal"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.docuseal.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.docuseal.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.docuseal.name⟩, locale: i18n_locale:⟨en⟩, text: "DocuSeal", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("DocuSeal"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.docuseal.description⟩) THEN (
    CREATE i18n_key:⟨connect.docuseal.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "docuseal.description", full_key: "connect.docuseal.description", description: "Description du connecteur docuseal", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.docuseal.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.docuseal.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.docuseal.description⟩, locale: i18n_locale:⟨fr⟩, text: "Envoyer des documents à signer depuis des modèles, suivre les signataires et tenir les modèles.", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Envoyer des documents à signer depuis des modèles, suivre les signataires et tenir les modèles."), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.docuseal.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.docuseal.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.docuseal.description⟩, locale: i18n_locale:⟨en⟩, text: "Send documents for signature from templates, follow signers and manage templates.", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Envoyer des documents à signer depuis des modèles, suivre les signataires et tenir les modèles."), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.docuseal.submitters_completed⟩) THEN (
    CREATE i18n_key:⟨connect.docuseal.submitters_completed⟩ CONTENT { namespace: i18n_namespace:connect, name: "docuseal.submitters_completed", full_key: "connect.docuseal.submitters_completed", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.docuseal.submitters_completed", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.docuseal.submitters_completed", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.docuseal.submitters_completed⟩, locale: i18n_locale:⟨fr⟩, text: "Document signé par une personne", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Document signé par une personne"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.docuseal.submitters_completed", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.docuseal.submitters_completed", "en", "installation"] CONTENT { key: i18n_key:⟨connect.docuseal.submitters_completed⟩, locale: i18n_locale:⟨en⟩, text: "Document signed by a person", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Document signé par une personne"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.pdfmonkey.name⟩) THEN (
    CREATE i18n_key:⟨connect.pdfmonkey.name⟩ CONTENT { namespace: i18n_namespace:connect, name: "pdfmonkey.name", full_key: "connect.pdfmonkey.name", description: "Nom du connecteur pdfmonkey", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.pdfmonkey.name", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.pdfmonkey.name", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.pdfmonkey.name⟩, locale: i18n_locale:⟨fr⟩, text: "PDFMonkey", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("PDFMonkey"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.pdfmonkey.name", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.pdfmonkey.name", "en", "installation"] CONTENT { key: i18n_key:⟨connect.pdfmonkey.name⟩, locale: i18n_locale:⟨en⟩, text: "PDFMonkey", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("PDFMonkey"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.pdfmonkey.description⟩) THEN (
    CREATE i18n_key:⟨connect.pdfmonkey.description⟩ CONTENT { namespace: i18n_namespace:connect, name: "pdfmonkey.description", full_key: "connect.pdfmonkey.description", description: "Description du connecteur pdfmonkey", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.pdfmonkey.description", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.pdfmonkey.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.pdfmonkey.description⟩, locale: i18n_locale:⟨fr⟩, text: "Créer des documents PDF et des images depuis des modèles et des données.", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Créer des documents PDF et des images depuis des modèles et des données."), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.pdfmonkey.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.pdfmonkey.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.pdfmonkey.description⟩, locale: i18n_locale:⟨en⟩, text: "Create PDF documents and images from templates and data.", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Créer des documents PDF et des images depuis des modèles et des données."), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.pdfmonkey.documents_generated⟩) THEN (
    CREATE i18n_key:⟨connect.pdfmonkey.documents_generated⟩ CONTENT { namespace: i18n_namespace:connect, name: "pdfmonkey.documents_generated", full_key: "connect.pdfmonkey.documents_generated", description: "Déclencheur d'un connecteur", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.pdfmonkey.documents_generated", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.pdfmonkey.documents_generated", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.pdfmonkey.documents_generated⟩, locale: i18n_locale:⟨fr⟩, text: "Document créé ou en échec", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Document créé ou en échec"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.pdfmonkey.documents_generated", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.pdfmonkey.documents_generated", "en", "installation"] CONTENT { key: i18n_key:⟨connect.pdfmonkey.documents_generated⟩, locale: i18n_locale:⟨en⟩, text: "Document generated or failed", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Document créé ou en échec"), created_at: time::now(), updated_at: time::now() }
) END;
