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
//! * dans le corps : expressions, `LET`, `IF`, `FOR`, `RETURN`, `THROW` ; fonctions des familles
//!   pures de SurrealQL (`string`, `array`, `object`, `math`, `time`, `duration`, `type` sauf
//!   celles qui fabriquent un enregistrement, `value`, `encoding::base64`, `parse::url`,
//!   `parse::email`), primitives pures de `lyxal_core` (liste `core_allowlist.txt`, vérifiée par
//!   la CI), `fn::result_ok`, `fn::error_result` et les fonctions du connecteur lui-même.
//!
//! Tout le reste est refusé : instructions d'écriture ou de lecture de table (`CREATE`,
//! `SELECT`…), autres `DEFINE`, `REMOVE`, transactions, `SLEEP`, identifiant d'enregistrement
//! littéral (`table:clé`, `r"…"`, `<record>`, `⟨…⟩`), parcours de graphe, `http::*` et toute autre
//! fonction, variables de session (`$auth`, `$session`, `$token`, `$access`).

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

/// Variables de session refusées (identité de l'appelant).
const FORBIDDEN_PARAMS: &[&str] = &["access", "auth", "session", "token"];

/// Règle enfreinte par un fichier de connecteur, avec sa ligne (1 pour le fichier entier).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Violation {
    /// Règle : `size`, `syntax`, `statement`, `prefix`, `definition`, `comment`, `keyword`,
    /// `function`, `record_literal`, `graph`, `parameter`.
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
                    if FORBIDDEN_KEYWORDS.contains(&upper.as_str()) {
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
                    }
                }
                Kind::Param(name) => {
                    if FORBIDDEN_PARAMS.contains(&name.to_ascii_lowercase().as_str()) {
                        violations.push(violation("parameter", token.line, format!("${name}")));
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
                Kind::Punct('<') => {
                    // Conversion en enregistrement : <record>, <record<table>>
                    if let Some(Token {
                        kind: Kind::Ident(word),
                        ..
                    }) = next
                    {
                        if word.eq_ignore_ascii_case("record") {
                            violations.push(violation(
                                "record_literal",
                                token.line,
                                "conversion <record>".to_string(),
                            ));
                        }
                    }
                }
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
    Ok((Function { name, line, body }, i + 1))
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
