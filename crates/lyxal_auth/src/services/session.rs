//! Contrôle d'un jeton d'accès, pour les hôtes qui n'ouvrent pas eux-mêmes de session.

use super::keys::SigningKeyService;
use super::tokens::{token_slot, verify_access_token};
use crate::error::AuthResult;
use crate::models::{SessionCaller, SessionCheckParams};
use crate::store::AuthStore;
use lyxal_crypto::{KeyResolver, SecretString};
use std::sync::Arc;

/// Identifie l'appelant d'un jeton d'accès, sur la session système de l'hôte.
pub struct SessionVerifier<R: KeyResolver> {
    store: AuthStore,
    keys: Arc<SigningKeyService<R>>,
    namespace: String,
    database: String,
}

impl<R: KeyResolver + 'static> SessionVerifier<R> {
    /// Jetons émis pour `namespace` et `database`.
    pub fn new(
        store: AuthStore,
        keys: Arc<SigningKeyService<R>>,
        namespace: String,
        database: String,
    ) -> Self {
        Self {
            store,
            keys,
            namespace,
            database,
        }
    }

    /// Signature et validité vérifiées avec la clé de l'emplacement du jeton, puis session contrôlée
    /// par la base (`fn::auth_session_check` : révocation, expiration, sujet, version des droits).
    pub async fn authenticate(&self, token: &SecretString) -> AuthResult<SessionCaller> {
        let slot = token_slot(token)?;
        let key = self.keys.verification_key(&slot).await?;
        let claims = verify_access_token(&key, token, &self.namespace, &self.database)?;
        let params = SessionCheckParams {
            session: claims.session,
            pv: claims.pv,
        };
        Ok(self.store.session_check(params).await?)
    }
}
