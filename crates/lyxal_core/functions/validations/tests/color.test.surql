-- lyxal-test: assertions
-- Tests de fn::validation_color (format : crates/lyxal_core/Readme.md, section « Tests »).

-- test: valeur absente
RETURN fn::validation_color(NONE) == { valid: false, value: NONE, code: "CORE_VALIDATION_REQUIRED", details: {} };

-- test: valeur NULL
RETURN fn::validation_color(NULL).code == "CORE_VALIDATION_NULL";

-- test: type int refusé
RETURN fn::validation_color(1) == { valid: false, value: NONE, code: "CORE_VALIDATION_TYPE", details: { expected: "string", actual: "int" } };

-- test: six chiffres, nettoyée et mise en majuscules
RETURN fn::validation_color(" #ff2968 ") == { valid: true, value: "#FF2968", code: NONE, details: {} };

-- test: huit chiffres (Apple)
RETURN fn::validation_color("#FF2968FF").value == "#FF2968FF";

-- test: chaîne blanche
RETURN fn::validation_color("  ").code == "CORE_VALIDATION_BLANK";

-- test: autres formes refusées
RETURN ["ff2968", "#fff", "#ff29689", "red", "#ff296g", "#ff2968\n;x"].all(|$v| fn::validation_color($v) == { valid: false, value: NONE, code: "CORE_VALIDATION_FORMAT", details: { expected: "color" } });
