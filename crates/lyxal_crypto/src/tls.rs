//! Server-side TLS (lot 2 of the mail programme, P6 a; CTO decisions C3 and C7) and client-side
//! TLS (lot 6, decision E12), with DANE authentication of mail exchangers (sub-lot 7e, CTO
//! decision W3: TLSA records, [`DaneTlsa`]).
//!
//! `lyxal_crypto` builds the complete `rustls` server and client configurations; hosts only
//! plug connections (`tokio_rustls::TlsAcceptor` / `TlsConnector`, STARTTLS). Fixed settings: `aws-lc-rs` provider
//! passed explicitly (never `ServerConfig::builder()`, which panics when both `rustls`
//! providers are active, as in the workspace), TLS 1.2 and 1.3 only, no 0-RTT, no client
//! certificate, no key log. Certificates are chosen by name (SNI, one-level wildcard) with an
//! optional default, and replaced atomically: new handshakes see the new certificate, open
//! connections keep the old one. Certificate and key bytes come from the host: this module
//! reads no file.
use crate::{CryptoError, SecretBytes};
use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
use rustls::client::{verify_server_name, ClientConnection, Resumption};
use rustls::crypto::aws_lc_rs;
use rustls::crypto::{verify_tls12_signature, verify_tls13_signature, WebPkiSupportedAlgorithms};
use rustls::server::{
    ClientHello, NoServerSessionStorage, ParsedCertificate, ResolvesServerCert,
    ServerSessionMemoryCache,
};
use rustls::sign::CertifiedKey;
use rustls::time_provider::{DefaultTimeProvider, TimeProvider};
use rustls::{
    ClientConfig, DigitallySignedStruct, NoKeyLog, ProtocolVersion, RootCertStore, ServerConfig,
    SignatureAlgorithm, SignatureScheme,
};
use rustls_pki_types::pem::PemObject;
use rustls_pki_types::{
    CertificateDer, PrivateKeyDer, PrivatePkcs1KeyDer, PrivatePkcs8KeyDer, PrivateSec1KeyDer,
    ServerName, UnixTime,
};
use std::collections::HashMap;
use std::fmt;
use std::sync::{Arc, RwLock};
use zeroize::Zeroizing;

mod dane;
#[cfg(test)]
mod dane_tests;
pub use dane::{
    DaneTlsa, TlsaMatch, TlsaMatching, TlsaRecord, TlsaSelector, TlsaUsage,
    DANE_MAX_REFERENCE_NAMES, DANE_MAX_TLSA_RECORDS, TLSA_MAX_FULL_BYTES,
};

/// Largest certificate chain accepted (PEM or total DER), in bytes.
const MAX_CHAIN_BYTES: usize = 64 * 1024;
/// Largest number of certificates in a chain (leaf first).
const MAX_CHAIN_CERTIFICATES: usize = 10;
/// Largest private key accepted (PEM or DER), in bytes: an RSA-4096 PEM is about 3.3 KiB.
const MAX_KEY_BYTES: usize = 16 * 1024;
/// ALPN bounds: 0 to 8 protocol names of 1 to 255 bytes.
const MAX_ALPN_PROTOCOLS: usize = 8;
/// Session cache bound (0 disables resumption by session ID and TLS 1.3 tickets).
const MAX_SESSION_CACHE_ENTRIES: usize = 65_536;
/// Label used to check that a wildcard certificate covers `*.<domain>` (any first label).
const WILDCARD_PROBE_LABEL: &str = "lyxal-wildcard-probe";

/// Handshake signature schemes accepted for the server key: RSA (2048 bits or more, enforced by
/// AWS-LC), ECDSA P-256 and P-384, Ed25519. P-521 and post-quantum keys are refused.
const ALLOWED_SCHEMES: &[SignatureScheme] = &[
    SignatureScheme::RSA_PSS_SHA512,
    SignatureScheme::RSA_PSS_SHA384,
    SignatureScheme::RSA_PSS_SHA256,
    SignatureScheme::RSA_PKCS1_SHA512,
    SignatureScheme::RSA_PKCS1_SHA384,
    SignatureScheme::RSA_PKCS1_SHA256,
    SignatureScheme::ECDSA_NISTP256_SHA256,
    SignatureScheme::ECDSA_NISTP384_SHA384,
    SignatureScheme::ED25519,
];

/// Certificate chain and private key of a server, checked together.
///
/// The private key is handed to `rustls` / `aws-lc-rs`, which keep it in C memory (not wiped
/// by this crate, SECURITY.md); every Rust copy made here is wiped. `Debug` is redacted; no
/// `Clone`, no export.
///
/// ```compile_fail
/// fn duplicate(key: &lyxal_crypto::TlsCertifiedKey) -> lyxal_crypto::TlsCertifiedKey {
///     key.clone()
/// }
/// ```
pub struct TlsCertifiedKey {
    inner: Arc<CertifiedKey>,
}

impl TlsCertifiedKey {
    /// Chain in PEM (`CERTIFICATE` blocks, leaf first, 10 at most, 64 KiB at most; other blocks
    /// ignored) and private key in PEM: `PRIVATE KEY` (PKCS#8), `RSA PRIVATE KEY` (PKCS#1) or
    /// `EC PRIVATE KEY` (SEC1; an `EC PARAMETERS` block is ignored), exactly one, 16 KiB at
    /// most. RSA 2048 bits or more, ECDSA P-256 / P-384, Ed25519; encrypted key refused.
    ///
    /// Errors: oversized input `InputTooLarge`; unreadable, empty or too long chain
    /// `InvalidCertificate`; unreadable, encrypted, weak or unsupported key
    /// `InvalidKeyEncoding`; key of another certificate `CertificateKeyMismatch`.
    pub fn from_pem(chain_pem: &[u8], private_key_pem: SecretBytes) -> Result<Self, CryptoError> {
        if chain_pem.len() > MAX_CHAIN_BYTES || private_key_pem.len() > MAX_KEY_BYTES {
            return Err(CryptoError::InputTooLarge);
        }
        let mut chain = Vec::new();
        for certificate in CertificateDer::pem_slice_iter(chain_pem) {
            if chain.len() == MAX_CHAIN_CERTIFICATES {
                return Err(CryptoError::InvalidCertificate);
            }
            chain.push(certificate.map_err(|_| CryptoError::InvalidCertificate)?);
        }
        let (kind, der) = private_key_der(&private_key_pem)?;
        drop(private_key_pem);
        let key = match kind {
            KeyKind::Pkcs8 => PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(der.as_slice())),
            KeyKind::Pkcs1 => PrivateKeyDer::Pkcs1(PrivatePkcs1KeyDer::from(der.as_slice())),
            KeyKind::Sec1 => PrivateKeyDer::Sec1(PrivateSec1KeyDer::from(der.as_slice())),
        };
        Self::build(chain, &key)
    }

    /// Chain in DER (leaf first, 10 at most, 64 KiB in total) and private key in PKCS#8 DER
    /// (16 KiB at most). Same keys and errors as [`TlsCertifiedKey::from_pem`].
    pub fn from_der(
        chain: Vec<Vec<u8>>,
        private_key_pkcs8_der: SecretBytes,
    ) -> Result<Self, CryptoError> {
        let total = chain
            .iter()
            .try_fold(0usize, |sum, cert| sum.checked_add(cert.len()));
        if total.is_none_or(|total| total > MAX_CHAIN_BYTES)
            || private_key_pkcs8_der.len() > MAX_KEY_BYTES
        {
            return Err(CryptoError::InputTooLarge);
        }
        if chain.len() > MAX_CHAIN_CERTIFICATES {
            return Err(CryptoError::InvalidCertificate);
        }
        let chain = chain.into_iter().map(CertificateDer::from).collect();
        let key = PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(
            private_key_pkcs8_der.expose_secret(),
        ));
        Self::build(chain, &key)
    }

    fn build(
        chain: Vec<CertificateDer<'static>>,
        key: &PrivateKeyDer<'_>,
    ) -> Result<Self, CryptoError> {
        let leaf = chain.first().ok_or(CryptoError::InvalidCertificate)?;
        ParsedCertificate::try_from(leaf).map_err(|_| CryptoError::InvalidCertificate)?;
        let signing_key = aws_lc_rs::sign::any_supported_type(key)
            .map_err(|_| CryptoError::InvalidKeyEncoding)?;
        let supported = matches!(
            signing_key.algorithm(),
            SignatureAlgorithm::RSA | SignatureAlgorithm::ECDSA | SignatureAlgorithm::ED25519
        ) && signing_key.choose_scheme(ALLOWED_SCHEMES).is_some();
        if !supported {
            return Err(CryptoError::InvalidKeyEncoding);
        }
        let certified = CertifiedKey::new(chain, signing_key);
        // A key whose public half cannot be compared is refused too (strict).
        certified
            .keys_match()
            .map_err(|_| CryptoError::CertificateKeyMismatch)?;
        Ok(Self {
            inner: Arc::new(certified),
        })
    }

    fn covers(&self, name: &str) -> bool {
        let Some(leaf) = self.inner.cert.first() else {
            return false;
        };
        let (Ok(parsed), Ok(server_name)) = (
            ParsedCertificate::try_from(leaf),
            ServerName::try_from(name),
        ) else {
            return false;
        };
        verify_server_name(&parsed, &server_name).is_ok()
    }
}
impl fmt::Debug for TlsCertifiedKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("TlsCertifiedKey([REDACTED])")
    }
}

#[derive(Clone, Copy)]
enum KeyKind {
    Pkcs8,
    Pkcs1,
    Sec1,
}

/// The single private key block of a PEM input, decoded into a wiped buffer whose capacity is
/// reserved first (no reallocation leaves an unwiped copy behind).
fn private_key_der(secret: &SecretBytes) -> Result<(KeyKind, Zeroizing<Vec<u8>>), CryptoError> {
    let text =
        std::str::from_utf8(secret.expose_secret()).map_err(|_| CryptoError::InvalidKeyEncoding)?;
    let mut found: Option<(KeyKind, &str)> = None;
    let mut rest = text;
    while let Some(begin) = rest.find("-----BEGIN ") {
        let after = &rest[begin + "-----BEGIN ".len()..];
        let label_end = after.find("-----").ok_or(CryptoError::InvalidKeyEncoding)?;
        let label = &after[..label_end];
        let body_and_rest = &after[label_end + "-----".len()..];
        let end_marker = ["-----END ", label, "-----"].concat();
        let body_end = body_and_rest
            .find(&end_marker)
            .ok_or(CryptoError::InvalidKeyEncoding)?;
        let body = &body_and_rest[..body_end];
        rest = &body_and_rest[body_end + end_marker.len()..];
        let kind = match label {
            "PRIVATE KEY" => KeyKind::Pkcs8,
            "RSA PRIVATE KEY" => KeyKind::Pkcs1,
            "EC PRIVATE KEY" => KeyKind::Sec1,
            // Encrypted keys (PKCS#8 or legacy headers) are refused, never decrypted here.
            "ENCRYPTED PRIVATE KEY" => return Err(CryptoError::InvalidKeyEncoding),
            _ => continue,
        };
        if found.replace((kind, body)).is_some() {
            return Err(CryptoError::InvalidKeyEncoding);
        }
    }
    let (kind, body) = found.ok_or(CryptoError::InvalidKeyEncoding)?;
    // Legacy encrypted PEM carries "Proc-Type:" / "DEK-Info:" headers: refused by the decoder.
    let mut compact = Zeroizing::new(Vec::new());
    compact
        .try_reserve_exact(body.len())
        .map_err(|_| CryptoError::AllocationFailed)?;
    compact.extend(body.bytes().filter(|b| !b.is_ascii_whitespace()));
    let mut der = Zeroizing::new(Vec::new());
    der.try_reserve_exact(compact.len() / 4 * 3 + 3)
        .map_err(|_| CryptoError::AllocationFailed)?;
    STANDARD
        .decode_vec(compact.as_slice(), &mut der)
        .map_err(|_| CryptoError::InvalidKeyEncoding)?;
    if der.is_empty() {
        return Err(CryptoError::InvalidKeyEncoding);
    }
    Ok((kind, der))
}

#[derive(Default)]
struct CertificateTable {
    default: Option<Arc<CertifiedKey>>,
    names: HashMap<String, Arc<CertifiedKey>>,
}

/// Certificates of a server: one per name (SNI; exact name or one-level wildcard
/// `*.domain`) and an optional default (client without SNI, IP address, unknown name).
/// Replacement is atomic: new handshakes see the new certificate, open connections keep the
/// old one. Requested name absent and no default: the handshake fails with a TLS alert.
pub struct TlsCertificateStore {
    table: RwLock<Arc<CertificateTable>>,
}

impl TlsCertificateStore {
    /// New store, with or without a default certificate.
    pub fn new(default: Option<TlsCertifiedKey>) -> Arc<Self> {
        Arc::new(Self {
            table: RwLock::new(Arc::new(CertificateTable {
                default: default.map(|key| key.inner),
                names: HashMap::new(),
            })),
        })
    }
    fn snapshot(&self) -> Arc<CertificateTable> {
        // The lock only guards an Arc swap: a poisoned lock still holds a consistent table.
        match self.table.read() {
            Ok(table) => Arc::clone(&table),
            Err(poisoned) => Arc::clone(&poisoned.into_inner()),
        }
    }
    fn update(&self, change: impl FnOnce(&mut CertificateTable)) {
        let mut guard = match self.table.write() {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        };
        let mut next = CertificateTable {
            default: guard.default.clone(),
            names: guard.names.clone(),
        };
        change(&mut next);
        *guard = Arc::new(next);
    }
    /// Replace (or remove, with `None`) the default certificate.
    pub fn set_default(&self, key: Option<TlsCertifiedKey>) {
        self.update(|table| table.default = key.map(|key| key.inner));
    }
    /// Serve `key` for `server_name` (DNS name, ASCII case ignored, or `*.domain` with at least
    /// two labels after the wildcard), replacing any previous certificate of that name.
    /// Invalid name, IP address, or certificate not covering the name: `InvalidCertificate`.
    pub fn insert(&self, server_name: &str, key: TlsCertifiedKey) -> Result<(), CryptoError> {
        let name = normalize_name(server_name)?;
        let covered = match name.strip_prefix("*.") {
            Some(domain) => key.covers(&[WILDCARD_PROBE_LABEL, ".", domain].concat()),
            None => key.covers(&name),
        };
        if !covered {
            return Err(CryptoError::InvalidCertificate);
        }
        self.update(|table| {
            table.names.insert(name, key.inner);
        });
        Ok(())
    }
    /// Stop serving `server_name`; returns whether it was present.
    pub fn remove(&self, server_name: &str) -> bool {
        let Ok(name) = normalize_name(server_name) else {
            return false;
        };
        let mut removed = false;
        self.update(|table| removed = table.names.remove(&name).is_some());
        removed
    }
}
impl fmt::Debug for TlsCertificateStore {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let table = self.snapshot();
        f.debug_struct("TlsCertificateStore")
            .field("names", &table.names.len())
            .field("default", &table.default.is_some())
            .finish()
    }
}
impl ResolvesServerCert for TlsCertificateStore {
    fn resolve(&self, client_hello: ClientHello<'_>) -> Option<Arc<CertifiedKey>> {
        let table = self.snapshot();
        if let Some(requested) = client_hello.server_name() {
            let requested = requested.to_ascii_lowercase();
            if let Some(key) = table.names.get(&requested) {
                return Some(Arc::clone(key));
            }
            if let Some((_, parent)) = requested.split_once('.') {
                if let Some(key) = table.names.get(&["*.", parent].concat()) {
                    return Some(Arc::clone(key));
                }
            }
        }
        table.default.clone()
    }
}

/// Lowercase DNS name, or `*.` followed by a DNS name of at least two labels.
fn normalize_name(server_name: &str) -> Result<String, CryptoError> {
    let name = server_name.to_ascii_lowercase();
    let (host, wildcard) = match name.strip_prefix("*.") {
        Some(domain) => (domain, true),
        None => (name.as_str(), false),
    };
    let valid = !host.ends_with('.')
        && (!wildcard || host.contains('.'))
        && matches!(ServerName::try_from(host), Ok(ServerName::DnsName(_)));
    if valid {
        Ok(name)
    } else {
        Err(CryptoError::InvalidCertificate)
    }
}

/// Lowest TLS version accepted (server or client configuration).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TlsMinVersion {
    /// TLS 1.2 and 1.3 (1.3 preferred).
    #[default]
    Tls12,
    /// TLS 1.3 only.
    Tls13,
}

/// Settings of a server configuration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TlsServerOptions {
    /// Lowest version; `Tls12` by default.
    pub min_version: TlsMinVersion,
    /// ALPN names in preference order, 0 to 8 names of 1 to 255 bytes (e.g. `imap`, `h2`,
    /// `acme-tls/1`); empty by default (no ALPN).
    pub alpn_protocols: Vec<Vec<u8>>,
    /// Server-side session cache, 0 to 65 536 entries (0 disables resumption); 4 096 by default.
    pub session_cache_entries: usize,
}
impl Default for TlsServerOptions {
    fn default() -> Self {
        Self {
            min_version: TlsMinVersion::Tls12,
            alpn_protocols: Vec::new(),
            session_cache_entries: 4096,
        }
    }
}

/// `rustls` server configuration ready for `tokio_rustls::TlsAcceptor` (host side): provider
/// `aws-lc-rs` (its cipher suites and key exchange groups, X25519MLKEM768 included), TLS 1.2
/// and 1.3 (or 1.3 only), no 0-RTT, no client certificate, no key log, certificates chosen by
/// `store`. ALPN or cache settings out of bounds: `InputTooLarge`.
pub fn tls_server_config(
    store: Arc<TlsCertificateStore>,
    options: &TlsServerOptions,
) -> Result<Arc<ServerConfig>, CryptoError> {
    check_bounds(&options.alpn_protocols, options.session_cache_entries)?;
    let versions = protocol_versions(options.min_version);
    // Never ServerConfig::builder(): no process-level provider exists when both rustls
    // providers are compiled in (workspace), and that constructor panics.
    let mut config = ServerConfig::builder_with_provider(Arc::new(aws_lc_rs::default_provider()))
        .with_protocol_versions(versions)
        .map_err(|_| CryptoError::EncryptionFailed)?
        .with_no_client_auth()
        .with_cert_resolver(store);
    config.max_early_data_size = 0;
    config.send_half_rtt_data = false;
    config.key_log = Arc::new(NoKeyLog {});
    config.alpn_protocols = options.alpn_protocols.clone();
    if options.session_cache_entries == 0 {
        config.session_storage = Arc::new(NoServerSessionStorage {});
        config.send_tls13_tickets = 0;
    } else {
        config.session_storage = ServerSessionMemoryCache::new(options.session_cache_entries);
    }
    Ok(Arc::new(config))
}

/// ALPN names (0 to 8 names of 1 to 255 bytes) and session cache (65 536 entries at most).
fn check_bounds(
    alpn_protocols: &[Vec<u8>],
    session_cache_entries: usize,
) -> Result<(), CryptoError> {
    if alpn_protocols.len() > MAX_ALPN_PROTOCOLS
        || alpn_protocols
            .iter()
            .any(|name| name.is_empty() || name.len() > 255)
        || session_cache_entries > MAX_SESSION_CACHE_ENTRIES
    {
        return Err(CryptoError::InputTooLarge);
    }
    Ok(())
}

fn protocol_versions(
    min_version: TlsMinVersion,
) -> &'static [&'static rustls::SupportedProtocolVersion] {
    const TLS12_AND_13: &[&rustls::SupportedProtocolVersion] =
        &[&rustls::version::TLS13, &rustls::version::TLS12];
    const TLS13_ONLY: &[&rustls::SupportedProtocolVersion] = &[&rustls::version::TLS13];
    match min_version {
        TlsMinVersion::Tls12 => TLS12_AND_13,
        TlsMinVersion::Tls13 => TLS13_ONLY,
    }
}

/// How a client configuration authenticates the server.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TlsServerVerification {
    /// Encryption without authentication of the server (RFC 7435, opportunistic TLS of mail
    /// transfer): chain, validity dates and name are not checked; the handshake signature is
    /// always checked against the public key of the certificate presented. Protects against
    /// passive eavesdropping only (SECURITY.md).
    Opportunistic,
    /// Chain checked against the authorities of `webpki-roots` (fixed version; the system
    /// roots are never read), validity dates checked against the clock, name checked against
    /// the server name given to the connection (outbound relay; lot 7: MTA-STS).
    WebPki,
    /// DANE for SMTP (RFC 7672): the chain is authenticated by the TLSA records of the mail
    /// exchanger, never by `webpki-roots` nor by the server name given to the connection.
    /// DANE-EE: leaf certificate or key matches, name and dates not checked; DANE-TA: chain
    /// verified up to the matching anchor, dates checked, leaf name one of the reference names
    /// of [`DaneTlsa`]. Handshake signature always verified. The records change from one MX
    /// to another: one configuration per connection, without session resumption (a session
    /// resumed from another configuration would skip this check).
    Dane(Arc<DaneTlsa>),
}

/// Settings of a client configuration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TlsClientOptions {
    /// Server authentication; `WebPki` by default.
    pub verification: TlsServerVerification,
    /// Lowest version; `Tls12` by default.
    pub min_version: TlsMinVersion,
    /// ALPN names offered in preference order, 0 to 8 names of 1 to 255 bytes; empty by default
    /// (no ALPN).
    pub alpn_protocols: Vec<Vec<u8>>,
    /// Client-side session cache, 0 to 65 536 entries (0 disables resumption); 256 by default.
    pub session_cache_entries: usize,
}
impl Default for TlsClientOptions {
    fn default() -> Self {
        Self {
            verification: TlsServerVerification::WebPki,
            min_version: TlsMinVersion::Tls12,
            alpn_protocols: Vec::new(),
            session_cache_entries: 256,
        }
    }
}

/// `rustls` client configuration ready for `tokio_rustls::TlsConnector` (host side): provider
/// `aws-lc-rs` passed explicitly (never `ClientConfig::builder()`), TLS 1.2 and 1.3 (or 1.3
/// only), no 0-RTT, no client certificate, no key log, SNI sent for DNS names (never for an IP
/// address, RFC 6066 §3), server authenticated as `options.verification` says. ALPN or cache
/// settings out of bounds: `InputTooLarge`.
pub fn tls_client_config(options: &TlsClientOptions) -> Result<Arc<ClientConfig>, CryptoError> {
    build_client_config(options, webpki_root_store, Arc::new(DefaultTimeProvider))
}

/// Trust anchors of the `webpki-roots` crate (version fixed in Cargo.toml).
fn webpki_root_store() -> RootCertStore {
    RootCertStore {
        roots: webpki_roots::TLS_SERVER_ROOTS.to_vec(),
    }
}

/// Body of [`tls_client_config`]; roots and clock are parameters so that unit tests check the
/// `WebPki` path against the test authority at a fixed date.
fn build_client_config(
    options: &TlsClientOptions,
    roots: fn() -> RootCertStore,
    time_provider: Arc<dyn TimeProvider>,
) -> Result<Arc<ClientConfig>, CryptoError> {
    check_bounds(&options.alpn_protocols, options.session_cache_entries)?;
    let provider = Arc::new(aws_lc_rs::default_provider());
    let algorithms = provider.signature_verification_algorithms;
    // Never ClientConfig::builder(): no process-level provider exists when both rustls
    // providers are compiled in (workspace), and that constructor panics.
    let builder = ClientConfig::builder_with_details(provider, time_provider)
        .with_protocol_versions(protocol_versions(options.min_version))
        .map_err(|_| CryptoError::EncryptionFailed)?;
    let builder =
        match &options.verification {
            TlsServerVerification::WebPki => builder.with_root_certificates(roots()),
            TlsServerVerification::Opportunistic => builder
                .dangerous()
                .with_custom_certificate_verifier(Arc::new(OpportunisticVerifier { algorithms })),
            TlsServerVerification::Dane(tlsa) => builder
                .dangerous()
                .with_custom_certificate_verifier(Arc::new(DaneVerifier {
                    tlsa: Arc::clone(tlsa),
                    algorithms,
                })),
        };
    let mut config = builder.with_no_client_auth();
    config.enable_early_data = false;
    config.enable_sni = true;
    config.key_log = Arc::new(NoKeyLog {});
    config.alpn_protocols = options.alpn_protocols.clone();
    let dane = matches!(options.verification, TlsServerVerification::Dane(_));
    config.resumption = if options.session_cache_entries == 0 || dane {
        Resumption::disabled()
    } else {
        Resumption::in_memory_sessions(options.session_cache_entries)
    };
    Ok(Arc::new(config))
}

/// Verifier of the `Opportunistic` mode: any readable end-entity certificate is accepted
/// (no chain, date or name check), but the handshake signature is verified by the `aws-lc-rs`
/// algorithms against the key of that certificate, as `WebPkiServerVerifier` does.
#[derive(Debug)]
struct OpportunisticVerifier {
    algorithms: WebPkiSupportedAlgorithms,
}
impl ServerCertVerifier for OpportunisticVerifier {
    fn verify_server_cert(
        &self,
        end_entity: &CertificateDer<'_>,
        _intermediates: &[CertificateDer<'_>],
        _server_name: &ServerName<'_>,
        _ocsp_response: &[u8],
        _now: UnixTime,
    ) -> Result<ServerCertVerified, rustls::Error> {
        ParsedCertificate::try_from(end_entity)?;
        Ok(ServerCertVerified::assertion())
    }
    fn verify_tls12_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        verify_tls12_signature(message, cert, dss, &self.algorithms)
    }
    fn verify_tls13_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        verify_tls13_signature(message, cert, dss, &self.algorithms)
    }
    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        self.algorithms.supported_schemes()
    }
}

/// Verifier of the `Dane` mode: the chain is checked against the TLSA records (`dane.rs`), the
/// handshake signature by the `aws-lc-rs` algorithms against the key of the leaf certificate.
#[derive(Debug)]
struct DaneVerifier {
    tlsa: Arc<DaneTlsa>,
    algorithms: WebPkiSupportedAlgorithms,
}
impl ServerCertVerifier for DaneVerifier {
    fn verify_server_cert(
        &self,
        end_entity: &CertificateDer<'_>,
        intermediates: &[CertificateDer<'_>],
        _server_name: &ServerName<'_>,
        _ocsp_response: &[u8],
        now: UnixTime,
    ) -> Result<ServerCertVerified, rustls::Error> {
        self.tlsa
            .verify(end_entity, intermediates, now, self.algorithms.all)
            .map(|_| ServerCertVerified::assertion())
    }
    fn verify_tls12_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        verify_tls12_signature(message, cert, dss, &self.algorithms)
    }
    fn verify_tls13_signature(
        &self,
        message: &[u8],
        cert: &CertificateDer<'_>,
        dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        verify_tls13_signature(message, cert, dss, &self.algorithms)
    }
    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        self.algorithms.supported_schemes()
    }
}

/// What a finished client handshake negotiated, for logs, metrics and trace headers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TlsPeerInfo {
    /// `TLSv1.2` or `TLSv1.3`.
    pub version: &'static str,
    /// Cipher suite, `rustls` name (e.g. `TLS13_AES_256_GCM_SHA384`).
    pub cipher_suite: &'static str,
    /// Whether the server was authenticated (`WebPki` mode, or `Dane` mode with `dane` set).
    pub verified: bool,
    /// `Dane` mode: the TLSA record that authenticated the server; `None` in the other modes.
    pub dane: Option<TlsaMatch>,
}

/// Negotiated version and cipher suite of `connection`, made with a configuration of
/// [`tls_client_config`] in mode `verification` (a connection does not record its verifier).
/// `None` while the handshake is in progress. In `Dane` mode, the presented chain is checked
/// again against the records at the current time to name the matching record (no session is
/// resumed in this mode, the chain is the one the verifier accepted); should that check fail
/// (a DANE-TA chain expiring in between), `verified` is false and `dane` is `None`.
pub fn tls_peer_info(
    connection: &ClientConnection,
    verification: &TlsServerVerification,
) -> Option<TlsPeerInfo> {
    if connection.is_handshaking() {
        return None;
    }
    let version = match connection.protocol_version()? {
        ProtocolVersion::TLSv1_2 => "TLSv1.2",
        ProtocolVersion::TLSv1_3 => "TLSv1.3",
        _ => return None,
    };
    let cipher_suite = connection.negotiated_cipher_suite()?.suite().as_str()?;
    let (verified, dane) = match verification {
        TlsServerVerification::Opportunistic => (false, None),
        TlsServerVerification::WebPki => (true, None),
        TlsServerVerification::Dane(tlsa) => {
            let algorithms = aws_lc_rs::default_provider()
                .signature_verification_algorithms
                .all;
            let dane = connection
                .peer_certificates()
                .and_then(|chain| chain.split_first())
                .and_then(|(leaf, intermediates)| {
                    tlsa.verify(leaf, intermediates, UnixTime::now(), algorithms)
                        .ok()
                });
            (dane.is_some(), dane)
        }
    };
    Some(TlsPeerInfo {
        version,
        cipher_suite,
        verified,
        dane,
    })
}

#[cfg(test)]
mod client_tests {
    //! `WebPki` path checked against the test authority at fixed dates (the public function
    //! only trusts `webpki-roots`, which no test certificate chains to).
    use super::*;
    use rustls::server::ServerConnection;
    use rustls::{CertificateError, Error};

    macro_rules! fixture {
        ($name:literal) => {
            include_bytes!(concat!("../tests/fixtures/tls_test_only/", $name)).as_slice()
        };
    }

    /// 2027-01-01T00:00:00Z: inside the validity of the test certificates.
    const VALID: u64 = 1_798_761_600;
    /// 2040-01-01T00:00:00Z: after the end of their validity (2036).
    const EXPIRED: u64 = 2_208_988_800;

    #[derive(Debug)]
    struct FixedTime(u64);
    impl TimeProvider for FixedTime {
        fn current_time(&self) -> Option<UnixTime> {
            Some(UnixTime::since_unix_epoch(std::time::Duration::from_secs(
                self.0,
            )))
        }
    }

    fn test_roots() -> RootCertStore {
        let mut roots = RootCertStore::empty();
        for certificate in CertificateDer::pem_slice_iter(fixture!("ca.pem")) {
            roots.add(certificate.unwrap()).unwrap();
        }
        roots
    }

    fn client(verification: TlsServerVerification, at: u64) -> Arc<ClientConfig> {
        let options = TlsClientOptions {
            verification,
            ..TlsClientOptions::default()
        };
        build_client_config(&options, test_roots, Arc::new(FixedTime(at))).unwrap()
    }

    fn server() -> Arc<ServerConfig> {
        let key = TlsCertifiedKey::from_pem(
            fixture!("p256.chain.pem"),
            SecretBytes::new(fixture!("p256.key.pem").to_vec()).unwrap(),
        )
        .unwrap();
        tls_server_config(
            TlsCertificateStore::new(Some(key)),
            &TlsServerOptions::default(),
        )
        .unwrap()
    }

    fn handshake(client: Arc<ClientConfig>, name: &str) -> Result<ClientConnection, Error> {
        let mut client =
            ClientConnection::new(client, ServerName::try_from(name.to_owned()).unwrap())?;
        let mut server = ServerConnection::new(server())?;
        for _ in 0..8 {
            let mut flight = Vec::new();
            while client.wants_write() {
                client.write_tls(&mut flight).unwrap();
            }
            let mut reader = flight.as_slice();
            while !reader.is_empty() {
                server.read_tls(&mut reader).unwrap();
                server.process_new_packets()?;
            }
            let mut flight = Vec::new();
            while server.wants_write() {
                server.write_tls(&mut flight).unwrap();
            }
            let mut reader = flight.as_slice();
            while !reader.is_empty() {
                client.read_tls(&mut reader).unwrap();
                client.process_new_packets()?;
            }
        }
        assert!(!client.is_handshaking());
        Ok(client)
    }

    #[test]
    fn webpki_accepts_a_chain_to_a_trusted_root_with_the_right_name() {
        let connection = handshake(
            client(TlsServerVerification::WebPki, VALID),
            "mail.example.test",
        )
        .unwrap();
        let info = tls_peer_info(&connection, &TlsServerVerification::WebPki).unwrap();
        assert!(info.verified);
        assert_eq!(info.version, "TLSv1.3");
    }

    #[test]
    fn webpki_refuses_a_wrong_name() {
        let error = handshake(
            client(TlsServerVerification::WebPki, VALID),
            "other.example.test",
        )
        .unwrap_err();
        assert!(
            matches!(
                error,
                Error::InvalidCertificate(CertificateError::NotValidForNameContext { .. })
            ),
            "{error:?}"
        );
    }

    #[test]
    fn webpki_refuses_an_expired_certificate() {
        let error = handshake(
            client(TlsServerVerification::WebPki, EXPIRED),
            "mail.example.test",
        )
        .unwrap_err();
        assert!(
            matches!(
                error,
                Error::InvalidCertificate(CertificateError::ExpiredContext { .. })
            ),
            "{error:?}"
        );
    }

    #[test]
    fn opportunistic_ignores_dates_and_names() {
        for (name, at) in [
            ("mail.example.test", EXPIRED),
            ("other.example.test", VALID),
        ] {
            let connection =
                handshake(client(TlsServerVerification::Opportunistic, at), name).unwrap();
            let info = tls_peer_info(&connection, &TlsServerVerification::Opportunistic).unwrap();
            assert!(!info.verified);
        }
    }

    #[test]
    fn public_webpki_roots_are_the_fixed_crate_roots() {
        let roots = webpki_root_store();
        assert_eq!(roots.len(), webpki_roots::TLS_SERVER_ROOTS.len());
        assert!(roots.len() > 100);
    }
}
