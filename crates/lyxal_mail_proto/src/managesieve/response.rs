/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <hello@stalw.art>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */
// Modifié pour Lyxal OS (sous-lot 10d) : porté de Stalwart `managesieve` (`src/core/mod.rs` :
// `ResponseCode`, `StatusResponse::serialize` ; `src/op/capability.rs` : lignes des capacités ;
// `src/op/listscripts.rs` et `src/op/getscript.rs` : lignes des scripts et littéral du
// serveur ; commit 3adead9). Changements : écriture dans un tampon de l'appelant ; codes
// `REFERRAL`, `SASL` et `TRANSITION-NEEDED` non portés (aucun renvoi, aucun mécanisme à
// données de fin, aucune transition) ; chaîne du serveur écrite en littéral `{n}` dès qu'elle
// ne peut pas être entre guillemets (CR, LF, octet nul, UTF-8 invalide, plus de 1 024
// octets ; Stalwart l'écrivait toujours entre guillemets) ; code `TAG` en chaîne ; capacités
// sans `NOTIFY` (question Q6) ni mécanismes à jeton, `OWNER` après l'authentification,
// `IMPLEMENTATION` sans numéro de version.

//! Écriture des réponses ManageSieve (RFC 5804 §1.3, §4) : `OK`, `NO` et `BYE` avec code et
//! texte, chaînes et littéraux du serveur, lignes de `LISTSCRIPTS`, capacités (§1.7).

use std::fmt;

/// Chaîne écrite entre guillemets au plus (au-delà : littéral).
const MAX_QUOTED_BYTES: usize = 1_024;

/// Issue d'une réponse.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    /// `OK`.
    Ok,
    /// `NO`.
    No,
    /// `BYE` : la connexion est fermée après la réponse.
    Bye,
}

impl Status {
    /// Mot de la réponse.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Ok => "OK",
            Self::No => "NO",
            Self::Bye => "BYE",
        }
    }
}

/// Code d'une réponse (RFC 5804 §1.3).
#[derive(Clone, PartialEq, Eq)]
pub enum ResponseCode {
    /// `AUTH-TOO-WEAK` : mécanisme refusé par la politique du serveur.
    AuthTooWeak,
    /// `ENCRYPT-NEEDED` : TLS exigé avant l'authentification.
    EncryptNeeded,
    /// `QUOTA` : place des scripts du compte épuisée.
    Quota,
    /// `QUOTA/MAXSCRIPTS` : nombre de scripts atteint.
    QuotaMaxScripts,
    /// `QUOTA/MAXSIZE` : script trop grand.
    QuotaMaxSize,
    /// `TRYLATER` : panne passagère.
    TryLater,
    /// `ACTIVE` : script actif (suppression refusée).
    Active,
    /// `NONEXISTENT` : script absent.
    NonExistent,
    /// `ALREADYEXISTS` : nom déjà pris.
    AlreadyExists,
    /// `WARNINGS` : script accepté avec des avertissements.
    Warnings,
    /// `TAG string` : étiquette de `NOOP` rendue telle quelle.
    Tag(Vec<u8>),
}

impl fmt::Debug for ResponseCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl ResponseCode {
    /// Nom du code.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::AuthTooWeak => "AUTH-TOO-WEAK",
            Self::EncryptNeeded => "ENCRYPT-NEEDED",
            Self::Quota => "QUOTA",
            Self::QuotaMaxScripts => "QUOTA/MAXSCRIPTS",
            Self::QuotaMaxSize => "QUOTA/MAXSIZE",
            Self::TryLater => "TRYLATER",
            Self::Active => "ACTIVE",
            Self::NonExistent => "NONEXISTENT",
            Self::AlreadyExists => "ALREADYEXISTS",
            Self::Warnings => "WARNINGS",
            Self::Tag(_) => "TAG",
        }
    }

    fn write(&self, out: &mut Vec<u8>) {
        out.extend_from_slice(self.as_str().as_bytes());
        if let Self::Tag(tag) = self {
            out.push(b' ');
            string(out, tag);
        }
    }
}

/// Vrai si `bytes` peut s'écrire entre guillemets (`quoted`, RFC 5804 §4 : UTF-8 sans CR, LF
/// ni octet nul).
fn is_quotable(bytes: &[u8]) -> bool {
    bytes.len() <= MAX_QUOTED_BYTES
        && !bytes.iter().any(|b| matches!(b, b'\r' | b'\n' | 0))
        && std::str::from_utf8(bytes).is_ok()
}

/// Chaîne du serveur : entre guillemets (`"` et `\` échappés) si elle le peut, sinon
/// littéral `{n}`.
pub fn string(out: &mut Vec<u8>, bytes: &[u8]) {
    if !is_quotable(bytes) {
        literal(out, bytes);
        return;
    }
    out.push(b'"');
    for &ch in bytes {
        if matches!(ch, b'"' | b'\\') {
            out.push(b'\\');
        }
        out.push(ch);
    }
    out.push(b'"');
}

/// Littéral du serveur `{n}` CRLF puis les octets (`literal-s2c`, RFC 5804 §4).
pub fn literal(out: &mut Vec<u8>, bytes: &[u8]) {
    literal_start(out, bytes.len());
    out.extend_from_slice(bytes);
}

/// Annonce d'un littéral de `size` octets (`{size}` puis CRLF), son contenu restant à écrire.
fn literal_start(out: &mut Vec<u8>, size: usize) {
    out.push(b'{');
    out.extend_from_slice(size.to_string().as_bytes());
    out.extend_from_slice(b"}\r\n");
}

/// Réponse `OK`, `NO` ou `BYE`, avec son code et son texte (absent si vide).
pub fn status(out: &mut Vec<u8>, status: Status, code: Option<&ResponseCode>, text: &str) {
    out.extend_from_slice(status.as_str().as_bytes());
    if let Some(code) = code {
        out.extend_from_slice(b" (");
        code.write(out);
        out.push(b')');
    }
    if !text.is_empty() {
        out.push(b' ');
        string(out, text.as_bytes());
    }
    out.extend_from_slice(b"\r\n");
}

/// Ligne d'un script de `LISTSCRIPTS` (RFC 5804 §2.7) : nom, puis `ACTIVE` pour le script
/// actif.
pub fn script_entry(out: &mut Vec<u8>, name: &str, active: bool) {
    string(out, name.as_bytes());
    if active {
        out.extend_from_slice(b" ACTIVE");
    }
    out.extend_from_slice(b"\r\n");
}

/// Début du texte d'un script de `GETSCRIPT` (RFC 5804 §2.9) : annonce du littéral de `size`
/// octets ; le texte est écrit ensuite tel quel (sans passer par le tampon des réponses), puis
/// [`script_end`].
pub fn script_start(out: &mut Vec<u8>, size: usize) {
    literal_start(out, size);
}

/// Fin du texte d'un script de `GETSCRIPT` : CRLF après le littéral.
pub fn script_end(out: &mut Vec<u8>) {
    out.extend_from_slice(b"\r\n");
}

/// Défi SASL (RFC 5804 §2.1) : chaîne seule sur sa ligne (vide pour `PLAIN`).
pub fn sasl_challenge(out: &mut Vec<u8>, challenge: &[u8]) {
    string(out, challenge);
    out.extend_from_slice(b"\r\n");
}

/// Capacités annoncées (RFC 5804 §1.7) : à l'accueil, après `STARTTLS`, et en réponse à
/// `CAPABILITY`.
#[derive(Debug, Clone, Copy)]
pub struct Capabilities<'a> {
    /// `IMPLEMENTATION` (nom du serveur, sans numéro de version).
    pub implementation: &'a str,
    /// Mécanismes SASL offerts (`SASL ""` sans mécanisme : TLS exigé d'abord).
    pub sasl: &'a [&'a str],
    /// Extensions Sieve permises (`SIEVE`).
    pub sieve: &'a [String],
    /// `STARTTLS` offert (connexion en clair qui peut passer en TLS).
    pub starttls: bool,
    /// `MAXREDIRECTS` : redirections au plus par exécution d'un script (absent : inconnu).
    pub max_redirects: Option<u32>,
    /// `OWNER` : identifiant authentifié (après l'authentification seulement).
    pub owner: Option<&'a str>,
}

impl Capabilities<'_> {
    /// Lignes des capacités (sans la réponse `OK` qui les termine).
    pub fn write(&self, out: &mut Vec<u8>) {
        let line = |out: &mut Vec<u8>, name: &str, value: Option<&[u8]>| {
            string(out, name.as_bytes());
            if let Some(value) = value {
                out.push(b' ');
                string(out, value);
            }
            out.extend_from_slice(b"\r\n");
        };
        line(out, "IMPLEMENTATION", Some(self.implementation.as_bytes()));
        line(out, "SASL", Some(self.sasl.join(" ").as_bytes()));
        line(out, "SIEVE", Some(self.sieve.join(" ").as_bytes()));
        if self.starttls {
            line(out, "STARTTLS", None);
        }
        if let Some(max) = self.max_redirects {
            line(out, "MAXREDIRECTS", Some(max.to_string().as_bytes()));
        }
        if let Some(owner) = self.owner {
            line(out, "OWNER", Some(owner.as_bytes()));
        }
        line(out, "VERSION", Some(b"1.0"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn written(write: impl FnOnce(&mut Vec<u8>)) -> String {
        let mut out = Vec::new();
        write(&mut out);
        String::from_utf8_lossy(&out).into_owned()
    }

    #[test]
    fn statuses_carry_code_and_escaped_text() {
        assert_eq!(written(|o| status(o, Status::Ok, None, "")), "OK\r\n");
        assert_eq!(
            written(|o| status(
                o,
                Status::No,
                Some(&ResponseCode::QuotaMaxSize),
                "Too \"big\" \\"
            )),
            "NO (QUOTA/MAXSIZE) \"Too \\\"big\\\" \\\\\"\r\n"
        );
        assert_eq!(
            written(|o| status(
                o,
                Status::Ok,
                Some(&ResponseCode::Tag(b"t1".to_vec())),
                "Done"
            )),
            "OK (TAG \"t1\") \"Done\"\r\n"
        );
        // Texte sur plusieurs lignes : littéral
        assert_eq!(
            written(|o| status(o, Status::No, None, "line 1\r\nline 2")),
            "NO {14}\r\nline 1\r\nline 2\r\n"
        );
        assert_eq!(
            written(|o| status(o, Status::Bye, Some(&ResponseCode::TryLater), "Bye.")),
            "BYE (TRYLATER) \"Bye.\"\r\n"
        );
    }

    #[test]
    fn scripts_and_challenges() {
        assert_eq!(
            written(|o| script_entry(o, "été", true)),
            "\"été\" ACTIVE\r\n"
        );
        assert_eq!(written(|o| script_entry(o, "b", false)), "\"b\"\r\n");
        assert_eq!(
            written(|o| {
                script_start(o, 7);
                o.extend_from_slice(b"keep;\r\n");
                script_end(o);
            }),
            "{7}\r\nkeep;\r\n\r\n"
        );
        assert_eq!(written(|o| sasl_challenge(o, b"")), "\"\"\r\n");
        // UTF-8 invalide : littéral
        assert_eq!(written(|o| string(o, &[0xff])), "{1}\r\n\u{fffd}");
    }

    #[test]
    fn capabilities_follow_rfc_5804() {
        let sieve = vec!["fileinto".to_string(), "vacation".to_string()];
        let before = written(|o| {
            Capabilities {
                implementation: "Lyxal",
                sasl: &[],
                sieve: &sieve,
                starttls: true,
                max_redirects: None,
                owner: None,
            }
            .write(o)
        });
        assert_eq!(
            before,
            "\"IMPLEMENTATION\" \"Lyxal\"\r\n\"SASL\" \"\"\r\n\"SIEVE\" \"fileinto vacation\"\r\n\"STARTTLS\"\r\n\"VERSION\" \"1.0\"\r\n"
        );
        let after = written(|o| {
            Capabilities {
                implementation: "Lyxal",
                sasl: &["PLAIN"],
                sieve: &sieve,
                starttls: false,
                max_redirects: Some(3),
                owner: Some("jean@example.org"),
            }
            .write(o)
        });
        assert!(after.contains("\"SASL\" \"PLAIN\"\r\n"), "{after}");
        assert!(after.contains("\"MAXREDIRECTS\" \"3\"\r\n"), "{after}");
        assert!(
            after.contains("\"OWNER\" \"jean@example.org\"\r\n"),
            "{after}"
        );
        assert!(!after.contains("STARTTLS"), "{after}");
    }
}
