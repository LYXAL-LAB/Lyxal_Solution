// SPDX-License-Identifier: AGPL-3.0-only

//! Lecture SASL commune aux protocoles du courrier (lot 8, plan §4.2) : éléments de l'échange
//! (réponse initiale ou ligne de continuation, Base64, annulation `*`) et mécanisme `PLAIN`
//! (RFC 4616).
//!
//! Sorti de `smtp::auth` (lot 6) pour servir aussi `AUTHENTICATE PLAIN` d'IMAP (réponse
//! initiale de `SASL-IR`, RFC 4959, ou ligne envoyée après la continuation `+`) : **une seule**
//! lecture de `PLAIN` dans le crate. Les réponses propres à chaque protocole (codes SMTP, états
//! IMAP) restent dans leur module ; ici, aucune réponse n'est écrite.
//!
//! Écrit pour Lyxal OS sur le modèle de Stalwart (`smtp-proto`, `smtp/src/inbound/auth.rs`) et
//! de Mox (`smtpserver/server.go`, `imapserver/server.go`, `cmdAuthenticate`), voir
//! `SOURCES.md`. Le module ne vérifie aucun mot de passe : la vérification appartient à
//! `lyxal_mail` (mots de passe d'application de `lyxal_auth`).
//!
//! **Secrets** : les données reçues et le mot de passe sont gardés dans des tampons effacés à
//! leur libération ([`SaslData`], [`Credentials`]) et n'apparaissent jamais dans un `Debug`.

use std::fmt;

use base64::alphabet;
use base64::engine::{DecodePaddingMode, GeneralPurpose, GeneralPurposeConfig};
use base64::Engine as _;
use zeroize::Zeroizing;

/// Longueur maximale d'un élément Base64 de l'échange (réponse initiale ou ligne), en octets
/// encodés.
pub const MAX_SASL_ELEMENT_BYTES: usize = 1_024;

/// Longueur maximale d'un nom de mécanisme SASL (RFC 4422 §3.1 : 20 caractères).
pub const MAX_MECHANISM_BYTES: usize = 20;

/// Longueur maximale d'un identifiant (`authcid`, `authzid`), en octets (RFC 4616 §2).
pub const MAX_IDENTITY_BYTES: usize = 255;

/// Base64 standard, remplissage `=` facultatif à la lecture (logiciels réels).
const BASE64_LENIENT: GeneralPurpose = GeneralPurpose::new(
    &alphabet::STANDARD,
    GeneralPurposeConfig::new().with_decode_padding_mode(DecodePaddingMode::Indifferent),
);

/// Données SASL reçues (réponse initiale ou ligne de l'échange), telles que reçues, sans
/// CRLF. Effacées à leur libération ; jamais affichées.
#[derive(Clone, PartialEq, Eq)]
pub struct SaslData(Zeroizing<Vec<u8>>);

impl SaslData {
    /// Données reçues.
    pub fn new(bytes: Vec<u8>) -> Self {
        Self(Zeroizing::new(bytes))
    }

    /// Octets reçus.
    pub fn as_bytes(&self) -> &[u8] {
        &self.0
    }

    /// Vrai pour `*` : le client annule l'échange (RFC 4954 §4, RFC 9051 §6.2.2).
    pub fn is_cancel(&self) -> bool {
        self.0.as_slice() == b"*"
    }
}

impl fmt::Debug for SaslData {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SaslData([REDACTED])")
    }
}

/// Identifiant et mot de passe lus. Le mot de passe est effacé à la libération et masqué dans
/// le `Debug`.
#[derive(Clone, PartialEq, Eq)]
pub struct Credentials {
    authcid: String,
    password: Zeroizing<Vec<u8>>,
}

impl Credentials {
    /// Identifiant et mot de passe déjà lus par le protocole (`LOGIN` d'IMAP, `AUTH LOGIN` de
    /// SMTP) ; mêmes contrôles que `PLAIN` : identifiant non vide, UTF-8, sans caractère de
    /// commande, 255 octets au plus ; mot de passe non vide, sans octet nul.
    pub fn new(authcid: &[u8], password: Zeroizing<Vec<u8>>) -> Result<Self, SaslError> {
        let authcid = utf8_identity(authcid)?;
        if password.is_empty() || password.contains(&0) {
            return Err(SaslError::Malformed);
        }
        Ok(Self { authcid, password })
    }

    /// Identifiant d'authentification (`authcid`), UTF-8, tel que reçu.
    pub fn authcid(&self) -> &str {
        &self.authcid
    }

    /// Mot de passe, tel que reçu (octets).
    pub fn password(&self) -> &[u8] {
        &self.password
    }
}

impl fmt::Debug for Credentials {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Credentials")
            .field("authcid", &self.authcid)
            .field("password", &"[REDACTED]")
            .finish()
    }
}

/// Élément SASL refusé. Aucune donnée du client n'y figure.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum SaslError {
    /// Le client a annulé l'échange (`*`).
    #[error("échange SASL annulé")]
    Cancelled,
    /// Élément Base64 plus long que [`MAX_SASL_ELEMENT_BYTES`].
    #[error("élément SASL trop long")]
    TooLong,
    /// Élément qui n'est pas du Base64 valide.
    #[error("Base64 invalide")]
    InvalidBase64,
    /// Contenu décodé mal formé (champs `PLAIN`, identifiant vide ou en UTF-8 invalide, mot de
    /// passe vide).
    #[error("réponse SASL mal formée")]
    Malformed,
    /// `authzid` non vide et différent de `authcid` : aucune connexion « au nom de ».
    #[error("identité d'autorisation refusée")]
    AuthzidRefused,
}

/// Décode un élément de l'échange (réponse initiale ou ligne) : `*` annule, `=` seul est la
/// réponse vide (RFC 4954 §4, RFC 4959 §3), sinon Base64. Le résultat est effacé à sa
/// libération.
pub fn decode_element(element: &SaslData) -> Result<Zeroizing<Vec<u8>>, SaslError> {
    if element.is_cancel() {
        return Err(SaslError::Cancelled);
    }
    let encoded = element.as_bytes();
    if encoded.len() > MAX_SASL_ELEMENT_BYTES {
        return Err(SaslError::TooLong);
    }
    if encoded == b"=" {
        return Ok(Zeroizing::new(Vec::new()));
    }
    let mut decoded = Zeroizing::new(Vec::with_capacity(encoded.len() / 4 * 3 + 3));
    BASE64_LENIENT
        .decode_vec(encoded, &mut decoded)
        .map_err(|_| SaslError::InvalidBase64)?;
    Ok(decoded)
}

/// Lit une réponse `PLAIN` encodée (réponse initiale ou ligne de continuation) : décodage par
/// [`decode_element`], puis [`parse_plain`]. Une réponse vide est mal formée (`PLAIN` n'a pas
/// de défi : la réponse porte tout l'échange).
pub fn read_plain(element: &SaslData) -> Result<Credentials, SaslError> {
    let decoded = decode_element(element)?;
    parse_plain(&decoded)
}

/// `message = [authzid] UTF8NUL authcid UTF8NUL passwd` (RFC 4616 §2). Un `authzid` non vide
/// doit être égal à `authcid` (aucune connexion « au nom de », plan du lot 6 §3.2).
pub fn parse_plain(message: &[u8]) -> Result<Credentials, SaslError> {
    let mut fields = message.splitn(3, |&b| b == 0);
    let (Some(authzid), Some(authcid), Some(password)) =
        (fields.next(), fields.next(), fields.next())
    else {
        return Err(SaslError::Malformed);
    };
    let credentials = Credentials::new(authcid, Zeroizing::new(password.to_vec()))?;
    if !authzid.is_empty() {
        let authzid = std::str::from_utf8(authzid).map_err(|_| SaslError::Malformed)?;
        if authzid != credentials.authcid {
            return Err(SaslError::AuthzidRefused);
        }
    }
    Ok(credentials)
}

/// Identifiant non vide, UTF-8 valide, sans octet nul ni caractère de commande,
/// [`MAX_IDENTITY_BYTES`] octets au plus (RFC 4616 §2).
pub fn utf8_identity(bytes: &[u8]) -> Result<String, SaslError> {
    let text = std::str::from_utf8(bytes).map_err(|_| SaslError::Malformed)?;
    if text.is_empty() || text.len() > MAX_IDENTITY_BYTES || text.chars().any(char::is_control) {
        return Err(SaslError::Malformed);
    }
    Ok(text.to_owned())
}
