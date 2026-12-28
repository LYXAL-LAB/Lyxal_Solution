-- lyxal-test: assertions
-- Tests de fn::validation_path_segment (format : crates/lyxal_core/Readme.md, section « Tests »).

-- test: valeur absente
RETURN fn::validation_path_segment(NONE, 255) == { valid: false, value: NONE, code: "CORE_VALIDATION_REQUIRED", details: {} };

-- test: valeur NULL
RETURN fn::validation_path_segment(NULL, 255).code == "CORE_VALIDATION_NULL";

-- test: type int refusé
RETURN fn::validation_path_segment(1, 255) == { valid: false, value: NONE, code: "CORE_VALIDATION_TYPE", details: { expected: "string", actual: "int" } };

-- test: rendu tel quel, espaces, arobase et accents compris
RETURN [" a ", "réunion@exemple.fr.ics", "50%.ics", "...", "a b"].all(|$v| fn::validation_path_segment($v, 255) == { valid: true, value: $v, code: NONE, details: {} });

-- test: chaîne vide
RETURN fn::validation_path_segment("", 255).code == "CORE_VALIDATION_BLANK";

-- test: longueur en octets, et non en caractères
RETURN fn::validation_path_segment("éé", 4).valid AND fn::validation_path_segment("éé", 3) == { valid: false, value: NONE, code: "CORE_VALIDATION_TOO_LONG", details: { max_length: 3, length: 4 } };

-- test: séparateur, points et caractères de contrôle refusés
RETURN [".", "..", "a/b", "/", "a\nb", "a\u{0}", "\u{85}"].all(|$v| fn::validation_path_segment($v, 255).code == "CORE_VALIDATION_FORMAT");

-- test: longueur maximale nulle
-- attendu-erreur: CORE_INVALID_ARGUMENT
RETURN fn::validation_path_segment("a", 0);
