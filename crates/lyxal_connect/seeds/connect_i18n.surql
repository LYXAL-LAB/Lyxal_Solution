-- ============================================================================
-- SEEDS : libellés des connecteurs (clés lyxal_i18n)
-- MODULE : lyxal_connect
-- TABLES : i18n_namespace, i18n_key, i18n_translation
-- ============================================================================
-- Rejouable et non destructif (CREATE protégé par record::exists). Espace de noms connect,
-- langue source fr, traduction anglaise fournie : catégories du catalogue et libellés du
-- connecteur d'essai test_echo. Les libellés d'un connecteur publié à chaud sont des clés de cet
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
