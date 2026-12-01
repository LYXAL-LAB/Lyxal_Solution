-- ============================================================================
-- SEEDS : libellés des connecteurs (clés lyxal_i18n)
-- MODULE : lyxal_connect
-- TABLES : i18n_namespace, i18n_key, i18n_translation
-- ============================================================================
-- Rejouable et non destructif (CREATE protégé par record::exists). Espace de noms connect,
-- langue source fr, traduction anglaise fournie : catégories du catalogue, libellés du
-- connecteur d'essai test_echo et des connecteurs de la V1 (http, slack, stripe, google,
-- microsoft : nom, description, opérations). Les libellés d'un connecteur publié à chaud sont des clés de cet
-- espace, ajoutées par lyxal_i18n (CONNECTORS.md).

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

IF !record::exists(i18n_key:⟨connect.test_echo.ping⟩) THEN (
    CREATE i18n_key:⟨connect.test_echo.ping⟩ CONTENT { namespace: i18n_namespace:connect, name: "test_echo.ping", full_key: "connect.test_echo.ping", description: "Opération du connecteur d'essai", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.test_echo.ping", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.test_echo.ping", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.test_echo.ping⟩, locale: i18n_locale:⟨fr⟩, text: "Vérifier la connexion", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Vérifier la connexion"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.test_echo.ping", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.test_echo.ping", "en", "installation"] CONTENT { key: i18n_key:⟨connect.test_echo.ping⟩, locale: i18n_locale:⟨en⟩, text: "Check the connection", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Vérifier la connexion"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.test_echo.message_send⟩) THEN (
    CREATE i18n_key:⟨connect.test_echo.message_send⟩ CONTENT { namespace: i18n_namespace:connect, name: "test_echo.message_send", full_key: "connect.test_echo.message_send", description: "Opération du connecteur d'essai", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.test_echo.message_send", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.test_echo.message_send", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.test_echo.message_send⟩, locale: i18n_locale:⟨fr⟩, text: "Envoyer un message", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Envoyer un message"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.test_echo.message_send", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.test_echo.message_send", "en", "installation"] CONTENT { key: i18n_key:⟨connect.test_echo.message_send⟩, locale: i18n_locale:⟨en⟩, text: "Send a message", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Envoyer un message"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.test_echo.items_list⟩) THEN (
    CREATE i18n_key:⟨connect.test_echo.items_list⟩ CONTENT { namespace: i18n_namespace:connect, name: "test_echo.items_list", full_key: "connect.test_echo.items_list", description: "Opération du connecteur d'essai", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.test_echo.items_list", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.test_echo.items_list", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.test_echo.items_list⟩, locale: i18n_locale:⟨fr⟩, text: "Lister des éléments", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Lister des éléments"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.test_echo.items_list", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.test_echo.items_list", "en", "installation"] CONTENT { key: i18n_key:⟨connect.test_echo.items_list⟩, locale: i18n_locale:⟨en⟩, text: "List items", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Lister des éléments"), created_at: time::now(), updated_at: time::now() }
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

IF !record::exists(i18n_key:⟨connect.http.request⟩) THEN (
    CREATE i18n_key:⟨connect.http.request⟩ CONTENT { namespace: i18n_namespace:connect, name: "http.request", full_key: "connect.http.request", description: "Opération du connecteur http générique", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.http.request", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.http.request", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.http.request⟩, locale: i18n_locale:⟨fr⟩, text: "Envoyer une requête HTTP", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Envoyer une requête HTTP"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.http.request", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.http.request", "en", "installation"] CONTENT { key: i18n_key:⟨connect.http.request⟩, locale: i18n_locale:⟨en⟩, text: "Send an HTTP request", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Envoyer une requête HTTP"), created_at: time::now(), updated_at: time::now() }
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

IF !record::exists(i18n_key:⟨connect.slack.auth_test⟩) THEN (
    CREATE i18n_key:⟨connect.slack.auth_test⟩ CONTENT { namespace: i18n_namespace:connect, name: "slack.auth_test", full_key: "connect.slack.auth_test", description: "Opération du connecteur slack", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.slack.auth_test", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.slack.auth_test", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.slack.auth_test⟩, locale: i18n_locale:⟨fr⟩, text: "Vérifier la connexion Slack", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Vérifier la connexion Slack"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.slack.auth_test", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.slack.auth_test", "en", "installation"] CONTENT { key: i18n_key:⟨connect.slack.auth_test⟩, locale: i18n_locale:⟨en⟩, text: "Check the Slack connection", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Vérifier la connexion Slack"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.slack.chat_post_message⟩) THEN (
    CREATE i18n_key:⟨connect.slack.chat_post_message⟩ CONTENT { namespace: i18n_namespace:connect, name: "slack.chat_post_message", full_key: "connect.slack.chat_post_message", description: "Opération du connecteur slack", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.slack.chat_post_message", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.slack.chat_post_message", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.slack.chat_post_message⟩, locale: i18n_locale:⟨fr⟩, text: "Publier un message dans un canal", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Publier un message dans un canal"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.slack.chat_post_message", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.slack.chat_post_message", "en", "installation"] CONTENT { key: i18n_key:⟨connect.slack.chat_post_message⟩, locale: i18n_locale:⟨en⟩, text: "Post a message to a channel", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Publier un message dans un canal"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.slack.conversations_list⟩) THEN (
    CREATE i18n_key:⟨connect.slack.conversations_list⟩ CONTENT { namespace: i18n_namespace:connect, name: "slack.conversations_list", full_key: "connect.slack.conversations_list", description: "Opération du connecteur slack", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.slack.conversations_list", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.slack.conversations_list", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.slack.conversations_list⟩, locale: i18n_locale:⟨fr⟩, text: "Lister les canaux", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Lister les canaux"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.slack.conversations_list", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.slack.conversations_list", "en", "installation"] CONTENT { key: i18n_key:⟨connect.slack.conversations_list⟩, locale: i18n_locale:⟨en⟩, text: "List channels", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Lister les canaux"), created_at: time::now(), updated_at: time::now() }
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

IF !record::exists(i18n_key:⟨connect.stripe.account_get⟩) THEN (
    CREATE i18n_key:⟨connect.stripe.account_get⟩ CONTENT { namespace: i18n_namespace:connect, name: "stripe.account_get", full_key: "connect.stripe.account_get", description: "Opération du connecteur stripe", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.stripe.account_get", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.stripe.account_get", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.stripe.account_get⟩, locale: i18n_locale:⟨fr⟩, text: "Lire le compte Stripe", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Lire le compte Stripe"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.stripe.account_get", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.stripe.account_get", "en", "installation"] CONTENT { key: i18n_key:⟨connect.stripe.account_get⟩, locale: i18n_locale:⟨en⟩, text: "Read the Stripe account", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Lire le compte Stripe"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.stripe.customer_list⟩) THEN (
    CREATE i18n_key:⟨connect.stripe.customer_list⟩ CONTENT { namespace: i18n_namespace:connect, name: "stripe.customer_list", full_key: "connect.stripe.customer_list", description: "Opération du connecteur stripe", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.stripe.customer_list", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.stripe.customer_list", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.stripe.customer_list⟩, locale: i18n_locale:⟨fr⟩, text: "Lister les clients", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Lister les clients"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.stripe.customer_list", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.stripe.customer_list", "en", "installation"] CONTENT { key: i18n_key:⟨connect.stripe.customer_list⟩, locale: i18n_locale:⟨en⟩, text: "List customers", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Lister les clients"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.stripe.payment_intent_list⟩) THEN (
    CREATE i18n_key:⟨connect.stripe.payment_intent_list⟩ CONTENT { namespace: i18n_namespace:connect, name: "stripe.payment_intent_list", full_key: "connect.stripe.payment_intent_list", description: "Opération du connecteur stripe", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.stripe.payment_intent_list", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.stripe.payment_intent_list", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.stripe.payment_intent_list⟩, locale: i18n_locale:⟨fr⟩, text: "Lister les paiements", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Lister les paiements"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.stripe.payment_intent_list", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.stripe.payment_intent_list", "en", "installation"] CONTENT { key: i18n_key:⟨connect.stripe.payment_intent_list⟩, locale: i18n_locale:⟨en⟩, text: "List payments", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Lister les paiements"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.stripe.customer_create⟩) THEN (
    CREATE i18n_key:⟨connect.stripe.customer_create⟩ CONTENT { namespace: i18n_namespace:connect, name: "stripe.customer_create", full_key: "connect.stripe.customer_create", description: "Opération du connecteur stripe", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.stripe.customer_create", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.stripe.customer_create", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.stripe.customer_create⟩, locale: i18n_locale:⟨fr⟩, text: "Créer un client", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Créer un client"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.stripe.customer_create", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.stripe.customer_create", "en", "installation"] CONTENT { key: i18n_key:⟨connect.stripe.customer_create⟩, locale: i18n_locale:⟨en⟩, text: "Create a customer", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Créer un client"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.stripe.invoice_create⟩) THEN (
    CREATE i18n_key:⟨connect.stripe.invoice_create⟩ CONTENT { namespace: i18n_namespace:connect, name: "stripe.invoice_create", full_key: "connect.stripe.invoice_create", description: "Opération du connecteur stripe", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.stripe.invoice_create", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.stripe.invoice_create", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.stripe.invoice_create⟩, locale: i18n_locale:⟨fr⟩, text: "Créer une facture brouillon", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Créer une facture brouillon"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.stripe.invoice_create", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.stripe.invoice_create", "en", "installation"] CONTENT { key: i18n_key:⟨connect.stripe.invoice_create⟩, locale: i18n_locale:⟨en⟩, text: "Create a draft invoice", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Créer une facture brouillon"), created_at: time::now(), updated_at: time::now() }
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
    CREATE i18n_translation:["connect.google.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.google.description⟩, locale: i18n_locale:⟨fr⟩, text: "Google : agenda, fichiers Drive et courriels Gmail", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Google : agenda, fichiers Drive et courriels Gmail"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.google.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.google.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.google.description⟩, locale: i18n_locale:⟨en⟩, text: "Google: Calendar, Drive files and Gmail email", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Google : agenda, fichiers Drive et courriels Gmail"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.google.userinfo⟩) THEN (
    CREATE i18n_key:⟨connect.google.userinfo⟩ CONTENT { namespace: i18n_namespace:connect, name: "google.userinfo", full_key: "connect.google.userinfo", description: "Opération du connecteur google", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.google.userinfo", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.google.userinfo", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.google.userinfo⟩, locale: i18n_locale:⟨fr⟩, text: "Lire le compte Google", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Lire le compte Google"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.google.userinfo", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.google.userinfo", "en", "installation"] CONTENT { key: i18n_key:⟨connect.google.userinfo⟩, locale: i18n_locale:⟨en⟩, text: "Read the Google account", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Lire le compte Google"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.google.calendar_event_list⟩) THEN (
    CREATE i18n_key:⟨connect.google.calendar_event_list⟩ CONTENT { namespace: i18n_namespace:connect, name: "google.calendar_event_list", full_key: "connect.google.calendar_event_list", description: "Opération du connecteur google", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.google.calendar_event_list", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.google.calendar_event_list", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.google.calendar_event_list⟩, locale: i18n_locale:⟨fr⟩, text: "Lister les événements d'agenda", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Lister les événements d'agenda"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.google.calendar_event_list", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.google.calendar_event_list", "en", "installation"] CONTENT { key: i18n_key:⟨connect.google.calendar_event_list⟩, locale: i18n_locale:⟨en⟩, text: "List calendar events", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Lister les événements d'agenda"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.google.calendar_event_create⟩) THEN (
    CREATE i18n_key:⟨connect.google.calendar_event_create⟩ CONTENT { namespace: i18n_namespace:connect, name: "google.calendar_event_create", full_key: "connect.google.calendar_event_create", description: "Opération du connecteur google", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.google.calendar_event_create", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.google.calendar_event_create", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.google.calendar_event_create⟩, locale: i18n_locale:⟨fr⟩, text: "Créer un événement d'agenda", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Créer un événement d'agenda"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.google.calendar_event_create", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.google.calendar_event_create", "en", "installation"] CONTENT { key: i18n_key:⟨connect.google.calendar_event_create⟩, locale: i18n_locale:⟨en⟩, text: "Create a calendar event", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Créer un événement d'agenda"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.google.calendar_event_update⟩) THEN (
    CREATE i18n_key:⟨connect.google.calendar_event_update⟩ CONTENT { namespace: i18n_namespace:connect, name: "google.calendar_event_update", full_key: "connect.google.calendar_event_update", description: "Opération du connecteur google", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.google.calendar_event_update", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.google.calendar_event_update", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.google.calendar_event_update⟩, locale: i18n_locale:⟨fr⟩, text: "Modifier un événement d'agenda", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Modifier un événement d'agenda"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.google.calendar_event_update", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.google.calendar_event_update", "en", "installation"] CONTENT { key: i18n_key:⟨connect.google.calendar_event_update⟩, locale: i18n_locale:⟨en⟩, text: "Update a calendar event", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Modifier un événement d'agenda"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.google.calendar_event_delete⟩) THEN (
    CREATE i18n_key:⟨connect.google.calendar_event_delete⟩ CONTENT { namespace: i18n_namespace:connect, name: "google.calendar_event_delete", full_key: "connect.google.calendar_event_delete", description: "Opération du connecteur google", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.google.calendar_event_delete", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.google.calendar_event_delete", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.google.calendar_event_delete⟩, locale: i18n_locale:⟨fr⟩, text: "Supprimer un événement d'agenda", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Supprimer un événement d'agenda"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.google.calendar_event_delete", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.google.calendar_event_delete", "en", "installation"] CONTENT { key: i18n_key:⟨connect.google.calendar_event_delete⟩, locale: i18n_locale:⟨en⟩, text: "Delete a calendar event", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Supprimer un événement d'agenda"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.google.calendar_freebusy⟩) THEN (
    CREATE i18n_key:⟨connect.google.calendar_freebusy⟩ CONTENT { namespace: i18n_namespace:connect, name: "google.calendar_freebusy", full_key: "connect.google.calendar_freebusy", description: "Opération du connecteur google", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.google.calendar_freebusy", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.google.calendar_freebusy", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.google.calendar_freebusy⟩, locale: i18n_locale:⟨fr⟩, text: "Consulter les disponibilités", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Consulter les disponibilités"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.google.calendar_freebusy", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.google.calendar_freebusy", "en", "installation"] CONTENT { key: i18n_key:⟨connect.google.calendar_freebusy⟩, locale: i18n_locale:⟨en⟩, text: "Check availability", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Consulter les disponibilités"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.google.drive_file_list⟩) THEN (
    CREATE i18n_key:⟨connect.google.drive_file_list⟩ CONTENT { namespace: i18n_namespace:connect, name: "google.drive_file_list", full_key: "connect.google.drive_file_list", description: "Opération du connecteur google", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.google.drive_file_list", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.google.drive_file_list", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.google.drive_file_list⟩, locale: i18n_locale:⟨fr⟩, text: "Lister les fichiers Drive", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Lister les fichiers Drive"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.google.drive_file_list", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.google.drive_file_list", "en", "installation"] CONTENT { key: i18n_key:⟨connect.google.drive_file_list⟩, locale: i18n_locale:⟨en⟩, text: "List Drive files", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Lister les fichiers Drive"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.google.drive_file_get⟩) THEN (
    CREATE i18n_key:⟨connect.google.drive_file_get⟩ CONTENT { namespace: i18n_namespace:connect, name: "google.drive_file_get", full_key: "connect.google.drive_file_get", description: "Opération du connecteur google", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.google.drive_file_get", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.google.drive_file_get", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.google.drive_file_get⟩, locale: i18n_locale:⟨fr⟩, text: "Lire les informations d'un fichier Drive", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Lire les informations d'un fichier Drive"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.google.drive_file_get", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.google.drive_file_get", "en", "installation"] CONTENT { key: i18n_key:⟨connect.google.drive_file_get⟩, locale: i18n_locale:⟨en⟩, text: "Read a Drive file's details", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Lire les informations d'un fichier Drive"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.google.drive_file_upload⟩) THEN (
    CREATE i18n_key:⟨connect.google.drive_file_upload⟩ CONTENT { namespace: i18n_namespace:connect, name: "google.drive_file_upload", full_key: "connect.google.drive_file_upload", description: "Opération du connecteur google", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.google.drive_file_upload", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.google.drive_file_upload", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.google.drive_file_upload⟩, locale: i18n_locale:⟨fr⟩, text: "Téléverser un fichier dans Drive", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Téléverser un fichier dans Drive"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.google.drive_file_upload", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.google.drive_file_upload", "en", "installation"] CONTENT { key: i18n_key:⟨connect.google.drive_file_upload⟩, locale: i18n_locale:⟨en⟩, text: "Upload a file to Drive", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Téléverser un fichier dans Drive"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.google.gmail_message_send⟩) THEN (
    CREATE i18n_key:⟨connect.google.gmail_message_send⟩ CONTENT { namespace: i18n_namespace:connect, name: "google.gmail_message_send", full_key: "connect.google.gmail_message_send", description: "Opération du connecteur google", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.google.gmail_message_send", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.google.gmail_message_send", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.google.gmail_message_send⟩, locale: i18n_locale:⟨fr⟩, text: "Envoyer un courriel", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Envoyer un courriel"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.google.gmail_message_send", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.google.gmail_message_send", "en", "installation"] CONTENT { key: i18n_key:⟨connect.google.gmail_message_send⟩, locale: i18n_locale:⟨en⟩, text: "Send an email", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Envoyer un courriel"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.google.gmail_message_list⟩) THEN (
    CREATE i18n_key:⟨connect.google.gmail_message_list⟩ CONTENT { namespace: i18n_namespace:connect, name: "google.gmail_message_list", full_key: "connect.google.gmail_message_list", description: "Opération du connecteur google", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.google.gmail_message_list", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.google.gmail_message_list", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.google.gmail_message_list⟩, locale: i18n_locale:⟨fr⟩, text: "Lister les courriels", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Lister les courriels"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.google.gmail_message_list", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.google.gmail_message_list", "en", "installation"] CONTENT { key: i18n_key:⟨connect.google.gmail_message_list⟩, locale: i18n_locale:⟨en⟩, text: "List emails", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Lister les courriels"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.google.gmail_message_get⟩) THEN (
    CREATE i18n_key:⟨connect.google.gmail_message_get⟩ CONTENT { namespace: i18n_namespace:connect, name: "google.gmail_message_get", full_key: "connect.google.gmail_message_get", description: "Opération du connecteur google", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.google.gmail_message_get", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.google.gmail_message_get", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.google.gmail_message_get⟩, locale: i18n_locale:⟨fr⟩, text: "Lire un courriel", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Lire un courriel"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.google.gmail_message_get", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.google.gmail_message_get", "en", "installation"] CONTENT { key: i18n_key:⟨connect.google.gmail_message_get⟩, locale: i18n_locale:⟨en⟩, text: "Read an email", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Lire un courriel"), created_at: time::now(), updated_at: time::now() }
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
    CREATE i18n_translation:["connect.microsoft.description", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.microsoft.description⟩, locale: i18n_locale:⟨fr⟩, text: "Microsoft 365 : courriels Outlook, agenda et fichiers OneDrive", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Microsoft 365 : courriels Outlook, agenda et fichiers OneDrive"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.microsoft.description", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.microsoft.description", "en", "installation"] CONTENT { key: i18n_key:⟨connect.microsoft.description⟩, locale: i18n_locale:⟨en⟩, text: "Microsoft 365: Outlook email, calendar and OneDrive files", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Microsoft 365 : courriels Outlook, agenda et fichiers OneDrive"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.microsoft.me⟩) THEN (
    CREATE i18n_key:⟨connect.microsoft.me⟩ CONTENT { namespace: i18n_namespace:connect, name: "microsoft.me", full_key: "connect.microsoft.me", description: "Opération du connecteur microsoft graph", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.microsoft.me", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.microsoft.me", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.microsoft.me⟩, locale: i18n_locale:⟨fr⟩, text: "Lire le compte Microsoft", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Lire le compte Microsoft"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.microsoft.me", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.microsoft.me", "en", "installation"] CONTENT { key: i18n_key:⟨connect.microsoft.me⟩, locale: i18n_locale:⟨en⟩, text: "Read the Microsoft account", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Lire le compte Microsoft"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.microsoft.mail_send⟩) THEN (
    CREATE i18n_key:⟨connect.microsoft.mail_send⟩ CONTENT { namespace: i18n_namespace:connect, name: "microsoft.mail_send", full_key: "connect.microsoft.mail_send", description: "Opération du connecteur microsoft graph", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.microsoft.mail_send", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.microsoft.mail_send", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.microsoft.mail_send⟩, locale: i18n_locale:⟨fr⟩, text: "Envoyer un courriel", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Envoyer un courriel"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.microsoft.mail_send", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.microsoft.mail_send", "en", "installation"] CONTENT { key: i18n_key:⟨connect.microsoft.mail_send⟩, locale: i18n_locale:⟨en⟩, text: "Send an email", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Envoyer un courriel"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.microsoft.mail_message_list⟩) THEN (
    CREATE i18n_key:⟨connect.microsoft.mail_message_list⟩ CONTENT { namespace: i18n_namespace:connect, name: "microsoft.mail_message_list", full_key: "connect.microsoft.mail_message_list", description: "Opération du connecteur microsoft graph", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.microsoft.mail_message_list", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.microsoft.mail_message_list", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.microsoft.mail_message_list⟩, locale: i18n_locale:⟨fr⟩, text: "Lister les courriels", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Lister les courriels"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.microsoft.mail_message_list", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.microsoft.mail_message_list", "en", "installation"] CONTENT { key: i18n_key:⟨connect.microsoft.mail_message_list⟩, locale: i18n_locale:⟨en⟩, text: "List emails", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Lister les courriels"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.microsoft.calendar_event_create⟩) THEN (
    CREATE i18n_key:⟨connect.microsoft.calendar_event_create⟩ CONTENT { namespace: i18n_namespace:connect, name: "microsoft.calendar_event_create", full_key: "connect.microsoft.calendar_event_create", description: "Opération du connecteur microsoft graph", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.microsoft.calendar_event_create", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.microsoft.calendar_event_create", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.microsoft.calendar_event_create⟩, locale: i18n_locale:⟨fr⟩, text: "Créer un événement d'agenda", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Créer un événement d'agenda"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.microsoft.calendar_event_create", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.microsoft.calendar_event_create", "en", "installation"] CONTENT { key: i18n_key:⟨connect.microsoft.calendar_event_create⟩, locale: i18n_locale:⟨en⟩, text: "Create a calendar event", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Créer un événement d'agenda"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.microsoft.calendar_event_list⟩) THEN (
    CREATE i18n_key:⟨connect.microsoft.calendar_event_list⟩ CONTENT { namespace: i18n_namespace:connect, name: "microsoft.calendar_event_list", full_key: "connect.microsoft.calendar_event_list", description: "Opération du connecteur microsoft graph", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.microsoft.calendar_event_list", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.microsoft.calendar_event_list", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.microsoft.calendar_event_list⟩, locale: i18n_locale:⟨fr⟩, text: "Lister les événements d'agenda", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Lister les événements d'agenda"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.microsoft.calendar_event_list", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.microsoft.calendar_event_list", "en", "installation"] CONTENT { key: i18n_key:⟨connect.microsoft.calendar_event_list⟩, locale: i18n_locale:⟨en⟩, text: "List calendar events", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Lister les événements d'agenda"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.microsoft.drive_item_list⟩) THEN (
    CREATE i18n_key:⟨connect.microsoft.drive_item_list⟩ CONTENT { namespace: i18n_namespace:connect, name: "microsoft.drive_item_list", full_key: "connect.microsoft.drive_item_list", description: "Opération du connecteur microsoft graph", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.microsoft.drive_item_list", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.microsoft.drive_item_list", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.microsoft.drive_item_list⟩, locale: i18n_locale:⟨fr⟩, text: "Lister un dossier OneDrive", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Lister un dossier OneDrive"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.microsoft.drive_item_list", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.microsoft.drive_item_list", "en", "installation"] CONTENT { key: i18n_key:⟨connect.microsoft.drive_item_list⟩, locale: i18n_locale:⟨en⟩, text: "List a OneDrive folder", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Lister un dossier OneDrive"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.microsoft.drive_file_upload⟩) THEN (
    CREATE i18n_key:⟨connect.microsoft.drive_file_upload⟩ CONTENT { namespace: i18n_namespace:connect, name: "microsoft.drive_file_upload", full_key: "connect.microsoft.drive_file_upload", description: "Opération du connecteur microsoft graph", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.microsoft.drive_file_upload", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.microsoft.drive_file_upload", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.microsoft.drive_file_upload⟩, locale: i18n_locale:⟨fr⟩, text: "Téléverser un fichier dans OneDrive", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Téléverser un fichier dans OneDrive"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.microsoft.drive_file_upload", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.microsoft.drive_file_upload", "en", "installation"] CONTENT { key: i18n_key:⟨connect.microsoft.drive_file_upload⟩, locale: i18n_locale:⟨en⟩, text: "Upload a file to OneDrive", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Téléverser un fichier dans OneDrive"), created_at: time::now(), updated_at: time::now() }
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

IF !record::exists(i18n_key:⟨connect.google.gmail_history_list⟩) THEN (
    CREATE i18n_key:⟨connect.google.gmail_history_list⟩ CONTENT { namespace: i18n_namespace:connect, name: "google.gmail_history_list", full_key: "connect.google.gmail_history_list", description: "Opération du connecteur google", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.google.gmail_history_list", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.google.gmail_history_list", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.google.gmail_history_list⟩, locale: i18n_locale:⟨fr⟩, text: "Lister les nouveaux courriels (historique)", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Lister les nouveaux courriels (historique)"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.google.gmail_history_list", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.google.gmail_history_list", "en", "installation"] CONTENT { key: i18n_key:⟨connect.google.gmail_history_list⟩, locale: i18n_locale:⟨en⟩, text: "List new emails (history)", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Lister les nouveaux courriels (historique)"), created_at: time::now(), updated_at: time::now() }
) END;

IF !record::exists(i18n_key:⟨connect.google.calendar_event_changes⟩) THEN (
    CREATE i18n_key:⟨connect.google.calendar_event_changes⟩ CONTENT { namespace: i18n_namespace:connect, name: "google.calendar_event_changes", full_key: "connect.google.calendar_event_changes", description: "Opération du connecteur google", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.google.calendar_event_changes", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.google.calendar_event_changes", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.google.calendar_event_changes⟩, locale: i18n_locale:⟨fr⟩, text: "Lister les changements d'un agenda", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Lister les changements d'un agenda"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.google.calendar_event_changes", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.google.calendar_event_changes", "en", "installation"] CONTENT { key: i18n_key:⟨connect.google.calendar_event_changes⟩, locale: i18n_locale:⟨en⟩, text: "List calendar changes", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Lister les changements d'un agenda"), created_at: time::now(), updated_at: time::now() }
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

IF !record::exists(i18n_key:⟨connect.test_echo.changes_list⟩) THEN (
    CREATE i18n_key:⟨connect.test_echo.changes_list⟩ CONTENT { namespace: i18n_namespace:connect, name: "test_echo.changes_list", full_key: "connect.test_echo.changes_list", description: "Opération du connecteur d'essai", params: [], created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.test_echo.changes_list", "fr", "installation"]) THEN (
    CREATE i18n_translation:["connect.test_echo.changes_list", "fr", "installation"] CONTENT { key: i18n_key:⟨connect.test_echo.changes_list⟩, locale: i18n_locale:⟨fr⟩, text: "Lister les changements (essai)", syntax: "plain", scope_key: "installation", is_source: true, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Lister les changements (essai)"), created_at: time::now(), updated_at: time::now() }
) END;
IF !record::exists(i18n_translation:["connect.test_echo.changes_list", "en", "installation"]) THEN (
    CREATE i18n_translation:["connect.test_echo.changes_list", "en", "installation"] CONTENT { key: i18n_key:⟨connect.test_echo.changes_list⟩, locale: i18n_locale:⟨en⟩, text: "List changes (test)", syntax: "plain", scope_key: "installation", is_source: false, state: "translated", revision: 1, outdated: false, source_hash: crypto::blake3("Lister les changements (essai)"), created_at: time::now(), updated_at: time::now() }
) END;
