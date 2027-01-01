//! Les trois régimes de destination (décision L5).
//!
//! | Régime | Qui choisit l'hôte | Contrôles |
//! | :--- | :--- | :--- |
//! | [`Destination::Fixed`] | Le code ([`FixedUrl`]) | HTTPS ; boucle locale en HTTP seulement par [`FixedUrl::local`] (essais) |
//! | [`Destination::Declared`] | La définition d'un connecteur (liste d'hôtes) | HTTPS, hôte dans la liste, résolution vérifiée et épinglée |
//! | [`Destination::UserChosen`] | Une personne (ou un navigateur) | HTTPS, hôte accepté par la règle du service et la liste de l'installation, résolution vérifiée et épinglée |
//!
//! Pour les deux derniers : ni identifiants ni adresse IP littérale dans l'adresse ; nom **résolu
//! à chaque appel** et **toutes** les adresses obtenues vérifiées par [`forbidden_ip`] ;
//! connexion faite **à l'adresse vérifiée** (aucune seconde résolution, pas de « rebinding »),
//! sans mandataire. Une adresse n'apparaît jamais dans une erreur ni un journal.

use reqwest::Url;
use std::fmt;
use std::net::IpAddr;
use std::ops::Deref;

use crate::error::OutboundError;

/// Adresse fixée dans le code : HTTPS, ou HTTP sur la boucle locale (essais seulement). Les
/// segments de chemin et paramètres ajoutés ne changent jamais l'hôte. Lecture seule par
/// `Deref<Target = Url>` ; `Debug` ne montre que le schéma et l'hôte (un segment peut porter un
/// secret : jeton d'appareil, identifiant de compte).
#[derive(Clone, PartialEq, Eq)]
pub struct FixedUrl {
    url: Url,
    local: bool,
}

impl fmt::Debug for FixedUrl {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("FixedUrl")
            .field("scheme", &self.url.scheme())
            .field("host", &self.url.host_str())
            .finish_non_exhaustive()
    }
}

impl Deref for FixedUrl {
    type Target = Url;

    fn deref(&self) -> &Url {
        &self.url
    }
}

/// Hôte de boucle locale (`localhost` ou adresse de boucle locale).
fn loopback_host(url: &Url) -> bool {
    match url.host_str() {
        Some("localhost") => true,
        Some(host) => host
            .trim_start_matches('[')
            .trim_end_matches(']')
            .parse::<IpAddr>()
            .is_ok_and(|ip| ip.is_loopback()),
        None => false,
    }
}

impl FixedUrl {
    /// Adresse de production, constante du code : HTTPS, hôte présent, sans identifiants.
    pub fn production(url: &str) -> Result<Self, OutboundError> {
        let url = Url::parse(url).map_err(|_| OutboundError::invalid("adresse fixe illisible"))?;
        if url.scheme() != "https" {
            return Err(OutboundError::forbidden("HTTPS seulement"));
        }
        if url.host_str().is_none_or(str::is_empty) {
            return Err(OutboundError::invalid("hôte absent"));
        }
        if !url.username().is_empty() || url.password().is_some() {
            return Err(OutboundError::forbidden("identifiants dans l'adresse"));
        }
        Ok(Self { url, local: false })
    }

    /// Réservé aux essais : faux service sur la boucle locale, en HTTP (`http://127.0.0.1:<port>`,
    /// `http://[::1]:<port>`, `http://localhost:<port>`). Toute autre adresse est refusée.
    pub fn local(url: &str) -> Result<Self, OutboundError> {
        let url = Url::parse(url).map_err(|_| OutboundError::invalid("adresse fixe illisible"))?;
        if url.scheme() != "http" || !loopback_host(&url) {
            return Err(OutboundError::forbidden(
                "faux service : http://127.0.0.1 seulement",
            ));
        }
        Ok(Self { url, local: true })
    }

    /// Adresse de la boucle locale des essais.
    pub fn is_local(&self) -> bool {
        self.local
    }

    /// Même adresse, segments ajoutés au chemin (chacun encodé ; un dernier segment vide est
    /// retiré d'abord) : un domaine Mailgun, un compte Twilio, un projet FCM ne sont que des
    /// segments, jamais l'hôte.
    pub fn with_segments(&self, segments: &[&str]) -> Result<Self, OutboundError> {
        let mut url = self.url.clone();
        url.path_segments_mut()
            .map_err(|_| OutboundError::invalid("adresse fixe sans chemin"))?
            .pop_if_empty()
            .extend(segments);
        Ok(Self {
            url,
            local: self.local,
        })
    }

    /// Même adresse, paramètres ajoutés (encodés).
    pub fn with_query(&self, pairs: &[(&str, &str)]) -> Self {
        let mut url = self.url.clone();
        if !pairs.is_empty() {
            let mut query = url.query_pairs_mut();
            for (name, value) in pairs {
                query.append_pair(name, value);
            }
        }
        Self {
            url,
            local: self.local,
        }
    }
}

/// Hôtes acceptés pour une destination déclarée ou choisie par une personne.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HostRule<'a> {
    /// Hôtes listés : noms exacts et suffixes (avec leur point initial : `.webhook.office.com`).
    Listed {
        /// Noms exacts (minuscules).
        exact: &'a [&'a str],
        /// Suffixes (minuscules, avec leur point initial).
        suffixes: &'a [&'a str],
    },
    /// Tout hôte public, dans la liste de l'installation si elle est réglée.
    AnyPublic,
}

impl HostRule<'_> {
    /// L'hôte (en minuscules) est-il accepté ? `allowed_hosts` : liste de l'installation
    /// (vide : aucune restriction), lue pour [`HostRule::AnyPublic`] seulement.
    pub fn accepts(&self, host: &str, allowed_hosts: &[String]) -> bool {
        match self {
            Self::Listed { exact, suffixes } => {
                exact.contains(&host) || suffixes.iter().any(|suffix| host.ends_with(suffix))
            }
            Self::AnyPublic => {
                allowed_hosts.is_empty() || allowed_hosts.iter().any(|allowed| allowed == host)
            }
        }
    }

    /// Contrôle une adresse sans l'appeler, comme le ferait un envoi en [`Destination::UserChosen`]
    /// (HTTPS, ni identifiants ni adresse IP, hôte accepté), sauf la résolution du nom ; rend
    /// l'adresse lue.
    ///
    /// # Errors
    ///
    /// `Failure::Forbidden`, sans l'adresse.
    pub fn check(&self, url: &str, allowed_hosts: &[String]) -> Result<Url, OutboundError> {
        vet(url, *self, allowed_hosts).map(|vetted| vetted.url)
    }
}

/// Destination d'un appel.
#[derive(Clone, Copy)]
pub enum Destination<'a> {
    /// Adresse fixée dans le code.
    Fixed(&'a FixedUrl),
    /// Adresse construite depuis la définition d'un connecteur : l'hôte doit être dans la liste
    /// déclarée ([`HostRule::Listed`] ; [`HostRule::AnyPublic`] est refusé).
    Declared {
        /// Adresse complète (secret possible : jamais journalisée).
        url: &'a str,
        /// Hôtes déclarés par la définition.
        hosts: HostRule<'a>,
    },
    /// Adresse choisie par une personne (messagerie, adresse web, service Web Push d'un
    /// navigateur, HTTP générique).
    UserChosen {
        /// Adresse complète (secret possible : jamais journalisée).
        url: &'a str,
        /// Hôtes acceptés pour ce service.
        hosts: HostRule<'a>,
        /// Liste d'hôtes de l'installation (vide : tout hôte public).
        allowed_hosts: &'a [String],
    },
}

impl fmt::Debug for Destination<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Jamais l'adresse : elle peut porter un secret
        f.write_str(match self {
            Self::Fixed(_) => "Destination::Fixed",
            Self::Declared { .. } => "Destination::Declared",
            Self::UserChosen { .. } => "Destination::UserChosen",
        })
    }
}

/// Adresse vérifiée avant résolution : hôte en minuscules et port.
pub(crate) struct VettedUrl {
    pub(crate) url: Url,
    pub(crate) host: String,
    pub(crate) port: u16,
}

/// Contrôles d'une adresse déclarée ou choisie, avant toute résolution : HTTPS, ni identifiants
/// ni adresse IP, hôte accepté. Les détails sont ceux de `lyxal_notification` (décision E3).
pub(crate) fn vet(
    url: &str,
    rule: HostRule<'_>,
    allowed_hosts: &[String],
) -> Result<VettedUrl, OutboundError> {
    let target = Url::parse(url).map_err(|_| OutboundError::forbidden("adresse illisible"))?;
    if target.scheme() != "https" {
        return Err(OutboundError::forbidden("HTTPS seulement"));
    }
    if !target.username().is_empty() || target.password().is_some() {
        return Err(OutboundError::forbidden("identifiants dans l'adresse"));
    }
    let host = target
        .host_str()
        .filter(|host| !host.is_empty())
        .ok_or_else(|| OutboundError::forbidden("hôte absent"))?
        .to_ascii_lowercase();
    if host
        .trim_start_matches('[')
        .trim_end_matches(']')
        .parse::<IpAddr>()
        .is_ok()
    {
        return Err(OutboundError::forbidden("adresse IP littérale"));
    }
    if !rule.accepts(&host, allowed_hosts) {
        return Err(OutboundError::forbidden(
            "hôte non autorisé pour ce service",
        ));
    }
    let port = target.port_or_known_default().unwrap_or(443);
    Ok(VettedUrl {
        url: target,
        host,
        port,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn host_rules() {
        let slack = HostRule::Listed {
            exact: &["hooks.slack.com"],
            suffixes: &[],
        };
        assert!(slack.accepts("hooks.slack.com", &[]));
        assert!(!slack.accepts("hooks.slack.com.pirate.test", &[]));
        let teams = HostRule::Listed {
            exact: &[],
            suffixes: &[".webhook.office.com"],
        };
        assert!(teams.accepts("alpha.webhook.office.com", &[]));
        assert!(!teams.accepts("webhook.office.com.pirate.test", &[]));
        assert!(HostRule::AnyPublic.accepts("crm.exemple.fr", &[]));
        let allowed = vec!["hooks.exemple.fr".to_string()];
        assert!(HostRule::AnyPublic.accepts("hooks.exemple.fr", &allowed));
        assert!(!HostRule::AnyPublic.accepts("crm.exemple.fr", &allowed));
        // La même règle, adresse entière, sans appel
        assert!(slack.check("https://hooks.slack.com/a", &[]).is_ok());
        for url in [
            "http://hooks.slack.com/a",
            "https://moi@hooks.slack.com/a",
            "https://x.test/a",
        ] {
            let refused = slack.check(url, &[]).unwrap_err();
            assert_eq!(refused.failure, crate::Failure::Forbidden, "{url}");
            assert!(!format!("{refused:?} {refused}").contains(url));
        }
    }

    #[test]
    fn urls_are_vetted_in_order() {
        for (url, detail) in [
            ("pas une adresse", "adresse illisible"),
            ("http://crm.exemple.fr/x", "HTTPS seulement"),
            (
                "https://a:b@crm.exemple.fr/x",
                "identifiants dans l'adresse",
            ),
            ("https://10.0.0.5/x", "adresse IP littérale"),
            ("https://[fd00::1]/x", "adresse IP littérale"),
        ] {
            let error = vet(url, HostRule::AnyPublic, &[]).err().expect(url);
            assert_eq!(error.detail, detail, "{url}");
            assert_eq!(error.class(), crate::ErrorClass::Forbidden);
        }
        let vetted = vet("https://Hooks.Exemple.fr:8443/x", HostRule::AnyPublic, &[]).expect("ok");
        assert_eq!(
            (vetted.host.as_str(), vetted.port),
            ("hooks.exemple.fr", 8443)
        );
    }

    #[test]
    fn fixed_urls_are_https_or_local_and_keep_their_host() {
        let fixed = FixedUrl::production("https://api.exemple.fr/v3/").expect("adresse");
        assert!(!fixed.is_local());
        let longer = fixed
            .with_segments(&["exemple.fr/../x", "messages"])
            .expect("segments");
        assert_eq!(longer.host_str(), Some("api.exemple.fr"));
        assert_eq!(longer.path(), "/v3/exemple.fr%2F..%2Fx/messages");
        assert_eq!(fixed.with_query(&[("page", "2")]).query(), Some("page=2"));
        assert!(!format!("{longer:?}").contains("messages"));
        for refused in [
            "http://api.exemple.fr",
            "https://u:p@api.exemple.fr",
            "pas une adresse",
        ] {
            assert!(FixedUrl::production(refused).is_err(), "{refused}");
        }
        assert!(FixedUrl::local("http://127.0.0.1:8080").is_ok_and(|u| u.is_local()));
        assert!(FixedUrl::local("http://[::1]:8080").is_ok());
        assert!(FixedUrl::local("http://localhost:8080/").is_ok());
        for refused in [
            "https://127.0.0.1:8080",
            "http://10.0.0.1",
            "http://api.exemple.fr",
            "pas une adresse",
        ] {
            assert!(FixedUrl::local(refused).is_err(), "{refused}");
        }
    }
}
