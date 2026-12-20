// SPDX-License-Identifier: AGPL-3.0-only

//! Syntaxe de MTA-STS (RFC 8461, sous-lot 7b du programme courrier) : enregistrement TXT
//! `_mta-sts.<domaine>` ([`discover`]), fichier de politique servi en HTTPS
//! ([`parse_policy`], [`StsPolicy::to_text`]), motifs `mx` ([`MxPattern`]) et type de contenu
//! de la réponse ([`is_policy_content_type`]) ; enregistrement TXT `_smtp._tls.<domaine>` des
//! rapports TLS (RFC 8460 §3, [`discover_tlsrpt`], sous-lot 7c).
//!
//! Écrit pour Lyxal OS depuis la RFC 8461 (§3.1, §3.2, §4.1), sur le modèle de Mox
//! (`mtasts/mtasts.go`, MIT) : voir `SOURCES.md`. Aucune requête n'est faite ici : le DNS et
//! le HTTPS appartiennent à `lyxal_mail`.

use std::fmt;

/// Taille maximale d'un fichier de politique lu (64 Kio, borne de Lyxal ; la RFC laisse la
/// borne à l'expéditeur).
pub const MAX_POLICY_BYTES: usize = 64 * 1024;
/// Durée de vie maximale d'une politique, en secondes (RFC 8461 §3.2 : 31 557 600).
pub const MAX_AGE_LIMIT: u64 = 31_557_600;
/// Motifs `mx` au plus dans une politique (borne de Lyxal).
pub const MAX_MX_PATTERNS: usize = 32;
/// Longueur maximale de l'identifiant `id` de l'enregistrement TXT (RFC 8461 §3.1).
pub const MAX_ID_LEN: usize = 32;
/// Longueur maximale d'un nom de domaine, en octets.
const MAX_NAME_BYTES: usize = 253;

/// Enregistrement TXT `_mta-sts` valide.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StsRecord {
    /// Identifiant de la politique en cours (1 à 32 lettres ou chiffres ASCII).
    pub id: String,
}

/// Résultat de la découverte d'une politique dans les enregistrements TXT d'un domaine.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StsDiscovery {
    /// Aucun enregistrement ne commence par `v=STSv1` : pas de politique.
    None,
    /// Un seul enregistrement `v=STSv1`, valide.
    Found(StsRecord),
    /// Plusieurs enregistrements `v=STSv1`, ou un seul illisible : pas de politique
    /// (RFC 8461 §3.1).
    Invalid,
}

/// Lit les enregistrements TXT de `_mta-sts.<domaine>` (chacun en une chaîne, morceaux
/// concaténés). Seuls ceux qui commencent par `v=STSv1` comptent (RFC 8461 §3.1) ; les champs
/// inconnus sont ignorés.
pub fn discover<'a>(records: impl IntoIterator<Item = &'a str>) -> StsDiscovery {
    let mut found: Option<Option<StsRecord>> = None;
    for record in records {
        if !starts_with_version(record) {
            continue;
        }
        if found.is_some() {
            return StsDiscovery::Invalid;
        }
        found = Some(parse_record(record));
    }
    match found {
        None => StsDiscovery::None,
        Some(Some(record)) => StsDiscovery::Found(record),
        Some(None) => StsDiscovery::Invalid,
    }
}

fn starts_with_version(record: &str) -> bool {
    let Some(first) = record.split(';').next() else {
        return false;
    };
    // `v=STSv1` tel quel : la RFC n'admet aucun blanc avant le premier champ
    first.trim_end_matches([' ', '\t']) == "v=STSv1"
}

fn parse_record(record: &str) -> Option<StsRecord> {
    let mut id = None;
    for (name, value) in record_fields(record)? {
        if name == "id" && id.is_none() {
            if value.len() > MAX_ID_LEN || !value.bytes().all(|b| b.is_ascii_alphanumeric()) {
                return None;
            }
            id = Some(value.to_string());
        } else if !value.bytes().all(is_record_value_byte) {
            return None;
        }
    }
    id.map(|id| StsRecord { id })
}

/// Champs `nom=valeur` d'un enregistrement TXT après sa version (RFC 8461 §3.1, RFC 8460 §3) :
/// séparés par `*WSP ";" *WSP`, un seul `;` final permis, nom de 1 à 32 caractères
/// (`ALPHA / DIGIT` puis `ALPHA / DIGIT / "_" / "-" / "."`), valeur non vide. `None` si la
/// syntaxe est fautive ; la forme de chaque valeur est contrôlée par l'appelant.
fn record_fields(record: &str) -> Option<Vec<(&str, &str)>> {
    let mut parts = record.split(';').skip(1).peekable();
    let mut fields = Vec::new();
    while let Some(field) = parts.next() {
        let field = field.trim_matches([' ', '\t']);
        if field.is_empty() {
            // `;` final seulement (cas de Mox : `id=a;;` refusé)
            if parts.peek().is_none() {
                break;
            }
            return None;
        }
        let (name, value) = field.split_once('=')?;
        if !is_field_name(name) || value.is_empty() {
            return None;
        }
        fields.push((name, value));
    }
    Some(fields)
}

fn is_field_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 32
        && name
            .bytes()
            .next()
            .is_some_and(|b| b.is_ascii_alphanumeric())
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-' || b == b'.')
}

fn is_record_value_byte(byte: u8) -> bool {
    // RFC 8461 §3.1 : `%x21-3A / %x3C / %x3E-7E` (ni `;`, ni `=`, ni blanc)
    matches!(byte, 0x21..=0x3A | 0x3C | 0x3E..=0x7E)
}

/// Mode d'une politique.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum StsMode {
    /// TLS vérifié exigé, MX limités aux motifs.
    Enforce,
    /// Vérifié tenté, échecs signalés, repli permis.
    Testing,
    /// Aucune politique active.
    None,
}

impl StsMode {
    /// Valeur du champ `mode`.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Enforce => "enforce",
            Self::Testing => "testing",
            Self::None => "none",
        }
    }

    /// Lit la valeur du champ `mode` (sensible à la casse, comme la RFC).
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "enforce" => Some(Self::Enforce),
            "testing" => Some(Self::Testing),
            "none" => Some(Self::None),
            _ => None,
        }
    }
}

/// Motif `mx` d'une politique : nom exact, ou joker d'une seule étiquette de tête
/// (`*.exemple.fr`), en minuscules, sans point final.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct MxPattern {
    wildcard: bool,
    /// Nom (sans le `*.` d'un joker).
    name: String,
}

impl MxPattern {
    /// Lit un motif ; `None` s'il est illisible.
    pub fn parse(value: &str) -> Option<Self> {
        let lowered = value.trim_end_matches('.').to_ascii_lowercase();
        let (wildcard, name) = match lowered.strip_prefix("*.") {
            Some(rest) => (true, rest.to_string()),
            None => (false, lowered),
        };
        is_dns_name(&name).then_some(Self { wildcard, name })
    }

    /// Le nom d'un MX correspond-il au motif ? Un joker couvre exactement une étiquette de
    /// tête : `*.exemple.fr` couvre `mx.exemple.fr`, ni `exemple.fr` ni `a.b.exemple.fr`
    /// (RFC 8461 §4.1).
    pub fn matches(&self, host: &str) -> bool {
        let host = host.trim_end_matches('.').to_ascii_lowercase();
        if !self.wildcard {
            return host == self.name;
        }
        match host.split_once('.') {
            Some((label, rest)) => !label.is_empty() && rest == self.name,
            None => false,
        }
    }
}

impl fmt::Display for MxPattern {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.wildcard {
            write!(f, "*.{}", self.name)
        } else {
            f.write_str(&self.name)
        }
    }
}

fn is_dns_name(name: &str) -> bool {
    if name.is_empty() || name.len() > MAX_NAME_BYTES || !name.contains('.') {
        return false;
    }
    name.split('.').all(|label| {
        !label.is_empty()
            && label.len() <= 63
            && !label.starts_with('-')
            && !label.ends_with('-')
            && label
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
    })
}

/// Politique MTA-STS lue.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StsPolicy {
    /// Mode.
    pub mode: StsMode,
    /// Motifs `mx` (1 à [`MAX_MX_PATTERNS`] ; aucun permis en mode `none`).
    pub mx: Vec<MxPattern>,
    /// Durée de vie en secondes ([`MAX_AGE_LIMIT`] au plus).
    pub max_age: u64,
}

impl StsPolicy {
    /// Un MX est-il permis par la politique ?
    pub fn allows(&self, host: &str) -> bool {
        self.mx.iter().any(|pattern| pattern.matches(host))
    }

    /// Texte canonique de la politique (lignes terminées par CRLF) : celui que nous servons
    /// et dont l'empreinte forme l'`id` publié.
    pub fn to_text(&self) -> String {
        let mut text = String::from("version: STSv1\r\n");
        text.push_str("mode: ");
        text.push_str(self.mode.as_str());
        text.push_str("\r\n");
        for pattern in &self.mx {
            text.push_str("mx: ");
            text.push_str(&pattern.to_string());
            text.push_str("\r\n");
        }
        text.push_str("max_age: ");
        text.push_str(&self.max_age.to_string());
        text.push_str("\r\n");
        text
    }

    /// Lignes de la politique sans fin de ligne (`policy-string` d'un rapport TLS, RFC 8460
    /// §4.4).
    pub fn lines(&self) -> Vec<String> {
        let mut lines = vec![
            "version: STSv1".to_string(),
            format!("mode: {}", self.mode.as_str()),
        ];
        lines.extend(self.mx.iter().map(|pattern| format!("mx: {pattern}")));
        lines.push(format!("max_age: {}", self.max_age));
        lines
    }
}

/// Politique illisible.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum PolicyError {
    /// Fichier plus grand que [`MAX_POLICY_BYTES`].
    #[error("politique trop grande")]
    TooLarge,
    /// Octets non UTF-8 ou ligne sans `:`.
    #[error("politique illisible")]
    Syntax,
    /// `version` absente ou autre que `STSv1`.
    #[error("version de politique absente ou inconnue")]
    Version,
    /// `mode` absent ou inconnu.
    #[error("mode de politique absent ou inconnu")]
    Mode,
    /// `max_age` absent, illisible ou au-delà de [`MAX_AGE_LIMIT`].
    #[error("durée de politique absente ou hors bornes")]
    MaxAge,
    /// Motif `mx` illisible, trop de motifs, ou aucun motif hors du mode `none`.
    #[error("motifs mx invalides")]
    Mx,
}

/// Lit un fichier de politique (RFC 8461 §3.2) : lignes `nom: valeur` séparées par CRLF (LF
/// seul accepté), champs inconnus ignorés, première occurrence retenue pour les champs autres
/// que `mx`.
pub fn parse_policy(body: &[u8]) -> Result<StsPolicy, PolicyError> {
    if body.len() > MAX_POLICY_BYTES {
        return Err(PolicyError::TooLarge);
    }
    let text = std::str::from_utf8(body).map_err(|_| PolicyError::Syntax)?;
    let mut version = None;
    let mut mode = None;
    let mut max_age = None;
    let mut mx = Vec::new();
    for line in text.split('\n') {
        let line = line.strip_suffix('\r').unwrap_or(line);
        if line.trim().is_empty() {
            continue;
        }
        let (name, value) = line.split_once(':').ok_or(PolicyError::Syntax)?;
        let value = value.trim_matches([' ', '\t']);
        match name {
            "version" if version.is_none() => version = Some(value),
            "mode" if mode.is_none() => mode = Some(value),
            "max_age" if max_age.is_none() => max_age = Some(value),
            "mx" => {
                if mx.len() == MAX_MX_PATTERNS {
                    return Err(PolicyError::Mx);
                }
                mx.push(MxPattern::parse(value).ok_or(PolicyError::Mx)?);
            }
            _ => {}
        }
    }
    if version != Some("STSv1") {
        return Err(PolicyError::Version);
    }
    let mode = mode.and_then(StsMode::parse).ok_or(PolicyError::Mode)?;
    let max_age = max_age
        .filter(|value| !value.is_empty() && value.len() <= 10)
        .filter(|value| value.bytes().all(|b| b.is_ascii_digit()))
        .and_then(|value| value.parse::<u64>().ok())
        .filter(|value| *value <= MAX_AGE_LIMIT)
        .ok_or(PolicyError::MaxAge)?;
    if mx.is_empty() && mode != StsMode::None {
        return Err(PolicyError::Mx);
    }
    Ok(StsPolicy { mode, mx, max_age })
}

/// Le type de contenu d'une réponse est-il `text/plain` (paramètres permis, casse ignorée ;
/// RFC 8461 §3.3) ?
pub fn is_policy_content_type(value: &str) -> bool {
    value
        .split(';')
        .next()
        .is_some_and(|media| media.trim().eq_ignore_ascii_case("text/plain"))
}

/// Adresses de rapport au plus lues dans un enregistrement `_smtp._tls` (borne de Lyxal).
pub const MAX_TLSRPT_URIS: usize = 8;

/// Lit les enregistrements TXT de `_smtp._tls.<domaine>` (RFC 8460 §3 ; sous-lot 7c) : un seul
/// enregistrement qui commence par `v=TLSRPTv1;` ; rend ses adresses `rua` (séparées par `,`,
/// champs `rua` répétés réunis, [`MAX_TLSRPT_URIS`] au plus). Chaque adresse doit être une URI
/// avec un schéma (RFC 3986) ; un enregistrement mal formé (champ vide, extension invalide,
/// adresse invalide) ne compte pas comme absent mais comme fautif. Aucun enregistrement,
/// plusieurs, un enregistrement fautif, ou `rua` absent : `None` (aucun rapport à envoyer).
pub fn discover_tlsrpt<'a>(records: impl IntoIterator<Item = &'a str>) -> Option<Vec<String>> {
    let mut found: Option<Option<Vec<String>>> = None;
    for record in records {
        let Some((version, _)) = record.split_once(';') else {
            continue;
        };
        if version.trim_end_matches([' ', '\t']) != "v=TLSRPTv1" {
            continue;
        }
        if found.is_some() {
            return None;
        }
        found = Some(parse_tlsrpt(record));
    }
    found.flatten()
}

fn parse_tlsrpt(record: &str) -> Option<Vec<String>> {
    let mut rua = Vec::new();
    for (name, value) in record_fields(record)? {
        if name == "rua" {
            for uri in value.split(',') {
                let uri = uri.trim_matches([' ', '\t']);
                if !is_uri(uri) {
                    return None;
                }
                if rua.len() < MAX_TLSRPT_URIS {
                    rua.push(uri.to_string());
                }
            }
        } else if !value.bytes().all(is_record_value_byte) {
            return None;
        }
    }
    (!rua.is_empty()).then_some(rua)
}

/// URI de la RFC 3986 avec schéma : `ALPHA *( ALPHA / DIGIT / "+" / "-" / "." ) ":"` puis
/// des caractères permis, `%` suivi de deux chiffres hexadécimaux.
fn is_uri(uri: &str) -> bool {
    let Some((scheme, rest)) = uri.split_once(':') else {
        return false;
    };
    let mut scheme_bytes = scheme.bytes();
    if !scheme_bytes.next().is_some_and(|b| b.is_ascii_alphabetic())
        || !scheme_bytes.all(|b| b.is_ascii_alphanumeric() || matches!(b, b'+' | b'-' | b'.'))
        || rest.is_empty()
    {
        return false;
    }
    let bytes = rest.as_bytes();
    let mut index = 0;
    while index < bytes.len() {
        let byte = bytes[index];
        if byte == b'%' {
            if !bytes
                .get(index + 1..index + 3)
                .is_some_and(|hex| hex.iter().all(u8::is_ascii_hexdigit))
            {
                return false;
            }
            index += 3;
            continue;
        }
        if !(byte.is_ascii_alphanumeric() || b"-._~:/?#[]@!$&'()*+,;=".contains(&byte)) {
            return false;
        }
        index += 1;
    }
    true
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod tests {
    use super::*;

    #[test]
    fn enregistrement_tlsrpt() {
        assert_eq!(
            discover_tlsrpt([
                "v=spf1 -all",
                "v=TLSRPTv1; rua=mailto:tls@exemple.test, https://rapports.exemple.test/tls"
            ]),
            Some(vec![
                "mailto:tls@exemple.test".to_string(),
                "https://rapports.exemple.test/tls".to_string()
            ])
        );
        assert_eq!(discover_tlsrpt(["v=TLSRPTv1;"]), None);
        assert_eq!(discover_tlsrpt(["v=TLSRPTv1; rua="]), None);
        assert_eq!(
            discover_tlsrpt([
                "v=TLSRPTv1; rua=mailto:a@b.test",
                "v=TLSRPTv1; rua=mailto:c@d.test"
            ]),
            None
        );
        assert_eq!(discover_tlsrpt(["v=TLSRPTv2; rua=mailto:a@b.test"]), None);
        assert_eq!(discover_tlsrpt(Vec::<&str>::new()), None);
    }

    #[test]
    fn decouverte() {
        assert_eq!(
            discover(["v=STSv1; id=20160831085700Z;"]),
            StsDiscovery::Found(StsRecord {
                id: "20160831085700Z".into()
            })
        );
        assert_eq!(
            discover(["v=spf1 -all", "v=STSv1;id=abc;ext=x"]),
            StsDiscovery::Found(StsRecord { id: "abc".into() })
        );
        assert_eq!(discover(["v=spf1 -all"]), StsDiscovery::None);
        assert_eq!(discover(Vec::<&str>::new()), StsDiscovery::None);
        assert_eq!(
            discover(["v=STSv1; id=a", "v=STSv1; id=b"]),
            StsDiscovery::Invalid
        );
        assert_eq!(discover(["v=STSv1; id="]), StsDiscovery::Invalid);
        assert_eq!(discover(["v=STSv1"]), StsDiscovery::Invalid);
        assert_eq!(discover(["v=STSv1; id=a-b"]), StsDiscovery::Invalid);
        assert_eq!(
            discover([format!("v=STSv1; id={}", "a".repeat(33)).as_str()]),
            StsDiscovery::Invalid
        );
        assert_eq!(discover([" v=STSv1; id=a"]), StsDiscovery::None);
        assert_eq!(discover(["v=STSv10; id=a"]), StsDiscovery::None);
    }

    #[test]
    fn politique_de_la_rfc() {
        let body = b"version: STSv1\r\nmode: enforce\r\nmx: mail.example.com\r\nmx: *.example.net\r\nmx: backupmx.example.com\r\nmax_age: 604800\r\n";
        let policy = parse_policy(body).expect("politique");
        assert_eq!(policy.mode, StsMode::Enforce);
        assert_eq!(policy.max_age, 604_800);
        assert_eq!(policy.mx.len(), 3);
        assert!(policy.allows("mail.example.com"));
        assert!(policy.allows("MAIL.Example.com."));
        assert!(policy.allows("mx1.example.net"));
        assert!(!policy.allows("example.net"));
        assert!(!policy.allows("a.b.example.net"));
        assert!(!policy.allows("mail.example.org"));
        assert_eq!(policy.to_text().as_bytes(), &body[..]);
        assert_eq!(policy.lines().len(), 6);
    }

    #[test]
    fn politique_tolerante() {
        let body = b"version: STSv1\nmode:testing\nfoo: bar\nmx: mx.example.com\nmax_age: 86400\nmode: enforce\n\n";
        let policy = parse_policy(body).expect("politique");
        assert_eq!(policy.mode, StsMode::Testing);
        let none = parse_policy(b"version: STSv1\r\nmode: none\r\nmax_age: 1\r\n").expect("none");
        assert!(none.mx.is_empty());
    }

    #[test]
    fn politiques_refusees() {
        assert_eq!(
            parse_policy(b"mode: enforce\nmx: a.b\nmax_age: 1\n"),
            Err(PolicyError::Version)
        );
        assert_eq!(
            parse_policy(b"version: STSv2\nmode: enforce\nmx: a.b\nmax_age: 1\n"),
            Err(PolicyError::Version)
        );
        assert_eq!(
            parse_policy(b"version: STSv1\nmode: Enforce\nmx: a.b\nmax_age: 1\n"),
            Err(PolicyError::Mode)
        );
        assert_eq!(
            parse_policy(b"version: STSv1\nmode: enforce\nmx: a.b\nmax_age: 31557601\n"),
            Err(PolicyError::MaxAge)
        );
        assert_eq!(
            parse_policy(b"version: STSv1\nmode: enforce\nmx: a.b\nmax_age: -1\n"),
            Err(PolicyError::MaxAge)
        );
        assert_eq!(
            parse_policy(b"version: STSv1\nmode: enforce\nmax_age: 1\n"),
            Err(PolicyError::Mx)
        );
        assert_eq!(
            parse_policy(b"version: STSv1\nmode: enforce\nmx: *.*.b.c\nmax_age: 1\n"),
            Err(PolicyError::Mx)
        );
        assert_eq!(
            parse_policy(b"version: STSv1\nmode enforce\n"),
            Err(PolicyError::Syntax)
        );
        assert_eq!(parse_policy(&[0xff, 0xfe]), Err(PolicyError::Syntax));
        let mut many = String::from("version: STSv1\nmode: enforce\nmax_age: 1\n");
        for index in 0..=MAX_MX_PATTERNS {
            many.push_str(&format!("mx: mx{index}.example.com\n"));
        }
        assert_eq!(parse_policy(many.as_bytes()), Err(PolicyError::Mx));
        assert_eq!(
            parse_policy(&vec![b'a'; MAX_POLICY_BYTES + 1]),
            Err(PolicyError::TooLarge)
        );
    }

    #[test]
    fn type_de_contenu() {
        assert!(is_policy_content_type("text/plain"));
        assert!(is_policy_content_type("Text/Plain; charset=utf-8"));
        assert!(!is_policy_content_type("text/html"));
        assert!(!is_policy_content_type(""));
    }
}
