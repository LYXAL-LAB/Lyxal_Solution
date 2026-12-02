/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <hello@stalw.art>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */
// Modifié pour Lyxal OS (sous-lot 9e) : porté de Stalwart `pop3` (`src/protocol/response.rs`,
// commit 3adead9). Changements : réponses écrites à la suite d'un tampon de la session (aucun
// `Vec` par réponse) ; listes de `LIST` et `UIDL` écrites ligne par ligne (la session les envoie
// par morceaux) ; `UIDL` en `<UIDVALIDITY>.<UID>` (le point manquait : deux couples différents
// pouvaient donner le même texte) ; codes de réponse de la RFC 2449 et de la RFC 3206
// ([`ResponseCode`]) ; `CAPA` selon l'état : `USER` et `SASL PLAIN` seulement sous TLS avant
// l'authentification, `AUTH-RESP-CODE`, ni `EXPIRE` ni `IMPLEMENTATION` (aucun nom de logiciel
// annoncé) ; en-tête d'un message sans compte préalable des octets bourrés (la session écrit le
// message en flux, sa taille rangée est annoncée) ; `itoa` remplacé par `write!` ; réponse
// d'erreur de `trc` retirée (la session traduit ses erreurs).

//! Écriture des réponses POP3 (RFC 1939, 2449, 3206).

use std::io::Write as _;

/// Code de réponse étendu (RFC 2449 §8, RFC 3206), entre crochets après `-ERR`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResponseCode {
    /// `[SYS/TEMP]` : panne passagère, à réessayer.
    SysTemp,
    /// `[SYS/PERM]` : refus durable (authentification sans TLS).
    SysPerm,
    /// `[AUTH]` : identifiants refusés.
    Auth,
    /// `[IN-USE]` : la boîte est déjà ouverte trop de fois.
    InUse,
}

impl ResponseCode {
    /// Texte du code.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::SysTemp => "SYS/TEMP",
            Self::SysPerm => "SYS/PERM",
            Self::Auth => "AUTH",
            Self::InUse => "IN-USE",
        }
    }
}

/// `+OK text` (`+OK` seul pour un texte vide).
pub fn ok(out: &mut Vec<u8>, text: &str) {
    out.extend_from_slice(b"+OK");
    if !text.is_empty() {
        out.push(b' ');
        out.extend_from_slice(text.as_bytes());
    }
    out.extend_from_slice(b"\r\n");
}

/// `-ERR [code] text`.
pub fn err(out: &mut Vec<u8>, code: Option<ResponseCode>, text: &str) {
    out.extend_from_slice(b"-ERR ");
    if let Some(code) = code {
        out.push(b'[');
        out.extend_from_slice(code.as_str().as_bytes());
        out.extend_from_slice(b"] ");
    }
    out.extend_from_slice(text.as_bytes());
    out.extend_from_slice(b"\r\n");
}

/// `+OK count size` (`STAT`).
pub fn stat(out: &mut Vec<u8>, count: u64, size: u64) {
    let _ = write!(out, "+OK {count} {size}\r\n");
}

/// `+OK msg size` (`LIST msg`).
pub fn scan_listing(out: &mut Vec<u8>, msg: u32, size: u64) {
    let _ = write!(out, "+OK {msg} {size}\r\n");
}

/// `+OK msg uidvalidity.uid` (`UIDL msg`).
pub fn unique_id(out: &mut Vec<u8>, msg: u32, uid_validity: u32, uid: u32) {
    let _ = write!(out, "+OK {msg} {uid_validity}.{uid}\r\n");
}

/// Première ligne d'une liste (`LIST`, `UIDL`) : `+OK count messages`.
pub fn list_start(out: &mut Vec<u8>, count: u64) {
    let _ = write!(out, "+OK {count} messages\r\n");
}

/// Ligne d'une liste de `LIST` : `msg size`.
pub fn scan_line(out: &mut Vec<u8>, msg: u32, size: u64) {
    let _ = write!(out, "{msg} {size}\r\n");
}

/// Ligne d'une liste de `UIDL` : `msg uidvalidity.uid` (RFC 1939 §7 : 1 à 70 caractères de
/// 0x21 à 0x7E, stables d'une session à l'autre).
pub fn unique_id_line(out: &mut Vec<u8>, msg: u32, uid_validity: u32, uid: u32) {
    let _ = write!(out, "{msg} {uid_validity}.{uid}\r\n");
}

/// Fin d'une réponse sur plusieurs lignes : `.`.
pub fn end(out: &mut Vec<u8>) {
    out.extend_from_slice(b".\r\n");
}

/// Première ligne de `RETR` : `+OK size octets` (taille rangée, avant bourrage).
pub fn message_start(out: &mut Vec<u8>, size: u64) {
    let _ = write!(out, "+OK {size} octets\r\n");
}

/// Capacités annoncées par `CAPA` (RFC 2449 §5), selon l'état de la session.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Capabilities {
    /// `STLS` offert (écoute `starttls`, connexion en clair).
    pub stls: bool,
    /// Authentification offerte (`USER`, `SASL PLAIN`) : sous TLS, avant l'authentification.
    pub authentication: bool,
}

impl Capabilities {
    /// `+OK`, les capacités, puis `.`.
    pub fn write(&self, out: &mut Vec<u8>) {
        out.extend_from_slice(b"+OK Capability list follows\r\n");
        if self.authentication {
            out.extend_from_slice(b"USER\r\nSASL PLAIN\r\n");
        }
        if self.stls {
            out.extend_from_slice(b"STLS\r\n");
        }
        for capability in [
            "TOP",
            "UIDL",
            "RESP-CODES",
            "AUTH-RESP-CODE",
            "PIPELINING",
            "UTF8",
        ] {
            out.extend_from_slice(capability.as_bytes());
            out.extend_from_slice(b"\r\n");
        }
        end(out);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(write: impl FnOnce(&mut Vec<u8>)) -> String {
        let mut out = Vec::new();
        write(&mut out);
        String::from_utf8(out).unwrap_or_default()
    }

    #[test]
    fn responses_are_written_as_the_rfc_shows() {
        assert_eq!(text(|out| ok(out, "Ready.")), "+OK Ready.\r\n");
        assert_eq!(text(|out| ok(out, "")), "+OK\r\n");
        assert_eq!(
            text(|out| err(out, Some(ResponseCode::SysTemp), "Try later.")),
            "-ERR [SYS/TEMP] Try later.\r\n"
        );
        assert_eq!(text(|out| err(out, None, "No.")), "-ERR No.\r\n");
        assert_eq!(text(|out| stat(out, 2, 320)), "+OK 2 320\r\n");
        assert_eq!(text(|out| scan_listing(out, 2, 200)), "+OK 2 200\r\n");
        assert_eq!(text(|out| unique_id(out, 2, 7, 9)), "+OK 2 7.9\r\n");
        assert_eq!(
            text(|out| {
                list_start(out, 2);
                unique_id_line(out, 1, 7, 1);
                unique_id_line(out, 2, 7, 11);
                end(out);
            }),
            "+OK 2 messages\r\n1 7.1\r\n2 7.11\r\n.\r\n"
        );
        assert_eq!(text(|out| message_start(out, 120)), "+OK 120 octets\r\n");
        assert_eq!(text(|out| scan_line(out, 3, 5)), "3 5\r\n");
        assert_eq!(ResponseCode::InUse.as_str(), "IN-USE");
        assert_eq!(ResponseCode::Auth.as_str(), "AUTH");
        assert_eq!(ResponseCode::SysPerm.as_str(), "SYS/PERM");
    }

    #[test]
    fn capabilities_follow_the_state() {
        let before_tls = text(|out| {
            Capabilities {
                stls: true,
                authentication: false,
            }
            .write(out)
        });
        assert!(before_tls.contains("STLS\r\n") && !before_tls.contains("USER"));
        assert!(!before_tls.contains("SASL"));
        let after_tls = text(|out| {
            Capabilities {
                stls: false,
                authentication: true,
            }
            .write(out)
        });
        assert!(after_tls.starts_with("+OK Capability list follows\r\nUSER\r\nSASL PLAIN\r\n"));
        assert!(after_tls.ends_with("UTF8\r\n.\r\n"));
        assert!(!after_tls.contains("STLS") && !after_tls.contains("IMPLEMENTATION"));
        assert!(after_tls.contains("RESP-CODES\r\nAUTH-RESP-CODE\r\nPIPELINING\r\n"));
    }
}
