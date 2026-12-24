-- ============================================================================
-- CONNECTEUR : dropbox, fonctions propres (cas particuliers et aides)
-- MODULE     : lyxal_connect
-- ============================================================================
-- Dropbox (API v2) : les routes RPC (POST JSON sur api.dropboxapi.com/2) sont déclarées
-- (services/*.json, générées depuis la spécification Stone de Dropbox, erreurs au pointeur
-- /error/.tag). Ici, les seules opérations dont la requête ou la réponse ne se déclare pas :
--   * account_whoami : essai et « qui suis-je » (compte extérieur = compte Dropbox) ;
--   * files_upload, files_download, files_get_thumbnail : routes de contenu sur
--     content.dropboxapi.com/2, arguments dans l'en-tête Dropbox-API-Arg (json_headers, sérialisé
--     en JSON ASCII par Rust), contenu binaire dans le corps (4 Mio au plus) ;
--   * files_changes : déclencheur par interrogation (curseur de files/list_folder).
--
-- Documentation du fournisseur : https://www.dropbox.com/developers/documentation/http/documentation
-- (users/get_current_account, files/upload, files/download, files/get_thumbnail,
-- files/list_folder/get_latest_cursor, files/list_folder/continue ; erreurs et débit :
-- « Errors », https://www.dropbox.com/developers/reference/data-ingress-guide).
--
-- Fonctions pures seulement : ni écriture, ni lecture de table, ni http::*, ni secret
-- (liste blanche de ConnectorChecker, CONNECTORS.md).

-- ----------------------------------------------------------------------------
-- Aides : objet sans valeurs absentes, erreurs, contenu téléchargé
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_dropbox_v0_compact($value: object) -> object {
    RETURN object::from_entries(array::filter(object::entries($value), |$e| $e[1] IS NOT NONE));
} COMMENT "Dropbox : objet sans ses membres absents (argument de Dropbox-API-Arg)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_dropbox_v0_error($p: object) -> object {
    LET $language = $p.language ?? "fr";
    LET $status = $p.response.status;
    LET $tag = $p.response.body.error[".tag"];
    LET $details = IF fn::validation_required_string($tag, 1, 64).valid { { status: $status, provider_code: $tag } } ELSE { { status: $status } };
    LET $wait = $p.response.headers["retry-after"];
    IF $status = 429 {
        RETURN fn::error_result("CONNECT_REMOTE_RATE_LIMITED", $language, IF fn::validation_required_string($wait, 1, NONE).valid { object::extend($details, { retry_after: $wait }) } ELSE { $details });
    };
    IF $status = 401 AND $tag = "missing_scope" { RETURN fn::error_result("CONNECT_SCOPE_MISSING", $language, $details); };
    IF $status = 401 { RETURN fn::error_result("CONNECT_REMOTE_AUTH_FAILED", $language, $details); };
    IF $status >= 500 { RETURN fn::error_result("CONNECT_REMOTE_UNAVAILABLE", $language, $details); };
    RETURN fn::error_result("CONNECT_REMOTE_REJECTED", $language, $details);
} COMMENT "Dropbox : erreur d'une réponse hors 2xx (débit en 429 avec Retry-After, portée manquante (401 missing_scope), jeton refusé, indisponibilité, autre refus dont 409 avec l'étiquette .tag de l'erreur en provider_code)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_dropbox_v0_content($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_dropbox_v0_error($p); };
    LET $metadata = $p.response.headers["dropbox-api-result"];
    IF !fn::validation_required_string($metadata, 1, NONE).valid { RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 }); };
    RETURN fn::result_ok({ output: { metadata_json: $metadata, content: $p.response.body } });
} COMMENT "Dropbox : réponse d'une route de téléchargement (métadonnées du fichier en texte JSON lu dans l'en-tête Dropbox-API-Result, contenu tel que remis par Rust : texte, ou { size, content_type, content_base64 })" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- account_whoami : essai et « qui suis-je »
-- ----------------------------------------------------------------------------

DEFINE FUNCTION OVERWRITE fn::connect_op_dropbox_v0_account_whoami_request($p: object) -> object {
    RETURN { method: "POST", path: ["users", "get_current_account"], auth: "default" };
} COMMENT "Dropbox POST /2/users/get_current_account : construit la requête (aucune entrée, aucun corps)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_dropbox_v0_account_whoami_response($p: object) -> object {
    IF $p.response.status != 200 { RETURN fn::connect_op_dropbox_v0_error($p); };
    LET $body = $p.response.body;
    IF !fn::validation_required_string($body.account_id, 1, 64).valid {
        RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $p.language ?? "fr", { status: 200 });
    };
    LET $name = fn::validation_required_string($body.name.display_name, 1, NONE);
    RETURN fn::result_ok({ output: {
        account_id: $body.account_id,
        account_label: IF $name.valid { string::slice($name.value, 0, 200) } ELSE { $body.account_id },
        account_type: $body.account_type[".tag"]
    } });
} COMMENT "Dropbox POST /2/users/get_current_account : lit la réponse (identifiant du compte, nom affiché, genre basic, pro ou business)" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- Routes de contenu : files_upload, files_download, files_get_thumbnail
-- ----------------------------------------------------------------------------
-- Adresse complète de l'hôte de contenu (content.dropboxapi.com, déclaré par le suffixe
-- dropboxapi.com) ; arguments dans Dropbox-API-Arg ; corps et réponses de 4 Mio au plus (les
-- sessions de téléversement et les fichiers plus grands en flux vers lyxal_storage sont à venir).

DEFINE FUNCTION OVERWRITE fn::connect_op_dropbox_v0_files_upload_request($p: object) -> object {
    LET $entry = $p.input;
    -- Mode update : révision attendue (sans elle, Dropbox refuse l'argument)
    LET $mode = IF $entry.mode = "update" { fn::connect_op_dropbox_v0_compact({ ".tag": "update", update: $entry.rev }) } ELSE { $entry.mode ?? "add" };
    RETURN {
        method: "POST",
        url: "https://content.dropboxapi.com/2/files/upload",
        json_headers: { "dropbox-api-arg": fn::connect_op_dropbox_v0_compact({
            path: $entry.path,
            mode: $mode,
            autorename: $entry.autorename,
            mute: $entry.mute,
            strict_conflict: $entry.strict_conflict
        }) },
        body: { base64: $entry.content_base64, content_type: "application/octet-stream" },
        auth: "default"
    };
} COMMENT "Dropbox POST content/2/files/upload : construit la requête ({ input : path, mode (add, overwrite, update avec rev), autorename, mute, strict_conflict, content_base64 }) ; réponse déclarée (métadonnées du fichier écrit)" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_dropbox_v0_files_download_request($p: object) -> object {
    RETURN {
        method: "POST",
        url: "https://content.dropboxapi.com/2/files/download",
        json_headers: { "dropbox-api-arg": fn::connect_op_dropbox_v0_compact({ path: $p.input.path, rev: $p.input.rev }) },
        auth: "default"
    };
} COMMENT "Dropbox POST content/2/files/download : construit la requête ({ input : path, rev })" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_dropbox_v0_files_download_response($p: object) -> object {
    RETURN fn::connect_op_dropbox_v0_content($p);
} COMMENT "Dropbox POST content/2/files/download : lit la réponse ({ metadata_json, content })" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_dropbox_v0_files_get_thumbnail_request($p: object) -> object {
    RETURN {
        method: "POST",
        url: "https://content.dropboxapi.com/2/files/get_thumbnail",
        json_headers: { "dropbox-api-arg": {
            path: $p.input.path,
            format: $p.input.format ?? "jpeg",
            size: $p.input.size ?? "w64h64",
            mode: $p.input.mode ?? "strict"
        } },
        auth: "default"
    };
} COMMENT "Dropbox POST content/2/files/get_thumbnail : construit la requête ({ input : path, format, size, mode })" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_dropbox_v0_files_get_thumbnail_response($p: object) -> object {
    RETURN fn::connect_op_dropbox_v0_content($p);
} COMMENT "Dropbox POST content/2/files/get_thumbnail : lit la réponse ({ metadata_json, content : image })" PERMISSIONS FULL;

-- ----------------------------------------------------------------------------
-- files_changes : fichiers et dossiers créés, modifiés ou supprimés (déclencheur files)
-- ----------------------------------------------------------------------------
-- Premier passage : files/list_folder/get_latest_cursor (dossier et récursivité de la
-- configuration, suppressions comprises) rend le curseur seul, rien n'est signalé. Passes
-- suivantes : files/list_folder/continue depuis le curseur, pages suivies tant que has_more ;
-- curseur rendu sur la dernière page. Curseur refusé (409 reset) : CONNECT_POLL_CURSOR_INVALID
-- (premier passage refait). Clés : identifiant et révision d'un fichier, identifiant d'un dossier,
-- chemin d'un élément supprimé (Dropbox ne donne ni identifiant ni date d'une suppression).

DEFINE FUNCTION OVERWRITE fn::connect_op_dropbox_v0_files_changes_request($p: object) -> object {
    LET $cursor = $p.page.cursor ?? $p.input.cursor;
    IF $cursor IS NOT NONE {
        RETURN { method: "POST", path: ["files", "list_folder", "continue"], body: { json: { cursor: $cursor } }, auth: "default" };
    };
    RETURN {
        method: "POST",
        path: ["files", "list_folder", "get_latest_cursor"],
        body: { json: { path: $p.input.path ?? "", recursive: $p.input.recursive ?? true, include_deleted: true, limit: 400 } },
        auth: "default"
    };
} COMMENT "Dropbox POST /2/files/list_folder/get_latest_cursor (premier passage) ou /2/files/list_folder/continue : construit la requête ({ input : path, recursive, cursor ; page : { cursor } })" PERMISSIONS FULL;

DEFINE FUNCTION OVERWRITE fn::connect_op_dropbox_v0_files_changes_response($p: object) -> object {
    LET $language = $p.language ?? "fr";
    IF $p.response.status = 409 AND $p.response.body.error[".tag"] = "reset" {
        RETURN fn::error_result("CONNECT_POLL_CURSOR_INVALID", $language, { status: 409, provider_code: "reset" });
    };
    IF $p.response.status != 200 { RETURN fn::connect_op_dropbox_v0_error($p); };
    LET $body = $p.response.body;
    IF !fn::validation_required_string($body.cursor, 1, 4096).valid {
        RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $language, { status: 200 });
    };
    IF $p.input.cursor IS NONE AND $p.page.cursor IS NONE {
        RETURN fn::result_ok({ output: { items: [], cursor: $body.cursor } });
    };
    LET $entries = $body.entries;
    IF !type::is_array($entries) OR !array::all($entries, |$e| type::is_string($e[".tag"]) AND type::is_string($e.path_lower)) {
        RETURN fn::error_result("CONNECT_RESPONSE_INVALID", $language, { status: 200 });
    };
    -- Suppression : chemin et curseur lu (deux suppressions du même chemin restent distinctes, une
    -- page relue garde ses clés) ; clé de plus de 256 caractères remplacée par son empreinte
    LET $read = $p.page.cursor ?? $p.input.cursor;
    LET $items = array::map($entries, |$e| {
        LET $raw = IF $e[".tag"] = "file" { ($e.id ?? $e.path_lower) + "@" + ($e.rev ?? "") }
            ELSE IF $e[".tag"] = "folder" { ($e.id ?? $e.path_lower) + "@folder" }
            ELSE { "deleted:" + fn::utils_cache_hash({ key: $read + "\n" + $e.path_lower }) };
        RETURN {
            key: IF string::len($raw) <= 256 { $raw } ELSE { "h:" + fn::utils_cache_hash({ key: $raw }) },
        at: $e.server_modified,
        type: $e[".tag"],
        data: {
            tag: $e[".tag"],
            id: $e.id,
            name: $e.name,
            path_display: $e.path_display,
            rev: $e.rev,
            size: $e.size,
            server_modified: $e.server_modified,
            content_hash: $e.content_hash
        }
        };
    });
    IF $body.has_more = true {
        RETURN fn::result_ok({ output: { items: $items }, next: { cursor: $body.cursor } });
    };
    RETURN fn::result_ok({ output: { items: $items, cursor: $body.cursor } });
} COMMENT "Dropbox files/list_folder : lit la réponse (premier passage : curseur seul ; sinon éléments fichier, dossier ou suppression avec résumé sans contenu, page suivante { cursor } tant que has_more, curseur sur la dernière page ; curseur refusé (409 reset) : CONNECT_POLL_CURSOR_INVALID)" PERMISSIONS FULL;
