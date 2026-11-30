//! Adresses fixes des points OAuth (autorisation, jeton, révocation) déclarés par les données
//! d'un connecteur : elles viennent d'une version contrôlée et publiée, jamais d'une personne, et
//! sont appelées par `lyxal_outbound` en régime fixe (HTTPS seulement, aucune redirection).
//! Les essais remplacent l'hôte déclaré par un faux service sur la boucle locale
//! ([`Endpoints::local`]), comme `lyxal_infra` et `lyxal_notification`.

use lyxal_outbound::{FixedUrl, Url};

use crate::error::{ConnectError, ConnectResult, DEFINITION_INVALID};

/// Façon de transformer une adresse déclarée en adresse appelée.
#[derive(Debug, Clone)]
pub struct Endpoints {
    local: Option<String>,
}

impl Endpoints {
    /// Production : l'adresse déclarée, en HTTPS.
    pub fn production() -> Self {
        Self { local: None }
    }

    /// Essais : chaque adresse déclarée est appelée sur le faux service `base`
    /// (`http://127.0.0.1:<port>`), même chemin et mêmes paramètres.
    pub fn local(base: impl Into<String>) -> Self {
        Self {
            local: Some(base.into()),
        }
    }

    /// Adresse appelée pour l'adresse `declared` des données d'un connecteur.
    pub fn fixed(&self, declared: &str) -> ConnectResult<FixedUrl> {
        let invalid = |detail: &str| {
            ConnectError::refused(DEFINITION_INVALID, format!("adresse OAuth : {detail}"))
        };
        match &self.local {
            None => FixedUrl::production(declared).map_err(|error| invalid(error.detail)),
            Some(base) => {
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
}
