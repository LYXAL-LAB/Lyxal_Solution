// SPDX-License-Identifier: AGPL-3.0-only

//! En-tête `Authentication-Results` (RFC 8601), écrit depuis la RFC : écriture de nos résultats
//! et retrait des en-têtes reçus qui portent notre `authserv-id` (§5).
//!
//! Les valeurs écrites viennent de nos seuls contrôles ; chacune est un `token` ou une chaîne
//! entre guillemets échappée, sans caractère de contrôle ni octet hors de l'ASCII (aucune
//! injection d'en-tête). `smtp.mailfrom` porte le **domaine** de l'identité contrôlée, jamais
//! l'adresse.
//!
//! Sous-lot 7d : lecture des résultats d'un en-tête reçu ([`read_results`]), pour le mot `arc=`
//! de notre propre en-tête (scellement ARC d'un transfert) et le `dmarc=` d'un
//! `ARC-Authentication-Results` (dérogation DMARC).

use super::arc::ArcOutput;
use super::dkim::DkimOutput;
use super::dmarc::DmarcOutput;
use super::headers::{HeaderError, MessageHeaders};
use super::iprev::IprevOutput;
use super::spf::{SpfIdentity, SpfOutput};
use std::net::IpAddr;

/// Nom du champ.
pub(crate) const FIELD_NAME: &str = "Authentication-Results";
/// Profondeur maximale des commentaires lus avant l'`authserv-id`.
const MAX_COMMENT_DEPTH: usize = 8;
/// Résultats lus au plus dans un en-tête reçu.
const MAX_READ_RESULTS: usize = 64;
/// Propriétés lues au plus par résultat.
const MAX_READ_PROPERTIES: usize = 16;

/// Résultats à écrire dans un en-tête `Authentication-Results`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AuthenticationResults {
    authserv_id: String,
    entries: Vec<String>,
}

impl AuthenticationResults {
    /// En-tête vide pour l'`authserv-id` de l'installation (`smtp.authserv_id`).
    pub fn new(authserv_id: &str) -> Self {
        Self {
            authserv_id: pvalue(authserv_id),
            entries: Vec::new(),
        }
    }

    /// Résultat SPF (`smtp.mailfrom` ou `smtp.helo`).
    pub fn spf(&mut self, output: &SpfOutput) -> &mut Self {
        let property = match output.identity {
            SpfIdentity::MailFrom => "smtp.mailfrom",
            SpfIdentity::Helo => "smtp.helo",
        };
        let mut entry = format!("spf={}", output.result.as_str());
        if let Some(domain) = &output.domain {
            entry.push_str(&format!(" {property}={}", pvalue(domain)));
        }
        self.entries.push(entry);
        self
    }

    /// Résultats DKIM, une entrée par signature (`header.d`, `header.s`, `header.b`).
    pub fn dkim(&mut self, outputs: &[DkimOutput]) -> &mut Self {
        for output in outputs {
            let mut entry = format!("dkim={}", output.result.as_str());
            if let Some(domain) = &output.domain {
                entry.push_str(&format!(" header.d={}", pvalue(domain)));
            }
            if let Some(selector) = &output.selector {
                entry.push_str(&format!(" header.s={}", pvalue(selector)));
            }
            if let Some(prefix) = &output.signature_prefix {
                entry.push_str(&format!(" header.b={}", pvalue(prefix)));
            }
            self.entries.push(entry);
        }
        self
    }

    /// Résultats DMARC, une entrée par domaine d'auteur (`header.from`, `policy.dmarc`).
    pub fn dmarc(&mut self, outputs: &[DmarcOutput]) -> &mut Self {
        for output in outputs {
            let mut entry = format!(
                "dmarc={} header.from={}",
                output.result.as_str(),
                pvalue(&output.from_domain)
            );
            if let Some(policy) = output.policy {
                entry.push_str(&format!(" policy.dmarc={}", policy.as_str()));
            }
            self.entries.push(entry);
        }
        self
    }

    /// Résultat du nom inverse (`policy.iprev`).
    pub fn iprev(&mut self, output: &IprevOutput) -> &mut Self {
        self.entries.push(format!(
            "iprev={} policy.iprev={}",
            output.result.as_str(),
            pvalue(&output.ip.to_string())
        ));
        self
    }

    /// Résultat ARC (RFC 8617 §10) : `arc=` avec, en commentaire, l'instance et le domaine du
    /// dernier scelleur, et `smtp.remote-ip` (adresse du client SMTP de ce saut, absente sur la
    /// route locale).
    pub fn arc(&mut self, output: &ArcOutput, remote_ip: Option<IpAddr>) -> &mut Self {
        let mut entry = format!("arc={}", output.result.as_str());
        if let Some(sealer) = &output.sealer {
            let domain: String = sealer
                .domain
                .chars()
                .filter(|character| character.is_ascii_alphanumeric() || ".-_".contains(*character))
                .collect();
            entry.push_str(&format!(" (i={} d={domain})", output.instances));
        }
        if let Some(ip) = remote_ip {
            entry.push_str(&format!(" smtp.remote-ip={}", pvalue(&ip.to_string())));
        }
        self.entries.push(entry);
        self
    }

    /// Champ complet, fin de ligne comprise, une méthode par ligne repliée ; `none` s'il n'y a
    /// aucun résultat (§2.2).
    pub fn to_header(&self) -> String {
        let mut header = format!("{FIELD_NAME}: {}", self.authserv_id);
        if self.entries.is_empty() {
            header.push_str("; none");
        }
        for entry in &self.entries {
            header.push_str(";\r\n\t");
            header.push_str(entry);
        }
        header.push_str("\r\n");
        header
    }
}

/// Valeur : `token` (RFC 2045 §5.1) si possible, sinon chaîne entre guillemets ; caractères de
/// contrôle et non ASCII retirés.
fn pvalue(value: &str) -> String {
    let clean: String = value
        .chars()
        .filter(|character| character.is_ascii() && !character.is_ascii_control())
        .collect();
    let is_token = !clean.is_empty()
        && clean
            .bytes()
            .all(|byte| byte.is_ascii_graphic() && !b"()<>@,;:\\\"/[]?=".contains(&byte));
    if is_token {
        return clean;
    }
    let mut quoted = String::with_capacity(clean.len() + 2);
    quoted.push('"');
    for character in clean.chars() {
        if character == '"' || character == '\\' {
            quoted.push('\\');
        }
        quoted.push(character);
    }
    quoted.push('"');
    quoted
}

/// Message à ranger : `prefix` (nos en-têtes de réception), puis le message sans les champs
/// `Authentication-Results` dont l'`authserv-id` est le nôtre (casse ignorée) ; les autres
/// champs et le corps sont gardés octet pour octet. Une seule copie du message est faite.
pub fn strip_forged_results(
    message: &[u8],
    authserv_id: &str,
    prefix: &[u8],
) -> Result<Vec<u8>, HeaderError> {
    let headers = MessageHeaders::parse(message)?;
    let base = message.as_ptr() as usize;
    let mut kept = Vec::with_capacity(prefix.len() + message.len());
    kept.extend_from_slice(prefix);
    let mut position = 0;
    for field in &headers.fields {
        if !field.is(FIELD_NAME)
            || !read_authserv_id(field.value).is_some_and(|id| id.eq_ignore_ascii_case(authserv_id))
        {
            continue;
        }
        let start = (field.raw.as_ptr() as usize).saturating_sub(base);
        kept.extend_from_slice(message.get(position..start).unwrap_or_default());
        position = start + field.raw.len();
    }
    kept.extend_from_slice(message.get(position..).unwrap_or_default());
    Ok(kept)
}

/// Résultat lu d'un en-tête reçu : méthode et résultat en minuscules, propriétés
/// (`ptype.property`, en minuscules, et valeur sans guillemets).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ReadResult {
    pub(crate) method: String,
    pub(crate) result: String,
    pub(crate) properties: Vec<(String, String)>,
}

impl ReadResult {
    /// Valeur de la propriété `name` (en minuscules).
    pub(crate) fn property(&self, name: &str) -> Option<&str> {
        self.properties
            .iter()
            .find(|(property, _)| property == name)
            .map(|(_, value)| value.as_str())
    }
}

/// Lit la valeur d'un `Authentication-Results` reçu (RFC 8601 §2.2) : `authserv-id` et résultats
/// (64 au plus, 16 propriétés chacun), commentaires retirés, espaces repliés et commentaires
/// permis autour de `=` et du `/` de la version de méthode (`dmarc = pass (c) header.from =
/// example.org`) ; `None` si elle est illisible (non UTF-8, guillemet ou commentaire non fermé,
/// commentaires trop imbriqués).
pub(crate) fn read_results(value: &[u8]) -> Option<(String, Vec<ReadResult>)> {
    let text = std::str::from_utf8(value).ok()?;
    // Commentaires remplacés par une espace ; points-virgules hors guillemets : séparateurs
    let mut parts: Vec<Vec<String>> = vec![Vec::new()];
    let mut word = String::new();
    let (mut depth, mut quoted, mut escaped) = (0usize, false, false);
    let flush = |parts: &mut Vec<Vec<String>>, word: &mut String| {
        if !word.is_empty() {
            if let Some(last) = parts.last_mut() {
                last.push(std::mem::take(word));
            }
        }
    };
    for character in text.chars() {
        if escaped {
            if depth == 0 {
                word.push(character);
            }
            escaped = false;
            continue;
        }
        match character {
            '\\' if quoted || depth > 0 => escaped = true,
            '"' if depth == 0 => quoted = !quoted,
            '(' if !quoted => {
                depth += 1;
                if depth > MAX_COMMENT_DEPTH {
                    return None;
                }
                if depth == 1 {
                    flush(&mut parts, &mut word);
                }
            }
            ')' if !quoted && depth > 0 => depth -= 1,
            _ if depth > 0 => {}
            ';' if !quoted => {
                flush(&mut parts, &mut word);
                if parts.len() > MAX_READ_RESULTS {
                    return None;
                }
                parts.push(Vec::new());
            }
            ' ' | '\t' | '\r' | '\n' if !quoted => flush(&mut parts, &mut word),
            _ => word.push(character),
        }
    }
    if quoted || depth > 0 || escaped {
        return None;
    }
    flush(&mut parts, &mut word);
    let mut parts = parts.into_iter();
    let authserv_id = parts.next()?.into_iter().next()?;
    let mut results = Vec::new();
    for words in parts {
        let mut words = join_operators(words).into_iter();
        let Some((method, result)) = words.next().and_then(|first| {
            let (method, result) = first.split_once('=')?;
            let method = method.split('/').next().unwrap_or_default();
            Some((method.to_ascii_lowercase(), result.to_ascii_lowercase()))
        }) else {
            continue;
        };
        let properties = words
            .filter_map(|word| {
                let (name, value) = word.split_once('=')?;
                Some((name.to_ascii_lowercase(), value.to_string()))
            })
            .take(MAX_READ_PROPERTIES)
            .collect();
        results.push(ReadResult {
            method,
            result,
            properties,
        });
    }
    Some((authserv_id, results))
}

/// Mots d'un résultat recollés autour des opérateurs séparés par des espaces ou des
/// commentaires (RFC 8601 §2.2, `[CFWS]`) : `=` entre un nom et sa valeur, `/` entre la méthode
/// et sa version (premier mot, avant son `=`). Un seul passage, sans récursion ; un mot n'est
/// recollé qu'à un nom encore sans `=` ou à un `nom=` qui attend sa valeur.
fn join_operators(words: Vec<String>) -> Vec<String> {
    let mut joined: Vec<String> = Vec::with_capacity(words.len());
    // Le dernier mot est `nom=` (seul `=`, en fin) : il attend sa valeur
    let awaits_value = |word: &str| word.find('=') == Some(word.len().saturating_sub(1));
    for word in words {
        let first = joined.len() == 1;
        let glue = joined.last().is_some_and(|last| {
            awaits_value(last)
                || (!last.contains('=') && word.starts_with('='))
                || (first && !last.contains('=') && (last.ends_with('/') || word.starts_with('/')))
        });
        match joined.last_mut() {
            Some(last) if glue => last.push_str(&word),
            _ => joined.push(word),
        }
    }
    joined
}

/// `authserv-id` d'une valeur reçue : premier mot après les espaces et commentaires.
pub(crate) fn read_authserv_id(value: &[u8]) -> Option<String> {
    let mut index = 0;
    loop {
        match value.get(index)? {
            b' ' | b'\t' | b'\r' | b'\n' => index += 1,
            b'(' => index = skip_comment(value, index)?,
            _ => break,
        }
    }
    if value.get(index) == Some(&b'"') {
        let mut id = Vec::new();
        index += 1;
        loop {
            match value.get(index)? {
                b'"' => break,
                b'\\' => {
                    id.push(*value.get(index + 1)?);
                    index += 2;
                }
                byte => {
                    id.push(*byte);
                    index += 1;
                }
            }
        }
        return String::from_utf8(id).ok();
    }
    let rest = value.get(index..)?;
    let end = rest
        .iter()
        .position(|byte| matches!(byte, b';' | b' ' | b'\t' | b'\r' | b'\n' | b'('))
        .unwrap_or(rest.len());
    String::from_utf8(rest.get(..end)?.to_vec()).ok()
}

/// Position après un commentaire (imbrication bornée).
fn skip_comment(value: &[u8], start: usize) -> Option<usize> {
    let mut depth = 0usize;
    let mut index = start;
    loop {
        match value.get(index)? {
            b'(' => {
                depth += 1;
                if depth > MAX_COMMENT_DEPTH {
                    return None;
                }
            }
            b')' => {
                depth -= 1;
                if depth == 0 {
                    return Some(index + 1);
                }
            }
            b'\\' => index += 1,
            _ => {}
        }
        index += 1;
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;
    use crate::auth::{DkimResult, DmarcPolicy, DmarcResult, IprevResult, SpfResult};

    #[test]
    fn ecriture() {
        let mut results = AuthenticationResults::new("mx.lyxal.test");
        results
            .spf(&SpfOutput {
                result: SpfResult::Pass,
                identity: SpfIdentity::MailFrom,
                domain: Some("example.net".into()),
            })
            .spf(&SpfOutput {
                result: SpfResult::None,
                identity: SpfIdentity::Helo,
                domain: None,
            })
            .dkim(&[DkimOutput {
                result: DkimResult::Pass,
                domain: Some("example.net".into()),
                selector: Some("sel".into()),
                signature_prefix: Some("ab/+=cd1".into()),
                testing: false,
            }])
            .dmarc(&[DmarcOutput {
                result: DmarcResult::Pass,
                from_domain: "example.net".into(),
                record_domain: Some("example.net".into()),
                policy: Some(DmarcPolicy::Reject),
                percentage: 100,
                spf_aligned: true,
                dkim_aligned: true,
                record: None,
                local_override: None,
            }])
            .iprev(&IprevOutput {
                result: IprevResult::Pass,
                ip: "2001:db8::1".parse().unwrap(),
                name: Some("mail.example.net".into()),
            });
        assert_eq!(
            results.to_header(),
            "Authentication-Results: mx.lyxal.test;\r\n\
             \tspf=pass smtp.mailfrom=example.net;\r\n\
             \tspf=none;\r\n\
             \tdkim=pass header.d=example.net header.s=sel header.b=\"ab/+=cd1\";\r\n\
             \tdmarc=pass header.from=example.net policy.dmarc=reject;\r\n\
             \tiprev=pass policy.iprev=\"2001:db8::1\"\r\n"
        );
        assert_eq!(
            AuthenticationResults::new("mx.lyxal.test").to_header(),
            "Authentication-Results: mx.lyxal.test; none\r\n"
        );
    }

    #[test]
    fn echappement() {
        assert_eq!(pvalue("example.net"), "example.net");
        assert_eq!(pvalue("a\r\nX-Injecte: 1"), "\"aX-Injecte: 1\"");
        assert_eq!(pvalue("a\"b\\c"), "\"a\\\"b\\\\c\"");
        assert_eq!(pvalue("été"), "t");
        assert_eq!(pvalue(""), "\"\"");
    }

    #[test]
    fn retrait_des_en_tetes_falsifies() {
        let message = b"Received: x\r\n\
            Authentication-Results: MX.Lyxal.Test; spf=pass\r\n\
            Authentication-Results: (commentaire (imbrique)) mx.lyxal.test 1;\r\n dkim=pass\r\n\
            Authentication-Results: \"mx.lyxal.test\"; dmarc=pass\r\n\
            Authentication-Results: autre.example; spf=fail\r\n\
            Authentication-Results: mx.lyxal.test.evil; spf=fail\r\n\
            Subject: s\r\n\r\nAuthentication-Results: mx.lyxal.test; corps garde\r\n";
        let stripped = strip_forged_results(message, "mx.lyxal.test", b"X-Nous: 1\r\n").unwrap();
        assert_eq!(
            stripped,
            b"X-Nous: 1\r\nReceived: x\r\n\
            Authentication-Results: autre.example; spf=fail\r\n\
            Authentication-Results: mx.lyxal.test.evil; spf=fail\r\n\
            Subject: s\r\n\r\nAuthentication-Results: mx.lyxal.test; corps garde\r\n"
                .to_vec()
        );
        let untouched = b"Subject: s\r\n\r\ncorps\r\n";
        assert_eq!(
            strip_forged_results(untouched, "mx.lyxal.test", b"").unwrap(),
            untouched.to_vec()
        );
        assert!(strip_forged_results(b" mal\r\n\r\n", "mx.lyxal.test", b"").is_err());
        assert_eq!(read_authserv_id(b" ((((((((((x))))))))) id;"), None);
    }

    #[test]
    fn resultat_arc() {
        use crate::auth::{ArcOutput, ArcResult, ArcSealer};
        let mut results = AuthenticationResults::new("mx.lyxal.test");
        results.arc(
            &ArcOutput {
                result: ArcResult::Pass,
                instances: 2,
                sealer: Some(ArcSealer {
                    domain: "liste.test".into(),
                    selector: "arc".into(),
                }),
                sealer_dmarc_pass: Vec::new(),
            },
            Some("192.0.2.1".parse().unwrap()),
        );
        results.arc(&ArcOutput::none(), None);
        assert_eq!(
            results.to_header(),
            "Authentication-Results: mx.lyxal.test;\r\n\
             \tarc=pass (i=2 d=liste.test) smtp.remote-ip=192.0.2.1;\r\n\
             \tarc=none\r\n"
        );
    }

    #[test]
    fn lecture_des_resultats() {
        let (id, results) = read_results(
            b" \"mx.lyxal.test\" 1;\r\n\tspf=pass (commentaire; avec (imbrique)) smtp.mailfrom=example.org;\r\n\
              \tdkim/1=PASS header.d=example.org header.b=\"ab;=cd\";\r\n\tarc=fail (i=1 d=x.test); none",
        )
        .unwrap();
        assert_eq!(id, "mx.lyxal.test");
        assert_eq!(results.len(), 3);
        assert_eq!(
            (results[0].method.as_str(), results[0].result.as_str()),
            ("spf", "pass")
        );
        assert_eq!(results[0].property("smtp.mailfrom"), Some("example.org"));
        assert_eq!(
            (results[1].method.as_str(), results[1].result.as_str()),
            ("dkim", "pass")
        );
        assert_eq!(results[1].property("header.b"), Some("ab;=cd"));
        assert_eq!(results[2].result, "fail");
        assert!(read_results(b" id; spf=pass (non ferme").is_none());
        // Espaces repliés et commentaires autour de `=` et de `/` (RFC 8601 §2.2)
        let (id, results) = read_results(
            b" (c) mx.test ; dmarc = pass (resultat)\r\n\theader.from = example.org\r\n\t policy.dmarc (p) =\r\n reject;\
              \tdkim / 1 (v) = (c) pass header.b = \"ab =cd\" header.d=\r\n\t\"=d.test\";\
              \tspf= fail smtp.mailfrom =x.test; arc =none",
        )
        .unwrap();
        assert_eq!(id, "mx.test");
        assert_eq!(results.len(), 4);
        assert_eq!(
            (results[0].method.as_str(), results[0].result.as_str()),
            ("dmarc", "pass")
        );
        assert_eq!(results[0].property("header.from"), Some("example.org"));
        assert_eq!(results[0].property("policy.dmarc"), Some("reject"));
        assert_eq!(
            (results[1].method.as_str(), results[1].result.as_str()),
            ("dkim", "pass")
        );
        assert_eq!(results[1].property("header.b"), Some("ab =cd"));
        assert_eq!(results[1].property("header.d"), Some("=d.test"));
        assert_eq!(
            (results[2].method.as_str(), results[2].result.as_str()),
            ("spf", "fail")
        );
        assert_eq!(results[2].property("smtp.mailfrom"), Some("x.test"));
        assert_eq!(
            (results[3].method.as_str(), results[3].result.as_str()),
            ("arc", "none")
        );
        // Une valeur n'est jamais recollée au nom suivant
        let (_, results) = read_results(b"id; dmarc=pass header.b=ab= header.from=a.test").unwrap();
        assert_eq!(results[0].property("header.b"), Some("ab="));
        assert_eq!(results[0].property("header.from"), Some("a.test"));
        // Beaucoup d'opérateurs isolés : un seul passage, aucune récursion
        let many = format!("id; dmarc{}pass", " =".repeat(10_000));
        let (_, results) = read_results(many.as_bytes()).unwrap();
        assert_eq!(results[0].method, "dmarc");
        assert!(read_results(b" id; spf=\"non ferme").is_none());
        assert!(read_results(b" ((((((((((x))))))))) id;").is_none());
    }
}
