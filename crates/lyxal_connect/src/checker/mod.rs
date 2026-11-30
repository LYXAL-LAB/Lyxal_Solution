//! Contrôle d'un fichier de connecteur sur liste blanche (décision L29, plan §7.5).
//!
//! Seul endroit de ces règles : la CI (`scripts/ci/check_connectors.py`, par le binaire
//! `lyxal-connect-check`), l'installation (hook `install`) et la publication à chaud
//! ([`crate::DefinitionInstaller`]) appellent [`ConnectorChecker::check`].
//!
//! Le SDK `surrealdb` 3.3 n'expose que la lecture d'une valeur (`surrealdb::parse::value`), pas
//! celle d'instructions : l'analyse est un découpage lexical propre (chaînes, commentaires,
//! identifiants, chemins de fonctions, ponctuation), sans arbre de syntaxe. La syntaxe elle-même
//! est contrôlée ensuite par la base, à l'installation. Ce qui est permis :
//!
//! * au niveau du fichier, des commentaires et des instructions
//!   `DEFINE FUNCTION OVERWRITE fn::connect_op_<id>_v<majeure>_<nom>(…) [-> type] { … }
//!   COMMENT "…" [PERMISSIONS FULL];`, avec exactement une fonction de données
//!   `…_definition` dont l'objet porte `id: "<id>"` et `version: "<x.y.z>"` en littéraux ;
//! * dans le corps : expressions, `LET`, `IF`, `RETURN`, `THROW` ; fonctions des familles
//!   pures de SurrealQL (`string`, `array`, `object`, `math`, `time`, `duration`, `type` sauf
//!   celles qui fabriquent un enregistrement, `value`, `encoding::base64`, `parse::url`,
//!   `parse::email`), primitives pures de `lyxal_core` (liste `core_allowlist.txt`, vérifiée par
//!   la CI : aucune ne fabrique d'enregistrement), `fn::result_ok`, `fn::error_result` et les
//!   fonctions du connecteur lui-même ; les variables déclarées par la fonction (paramètres,
//!   `LET`, paramètres d'une fermeture).
//!
//! Tout le reste est refusé : instructions d'écriture ou de lecture de table (`CREATE`,
//! `SELECT`…), autres `DEFINE`, `REMOVE`, transactions, `SLEEP`, identifiant d'enregistrement
//! littéral (`table:clé`, `table:clé.champ`, `r"…"`, `⟨…⟩`), type ou conversion `record` /
//! `thing` (paramètres, type de retour, `<record>`, `<array<record>>`), parcours de graphe
//! (`->`, `<-`), `http::*` et toute autre fonction, variables de session (`$auth`, `$session`,
//! `$token`, `$access`) et toute variable non déclarée par la fonction.
//!
//! Aucune valeur d'enregistrement ne peut donc naître dans un connecteur : l'accès à un champ
//! (`$x.champ`) ne lit jamais une ligne de la base. C'est ce qui permet d'exécuter la fonction de
//! données par la session système, dans la transaction d'installation (elle doit y voir les
//! fonctions qui viennent d'être définies, et une transaction ne change pas d'identité).
//!
//! Aucune boucle (décision L32 ; le `TIMEOUT` n'interrompt pas un calcul pur) : ni `FOR`, ni
//! plage non littérale (`0..$n`, `0..` ; une tranche `$tableau[0..$n]` reste permise), ni
//! générateur aux arguments non littéraux (`array::range`, `array::sequence`, `array::repeat`,
//! `string::repeat`, `type::range`), ni appel récursif entre fonctions du connecteur, ni
//! fermeture rangée dans une variable, un tableau ou un objet, appelée par une variable ou remise
//! ailleurs qu'en dernier argument d'une fonction de SurrealQL ou du Core (une fermeture qui se
//! recevrait elle-même pourrait s'appeler sans fin).

mod lexer;

use std::collections::BTreeSet;

use lexer::{lex, Kind, Token};

/// Taille maximale d'un fichier de connecteur (256 Kio).
pub const MAX_FILE_BYTES: usize = 256 * 1024;
/// Lignes au plus du corps d'une fonction de connecteur (§5.3 des règles).
pub const MAX_FUNCTION_LINES: usize = 300;

/// Primitives pures de `lyxal_core` permises aux connecteurs (une par ligne, sans `fn::`).
const CORE_ALLOWLIST: &str = include_str!("core_allowlist.txt");

/// Instructions refusées dans le corps d'une fonction de connecteur (mots-clés).
const FORBIDDEN_KEYWORDS: &[&str] = &[
    "ACCESS", "ALTER", "BEGIN", "CANCEL", "COMMIT", "CREATE", "DEFINE", "DELETE", "FROM", "INFO",
    "INSERT", "KILL", "LIVE", "OPTION", "REBUILD", "RELATE", "REMOVE", "SELECT", "SHOW", "SLEEP",
    "UPDATE", "UPSERT", "USE",
];

/// Mots-clés qui peuvent précéder une parenthèse sans être un appel de fonction.
const KEYWORDS_BEFORE_PAREN: &[&str] = &[
    "AND",
    "CONTAINS",
    "CONTAINSALL",
    "CONTAINSANY",
    "CONTAINSNONE",
    "CONTAINSNOT",
    "ELSE",
    "FOR",
    "IF",
    "IN",
    "INSIDE",
    "INTERSECTS",
    "IS",
    "LET",
    "NOT",
    "NOTINSIDE",
    "OR",
    "OUTSIDE",
    "RETURN",
    "THEN",
    "THROW",
    "ALLINSIDE",
    "ANYINSIDE",
    "NONEINSIDE",
];

/// Familles de fonctions de SurrealQL permises (premier segment du chemin).
const BUILTIN_FAMILIES: &[&str] = &[
    "array", "duration", "math", "object", "string", "time", "type", "value",
];

/// Fonctions d'une famille permise qui fabriquent un enregistrement ou une table : refusées.
const BUILTIN_DENIED: &[&str] = &[
    "type::field",
    "type::fields",
    "type::file",
    "type::record",
    "type::table",
    "type::thing",
];

/// Générateurs de valeurs (taille donnée par leurs arguments) : arguments littéraux seulement.
const GENERATORS: &[&str] = &[
    "array::range",
    "array::repeat",
    "array::sequence",
    "string::repeat",
    "type::range",
];

/// Types qui désignent un enregistrement (paramètre, type de retour, conversion).
const RECORD_TYPES: &[&str] = &["record", "thing"];

/// Variables de session refusées (identité de l'appelant).
const FORBIDDEN_PARAMS: &[&str] = &["access", "auth", "session", "token"];

/// Règle enfreinte par un fichier de connecteur, avec sa ligne (1 pour le fichier entier).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Violation {
    /// Règle : `size`, `syntax`, `statement`, `prefix`, `definition`, `comment`, `keyword`,
    /// `function`, `record_literal`, `record_type`, `graph`, `parameter`, `loop`.
    pub rule: &'static str,
    /// Ligne (à partir de 1).
    pub line: usize,
    /// Détail court (mot-clé, fonction ou nom en cause ; jamais un extrait de chaîne).
    pub detail: String,
}

/// Fichier de connecteur accepté : identifiant, version et fonctions définies.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckedConnector {
    /// Identifiant du connecteur (`id` des données).
    pub id: String,
    /// Version (`version` des données, MAJEURE.MINEURE.CORRECTIF).
    pub version: String,
    /// Version majeure (préfixe `v<majeure>` des fonctions).
    pub major: u32,
    /// Fonctions définies par le fichier (noms sans `fn::`), triées.
    pub functions: Vec<String>,
}

impl CheckedConnector {
    /// Préfixe des fonctions du connecteur (`connect_op_<id>_v<majeure>_`).
    pub fn prefix(&self) -> String {
        prefix(&self.id, self.major)
    }

    /// Nom de la fonction de données (`connect_op_<id>_v<majeure>_definition`).
    pub fn definition_function(&self) -> String {
        format!("{}definition", self.prefix())
    }
}

fn prefix(id: &str, major: u32) -> String {
    format!("connect_op_{id}_v{major}_")
}

/// Contrôle des fichiers de connecteurs.
#[derive(Debug, Clone)]
pub struct ConnectorChecker {
    core: BTreeSet<&'static str>,
}

impl Default for ConnectorChecker {
    fn default() -> Self {
        Self::new()
    }
}

/// Fonction lue dans le fichier.
struct Function {
    name: String,
    line: usize,
    /// Paramètres et type de retour (de la parenthèse ouvrante à l'accolade du corps).
    signature: std::ops::Range<usize>,
    body: std::ops::Range<usize>,
}

impl ConnectorChecker {
    /// Contrôle avec la liste des primitives pures de `lyxal_core` embarquée.
    pub fn new() -> Self {
        Self {
            core: CORE_ALLOWLIST
                .lines()
                .map(str::trim)
                .filter(|name| !name.is_empty())
                .collect(),
        }
    }

    /// Primitives de `lyxal_core` permises (pour la CI, qui la compare au Core).
    pub fn core_allowlist(&self) -> impl Iterator<Item = &&'static str> {
        self.core.iter()
    }

    /// Contrôle le texte d'un fichier de connecteur. `expected_id` : identifiant attendu (nom du
    /// fichier `connectors/<id>.surql`), ou `None` pour une publication à chaud. Rend le
    /// connecteur accepté, ou toutes les règles enfreintes (la première ligne d'abord).
    pub fn check(
        &self,
        source: &str,
        expected_id: Option<&str>,
    ) -> Result<CheckedConnector, Vec<Violation>> {
        if source.len() > MAX_FILE_BYTES {
            return Err(vec![violation(
                "size",
                1,
                format!("fichier de plus de {MAX_FILE_BYTES} octets"),
            )]);
        }
        let tokens = match lex(source) {
            Ok(tokens) => tokens,
            Err(error) => return Err(vec![violation("syntax", error.line, error.detail)]),
        };
        let mut violations = Vec::new();
        let functions = self.statements(&tokens, &mut violations);
        let checked = self.identity(source, &tokens, &functions, expected_id, &mut violations);
        if let Some(checked) = &checked {
            for function in &functions {
                self.body(&tokens, function, checked, &mut violations);
            }
            recursion(&tokens, &functions, &mut violations);
        }
        violations.sort_by(|a, b| a.line.cmp(&b.line).then(a.rule.cmp(b.rule)));
        match checked {
            Some(checked) if violations.is_empty() => Ok(checked),
            _ => Err(violations),
        }
    }

    /// Instructions du fichier : uniquement des `DEFINE FUNCTION OVERWRITE fn::… { … }
    /// COMMENT "…" [PERMISSIONS FULL];`.
    fn statements(&self, tokens: &[Token], violations: &mut Vec<Violation>) -> Vec<Function> {
        let mut functions = Vec::new();
        let mut at = 0;
        while at < tokens.len() {
            let start = &tokens[at];
            match parse_function(tokens, at) {
                Ok((function, next)) => {
                    functions.push(function);
                    at = next;
                }
                Err(detail) => {
                    violations.push(violation("statement", start.line, detail));
                    // Instruction suivante : après le prochain `;` de premier niveau
                    at = skip_statement(tokens, at);
                }
            }
        }
        let mut seen = BTreeSet::new();
        for function in &functions {
            if !seen.insert(function.name.as_str()) {
                violations.push(violation(
                    "statement",
                    function.line,
                    format!("fonction définie deux fois : {}", function.name),
                ));
            }
        }
        functions
    }

    /// Identifiant, version et préfixe : fonction de données unique, littéraux `id` et
    /// `version`, toutes les fonctions sous le même préfixe.
    fn identity(
        &self,
        source: &str,
        tokens: &[Token],
        functions: &[Function],
        expected_id: Option<&str>,
        violations: &mut Vec<Violation>,
    ) -> Option<CheckedConnector> {
        let definitions: Vec<&Function> = functions
            .iter()
            .filter(|f| f.name.starts_with("connect_op_") && f.name.ends_with("_definition"))
            .collect();
        let [definition] = definitions.as_slice() else {
            violations.push(violation(
                "definition",
                definitions.get(1).map_or(1, |f| f.line),
                "une et une seule fonction de données fn::connect_op_<id>_v<majeure>_definition"
                    .to_string(),
            ));
            return None;
        };
        let literal = |key: &str| literal_after(source, &tokens[definition.body.clone()], key);
        let (Some(id), Some(version)) = (literal("id"), literal("version")) else {
            violations.push(violation(
                "definition",
                definition.line,
                "littéraux id et version absents des données".to_string(),
            ));
            return None;
        };
        let parts: Vec<&str> = version.split('.').collect();
        let numeric = |part: &&str| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit());
        let major = match parts.as_slice() {
            [major, _, _] if parts.iter().all(numeric) => major.parse::<u32>().ok(),
            _ => None,
        };
        let valid_id = id.len() <= 64
            && id.starts_with(|c: char| c.is_ascii_lowercase())
            && id
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_');
        let Some(major) = major.filter(|_| valid_id) else {
            violations.push(violation(
                "definition",
                definition.line,
                "id (snake_case) ou version (MAJEURE.MINEURE.CORRECTIF) invalide".to_string(),
            ));
            return None;
        };
        if expected_id.is_some_and(|expected| expected != id) {
            violations.push(violation(
                "prefix",
                definition.line,
                format!("identifiant {id} différent du nom du fichier"),
            ));
        }
        let own = prefix(&id, major);
        if definition.name != format!("{own}definition") {
            violations.push(violation(
                "prefix",
                definition.line,
                format!("fonction de données hors du préfixe {own}"),
            ));
        }
        for function in functions {
            if !function.name.starts_with(&own) {
                violations.push(violation(
                    "prefix",
                    function.line,
                    format!("fonction hors du préfixe {own} : {}", function.name),
                ));
            }
        }
        let mut names: Vec<String> = functions.iter().map(|f| f.name.clone()).collect();
        names.sort();
        names.dedup();
        Some(CheckedConnector {
            id,
            version,
            major,
            functions: names,
        })
    }

    /// Règles du corps d'une fonction.
    fn body(
        &self,
        tokens: &[Token],
        function: &Function,
        checked: &CheckedConnector,
        violations: &mut Vec<Violation>,
    ) {
        let body = &tokens[function.body.clone()];
        if let (Some(first), Some(last)) = (body.first(), body.last()) {
            if last.line - first.line + 1 > MAX_FUNCTION_LINES {
                violations.push(violation(
                    "size",
                    function.line,
                    format!("fonction de plus de {MAX_FUNCTION_LINES} lignes"),
                ));
            }
        }
        let own = checked.prefix();
        let signature = &tokens[function.signature.clone()];
        // Type `record` d'un paramètre ou du retour : conversion d'une chaîne en enregistrement
        for token in signature {
            if let Kind::Ident(word) = &token.kind {
                if RECORD_TYPES.contains(&word.to_ascii_lowercase().as_str()) {
                    violations.push(violation("record_type", token.line, format!("type {word}")));
                }
            }
        }
        let closure_params = closures(body, &own, violations);
        // Variables déclarées : paramètres, `LET`, paramètres des fermetures
        let mut declared: BTreeSet<&str> = BTreeSet::new();
        for (i, token) in signature.iter().chain(body.iter()).enumerate() {
            if let Kind::Param(name) = &token.kind {
                let in_body = i.checked_sub(signature.len());
                let let_bound = in_body
                    .and_then(|b| b.checked_sub(1))
                    .is_some_and(|p| is_word(&body[p], "LET"));
                if in_body.is_none()
                    || let_bound
                    || in_body.is_some_and(|b| closure_params.contains(&b))
                {
                    declared.insert(name.as_str());
                }
            }
        }
        for (i, token) in body.iter().enumerate() {
            let next = body.get(i + 1);
            let previous = i.checked_sub(1).map(|p| &body[p]);
            match &token.kind {
                Kind::Ident(word) => {
                    let after_dot = previous.is_some_and(|p| p.kind == Kind::Punct('.'));
                    let key = next.is_some_and(|n| n.kind == Kind::Punct(':'));
                    // `table:clé` : identifiant, deux-points et valeur collés
                    if key && !after_dot {
                        let colon = &body[i + 1];
                        let value = body.get(i + 2);
                        if colon.start == token.end
                            && value.is_some_and(|v| v.start == colon.end && v.kind.is_value())
                        {
                            violations.push(violation(
                                "record_literal",
                                token.line,
                                format!("identifiant d'enregistrement littéral {word}:…"),
                            ));
                            continue;
                        }
                    }
                    if after_dot || key {
                        continue;
                    }
                    let upper = word.to_ascii_uppercase();
                    if upper == "FOR" {
                        violations.push(violation("loop", token.line, upper));
                    } else if RECORD_TYPES.contains(&word.to_ascii_lowercase().as_str()) {
                        // `<record>`, `<array<record<t>>>`, `|$x: record|`
                        violations.push(violation(
                            "record_type",
                            token.line,
                            format!("type {word}"),
                        ));
                    } else if FORBIDDEN_KEYWORDS.contains(&upper.as_str()) {
                        violations.push(violation("keyword", token.line, upper));
                    } else if next.is_some_and(|n| n.kind == Kind::Punct('('))
                        && !KEYWORDS_BEFORE_PAREN.contains(&upper.as_str())
                        && previous.is_none_or(|p| p.kind != Kind::Punct('<'))
                    {
                        violations.push(violation("function", token.line, word.clone()));
                    }
                }
                Kind::Path(path) => {
                    if !self.path_allowed(path, &own) {
                        violations.push(violation("function", token.line, path.clone()));
                    } else if GENERATORS.contains(&path.to_ascii_lowercase().as_str())
                        && !literal_arguments(body, i + 1)
                    {
                        violations.push(violation(
                            "loop",
                            token.line,
                            format!("{path} : arguments littéraux seulement"),
                        ));
                    }
                }
                Kind::Param(name) => {
                    if FORBIDDEN_PARAMS.contains(&name.to_ascii_lowercase().as_str()) {
                        violations.push(violation("parameter", token.line, format!("${name}")));
                    } else if !declared.contains(name.as_str()) {
                        violations.push(violation(
                            "parameter",
                            token.line,
                            format!("variable non déclarée ${name}"),
                        ));
                    } else if next.is_some_and(|n| n.kind == Kind::Punct('(')) {
                        violations.push(violation(
                            "loop",
                            token.line,
                            format!("appel de la variable ${name}"),
                        ));
                    }
                }
                Kind::Graph => violations.push(violation(
                    "graph",
                    token.line,
                    "parcours de graphe".to_string(),
                )),
                Kind::RecordString | Kind::RecordBracket => violations.push(violation(
                    "record_literal",
                    token.line,
                    "identifiant d'enregistrement littéral".to_string(),
                )),
                Kind::Punct('.') if is_range(body, i) && !bounded_range(body, i) => violations
                    .push(violation(
                        "loop",
                        token.line,
                        "plage non littérale".to_string(),
                    )),
                _ => {}
            }
        }
    }

    /// Chemin de fonction permis : famille pure de SurrealQL, primitive pure du Core, contrat de
    /// retour universel, fonction du connecteur lui-même.
    fn path_allowed(&self, path: &str, own: &str) -> bool {
        if let Some(name) = path.strip_prefix("fn::") {
            return name == "result_ok"
                || name == "error_result"
                || name.starts_with(own)
                || self.core.contains(name);
        }
        let lower = path.to_ascii_lowercase();
        if BUILTIN_DENIED.contains(&lower.as_str()) {
            return false;
        }
        let family = lower.split("::").next().unwrap_or_default();
        BUILTIN_FAMILIES.contains(&family)
            || lower.starts_with("encoding::base64::")
            || lower.starts_with("parse::url::")
            || lower.starts_with("parse::email::")
    }
}

fn violation(rule: &'static str, line: usize, detail: String) -> Violation {
    Violation { rule, line, detail }
}

/// Lit `DEFINE FUNCTION OVERWRITE fn::nom(…) [-> type] { corps } COMMENT "…" [PERMISSIONS FULL];`
/// à partir de `at` ; rend la fonction et l'indice qui suit le `;`.
fn parse_function(tokens: &[Token], at: usize) -> Result<(Function, usize), String> {
    let word = |i: usize, expected: &str| matches!(tokens.get(i), Some(Token { kind: Kind::Ident(w), .. }) if w.eq_ignore_ascii_case(expected));
    if !word(at, "DEFINE") {
        return Err(describe(tokens.get(at)));
    }
    if !word(at + 1, "FUNCTION") {
        return Err("seul DEFINE FUNCTION est permis".to_string());
    }
    if !word(at + 2, "OVERWRITE") {
        return Err("DEFINE FUNCTION OVERWRITE attendu".to_string());
    }
    let (name, line) = match tokens.get(at + 3) {
        Some(Token {
            kind: Kind::Path(path),
            line,
            ..
        }) if path.starts_with("fn::") => (path["fn::".len()..].to_string(), *line),
        _ => return Err("nom de fonction fn::… attendu".to_string()),
    };
    if !name.starts_with("connect_op_") {
        return Err(format!("fonction hors du préfixe fn::connect_op_ : {name}"));
    }
    if tokens.get(at + 4).map(|t| &t.kind) != Some(&Kind::Punct('(')) {
        return Err("liste de paramètres attendue".to_string());
    }
    let signature_start = at + 4;
    let mut i = matching(tokens, at + 4, '(', ')').ok_or("parenthèse non fermée")? + 1;
    // Type de retour : jusqu'à l'accolade du corps
    if tokens.get(i).map(|t| &t.kind) == Some(&Kind::Graph) {
        while tokens
            .get(i)
            .is_some_and(|t| t.kind != Kind::Punct('{') && t.kind != Kind::Punct(';'))
        {
            i += 1;
        }
    }
    if tokens.get(i).map(|t| &t.kind) != Some(&Kind::Punct('{')) {
        return Err("corps de fonction attendu".to_string());
    }
    let close = matching(tokens, i, '{', '}').ok_or("accolade non fermée")?;
    let signature = signature_start..i;
    let body = i + 1..close;
    i = close + 1;
    let mut comment = false;
    loop {
        match tokens.get(i).map(|t| &t.kind) {
            Some(Kind::Ident(w)) if w.eq_ignore_ascii_case("COMMENT") => {
                if !matches!(tokens.get(i + 1).map(|t| &t.kind), Some(Kind::Str)) {
                    return Err("COMMENT \"…\" attendu".to_string());
                }
                comment = true;
                i += 2;
            }
            Some(Kind::Ident(w)) if w.eq_ignore_ascii_case("PERMISSIONS") => {
                if !word(i + 1, "FULL") {
                    return Err("seul PERMISSIONS FULL est permis".to_string());
                }
                i += 2;
            }
            Some(Kind::Punct(';')) => break,
            _ => return Err("COMMENT, PERMISSIONS FULL ou ; attendu".to_string()),
        }
    }
    if !comment {
        return Err(format!("COMMENT obligatoire : {name}"));
    }
    Ok((
        Function {
            name,
            line,
            signature,
            body,
        },
        i + 1,
    ))
}

fn is_word(token: &Token, expected: &str) -> bool {
    matches!(&token.kind, Kind::Ident(w) if w.eq_ignore_ascii_case(expected))
}

/// Fin d'une valeur : ce qui précède `[` dans une tranche, ou `|` dans un « ou » (`||`).
fn ends_value(token: &Token) -> bool {
    match &token.kind {
        Kind::Ident(word) => !KEYWORDS_BEFORE_PAREN.contains(&word.to_ascii_uppercase().as_str()),
        Kind::Param(_) | Kind::Str | Kind::Number | Kind::Path(_) => true,
        Kind::Punct(c) => matches!(c, ')' | ']' | '}'),
        _ => false,
    }
}

/// Premier point d'une plage `a..b` (deux points collés, pas trois).
fn is_range(body: &[Token], i: usize) -> bool {
    let glued = |a: usize, b: usize| match (body.get(a), body.get(b)) {
        (Some(x), Some(y)) => {
            x.kind == Kind::Punct('.') && y.kind == Kind::Punct('.') && x.end == y.start
        }
        _ => false,
    };
    glued(i, i + 1) && !(i > 0 && glued(i - 1, i)) && !glued(i + 1, i + 2)
}

/// Plage permise : bornes toutes deux littérales (`0..10`, `0>..=10`), ou tranche d'une valeur
/// (`$tableau[0..$n]`), qui ne parcourt rien.
fn bounded_range(body: &[Token], i: usize) -> bool {
    let mut low = i.checked_sub(1);
    if low.is_some_and(|l| body[l].kind == Kind::Punct('>')) {
        low = low.and_then(|l| l.checked_sub(1));
    }
    let mut high = i + 2;
    if body.get(high).is_some_and(|t| t.kind == Kind::Punct('=')) {
        high += 1;
    }
    let operator = |t: &Token| matches!(t.kind, Kind::Punct(c) if "+-*/%^.".contains(c));
    let low_literal = low.is_some_and(|l| {
        body[l].kind == Kind::Number && l.checked_sub(1).is_none_or(|p| !operator(&body[p]))
    });
    let high_literal = body.get(high).is_some_and(|t| t.kind == Kind::Number)
        && body
            .get(high + 1)
            .is_none_or(|t| matches!(t.kind, Kind::Punct(c) if ")],;}".contains(c)));
    if low_literal && high_literal {
        return true;
    }
    // Tranche : seule chose entre `[` et `]`, `[` collé à une valeur
    let mut depth = 0i64;
    let mut open = None;
    for at in (0..i).rev() {
        match body[at].kind {
            Kind::Punct(')') | Kind::Punct(']') | Kind::Punct('}') => depth += 1,
            Kind::Punct('(') | Kind::Punct('{') if depth == 0 => return false,
            Kind::Punct('(') | Kind::Punct('{') | Kind::Punct('[') if depth > 0 => depth -= 1,
            Kind::Punct('[') => {
                open = Some(at);
                break;
            }
            Kind::Punct(',') | Kind::Punct(';') | Kind::Punct('|') if depth == 0 => return false,
            _ => {}
        }
    }
    let Some(open) = open else { return false };
    let glued_to_value = open
        .checked_sub(1)
        .is_some_and(|p| ends_value(&body[p]) && body[p].end == body[open].start);
    if !glued_to_value {
        return false;
    }
    let Some(close) = matching(body, open, '[', ']') else {
        return false;
    };
    !(open + 1..close).any(|k| {
        matches!(
            body[k].kind,
            Kind::Punct(',') | Kind::Punct(';') | Kind::Punct('|')
        ) || (k != i && is_range(body, k))
    })
}

/// Arguments littéraux de l'appel dont la parenthèse ouvrante est en `open` (nombres, chaînes,
/// tableaux de littéraux).
fn literal_arguments(body: &[Token], open: usize) -> bool {
    if body.get(open).map(|t| &t.kind) != Some(&Kind::Punct('(')) {
        return false;
    }
    let Some(close) = matching(body, open, '(', ')') else {
        return false;
    };
    body[open + 1..close].iter().all(|t| match t.kind {
        Kind::Number | Kind::Str => true,
        Kind::Punct(c) => ",-[]".contains(c),
        _ => false,
    })
}

/// Repère les fermetures (`|$a, $b: type| …`) et rend les indices des paramètres qu'elles
/// déclarent. Refuse (décision L32) celles qui ne sont pas le dernier argument d'une fonction de
/// SurrealQL ou du Core : rangée dans une variable, un tableau ou un objet, rendue, ou remise à
/// une fonction du connecteur, une fermeture pourrait se recevoir elle-même et s'appeler sans fin.
fn closures(body: &[Token], own: &str, violations: &mut Vec<Violation>) -> BTreeSet<usize> {
    let mut params = BTreeSet::new();
    let mut i = 0;
    while i < body.len() {
        if body[i].kind != Kind::Punct('|') {
            i += 1;
            continue;
        }
        let previous = i.checked_sub(1).map(|p| &body[p]);
        // `||` (ou logique) : premier `|` après une valeur, second collé au premier
        if previous.is_some_and(|p| ends_value(p) || p.kind == Kind::Punct('|')) {
            i += 1;
            continue;
        }
        // En-tête : jusqu'au `|` fermant
        let mut close = i + 1;
        while close < body.len() && body[close].kind != Kind::Punct('|') {
            if matches!(body[close].kind, Kind::Param(_))
                && matches!(body[close - 1].kind, Kind::Punct('|') | Kind::Punct(','))
            {
                params.insert(close);
            }
            close += 1;
        }
        let argument =
            previous.is_some_and(|p| matches!(p.kind, Kind::Punct('(') | Kind::Punct(',')));
        if !argument || !last_argument_of_builtin(body, close + 1, own) {
            violations.push(violation(
                "loop",
                body[i].line,
                "fermeture hors du dernier argument d'une fonction de SurrealQL ou du Core"
                    .to_string(),
            ));
        }
        i = close + 1;
    }
    params
}

/// Vrai si l'expression qui commence en `from` se termine par la parenthèse fermante d'un appel
/// de fonction de SurrealQL ou du Core (ou d'une méthode `.map(…)`), sans autre argument après.
fn last_argument_of_builtin(body: &[Token], from: usize, own: &str) -> bool {
    let mut depth = 0i64;
    for at in from..body.len() {
        match body[at].kind {
            Kind::Punct('(') | Kind::Punct('[') | Kind::Punct('{') => depth += 1,
            Kind::Punct(')') | Kind::Punct(']') | Kind::Punct('}') if depth > 0 => depth -= 1,
            Kind::Punct(')') => return caller_is_builtin(body, at, own),
            Kind::Punct(']') | Kind::Punct('}') => return false,
            Kind::Punct(',') | Kind::Punct(';') if depth == 0 => return false,
            _ => {}
        }
    }
    false
}

/// La parenthèse fermante `close` termine l'appel d'une fonction de SurrealQL, du Core ou d'une
/// méthode (jamais d'une fonction du connecteur).
fn caller_is_builtin(body: &[Token], close: usize, own: &str) -> bool {
    let mut level = 0i64;
    for back in (0..close).rev() {
        match body[back].kind {
            Kind::Punct(')') => level += 1,
            Kind::Punct('(') if level > 0 => level -= 1,
            Kind::Punct('(') => {
                return back.checked_sub(1).is_some_and(|c| match &body[c].kind {
                    Kind::Path(path) => !path
                        .strip_prefix("fn::")
                        .is_some_and(|name| name.starts_with(own)),
                    Kind::Ident(_) => c > 0 && body[c - 1].kind == Kind::Punct('.'),
                    _ => false,
                });
            }
            _ => {}
        }
    }
    false
}

/// Appels entre fonctions du connecteur : tout cycle (une fonction qui s'appelle elle-même, ou
/// plusieurs qui s'appellent l'une l'autre) est une boucle (décision L32).
fn recursion(tokens: &[Token], functions: &[Function], violations: &mut Vec<Violation>) {
    let calls: Vec<BTreeSet<usize>> = functions
        .iter()
        .map(|function| {
            tokens[function.body.clone()]
                .iter()
                .filter_map(|t| match &t.kind {
                    Kind::Path(path) => path.strip_prefix("fn::"),
                    _ => None,
                })
                .filter_map(|name| functions.iter().position(|f| f.name == name))
                .collect()
        })
        .collect();
    for (start, function) in functions.iter().enumerate() {
        // Parcours depuis les fonctions appelées par `start` : revient-on à `start` ?
        let mut seen = BTreeSet::new();
        let mut stack: Vec<usize> = calls[start].iter().copied().collect();
        while let Some(at) = stack.pop() {
            if at == start {
                violations.push(violation(
                    "loop",
                    function.line,
                    format!("appel récursif : {}", function.name),
                ));
                break;
            }
            if seen.insert(at) {
                stack.extend(calls[at].iter().copied());
            }
        }
    }
}

fn describe(token: Option<&Token>) -> String {
    match token.map(|t| &t.kind) {
        Some(Kind::Ident(word)) => format!("instruction refusée : {}", word.to_ascii_uppercase()),
        _ => "instruction refusée".to_string(),
    }
}

/// Indice de la parenthèse ou de l'accolade fermante qui correspond à celle de `open_at`.
fn matching(tokens: &[Token], open_at: usize, open: char, close: char) -> Option<usize> {
    let mut depth = 0usize;
    for (offset, token) in tokens[open_at..].iter().enumerate() {
        if token.kind == Kind::Punct(open) {
            depth += 1;
        } else if token.kind == Kind::Punct(close) {
            depth = depth.checked_sub(1)?;
            if depth == 0 {
                return Some(open_at + offset);
            }
        }
    }
    None
}

/// Indice qui suit le prochain `;` hors accolades, ou la fin.
fn skip_statement(tokens: &[Token], at: usize) -> usize {
    let mut depth = 0i64;
    for (offset, token) in tokens[at..].iter().enumerate() {
        match token.kind {
            Kind::Punct('{') | Kind::Punct('(') | Kind::Punct('[') => depth += 1,
            Kind::Punct('}') | Kind::Punct(')') | Kind::Punct(']') => depth -= 1,
            Kind::Punct(';') if depth <= 0 => return at + offset + 1,
            _ => {}
        }
    }
    tokens.len()
}

/// Premier littéral de chaîne qui suit `<clé> :` dans un corps (valeur non échappée).
fn literal_after(source: &str, body: &[Token], key: &str) -> Option<String> {
    body.windows(3)
        .find_map(|w| match (&w[0].kind, &w[1].kind, &w[2].kind) {
            (Kind::Ident(k), Kind::Punct(':'), Kind::Str) if k == key => {
                let text = &source[w[2].start..w[2].end];
                let inner = text.get(1..text.len().checked_sub(1)?)?;
                (!inner.contains('\\')).then(|| inner.to_string())
            }
            _ => None,
        })
}

#[cfg(test)]
mod tests;
