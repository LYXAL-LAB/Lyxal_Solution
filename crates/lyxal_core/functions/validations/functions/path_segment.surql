-- ============================================================================
-- LYXAL OS — CORE VALIDATION
-- ============================================================================
-- Fichier  : crates/lyxal_core/functions/validations/functions/path_segment.surql
-- Fonction : fn::validation_path_segment
--
-- Valide un segment d'adresse déjà décodé (nom d'un membre de collection WebDAV,
-- clé d'une adresse) : ni « / », ni caractère de contrôle, ni « . » ou « .. ».
-- Espaces, « @ », accents et « % » sont permis ; la valeur n'est jamais nettoyée,
-- car deux noms qui diffèrent d'un espace sont deux membres différents.
--
-- Paramètres
--   $value     : any — valeur à contrôler
--   $max_bytes : int — longueur maximale en octets UTF-8 (>= 1)
--
-- Résultat : { valid, value, code, details } (contrat : crates/lyxal_core/Readme.md)
--   valid = true  → value = la chaîne telle quelle, code = NONE
--   valid = false → value = NONE, code parmi :
--     CORE_VALIDATION_REQUIRED
--     CORE_VALIDATION_NULL
--     CORE_VALIDATION_TYPE
--     CORE_VALIDATION_BLANK
--     CORE_VALIDATION_TOO_LONG
--     CORE_VALIDATION_FORMAT
--
-- Erreurs de programmation (THROW)
--   CORE_INVALID_ARGUMENT : $max_bytes < 1
--
-- Exemple (dans une fonction de module)
--   LET $check = fn::validation_path_segment($params.name, 255);
--   IF !$check.valid {
--       RETURN fn::error_result("<MODULE>_<DOMAINE>_INVALID", $params.language, { reason: $check.code });
--   };
-- ============================================================================

DEFINE FUNCTION OVERWRITE fn::validation_path_segment(
    $value: any,
    $max_bytes: int
) -> object {
    IF $max_bytes < 1 { THROW "CORE_INVALID_ARGUMENT"; };
    IF $value IS NONE { RETURN { valid: false, value: NONE, code: "CORE_VALIDATION_REQUIRED", details: {} }; };
    IF type::is_null($value) { RETURN { valid: false, value: NONE, code: "CORE_VALIDATION_NULL", details: {} }; };
    IF !type::is_string($value) {
        RETURN { valid: false, value: NONE, code: "CORE_VALIDATION_TYPE", details: { expected: "string", actual: type::of($value) } };
    };
    IF $value = "" { RETURN { valid: false, value: NONE, code: "CORE_VALIDATION_BLANK", details: {} }; };
    LET $length = bytes::len(<bytes> $value);
    IF $length > $max_bytes {
        RETURN { valid: false, value: NONE, code: "CORE_VALIDATION_TOO_LONG", details: { max_length: $max_bytes, length: $length } };
    };
    IF $value IN [".", ".."] OR !string::matches($value, "^[^/\\p{Cc}]+$") { RETURN { valid: false, value: NONE, code: "CORE_VALIDATION_FORMAT", details: { expected: "path_segment" } }; };
    RETURN { valid: true, value: $value, code: NONE, details: {} };
}
COMMENT "Valide un segment d'adresse décodé, rendu tel quel. Renvoie { valid, value, code, details }."
PERMISSIONS FULL;
