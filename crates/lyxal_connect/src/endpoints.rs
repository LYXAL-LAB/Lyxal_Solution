//! Points OAuth (autorisation, jeton, révocation), en un seul endroit ([`Endpoints::oauth_point`],
//! [`Endpoints::authorize_endpoint`]) :
//!
//! * **déclarés** par les données d'un connecteur (gabarit rempli par les étiquettes, décision
//!   L42, hôte contrôlé contre les hôtes déclarés) : ils viennent d'une version contrôlée et
//!   publiée, jamais d'une personne, et sont appelés par `lyxal_outbound` en régime fixe (HTTPS
//!   seulement, aucune redirection). Les essais remplacent l'hôte déclaré par un faux service sur
//!   la boucle locale ([`Endpoints::local`]), comme `lyxal_infra` et `lyxal_notification`, ou
//!   gardent cet hôte, que leur résolveur mène au faux service ([`Endpoints::named`]) ;
//! * **saisis** par une personne (connecteur HTTP générique, application propre à une connexion,
//!   plan §5.2) : adresses déjà vérifiées en SurrealQL (HTTPS, hôtes permis par
//!   `http_allowed_hosts`, non refusés), appelées par `lyxal_outbound` en destination choisie
//!   ([`OAuthPoint::destination`] : seul leur hôte permis, résolution vérifiée et épinglée,
//!   réseaux internes refusés, aucune redirection). Jamais réécrites pour les essais : le
//!   résolveur des essais de `lyxal_outbound` mène leur hôte au faux service.

use lyxal_outbound::auth::oauth2::TokenError;
use lyxal_outbound::{Destination, ErrorClass, FixedUrl, HostRule, Url};
use serde_json::{Map, Value};
use std::fmt;

use crate::error::{ConnectError, ConnectResult, DEFINITION_INVALID};
use crate::models::HostList;

/// Point OAuth appelé (jeton, révocation).
pub enum OAuthPoint {
    /// Adresse déclarée par la version en service d'un connecteur.
    Fixed(FixedUrl),
    /// Adresse saisie par une personne, et son seul hôte permis.
    Chosen {
        /// Adresse (jamais journalisée).
        url: String,
        /// Hôte de l'adresse, seul permis.
        host: Vec<String>,
    },
}

impl fmt::Debug for OAuthPoint {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Jamais l'adresse
        f.write_str(match self {
            Self::Fixed(_) => "OAuthPoint::Fixed",
            Self::Chosen { .. } => "OAuthPoint::Chosen",
        })
    }
}

impl OAuthPoint {
    /// Destination de `lyxal_outbound` : régime fixe, ou destination choisie limitée à l'hôte de
    /// l'adresse saisie (contrôle SSRF complet).
    pub fn destination(&self) -> Destination<'_> {
        match self {
            Self::Fixed(url) => Destination::Fixed(url),
            Self::Chosen { url, host } => Destination::UserChosen {
                url,
                hosts: HostRule::AnyPublic,
                allowed_hosts: host,
            },
        }
    }
}

/// Échec d'une demande au point de jeton ou de révocation : destination refusée par le contrôle
/// de `lyxal_outbound` (adresse résolue interne, hôte non permis) en
/// `CONNECT_DESTINATION_FORBIDDEN`, rien n'étant parti ; sinon `code` (jamais le détail du
/// fournisseur ni l'adresse).
pub(crate) fn token_failure(error: &TokenError, code: &'static str, detail: &str) -> ConnectError {
    match error {
        TokenError::Transport(transport) if transport.class() == ErrorClass::Forbidden => {
            ConnectError::refused(
                crate::error::DESTINATION_FORBIDDEN,
                "point OAuth refusé par le contrôle de la destination",
            )
        }
        _ => ConnectError::refused(code, detail.to_string()),
    }
}

/// Adresse saisie : HTTPS, sans identifiants, avec un hôte (déjà vérifiée en SurrealQL ; refaite
/// ici avant tout usage).
fn chosen_url(url: &str) -> ConnectResult<Url> {
    let refused = |detail: &str| {
        ConnectError::refused(crate::error::DESTINATION_FORBIDDEN, detail.to_string())
    };
    let parsed = Url::parse(url).map_err(|_| refused("adresse OAuth saisie illisible"))?;
    if parsed.scheme() != "https" || !parsed.username().is_empty() || parsed.password().is_some() {
        return Err(refused("adresse OAuth saisie : HTTPS sans identifiants"));
    }
    if parsed.host_str().is_none_or(str::is_empty) {
        return Err(refused("adresse OAuth saisie sans hôte"));
    }
    Ok(parsed)
}

/// Façon de transformer une adresse déclarée en adresse appelée.
#[derive(Debug, Clone)]
pub struct Endpoints {
    mode: Mode,
}

#[derive(Debug, Clone)]
enum Mode {
    Production,
    Local(String),
    Named,
}

impl Endpoints {
    /// Production : l'adresse déclarée, en HTTPS.
    pub fn production() -> Self {
        Self {
            mode: Mode::Production,
        }
    }

    /// Essais : chaque adresse déclarée est appelée sur le faux service `base`
    /// (`http://127.0.0.1:<port>`), même chemin et mêmes paramètres.
    pub fn local(base: impl Into<String>) -> Self {
        Self {
            mode: Mode::Local(base.into()),
        }
    }

    /// Essais : chaque adresse déclarée garde son hôte et passe par le résolveur de noms
    /// (`StaticResolver` d'un client `for_local_tests`), qui la mène au faux service : l'hôte
    /// appelé (région, environnement de test) est alors reçu et contrôlé par l'essai.
    pub fn named() -> Self {
        Self { mode: Mode::Named }
    }

    /// Point OAuth appelé pour l'adresse `url` d'un moyen d'authentification : gabarit déclaré
    /// (`chosen` faux : étiquettes `values` remplacées, hôte contrôlé contre `hosts`, régime fixe)
    /// ou adresse saisie de l'application propre d'une connexion (`chosen` vrai : destination
    /// choisie limitée à son hôte).
    pub fn oauth_point(
        &self,
        url: &str,
        chosen: bool,
        values: &Map<String, Value>,
        hosts: &HostList,
    ) -> ConnectResult<OAuthPoint> {
        if chosen {
            let parsed = chosen_url(url)?;
            let host = parsed
                .host_str()
                .map(str::to_ascii_lowercase)
                .unwrap_or_default();
            return Ok(OAuthPoint::Chosen {
                url: parsed.to_string(),
                host: vec![host],
            });
        }
        let url = crate::address::resolve(url, values, hosts)?;
        if matches!(self.mode, Mode::Named) {
            return Ok(OAuthPoint::Chosen {
                host: vec![crate::address::host_of(&url)],
                url,
            });
        }
        Ok(OAuthPoint::Fixed(self.fixed(&url)?))
    }

    /// Adresse d'autorisation où envoyer le navigateur : gabarit déclaré rempli (hôte contrôlé ;
    /// faux service des essais) ou adresse saisie (`chosen`, HTTPS).
    pub fn authorize_endpoint(
        &self,
        url: &str,
        chosen: bool,
        values: &Map<String, Value>,
        hosts: &HostList,
    ) -> ConnectResult<Url> {
        if chosen {
            return chosen_url(url);
        }
        let fixed = self.fixed(&crate::address::resolve(url, values, hosts)?)?;
        Ok(Url::clone(&fixed))
    }

    /// Adresse appelée pour l'adresse `declared` des données d'un connecteur.
    pub fn fixed(&self, declared: &str) -> ConnectResult<FixedUrl> {
        let invalid = |detail: &str| {
            ConnectError::refused(DEFINITION_INVALID, format!("adresse OAuth : {detail}"))
        };
        match &self.mode {
            Mode::Production | Mode::Named => {
                FixedUrl::production(declared).map_err(|error| invalid(error.detail))
            }
            Mode::Local(base) => {
                let url = Url::parse(declared).map_err(|_| invalid("illisible"))?;
                let mut target = format!("{}{}", base.trim_end_matches('/'), url.path());
                if let Some(query) = url.query() {
                    target.push('?');
                    target.push_str(query);
                }
                FixedUrl::local(&target).map_err(|error| invalid(error.detail))
            }
        }
    }
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod tests {
    use super::*;

    #[test]
    fn declared_addresses_are_https_or_rewritten_for_tests() {
        let production = Endpoints::production();
        assert_eq!(
            production
                .fixed("https://echo.lyxal.test/oauth/token")
                .expect("adresse")
                .as_str(),
            "https://echo.lyxal.test/oauth/token"
        );
        assert!(production
            .fixed("http://echo.lyxal.test/oauth/token")
            .is_err());
        let local = Endpoints::local("http://127.0.0.1:4000");
        assert_eq!(
            local
                .fixed("https://echo.lyxal.test/oauth/token?a=1")
                .expect("adresse")
                .as_str(),
            "http://127.0.0.1:4000/oauth/token?a=1"
        );
    }

    #[test]
    fn a_closed_choice_leads_to_the_accounts_host_of_its_region() {
        let hosts = HostList {
            exact: vec![
                "comptes.exemple.com".into(),
                "comptes.exemple.com.au".into(),
            ],
            suffixes: Vec::new(),
        };
        for host in &hosts.exact {
            let values = serde_json::json!({ "region": { "comptes": host } });
            let point = Endpoints::production()
                .oauth_point(
                    "https://{region.comptes}/oauth/token",
                    false,
                    values.as_object().expect("objet"),
                    &hosts,
                )
                .expect("adresse");
            match point {
                OAuthPoint::Fixed(url) => {
                    assert_eq!(url.as_str(), format!("https://{host}/oauth/token"));
                }
                OAuthPoint::Chosen { .. } => unreachable!("adresse déclarée"),
            }
        }
    }

    #[test]
    fn chosen_addresses_keep_their_host_and_refuse_anything_but_https() {
        let local = Endpoints::local("http://127.0.0.1:4000");
        let point = local
            .oauth_point(
                "https://SSO.crm.exemple.test/oauth/token",
                true,
                &Map::new(),
                &HostList::default(),
            )
            .expect("adresse saisie");
        match &point {
            OAuthPoint::Chosen { url, host } => {
                assert_eq!(url, "https://sso.crm.exemple.test/oauth/token");
                assert_eq!(host, &["sso.crm.exemple.test".to_string()]);
            }
            OAuthPoint::Fixed(_) => unreachable!("jamais réécrite pour les essais"),
        }
        assert_eq!(format!("{point:?}"), "OAuthPoint::Chosen");
        assert!(matches!(
            point.destination(),
            Destination::UserChosen { .. }
        ));
        for refused in [
            "http://sso.crm.exemple.test/token",
            "https://a:b@sso.crm.exemple.test/token",
            "pas une adresse",
        ] {
            let error = local
                .oauth_point(refused, true, &Map::new(), &HostList::default())
                .expect_err(refused);
            assert_eq!(error.code(), "CONNECT_DESTINATION_FORBIDDEN", "{refused}");
        }
        assert_eq!(
            local
                .authorize_endpoint(
                    "https://sso.crm.exemple.test/authorize?x=1",
                    true,
                    &Map::new(),
                    &HostList::default()
                )
                .expect("adresse")
                .as_str(),
            "https://sso.crm.exemple.test/authorize?x=1"
        );
    }
}
