//! Forme canonique des valeurs DNS (plan §3.3) : celle que contrôle la déclaration en SurrealQL
//! (`fn::infra__record_value`) et que comparent le plan et la vérification. Chaque adaptateur
//! traduit son format vers cette forme ; la vérification y ramène aussi les réponses des
//! serveurs faisant autorité.
//!
//! | Type | Forme canonique |
//! | :--- | :--- |
//! | A | IPv4 pointée |
//! | AAAA | IPv6 compressée (RFC 5952), minuscules |
//! | CNAME | nom complet en minuscules, sans point final |
//! | MX | `"<priorité> <cible>"` |
//! | TXT | texte logique non découpé |
//! | SRV | `"<priorité> <poids> <port> <cible>"` |
//! | CAA | `"<drapeaux> <balise> \"<valeur>\""` |

use std::net::{Ipv4Addr, Ipv6Addr};

/// Taille maximale d'une valeur canonique (contrôle de la photo d'une zone).
pub const MAX_VALUE_CHARS: usize = 4096;
/// Taille maximale d'une chaîne d'un TXT (RFC 1035), en octets.
pub const TXT_CHUNK_BYTES: usize = 255;

/// Nom DNS canonique : minuscules, sans point final.
pub fn name(value: &str) -> String {
    value.trim().trim_end_matches('.').to_ascii_lowercase()
}

/// Valeur canonique d'un enregistrement de type `kind` donnée en forme de présentation
/// (`"10 mx.exemple.fr."`, adresse IPv6 non compressée…). Une valeur qui ne se lit pas selon son
/// type est rendue nettoyée (espaces superflus retirés) : elle ne sera égale à aucune valeur
/// voulue, donc jamais prise pour une écriture de Lyxal.
pub fn value(kind: &str, raw: &str) -> String {
    let trimmed = raw.trim();
    let canonical = match kind {
        "A" => trimmed.parse::<Ipv4Addr>().ok().map(|ip| ip.to_string()),
        "AAAA" => trimmed.parse::<Ipv6Addr>().ok().map(|ip| ip.to_string()),
        "CNAME" | "NS" | "PTR" => Some(name(trimmed)),
        "MX" => numbered(trimmed, 1),
        "SRV" => numbered(trimmed, 3),
        "CAA" => caa(trimmed),
        "TXT" => Some(raw.to_string()),
        _ => None,
    };
    bounded(canonical.unwrap_or_else(|| words(trimmed).join(" ")))
}

fn words(value: &str) -> Vec<&str> {
    value.split_whitespace().collect()
}

fn bounded(value: String) -> String {
    if value.chars().count() <= MAX_VALUE_CHARS {
        value
    } else {
        value.chars().take(MAX_VALUE_CHARS).collect()
    }
}

/// `count` nombres puis un nom : `"<n1> … <nom>"`.
fn numbered(value: &str, count: usize) -> Option<String> {
    let parts = words(value);
    if parts.len() != count + 1 {
        return None;
    }
    let mut out = Vec::with_capacity(count + 1);
    for part in &parts[..count] {
        out.push(part.parse::<u16>().ok()?.to_string());
    }
    out.push(name(parts[count]));
    Some(out.join(" "))
}

fn caa(value: &str) -> Option<String> {
    let mut parts = value.splitn(3, char::is_whitespace);
    let flags = parts.next()?.parse::<u8>().ok()?;
    let tag = parts.next()?.to_ascii_lowercase();
    let rest = parts.next()?.trim();
    let inner = rest
        .strip_prefix('"')
        .and_then(|r| r.strip_suffix('"'))
        .unwrap_or(rest);
    Some(format!("{flags} {tag} \"{inner}\""))
}

/// Texte d'un TXT découpé en chaînes de 255 octets au plus (ASCII : jamais au milieu d'un
/// caractère ; un caractère hors ASCII n'est jamais coupé).
pub fn txt_chunks(text: &str) -> Vec<&str> {
    let mut chunks = Vec::new();
    let mut rest = text;
    while rest.len() > TXT_CHUNK_BYTES {
        let mut cut = TXT_CHUNK_BYTES;
        while !rest.is_char_boundary(cut) {
            cut -= 1;
        }
        let (head, tail) = rest.split_at(cut);
        chunks.push(head);
        rest = tail;
    }
    chunks.push(rest);
    chunks
}

/// Forme écrite d'un TXT : chaînes entre guillemets séparées d'une espace, `"` et `\` échappés.
pub fn txt_quote(text: &str) -> String {
    txt_chunks(text)
        .into_iter()
        .map(|chunk| {
            let escaped = chunk.replace('\\', "\\\\").replace('"', "\\\"");
            format!("\"{escaped}\"")
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Texte logique d'un TXT lu : une suite de chaînes entre guillemets (échappements `\"` et
/// `\\`) est recollée ; une valeur sans guillemets est rendue telle quelle.
pub fn txt_unquote(data: &str) -> String {
    let trimmed = data.trim();
    if !trimmed.starts_with('"') {
        return data.to_string();
    }
    let mut out = String::with_capacity(trimmed.len());
    let mut chars = trimmed.chars();
    let mut inside = false;
    while let Some(c) = chars.next() {
        match (inside, c) {
            (false, '"') => inside = true,
            (false, c) if c.is_whitespace() => {}
            (false, _) => return data.to_string(),
            (true, '"') => inside = false,
            (true, '\\') => match chars.next() {
                Some(next) => out.push(next),
                None => return data.to_string(),
            },
            (true, c) => out.push(c),
        }
    }
    if inside {
        return data.to_string();
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn addresses_are_canonical() {
        assert_eq!(value("A", " 192.0.2.10 "), "192.0.2.10");
        assert_eq!(value("AAAA", "2001:DB8:0:0:0:0:0:1"), "2001:db8::1");
        assert_eq!(
            value("AAAA", "2001:0db8:0000:0001:0000:0000:0000:0005"),
            "2001:db8:0:1::5"
        );
        // Illisible : nettoyé, jamais égal à une valeur voulue
        assert_eq!(value("A", "not  an ip"), "not an ip");
    }

    #[test]
    fn names_mx_srv_caa_are_canonical() {
        assert_eq!(value("CNAME", "Pages.Example.NET."), "pages.example.net");
        assert_eq!(value("MX", "10   MX.exemple.fr."), "10 mx.exemple.fr");
        assert_eq!(value("MX", "010 mx.exemple.fr"), "10 mx.exemple.fr");
        assert_eq!(
            value("SRV", "10 5 5060 sip.exemple.fr."),
            "10 5 5060 sip.exemple.fr"
        );
        assert_eq!(
            value("CAA", "0 ISSUE \"letsencrypt.org\""),
            "0 issue \"letsencrypt.org\""
        );
        assert_eq!(
            value("CAA", "128 iodef mailto:a@b.fr"),
            "128 iodef \"mailto:a@b.fr\""
        );
        assert_eq!(value("MX", "mx.exemple.fr"), "mx.exemple.fr");
    }

    #[test]
    fn txt_is_split_at_255_bytes_and_read_back() {
        let key = format!("v=DKIM1; k=rsa; p={}", "A".repeat(400));
        let chunks = txt_chunks(&key);
        assert_eq!(chunks.len(), 2);
        assert!(chunks.iter().all(|c| c.len() <= TXT_CHUNK_BYTES));
        let written = txt_quote(&key);
        assert!(written.starts_with("\"v=DKIM1") && written.contains("\" \""));
        assert_eq!(txt_unquote(&written), key);
        // Guillemets et barres obliques échappés
        let tricky = r#"a "b" \c"#;
        assert_eq!(txt_quote(tricky), r#""a \"b\" \\c""#);
        assert_eq!(txt_unquote(&txt_quote(tricky)), tricky);
        // Forme sans guillemets, et guillemets non fermés : rendue telle quelle
        assert_eq!(txt_unquote("v=spf1 -all"), "v=spf1 -all");
        assert_eq!(txt_unquote("\"ouvert"), "\"ouvert");
        assert_eq!(txt_chunks(""), vec![""]);
    }

    #[test]
    fn long_values_are_bounded() {
        assert_eq!(value("TXT", &"x".repeat(5000)).len(), MAX_VALUE_CHARS);
    }
}
