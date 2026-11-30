// SPDX-License-Identifier: AGPL-3.0-only

//! `AUTH` côté serveur (RFC 4954) : mécanismes `PLAIN` (RFC 4616) et `LOGIN`
//! (`draft-murchison-sasl-login`, demandé par d'anciens logiciels Outlook).
//!
//! Écrit pour Lyxal OS sur le modèle de Stalwart (`smtp-proto`, `request/parser.rs` :
//! commande `AUTH` et réponse initiale ; `smtp/src/inbound/auth.rs` : échange par mécanisme) et
//! de Mox (`smtpserver/server.go`, `cmdAuth` : réponse initiale `=`, annulation `*`). Le module
//! ne vérifie aucun mot de passe : il rend l'identifiant et le mot de passe lus, la vérification
//! appartient à `lyxal_mail` (mots de passe d'application de `lyxal_auth`).
//!
//! Déroulé côté session :
//!
//! 1. [`Request::Auth`](super::Request::Auth) lu par [`super::CommandReceiver::ingest`] ;
//! 2. [`AuthExchange::start`] avec le mécanisme et la réponse initiale ;
//! 3. tant qu'il rend [`AuthStep::Challenge`] : la session envoie le défi `334`, lit la ligne
//!    suivante par [`super::CommandReceiver::ingest_line`], puis [`AuthExchange::step`] ;
//! 4. [`AuthStep::Credentials`] : identifiant et mot de passe ; une [`AuthError`] donne la
//!    réponse par [`AuthError::response`] et termine l'échange.
//!
//! **Secrets** : la lecture des éléments de l'échange, de `PLAIN` et des identifiants est celle
//! du module commun [`crate::sasl`] (tampons effacés, `Debug` masqué) ; ce module n'ajoute que
//! le mécanisme `LOGIN` et les réponses SMTP.

use crate::sasl::{self, Credentials, SaslData, SaslError};

use super::response::{EnhancedStatus, Response};

/// Défi `LOGIN` « Username: » en Base64.
const LOGIN_USERNAME: &str = "VXNlcm5hbWU6";
/// Défi `LOGIN` « Password: » en Base64.
const LOGIN_PASSWORD: &str = "UGFzc3dvcmQ6";

/// Mécanisme pris en charge.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SaslMechanism {
    /// `PLAIN` (RFC 4616).
    Plain,
    /// `LOGIN` (`draft-murchison-sasl-login`).
    Login,
}

impl SaslMechanism {
    /// Mécanisme nommé, sans égard à la casse ; `None` s'il n'est pas pris en charge.
    pub fn from_name(name: &str) -> Option<Self> {
        if name.eq_ignore_ascii_case("PLAIN") {
            Some(Self::Plain)
        } else if name.eq_ignore_ascii_case("LOGIN") {
            Some(Self::Login)
        } else {
            None
        }
    }

    /// Nom du mécanisme, en capitales.
    pub const fn name(&self) -> &'static str {
        match self {
            Self::Plain => "PLAIN",
            Self::Login => "LOGIN",
        }
    }
}

/// Étape suivante de l'échange.
#[derive(Debug, PartialEq, Eq)]
pub enum AuthStep {
    /// Défi `334` à envoyer ; la ligne suivante du client est la réponse.
    Challenge(Response),
    /// Échange terminé : identifiant et mot de passe à vérifier.
    Credentials(Credentials),
}

/// Échange refusé. Aucune donnée du client n'y figure.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum AuthError {
    /// Mécanisme inconnu ou non pris en charge.
    #[error("mécanisme SASL non pris en charge")]
    UnsupportedMechanism,
    /// Le client a annulé l'échange (`*`).
    #[error("échange SASL annulé")]
    Cancelled,
    /// Élément Base64 plus long que [`crate::sasl::MAX_SASL_ELEMENT_BYTES`].
    #[error("élément SASL trop long")]
    TooLong,
    /// Élément qui n'est pas du Base64 valide.
    #[error("Base64 invalide")]
    InvalidBase64,
    /// Contenu décodé mal formé (champs `PLAIN`, identifiant vide ou en UTF-8 invalide, mot de
    /// passe vide, réponse initiale vide).
    #[error("réponse SASL mal formée")]
    Malformed,
    /// `authzid` non vide et différent de `authcid` : aucune connexion « au nom de ».
    #[error("identité d'autorisation refusée")]
    AuthzidRefused,
    /// Échange déjà terminé.
    #[error("échange SASL terminé")]
    Finished,
}

impl From<SaslError> for AuthError {
    fn from(error: SaslError) -> Self {
        match error {
            SaslError::Cancelled => Self::Cancelled,
            SaslError::TooLong => Self::TooLong,
            SaslError::InvalidBase64 => Self::InvalidBase64,
            SaslError::Malformed => Self::Malformed,
            SaslError::AuthzidRefused => Self::AuthzidRefused,
        }
    }
}

impl AuthError {
    /// Réponse normalisée (RFC 4954 §4, §6), sans donnée du client.
    pub fn response(&self) -> Response {
        let (code, class, subject, detail, text) = match self {
            Self::UnsupportedMechanism => (504, 5, 5, 4, "Unrecognized authentication type"),
            Self::Cancelled => (501, 5, 0, 0, "Authentication cancelled"),
            Self::TooLong => (500, 5, 5, 6, "Authentication exchange line is too long"),
            Self::InvalidBase64 => (501, 5, 5, 2, "Cannot decode response"),
            Self::Malformed => (501, 5, 5, 2, "Malformed authentication response"),
            Self::AuthzidRefused => (535, 5, 7, 8, "Authentication credentials invalid"),
            Self::Finished => (503, 5, 5, 1, "Authentication already completed"),
        };
        Response::fixed(code, EnhancedStatus::known(class, subject, detail), text)
    }
}

#[derive(Debug)]
enum State {
    /// `PLAIN` sans réponse initiale : la réponse complète est attendue.
    Plain,
    /// `LOGIN` : identifiant attendu.
    LoginUsername,
    /// `LOGIN` : mot de passe attendu.
    LoginPassword { authcid: String },
    /// Terminé (succès ou refus).
    Done,
}

/// Échange `AUTH` d'une session.
#[derive(Debug)]
pub struct AuthExchange {
    state: State,
}

impl AuthExchange {
    /// Commence l'échange pour `mechanism` (nom tel que reçu) et la réponse initiale
    /// éventuelle (`=` : réponse vide).
    pub fn start(
        mechanism: &str,
        initial: Option<&SaslData>,
    ) -> Result<(Self, AuthStep), AuthError> {
        let mechanism =
            SaslMechanism::from_name(mechanism).ok_or(AuthError::UnsupportedMechanism)?;
        let mut exchange = Self {
            state: match mechanism {
                SaslMechanism::Plain => State::Plain,
                SaslMechanism::Login => State::LoginUsername,
            },
        };
        let step = match initial {
            Some(initial) => exchange.step(initial)?,
            None => exchange.challenge(),
        };
        Ok((exchange, step))
    }

    /// Traite une réponse du client (réponse initiale ou ligne lue après un défi).
    pub fn step(&mut self, response: &SaslData) -> Result<AuthStep, AuthError> {
        let state = std::mem::replace(&mut self.state, State::Done);
        if matches!(state, State::Done) {
            return Err(AuthError::Finished);
        }
        match state {
            State::Plain => Ok(AuthStep::Credentials(sasl::read_plain(response)?)),
            State::LoginUsername => {
                let decoded = sasl::decode_element(response)?;
                let authcid = sasl::utf8_identity(&decoded)?;
                self.state = State::LoginPassword { authcid };
                Ok(self.challenge())
            }
            State::LoginPassword { authcid } => {
                let password = sasl::decode_element(response)?;
                Ok(AuthStep::Credentials(Credentials::new(
                    authcid.as_bytes(),
                    password,
                )?))
            }
            State::Done => Err(AuthError::Finished),
        }
    }

    fn challenge(&self) -> AuthStep {
        let text = match self.state {
            State::LoginUsername => LOGIN_USERNAME,
            State::LoginPassword { .. } => LOGIN_PASSWORD,
            State::Plain | State::Done => "",
        };
        AuthStep::Challenge(Response::continuation(text))
    }
}
