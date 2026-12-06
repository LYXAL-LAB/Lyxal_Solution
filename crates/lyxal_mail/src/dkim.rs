// SPDX-License-Identifier: AGPL-3.0-only

//! Signature DKIM des messages sortants (plan du lot 6, §9 ; décision E18).
//!
//! * [`DkimKeyCache`] : clés privées lues dans `lyxal_secrets` (organisation du domaine, chemin
//!   `mail/dkim/<domaine>/<sélecteur>`), gardées 10 minutes dans le nœud, 1 024 au plus ; une clé
//!   qui n'est plus `active` n'est jamais servie (état relu par `fn::mail_dkim_signers` à chaque
//!   message).
//! * [`sign_headers`] : en-têtes `DKIM-Signature` (`relaxed/relaxed`, `t=` posé, ni `x=`, ni
//!   `l=`, ni `i=`) sur la liste d'en-têtes de Mox (`mox-/config.go`) étendue, sur-signée ;
//!   octets signés et signature par `lyxal_crypto::dkim` (règle 13 du §11.3), écriture des
//!   balises et repliement ici.
//! * [`DkimProvisioner`] : tâche `mail.dkim_provision` (toutes les 10 minutes) : deux clés par
//!   domaine actif (RSA 2 048 bits, générée hors de la boucle asynchrone, et Ed25519), rangées
//!   par `export_pkcs8` dans `lyxal_secrets` seulement, fiche publique `pending` ; si l'hôte règle
//!   la publication DNS ([`DkimProvisioner::with_dns`]), enregistrements de chaque domaine (MX,
//!   SPF, DMARC, une clé DKIM par sélecteur publié) déclarés à `lyxal_infra` par son contrat
//!   public SurrealQL (`fn::mail_dns_sync`, `fn::mail_dns_declare`) ; activation quand
//!   `lyxal_infra` dit l'enregistrement publié, sinon quand le résolveur du nœud le montre.
//! * [`ReturnToken`] : jeton de l'adresse de retour `rp=<jeton>@<domaine>` (§11), 128 bits tirés
//!   par `OsRng`, base 32 de Crockford en minuscules.

use base64::engine::general_purpose::STANDARD;
use base64::Engine as _;
use lyxal_crypto::{
    DkimCanonicalization, DkimHeaderCanonicalizer, DkimSigningKey, Ed25519SigningKey,
    RsaModulusBits, RsaSigningKey,
};
use lyxal_secrets::models::{SecretCreateParams, Stage};
use lyxal_secrets::{ClientRead, ClientWrite, SecretsClient, SecretsStore};
use lyxal_surreal::ToSql;
use rand_core::{OsRng, RngCore};
use std::collections::HashMap;
use std::fmt;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use crate::auth::HeaderField;
use crate::dns::MailResolver;
use crate::error::{MailError, MailResult};
use crate::models::{
    DkimAlgorithm, DkimKeyActivateParams, DkimKeyCreateParams, DkimPendingParams, DkimSignerKey,
    DnsDeclareParams, DnsPublishConfig, DnsRecordState, DnsSyncParams,
};
use crate::store::MailStore;
use crate::tls_policy::StsCoverage;
use crate::MODULE_ID;

/// En-têtes signés quand ils sont présents (Mox, étendu de `List-*` : RFC 8058).
pub const SIGNED_HEADERS: [&str; 16] = [
    "From",
    "To",
    "Cc",
    "Reply-To",
    "Subject",
    "Date",
    "Message-ID",
    "In-Reply-To",
    "References",
    "Content-Type",
    "MIME-Version",
    "Content-Transfer-Encoding",
    "Sender",
    "List-Id",
    "List-Unsubscribe",
    "List-Unsubscribe-Post",
];
/// En-têtes sur-signés : nommés une fois de plus que leurs occurrences dans `h=` (un en-tête
/// ajouté en chemin casse la signature).
pub const OVERSIGNED_HEADERS: [&str; 9] = [
    "From",
    "To",
    "Cc",
    "Subject",
    "Date",
    "Message-ID",
    "Reply-To",
    "Content-Type",
    "MIME-Version",
];
/// Durée de garde d'une clé ouverte.
pub const KEY_CACHE_TTL: Duration = Duration::from_secs(600);
/// Clés gardées au plus.
pub const KEY_CACHE_ENTRIES: usize = 1_024;
/// Colonne de repliement des en-têtes écrits.
const FOLD_COLUMN: usize = 72;

/// Clé de signature d'un domaine et son sélecteur.
#[derive(Clone)]
pub struct SigningIdentity {
    /// Domaine signataire (`d=`).
    pub domain: String,
    /// Sélecteur (`s=`).
    pub selector: String,
    /// Clé.
    pub key: Arc<DkimSigningKey>,
}

impl fmt::Debug for SigningIdentity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SigningIdentity")
            .field("selector", &self.selector)
            .field("key", &"[REDACTED]")
            .finish_non_exhaustive()
    }
}

/// Clés DKIM ouvertes du nœud.
#[derive(Default)]
pub struct DkimKeyCache {
    entries: Mutex<HashMap<String, (Arc<DkimSigningKey>, Instant)>>,
}

impl DkimKeyCache {
    /// Cache vide.
    pub fn new() -> Self {
        Self::default()
    }

    /// Clé d'un signataire actif (`fn::mail_dkim_signers`) de l'organisation `tenant` : depuis le
    /// cache, sinon lue dans le coffre-fort (lecture tracée) et ouverte.
    pub async fn key(
        &self,
        secrets: &SecretsClient,
        tenant: &str,
        signer: &DkimSignerKey,
    ) -> MailResult<Arc<DkimSigningKey>> {
        let cache_key = format!("{tenant}|{}", signer.secret_path);
        {
            let entries = self.entries.lock().unwrap_or_else(PoisonError::into_inner);
            if let Some((key, loaded)) = entries.get(&cache_key) {
                if loaded.elapsed() < KEY_CACHE_TTL {
                    return Ok(key.clone());
                }
            }
        }
        let revealed = secrets
            .read(ClientRead {
                tenant: Some(tenant.to_string()),
                path: signer.secret_path.clone(),
                label: None,
            })
            .await?;
        let key = Arc::new(match signer.algorithm {
            DkimAlgorithm::RsaSha256 => {
                DkimSigningKey::Rsa(RsaSigningKey::import_pkcs8(revealed.value)?)
            }
            DkimAlgorithm::Ed25519Sha256 => {
                DkimSigningKey::Ed25519(Ed25519SigningKey::import_pkcs8(revealed.value)?)
            }
        });
        let mut entries = self.entries.lock().unwrap_or_else(PoisonError::into_inner);
        entries.retain(|_, (_, loaded)| loaded.elapsed() < KEY_CACHE_TTL);
        if entries.len() >= KEY_CACHE_ENTRIES {
            entries.clear();
        }
        entries.insert(cache_key, (key.clone(), Instant::now()));
        Ok(key)
    }

    /// Clés gardées.
    pub fn len(&self) -> usize {
        self.entries
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .len()
    }

    /// Vrai si aucune clé n'est gardée.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

/// Liste `h=` : chaque en-tête signé présent, autant de fois que ses occurrences, plus une fois
/// pour un en-tête sur-signé (présent ou non).
fn signed_names(fields: &[HeaderField<'_>]) -> Vec<&'static str> {
    let mut names = Vec::new();
    for name in SIGNED_HEADERS {
        let count = fields.iter().filter(|field| field.is(name)).count();
        let extra = usize::from(OVERSIGNED_HEADERS.contains(&name));
        names.extend(std::iter::repeat_n(name, count + extra));
    }
    names
}

/// Liste `h=` d'un `ARC-Message-Signature` (RFC 8617 §4.1.2) : celle de nos `DKIM-Signature`,
/// plus chaque `DKIM-Signature` présent ; jamais `Authentication-Results` ni un en-tête `ARC-*`.
pub(crate) fn arc_signed_names(fields: &[HeaderField<'_>]) -> Vec<&'static str> {
    let mut names = signed_names(fields);
    let signatures = fields
        .iter()
        .filter(|field| field.is("DKIM-Signature"))
        .count();
    names.extend(std::iter::repeat_n("DKIM-Signature", signatures));
    names
}

/// Ajoute `piece` à `out` replié : retour à la ligne (« \r\n\t ») avant de dépasser la colonne
/// [`FOLD_COLUMN`].
fn fold_into(out: &mut String, column: &mut usize, piece: &str) {
    if *column + piece.len() > FOLD_COLUMN && *column > 1 {
        out.push_str("\r\n\t");
        *column = 1;
    }
    out.push_str(piece);
    *column += piece.len();
}

/// Ajoute `signature` en Base64 à la valeur `value` qui finit par `b=`, repliée par morceaux.
pub(crate) fn push_signature(value: &mut String, signature: &[u8]) {
    let signature = STANDARD.encode(signature);
    let mut column = 3;
    for chunk in signature.as_bytes().chunks(64) {
        let piece = String::from_utf8_lossy(chunk);
        if column + piece.len() > FOLD_COLUMN {
            value.push_str("\r\n\t ");
            column = 2;
        }
        value.push_str(&piece);
        column += piece.len();
    }
}

/// Champ de signature `name` (`DKIM-Signature`, ou `ARC-Message-Signature` au sous-lot 7d), ligne
/// CRLF, de l'identité `identity` : balises `lead` (`v=1; ` ou `i=<n>; `), `a=`,
/// `c=relaxed/relaxed`, `d=`, `s=`, `t=`, `h=` (`names`), `bh=` ; octets signés et signature par
/// `lyxal_crypto::dkim` (règle 13 du §11.3).
pub(crate) fn signature_field(
    name: &str,
    lead: &str,
    identity: &SigningIdentity,
    names: &[&str],
    fields: &[HeaderField<'_>],
    body_hash: &[u8; 32],
    timestamp: u64,
) -> MailResult<String> {
    let algorithm = identity.key.algorithm().as_tag();
    let mut value = format!(
        " {lead}a={algorithm}; c=relaxed/relaxed; d={}; s={};\r\n\tt={timestamp}; h=",
        identity.domain, identity.selector
    );
    let mut column = 1 + "t=; h=".len() + timestamp.to_string().len();
    for (index, header) in names.iter().enumerate() {
        let piece = if index + 1 == names.len() {
            format!("{header};")
        } else {
            format!("{header}:")
        };
        fold_into(&mut value, &mut column, &piece);
    }
    value.push_str("\r\n\tbh=");
    value.push_str(&STANDARD.encode(body_hash));
    value.push_str(";\r\n\tb=");
    // Octets signés : en-têtes de h= (occurrences du bas vers le haut, RFC 6376 §5.4.2), puis
    // l'en-tête de signature, b= vide
    let mut canonicalizer = DkimHeaderCanonicalizer::new(DkimCanonicalization::Relaxed);
    let mut used: HashMap<&str, usize> = HashMap::new();
    for header in names {
        let seen = used.entry(header).or_insert(0);
        let found = fields
            .iter()
            .rev()
            .filter(|field| field.is(header))
            .nth(*seen);
        *seen += 1;
        if let Some(field) = found {
            canonicalizer.push_header(field.name, field.value)?;
        }
    }
    let data = canonicalizer.finish(name.as_bytes(), value.as_bytes())?;
    push_signature(&mut value, &identity.key.sign(&data)?);
    Ok(format!("{name}:{value}\r\n"))
}

/// En-têtes `DKIM-Signature` (lignes CRLF) des identités `identities` sur un message dont les
/// champs d'en-tête sont `fields` (tels qu'envoyés) et dont l'empreinte du corps canonisé
/// `relaxed` est `body_hash`, à l'instant `timestamp` (secondes depuis 1970).
pub fn sign_headers(
    identities: &[SigningIdentity],
    fields: &[HeaderField<'_>],
    body_hash: &[u8; 32],
    timestamp: u64,
) -> MailResult<String> {
    let names = signed_names(fields);
    let mut headers = String::new();
    for identity in identities {
        headers.push_str(&signature_field(
            "DKIM-Signature",
            "v=1; ",
            identity,
            &names,
            fields,
            body_hash,
            timestamp,
        )?);
    }
    Ok(headers)
}

/// Jeton d'une adresse de retour : 26 caractères en base 32 de Crockford, minuscules (128 bits
/// tirés par `OsRng`). Le `Debug` le masque.
#[derive(Clone, PartialEq, Eq)]
pub struct ReturnToken(String);

/// Alphabet de Crockford, minuscules (sans `i`, `l`, `o`, `u`).
const CROCKFORD: &[u8; 32] = b"0123456789abcdefghjkmnpqrstvwxyz";

impl ReturnToken {
    /// Nouveau jeton.
    pub fn generate() -> MailResult<Self> {
        let mut bytes = [0u8; 16];
        OsRng
            .try_fill_bytes(&mut bytes)
            .map_err(|_| MailError::Unavailable("générateur aléatoire du système".into()))?;
        Ok(Self::from_bytes(bytes))
    }

    fn from_bytes(bytes: [u8; 16]) -> Self {
        let value = u128::from_be_bytes(bytes);
        let text = (0..26)
            .rev()
            .map(|index| {
                CROCKFORD[usize::try_from((value >> (index * 5)) & 31).unwrap_or(0)] as char
            })
            .collect();
        Self(text)
    }

    /// Texte du jeton.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for ReturnToken {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ReturnToken([REDACTED])")
    }
}

/// Bilan d'un passage de `mail.dkim_provision`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ProvisionReport {
    /// Clés créées (secret rangé, fiche `pending`).
    pub created: u64,
    /// Clés activées (publiées d'après `lyxal_infra`, ou enregistrement vu par le résolveur).
    pub activated: u64,
    /// Clés activées parce que `lyxal_infra` les dit publiées (comprises dans `activated`).
    pub activated_by_infra: u64,
    /// Clés toujours en attente de publication.
    pub pending: u64,
    /// Domaines déclarés à `lyxal_infra` (enregistrements changés).
    pub declared: u64,
    /// Domaines supprimés ou désactivés dont les enregistrements ont été retirés.
    pub released: u64,
    /// Domaines ou étapes en échec ce passage (repris au suivant).
    pub failed: u64,
    /// Domaines actifs en MTA-STS `testing` ou `enforce` sans certificat de l'hôte pour
    /// `mta-sts.<domaine>` (sous-lot 7b ; rien n'est publié pour eux).
    pub sts_uncovered: u64,
}

/// Pages au plus d'un passage de la publication DNS (`fn::mail_dns_sync`).
const DNS_MAX_PAGES: usize = 1_000;

/// Tâche `mail.dkim_provision` : clés des domaines actifs, publication DNS par `lyxal_infra`
/// quand l'hôte la règle, activation des clés.
#[derive(Clone)]
pub struct DkimProvisioner {
    store: MailStore,
    secrets_store: SecretsStore,
    secrets: SecretsClient,
    resolver: Arc<dyn MailResolver>,
    batch: i64,
    dns: Option<DnsPublishConfig>,
    sts_coverage: Option<StsCoverage>,
}

/// Sélecteur d'un mois et d'un algorithme (`lyx<aaaamm>r`, `lyx<aaaamm>e`).
pub fn selector_for(year: i32, month: u8, algorithm: DkimAlgorithm) -> String {
    let suffix = match algorithm {
        DkimAlgorithm::RsaSha256 => 'r',
        DkimAlgorithm::Ed25519Sha256 => 'e',
    };
    format!("lyx{year:04}{month:02}{suffix}")
}

impl DkimProvisioner {
    /// Tâche sur la session système de l'hôte (`store`, `secrets_store`), coffre-fort
    /// `secrets` (consommateur `lyxal_mail`), résolveur du nœud.
    pub fn new(
        store: MailStore,
        secrets_store: SecretsStore,
        secrets: SecretsClient,
        resolver: Arc<dyn MailResolver>,
        batch: u32,
    ) -> Self {
        Self {
            store,
            secrets_store,
            secrets,
            resolver,
            batch: i64::from(batch.clamp(1, 1_000)),
            dns: None,
            sts_coverage: None,
        }
    }

    /// Compte des domaines en MTA-STS sans certificat de l'hôte, posé après chaque passage
    /// complet de la publication DNS (lu par la sonde, sous-lot 7b).
    pub fn with_sts_coverage(mut self, coverage: StsCoverage) -> Self {
        self.sts_coverage = Some(coverage);
        self
    }

    /// Publication DNS des domaines par `lyxal_infra` (README de `lyxal_infra`, §3.1) : à chaque
    /// passage, enregistrements de chaque domaine actif déclarés (MX, SPF, DMARC et une clé DKIM
    /// par sélecteur publié, valeurs `config`), état relu, domaines disparus retirés ; une clé
    /// que `lyxal_infra` dit publiée est activée sans question DNS. Sans cette publication, la
    /// clé est activée quand le résolveur du nœud montre l'enregistrement (publication à la
    /// main).
    pub fn with_dns(mut self, config: DnsPublishConfig) -> Self {
        self.dns = Some(config);
        self
    }

    /// Un passage : clés manquantes créées ; enregistrements déclarés à `lyxal_infra` et état
    /// relu (si la publication DNS est réglée) ; clés en attente activées si `lyxal_infra` les
    /// dit publiées, sinon si le résolveur montre l'enregistrement.
    pub async fn run(&self) -> MailResult<ProvisionReport> {
        let work = self
            .store
            .dkim_pending(DkimPendingParams {
                limit: Some(self.batch),
            })
            .await?;
        let mut report = ProvisionReport::default();
        let now = time::OffsetDateTime::now_utc();
        for missing in &work.missing {
            let selector = selector_for(now.year(), u8::from(now.month()), missing.algorithm);
            match self
                .create(
                    &missing.tenant.to_sql(),
                    &missing.domain.to_sql(),
                    &missing.name,
                    &selector,
                    missing.algorithm,
                )
                .await
            {
                Ok(()) => report.created += 1,
                Err(error) => {
                    report.failed += 1;
                    tracing::warn!(code = %error.code(), "clé DKIM non créée : reprise au passage suivant");
                }
            }
        }
        // Publication DNS : déclarations, puis clés en attente relues avec leur état DNS
        let pending = match &self.dns {
            Some(config) => {
                self.publish(config, &mut report).await;
                self.store
                    .dkim_pending(DkimPendingParams {
                        limit: Some(self.batch),
                    })
                    .await?
                    .pending
            }
            None => work.pending,
        };
        for pending in &pending {
            // Publiée d'après lyxal_infra (servie par tous les serveurs faisant autorité de la
            // zone) ; sinon, comme pour une publication à la main, lue par le résolveur du nœud
            let by_infra = pending.dns_state == Some(DnsRecordState::Published);
            let published = by_infra || {
                let name = format!("{}._domainkey.{}", pending.selector, pending.name);
                match self.resolver.txt(&name).await {
                    Ok(answer) => answer.records.iter().any(|record| {
                        record_key(record).as_deref() == Some(pending.public_key.as_str())
                    }),
                    Err(_) => false,
                }
            };
            if !published {
                report.pending += 1;
                continue;
            }
            match self
                .store
                .dkim_key_activate(DkimKeyActivateParams {
                    key: pending.key.to_sql(),
                })
                .await
            {
                Ok(_) => {
                    report.activated += 1;
                    report.activated_by_infra += u64::from(by_infra);
                }
                Err(error) => {
                    report.failed += 1;
                    tracing::warn!(code = %MailError::from(error).code(), "clé DKIM non activée");
                }
            }
        }
        Ok(report)
    }

    /// Publication DNS d'un passage : pages de `fn::mail_dns_sync` (domaines à déclarer, état
    /// relu, sujets disparus retirés), puis `fn::mail_dns_declare` pour chaque domaine dû. Un
    /// refus de `lyxal_infra` (droit manquant, zone qui n'accepte pas l'organisation, SPF tenu
    /// par un autre) est compté et noté au journal par ses codes, jamais par un nom ; il
    /// n'empêche pas l'activation des clés par le résolveur.
    async fn publish(&self, config: &DnsPublishConfig, report: &mut ProvisionReport) {
        let mut params = DnsSyncParams {
            config: config.clone(),
            domains: Some(true),
            after: None,
            subjects: Some(true),
            subjects_after: None,
            limit: Some(self.batch.min(500)),
        };
        for _ in 0..DNS_MAX_PAGES {
            let page = match self.store.dns_sync(params.clone()).await {
                Ok(page) => page,
                Err(error) => {
                    let error = MailError::from(error);
                    report.failed += 1;
                    tracing::warn!(
                        code = %error.code(),
                        refusal = error.detail_code().as_deref().unwrap_or("-"),
                        "publication DNS du courrier interrompue : reprise au passage suivant"
                    );
                    return;
                }
            };
            report.released += u64::try_from(page.released).unwrap_or(0);
            report.sts_uncovered += u64::try_from(page.sts_uncovered).unwrap_or(0);
            for domain in &page.due {
                match self
                    .store
                    .dns_declare(DnsDeclareParams {
                        domain: domain.to_sql(),
                        config: config.clone(),
                    })
                    .await
                {
                    Ok(declared) => report.declared += u64::from(declared.declared),
                    Err(error) => {
                        let error = MailError::from(error);
                        report.failed += 1;
                        tracing::warn!(
                            domain = %domain.to_sql(),
                            code = %error.code(),
                            refusal = error.detail_code().as_deref().unwrap_or("-"),
                            "enregistrements DNS d'un domaine non déclarés : reprise au passage suivant"
                        );
                    }
                }
            }
            params.domains = Some(page.next.is_some());
            params.after = page.next;
            params.subjects = Some(page.subjects_next.is_some());
            params.subjects_after = page.subjects_next;
            if params.domains == Some(false) && params.subjects == Some(false) {
                if let Some(coverage) = &self.sts_coverage {
                    coverage.set(report.sts_uncovered);
                }
                return;
            }
        }
        tracing::warn!(
            pages = DNS_MAX_PAGES,
            "publication DNS du courrier : pages au plus atteintes, reprise au passage suivant"
        );
    }

    async fn create(
        &self,
        tenant: &str,
        domain: &str,
        name: &str,
        selector: &str,
        algorithm: DkimAlgorithm,
    ) -> MailResult<()> {
        let key = match algorithm {
            // Génération RSA hors de la boucle asynchrone (règle 12 du §11.3), attendue aussitôt
            DkimAlgorithm::RsaSha256 => tokio::task::spawn_blocking(|| {
                RsaSigningKey::generate(RsaModulusBits::Rsa2048).map(DkimSigningKey::Rsa)
            })
            .await
            .map_err(|_| MailError::Unavailable("génération de clé interrompue".into()))??,
            DkimAlgorithm::Ed25519Sha256 => DkimSigningKey::Ed25519(Ed25519SigningKey::generate()?),
        };
        let path = format!("mail/dkim/{name}/{selector}");
        let mut fiche = SecretCreateParams::new(Some(tenant.to_string()), &path, "signing_key");
        fiche.description = Some("Clé privée DKIM d'un domaine de courrier".into());
        fiche.consumers = vec![MODULE_ID.to_string()];
        match self.secrets_store.secret_create(fiche).await {
            Ok(_) => {}
            // Arrêt entre le secret et la fiche publique au passage précédent : secret réécrit
            Err(error) if error.is_business_code("SECRETS_SECRET_EXISTS") => {}
            Err(error) => return Err(MailError::from(error)),
        }
        let pkcs8 = match &key {
            DkimSigningKey::Rsa(rsa) => rsa.export_pkcs8(),
            DkimSigningKey::Ed25519(ed) => ed.export_pkcs8(),
        };
        self.secrets
            .write(ClientWrite {
                tenant: Some(tenant.to_string()),
                path: path.clone(),
                value: pkcs8,
                stage: Stage::Current,
            })
            .await?;
        self.store
            .dkim_key_create(DkimKeyCreateParams {
                domain: domain.to_string(),
                selector: selector.to_string(),
                algorithm,
                bits: matches!(algorithm, DkimAlgorithm::RsaSha256).then_some(2048),
                public_key: STANDARD.encode(key.public_key_record_bytes()),
                secret_path: path,
            })
            .await?;
        Ok(())
    }
}

/// Valeur de `p=` d'un enregistrement TXT DKIM (espaces retirés), s'il y en a une.
fn record_key(record: &str) -> Option<String> {
    record.split(';').find_map(|tag| {
        let (name, value) = tag.split_once('=')?;
        (name.trim() == "p").then(|| value.chars().filter(|c| !c.is_whitespace()).collect())
    })
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use crate::auth::MessageHeaders;

    #[test]
    fn return_tokens_are_26_crockford_characters() {
        let token = ReturnToken::from_bytes([0xff; 16]);
        assert_eq!(token.as_str().len(), 26);
        assert!(token.as_str().bytes().all(|b| CROCKFORD.contains(&b)));
        assert_eq!(ReturnToken::from_bytes([0; 16]).as_str(), "0".repeat(26));
        let drawn = ReturnToken::generate().unwrap();
        assert_ne!(drawn, ReturnToken::generate().unwrap());
        assert_eq!(format!("{drawn:?}"), "ReturnToken([REDACTED])");
    }

    #[test]
    fn signed_names_oversign_and_skip_unsigned_headers() {
        let raw = b"From: a@alpha.test\r\nTo: b@ailleurs.test\r\nTo: c@ailleurs.test\r\nReceived: x\r\nSubject: s\r\n\r\nbody";
        let headers = MessageHeaders::parse(raw).unwrap();
        let names = signed_names(&headers.fields);
        assert_eq!(names.iter().filter(|n| **n == "From").count(), 2);
        assert_eq!(names.iter().filter(|n| **n == "To").count(), 3);
        assert_eq!(names.iter().filter(|n| **n == "Reply-To").count(), 1);
        assert!(!names.contains(&"Received"));
        assert!(!names.contains(&"In-Reply-To"), "absent et non sur-signé");
    }

    #[test]
    fn selectors_and_record_keys() {
        assert_eq!(
            selector_for(2026, 11, DkimAlgorithm::RsaSha256),
            "lyx202611r"
        );
        assert_eq!(
            selector_for(2027, 1, DkimAlgorithm::Ed25519Sha256),
            "lyx202701e"
        );
        assert_eq!(
            record_key("v=DKIM1; k=ed25519; p=abc def").as_deref(),
            Some("abcdef")
        );
        assert_eq!(record_key("v=DKIM1"), None);
    }
}
