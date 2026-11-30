//! Découpage lexical d'un fichier SurrealQL pour le contrôle des connecteurs : commentaires et
//! chaînes écartés (un mot-clé écrit dans une chaîne ou un commentaire n'est pas une
//! instruction), identifiants, chemins `a::b::c`, variables `$x`, nombres, ponctuation.

/// Sorte d'un élément lexical.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Kind {
    /// Identifiant (mot-clé compris), ou identifiant entre accents graves.
    Ident(String),
    /// Chemin `a::b(::c)*` (fonction, constante).
    Path(String),
    /// Variable `$nom`.
    Param(String),
    /// Chaîne (guillemets simples ou doubles, préfixes `d`, `u`, `s`, `b` compris).
    Str,
    /// Chaîne d'enregistrement ou de fichier (`r"…"`, `f"…"`).
    RecordString,
    /// Identifiant d'enregistrement entre chevrons `⟨…⟩`.
    RecordBracket,
    /// Nombre, durée (`30s`), décimal.
    Number,
    /// Flèche `->`, `<-` ou `<->`.
    Graph,
    /// Autre caractère de ponctuation.
    Punct(char),
}

impl Kind {
    /// Peut suivre `table:` dans un identifiant d'enregistrement littéral.
    pub(super) fn is_value(&self) -> bool {
        matches!(
            self,
            Kind::Ident(_)
                | Kind::Number
                | Kind::Str
                | Kind::Param(_)
                | Kind::RecordBracket
                | Kind::Punct('[')
                | Kind::Punct('{')
                | Kind::Punct('(')
        )
    }
}

/// Élément lexical : sorte, ligne, positions en octets dans le texte.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Token {
    pub kind: Kind,
    pub line: usize,
    pub start: usize,
    pub end: usize,
}

/// Texte illisible : chaîne, commentaire ou identifiant non terminé.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct LexError {
    pub line: usize,
    pub detail: String,
}

fn is_ident_start(c: char) -> bool {
    c.is_ascii_alphabetic() || c == '_'
}

fn is_ident(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// Découpe `source` ; les commentaires (`--`, `//`, `#`, `/* */`) et les blancs sont écartés.
pub(super) fn lex(source: &str) -> Result<Vec<Token>, LexError> {
    let chars: Vec<(usize, char)> = source.char_indices().collect();
    let end_of = |i: usize| chars.get(i).map_or(source.len(), |(at, _)| *at);
    let mut tokens = Vec::new();
    let mut i = 0;
    let mut line = 1;
    while i < chars.len() {
        let (start, c) = chars[i];
        let next = chars.get(i + 1).map(|(_, c)| *c);
        // Blancs et commentaires
        if c == '\n' {
            line += 1;
            i += 1;
            continue;
        }
        if c.is_whitespace() {
            i += 1;
            continue;
        }
        if (c == '-' && next == Some('-')) || (c == '/' && next == Some('/')) || c == '#' {
            while i < chars.len() && chars[i].1 != '\n' {
                i += 1;
            }
            continue;
        }
        if c == '/' && next == Some('*') {
            let opened = line;
            i += 2;
            loop {
                match chars.get(i) {
                    None => {
                        return Err(LexError {
                            line: opened,
                            detail: "commentaire non fermé".to_string(),
                        })
                    }
                    Some((_, '*')) if chars.get(i + 1).map(|(_, c)| *c) == Some('/') => {
                        i += 2;
                        break;
                    }
                    Some((_, '\n')) => line += 1,
                    _ => {}
                }
                i += 1;
            }
            continue;
        }
        let token_line = line;
        // Chaînes, avec préfixe facultatif
        let prefixed = matches!(c, 'r' | 'f' | 'd' | 'u' | 's' | 'b')
            && matches!(next, Some('"') | Some('\''))
            && tokens_end_before(&chars, i);
        if c == '"' || c == '\'' || prefixed {
            let quote_at = if prefixed { i + 1 } else { i };
            let quote = chars[quote_at].1;
            let mut j = quote_at + 1;
            loop {
                match chars.get(j) {
                    None => {
                        return Err(LexError {
                            line: token_line,
                            detail: "chaîne non fermée".to_string(),
                        })
                    }
                    Some((_, '\\')) => j += 2,
                    Some((_, ch)) if *ch == quote => break,
                    Some((_, '\n')) => {
                        line += 1;
                        j += 1;
                    }
                    _ => j += 1,
                }
            }
            let kind = if prefixed && matches!(c, 'r' | 'f') {
                Kind::RecordString
            } else {
                Kind::Str
            };
            tokens.push(Token {
                kind,
                line: token_line,
                start,
                end: end_of(j + 1),
            });
            i = j + 1;
            continue;
        }
        if c == '`' {
            let mut j = i + 1;
            while chars
                .get(j)
                .is_some_and(|(_, ch)| *ch != '`' && *ch != '\n')
            {
                j += 1;
            }
            if chars.get(j).map(|(_, ch)| *ch) != Some('`') {
                return Err(LexError {
                    line: token_line,
                    detail: "identifiant non fermé".to_string(),
                });
            }
            tokens.push(Token {
                kind: Kind::Ident(source[end_of(i + 1)..chars[j].0].to_string()),
                line: token_line,
                start,
                end: end_of(j + 1),
            });
            i = j + 1;
            continue;
        }
        if c == '⟨' {
            let mut j = i + 1;
            while chars.get(j).is_some_and(|(_, ch)| *ch != '⟩') {
                j += 1;
            }
            tokens.push(Token {
                kind: Kind::RecordBracket,
                line: token_line,
                start,
                end: end_of(j + 1),
            });
            i = j + 1;
            continue;
        }
        if c == '$' && chars.get(i + 1).is_some_and(|(_, ch)| is_ident_start(*ch)) {
            let mut j = i + 1;
            while chars.get(j).is_some_and(|(_, ch)| is_ident(*ch)) {
                j += 1;
            }
            tokens.push(Token {
                kind: Kind::Param(source[end_of(i + 1)..end_of(j)].to_string()),
                line: token_line,
                start,
                end: end_of(j),
            });
            i = j;
            continue;
        }
        if is_ident_start(c) {
            // Identifiant, puis segments `::nom` éventuels (chemin)
            let mut j = i;
            let mut path = false;
            loop {
                while chars.get(j).is_some_and(|(_, ch)| is_ident(*ch)) {
                    j += 1;
                }
                let colons = chars.get(j).map(|(_, ch)| *ch) == Some(':')
                    && chars.get(j + 1).map(|(_, ch)| *ch) == Some(':');
                if colons && chars.get(j + 2).is_some_and(|(_, ch)| is_ident_start(*ch)) {
                    path = true;
                    j += 2;
                } else {
                    break;
                }
            }
            let text = source[start..end_of(j)].to_string();
            tokens.push(Token {
                kind: if path {
                    Kind::Path(text)
                } else {
                    Kind::Ident(text)
                },
                line: token_line,
                start,
                end: end_of(j),
            });
            i = j;
            continue;
        }
        if c.is_ascii_digit() {
            let mut j = i + 1;
            while let Some((_, ch)) = chars.get(j) {
                let decimal = *ch == '.'
                    && chars.get(j + 1).is_some_and(|(_, d)| d.is_ascii_digit())
                    && chars.get(j.wrapping_sub(1)).map(|(_, p)| *p) != Some('.');
                if is_ident(*ch) || decimal {
                    j += 1;
                } else {
                    break;
                }
            }
            tokens.push(Token {
                kind: Kind::Number,
                line: token_line,
                start,
                end: end_of(j),
            });
            i = j;
            continue;
        }
        // Flèches de graphe : ->, <-, <->
        let graph = match (c, next) {
            ('-', Some('>')) => Some(2),
            ('<', Some('-')) if chars.get(i + 2).map(|(_, ch)| *ch) == Some('>') => Some(3),
            ('<', Some('-')) => Some(2),
            _ => None,
        };
        if let Some(width) = graph {
            tokens.push(Token {
                kind: Kind::Graph,
                line: token_line,
                start,
                end: end_of(i + width),
            });
            i += width;
            continue;
        }
        tokens.push(Token {
            kind: Kind::Punct(c),
            line: token_line,
            start,
            end: end_of(i + 1),
        });
        i += 1;
    }
    Ok(tokens)
}

/// Vrai si le caractère `i` commence un mot (le précédent n'appartient pas à un identifiant) :
/// `r"…"` est une chaîne d'enregistrement, `bar"…"` n'en est pas une.
fn tokens_end_before(chars: &[(usize, char)], i: usize) -> bool {
    i == 0 || !is_ident(chars[i - 1].1)
}
