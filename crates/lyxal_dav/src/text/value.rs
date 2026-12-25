// SPDX-License-Identifier: AGPL-3.0-only

//! Valeurs de texte : échappement et découpage (RFC 5545 §3.3.11), écrits pour Lyxal.

/// Retire l'échappement. Une barre oblique inverse devant un caractère qui n'a pas à être échappé
/// est gardée : rien n'est perdu.
pub(crate) fn unescape_text(raw: &str) -> String {
    let mut text = String::with_capacity(raw.len());
    let mut chars = raw.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            text.push(c);
            continue;
        }
        match chars.next() {
            Some('n' | 'N') => text.push('\n'),
            Some(escaped @ ('\\' | ',' | ';')) => text.push(escaped),
            Some(other) => {
                text.push('\\');
                text.push(other);
            }
            None => text.push('\\'),
        }
    }
    text
}

/// Ajoute un texte échappé. `CRLF` et `CR` deviennent des sauts de ligne ordinaires.
pub(crate) fn escape_text(out: &mut String, text: &str) {
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\\' | ',' | ';' => {
                out.push('\\');
                out.push(c);
            }
            '\r' => {
                chars.next_if_eq(&'\n');
                out.push_str("\\n");
            }
            '\n' => out.push_str("\\n"),
            _ => out.push(c),
        }
    }
}

/// Découpe une valeur aux séparateurs qui ne sont pas échappés.
pub(crate) fn split_values(raw: &str, separator: char) -> impl Iterator<Item = &str> {
    let mut escaped = false;
    raw.split(move |c: char| {
        let protected = escaped;
        escaped = c == '\\' && !protected;
        c == separator && !protected
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_is_unescaped_without_loss() {
        assert_eq!(
            unescape_text(r"a\nb\Nc\, d\; e\\n \: f\"),
            "a\nb\nc, d; e\\n \\: f\\"
        );
    }

    #[test]
    fn text_survives_a_round_trip() {
        let text = "ligne 1\nligne 2; a, b \\n \\";
        let mut escaped = String::new();
        escape_text(&mut escaped, text);
        assert_eq!(unescape_text(&escaped), text);
        let mut escaped = String::new();
        escape_text(&mut escaped, "a\r\nb\rc");
        assert_eq!(escaped, "a\\nb\\nc");
    }

    #[test]
    fn escaped_separators_do_not_split() {
        let parts: Vec<_> = split_values(r"a\,b,c\\,,d", ',').collect();
        assert_eq!(parts, [r"a\,b", r"c\\", "", "d"]);
    }
}
