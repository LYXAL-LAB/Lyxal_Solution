//! DANE for SMTP (RFC 6698, 7671, 7672): TLSA records of a mail exchanger and the check of the
//! certificate chain a server presents against them (sub-lot 7e of the mail programme, plan
//! §9.4, CTO decision W3).
//!
//! Written for Lyxal from the RFCs; Mox (`github.com/mjl-/mox`, package `dane`, MIT) was read as
//! a reference of behaviour only, no code was taken (SOURCES.md). What the DNS says (DNSSEC
//! validation, TLSA base domain, CNAME expansion, choice between DANE, MTA-STS and opportunistic
//! TLS) belongs to the mail crates; this module only compares certificates.
//!
//! Rules (RFC 7672 §3.1, §3.2):
//! * usages DANE-TA (2) and DANE-EE (3) only: PKIX-TA (0) and PKIX-EE (1) are unusable for SMTP,
//!   like unknown usages, selectors and matching types ([`TlsaRecord::from_parts`] returns
//!   `Ok(None)`);
//! * DANE-EE: the leaf certificate (whole, or its public key) matches; neither name nor validity
//!   dates nor issuer are checked;
//! * DANE-TA: a certificate of the presented chain matches (or the record holds the full trust
//!   anchor certificate, which the server may omit, RFC 7671 §5.2.2); the chain from the leaf to
//!   that anchor is verified by `rustls-webpki` (signatures, dates, server authentication usage)
//!   and the leaf name must be one of the reference names (TLSA base domain, MX name);
//! * DANE-TA by certificate (selector Cert, 0): the whole anchor certificate is authenticated by
//!   the record, so its constraints apply (RFC 7672 §3.1.2): name constraints (kept by
//!   `rustls-webpki` in the anchor) and the `pathLenConstraint` of its `basicConstraints`, read
//!   here (`anchor_path_len`): a chain with more intermediates between the leaf and the anchor
//!   is refused (`PathLenConstraintViolated`) unless another path through the presented
//!   certificates stays within the limit. Every intermediate counts, self-issued ones included (stricter than RFC 5280
//!   §6.1.4 l, as `rustls-webpki` does for the intermediates themselves). The constraint applies
//!   whenever present, `cA` asserted or not (fail closed). `cA=TRUE` is not required of the
//!   anchor: neither RFC 7671 nor 7672 requires it, RFC 5280 §6.1 does not process the trust
//!   anchor as a certificate of the path, and an anchor without `basicConstraints` gets no
//!   length limit. DANE-TA by key (selector SPKI, 1): only the key is authenticated, the other
//!   fields of a presented certificate are not, so no constraint is carried (RFC 7672 §3.1.2
//!   advises against SPKI anchors for that reason);
//! * the handshake signature is always verified against the leaf key (verifier of `tls.rs`).
use crate::CryptoError;
use rustls::client::{verify_server_cert_signed_by_trust_anchor, verify_server_name};
use rustls::pki_types::{CertificateDer, ServerName, SignatureVerificationAlgorithm, UnixTime};
use rustls::server::ParsedCertificate;
use rustls::{CertificateError, OtherError, RootCertStore};
use std::fmt;
use std::sync::Arc;

/// Largest number of TLSA records in one [`DaneTlsa`].
pub const DANE_MAX_TLSA_RECORDS: usize = 32;
/// Largest number of reference names in one [`DaneTlsa`] (RFC 7672 §3.2.2: TLSA base domain,
/// MX name, and their CNAME-expanded forms).
pub const DANE_MAX_REFERENCE_NAMES: usize = 4;
/// Largest association data of a `Full` (0) TLSA record, in bytes.
pub const TLSA_MAX_FULL_BYTES: usize = 8 * 1024;
const SHA256_BYTES: usize = 32;
const SHA512_BYTES: usize = 64;

/// Certificate usage field of a TLSA record usable for SMTP (RFC 7672 §3.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TlsaUsage {
    /// DANE-TA (2): trust anchor of the chain.
    DaneTa,
    /// DANE-EE (3): the end-entity certificate itself.
    DaneEe,
}
impl TlsaUsage {
    /// Value of the field in the DNS record.
    pub fn code(self) -> u8 {
        match self {
            Self::DaneTa => 2,
            Self::DaneEe => 3,
        }
    }
}

/// Selector field of a TLSA record: what part of the certificate is matched.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TlsaSelector {
    /// Cert (0): the whole certificate, DER.
    FullCertificate,
    /// SPKI (1): its `SubjectPublicKeyInfo`, DER.
    SubjectPublicKeyInfo,
}
impl TlsaSelector {
    /// Value of the field in the DNS record.
    pub fn code(self) -> u8 {
        match self {
            Self::FullCertificate => 0,
            Self::SubjectPublicKeyInfo => 1,
        }
    }
}

/// Matching type field of a TLSA record: how the selected bytes are compared.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TlsaMatching {
    /// Full (0): the selected bytes themselves.
    Full,
    /// SHA2-256 (1).
    Sha256,
    /// SHA2-512 (2).
    Sha512,
}
impl TlsaMatching {
    /// Value of the field in the DNS record.
    pub fn code(self) -> u8 {
        match self {
            Self::Full => 0,
            Self::Sha256 => 1,
            Self::Sha512 => 2,
        }
    }
}

/// Which record authenticated a connection (for logs, metrics and TLS reports).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TlsaMatch {
    /// Usage of the matching record.
    pub usage: TlsaUsage,
    /// Selector of the matching record.
    pub selector: TlsaSelector,
    /// Matching type of the matching record.
    pub matching: TlsaMatching,
}

/// One usable TLSA record. Its data are public (published in the DNS): `Debug` shows them in
/// hexadecimal (digests) or by length (`Full`).
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct TlsaRecord {
    usage: TlsaUsage,
    selector: TlsaSelector,
    matching: TlsaMatching,
    data: Vec<u8>,
}

impl TlsaRecord {
    /// Record from the four fields of the DNS answer.
    ///
    /// `Ok(None)`: usage (PKIX-TA 0, PKIX-EE 1, unknown), selector or matching type not usable
    /// for SMTP (RFC 7672 §3.1.3), the record is ignored. `Err`: usable fields but malformed
    /// data — `InvalidTlsaRecord` for a digest of the wrong length (32 bytes for SHA-256, 64
    /// for SHA-512), empty `Full` data, a `Full` certificate that is not a readable certificate
    /// or a `Full` public key that is not one DER sequence; `InputTooLarge` beyond 8 KiB. A
    /// malformed record is unusable too (RFC 7672 §2.2): the caller drops it, and uses no DANE
    /// at all when no usable record is left (plan §9.3 of the mail crate).
    pub fn from_parts(
        usage: u8,
        selector: u8,
        matching: u8,
        data: &[u8],
    ) -> Result<Option<Self>, CryptoError> {
        let usage = match usage {
            2 => TlsaUsage::DaneTa,
            3 => TlsaUsage::DaneEe,
            _ => return Ok(None),
        };
        let selector = match selector {
            0 => TlsaSelector::FullCertificate,
            1 => TlsaSelector::SubjectPublicKeyInfo,
            _ => return Ok(None),
        };
        let matching = match matching {
            0 => TlsaMatching::Full,
            1 => TlsaMatching::Sha256,
            2 => TlsaMatching::Sha512,
            _ => return Ok(None),
        };
        match matching {
            TlsaMatching::Sha256 if data.len() != SHA256_BYTES => {
                return Err(CryptoError::InvalidTlsaRecord)
            }
            TlsaMatching::Sha512 if data.len() != SHA512_BYTES => {
                return Err(CryptoError::InvalidTlsaRecord)
            }
            TlsaMatching::Full if data.len() > TLSA_MAX_FULL_BYTES => {
                return Err(CryptoError::InputTooLarge)
            }
            TlsaMatching::Full if data.is_empty() => return Err(CryptoError::InvalidTlsaRecord),
            TlsaMatching::Full => {
                let readable = match selector {
                    TlsaSelector::FullCertificate => {
                        webpki::anchor_from_trusted_cert(&CertificateDer::from(data)).is_ok()
                    }
                    TlsaSelector::SubjectPublicKeyInfo => is_one_der_sequence(data),
                };
                if !readable {
                    return Err(CryptoError::InvalidTlsaRecord);
                }
            }
            TlsaMatching::Sha256 | TlsaMatching::Sha512 => {}
        }
        Ok(Some(Self {
            usage,
            selector,
            matching,
            data: data.to_vec(),
        }))
    }
    /// Certificate usage.
    pub fn usage(&self) -> TlsaUsage {
        self.usage
    }
    /// Selector.
    pub fn selector(&self) -> TlsaSelector {
        self.selector
    }
    /// Matching type.
    pub fn matching(&self) -> TlsaMatching {
        self.matching
    }
    /// Certificate association data.
    pub fn data(&self) -> &[u8] {
        &self.data
    }
    fn describe(&self) -> TlsaMatch {
        TlsaMatch {
            usage: self.usage,
            selector: self.selector,
            matching: self.matching,
        }
    }
    /// Whether `certificate` (parsed as `parsed`) matches this record.
    fn matches(&self, certificate: &CertificateDer<'_>, parsed: &ParsedCertificate<'_>) -> bool {
        let spki;
        let selected: &[u8] = match self.selector {
            TlsaSelector::FullCertificate => certificate.as_ref(),
            TlsaSelector::SubjectPublicKeyInfo => {
                spki = parsed.subject_public_key_info();
                spki.as_ref()
            }
        };
        match self.matching {
            TlsaMatching::Full => selected == self.data.as_slice(),
            TlsaMatching::Sha256 => {
                crate::hash::sha256(selected).as_slice() == self.data.as_slice()
            }
            TlsaMatching::Sha512 => {
                ::aws_lc_rs::digest::digest(&::aws_lc_rs::digest::SHA512, selected).as_ref()
                    == self.data.as_slice()
            }
        }
    }
}
impl fmt::Debug for TlsaRecord {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut out = f.debug_struct("TlsaRecord");
        out.field("usage", &self.usage)
            .field("selector", &self.selector)
            .field("matching", &self.matching);
        match self.matching {
            TlsaMatching::Full => out.field("data_len", &self.data.len()),
            TlsaMatching::Sha256 | TlsaMatching::Sha512 => {
                out.field("data", &hex::encode(&self.data))
            }
        };
        out.finish()
    }
}

/// `data` is exactly one DER `SEQUENCE` (tag, definite minimal length, contents to the end).
fn is_one_der_sequence(data: &[u8]) -> bool {
    let (Some(&0x30), Some(&first)) = (data.first(), data.get(1)) else {
        return false;
    };
    let (length, header) = match first {
        0..=0x7f => (usize::from(first), 2),
        0x81 => match data.get(2) {
            Some(&byte) if byte >= 0x80 => (usize::from(byte), 3),
            _ => return false,
        },
        0x82 => match (data.get(2), data.get(3)) {
            (Some(&high), Some(&low)) if high != 0 => {
                ((usize::from(high) << 8) | usize::from(low), 4)
            }
            _ => return false,
        },
        _ => return false,
    };
    header + length == data.len()
}

/// TLSA records of one mail exchanger and the names its certificate may carry (RFC 7672 §3.2.2),
/// given to [`super::TlsServerVerification::Dane`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DaneTlsa {
    records: Vec<TlsaRecord>,
    reference_names: Vec<ServerName<'static>>,
}

impl DaneTlsa {
    /// `records`: the usable records of the TLSA RRset, 1 to 32 (empty: `InvalidTlsaRecord`;
    /// more: `InputTooLarge`). `reference_names`: TLSA base domain and MX name (and their
    /// CNAME-expanded forms), 1 to 4 DNS names, ASCII case ignored, one final dot allowed;
    /// empty, IP address, wildcard or invalid name: `InvalidServerName`; more: `InputTooLarge`.
    /// The names are only checked for DANE-TA records (RFC 7672 §3.2.2).
    pub fn new(
        records: Vec<TlsaRecord>,
        reference_names: Vec<String>,
    ) -> Result<Self, CryptoError> {
        if records.len() > DANE_MAX_TLSA_RECORDS || reference_names.len() > DANE_MAX_REFERENCE_NAMES
        {
            return Err(CryptoError::InputTooLarge);
        }
        if records.is_empty() {
            return Err(CryptoError::InvalidTlsaRecord);
        }
        if reference_names.is_empty() {
            return Err(CryptoError::InvalidServerName);
        }
        let reference_names = reference_names
            .into_iter()
            .map(|name| reference_name(&name))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Self {
            records,
            reference_names,
        })
    }
    /// The records, in the order given.
    pub fn records(&self) -> &[TlsaRecord] {
        &self.records
    }

    /// Check of a presented chain (`end_entity` then `intermediates`, as sent by the server) at
    /// `now`: DANE-EE records first, then DANE-TA records, each in the order given; the first
    /// that authenticates the chain is returned. No match: `ApplicationVerificationFailure`;
    /// unreadable leaf: `BadEncoding`; a DANE-TA anchor found but its chain or name refused:
    /// the first such refusal (expired, unknown issuer, wrong name…), as `rustls` reports it.
    pub(super) fn verify(
        &self,
        end_entity: &CertificateDer<'_>,
        intermediates: &[CertificateDer<'_>],
        now: UnixTime,
        algorithms: &[&dyn SignatureVerificationAlgorithm],
    ) -> Result<TlsaMatch, rustls::Error> {
        let leaf = ParsedCertificate::try_from(end_entity)
            .map_err(|_| rustls::Error::InvalidCertificate(CertificateError::BadEncoding))?;
        for record in self.records.iter().filter(|r| r.usage == TlsaUsage::DaneEe) {
            if record.matches(end_entity, &leaf) {
                return Ok(record.describe());
            }
        }
        let mut refusal = None;
        for record in self.records.iter().filter(|r| r.usage == TlsaUsage::DaneTa) {
            let Some(anchor) = self.anchor(record, end_entity, &leaf, intermediates) else {
                continue;
            };
            let constrained = record.selector == TlsaSelector::FullCertificate;
            let checked = self.verify_chain(
                end_entity,
                &leaf,
                &anchor,
                constrained,
                intermediates,
                now,
                algorithms,
            );
            match checked {
                Ok(()) => return Ok(record.describe()),
                Err(error) => {
                    refusal.get_or_insert(error);
                }
            }
        }
        Err(refusal.unwrap_or(rustls::Error::InvalidCertificate(
            CertificateError::ApplicationVerificationFailure,
        )))
    }

    /// Trust anchor designated by a DANE-TA `record`: the full certificate it holds (the server
    /// may omit it, RFC 7671 §5.2.2), otherwise the first presented certificate that matches.
    fn anchor(
        &self,
        record: &TlsaRecord,
        end_entity: &CertificateDer<'_>,
        leaf: &ParsedCertificate<'_>,
        intermediates: &[CertificateDer<'_>],
    ) -> Option<CertificateDer<'static>> {
        if record.selector == TlsaSelector::FullCertificate && record.matching == TlsaMatching::Full
        {
            return Some(CertificateDer::from(record.data.clone()));
        }
        if record.matches(end_entity, leaf) {
            return Some(end_entity.clone().into_owned());
        }
        intermediates.iter().find_map(|certificate| {
            let parsed = ParsedCertificate::try_from(certificate).ok()?;
            record
                .matches(certificate, &parsed)
                .then(|| certificate.clone().into_owned())
        })
    }

    /// Chain from the leaf to `anchor`, then the reference names. `constrained`: the whole
    /// anchor certificate is authenticated (selector Cert), its `pathLenConstraint` applies.
    #[allow(clippy::too_many_arguments)]
    fn verify_chain(
        &self,
        end_entity: &CertificateDer<'_>,
        leaf: &ParsedCertificate<'_>,
        anchor_certificate: &CertificateDer<'_>,
        constrained: bool,
        intermediates: &[CertificateDer<'_>],
        now: UnixTime,
        algorithms: &[&dyn SignatureVerificationAlgorithm],
    ) -> Result<(), rustls::Error> {
        let bad_encoding = || rustls::Error::InvalidCertificate(CertificateError::BadEncoding);
        let anchor =
            webpki::anchor_from_trusted_cert(anchor_certificate).map_err(|_| bad_encoding())?;
        let path_len = if constrained {
            anchor_path_len(anchor_certificate.as_ref()).ok_or_else(bad_encoding)?
        } else {
            None
        };
        let roots = RootCertStore {
            roots: vec![anchor.to_owned()],
        };
        // Signatures, dates, usage, name constraints, with the error kinds of `rustls`.
        verify_server_cert_signed_by_trust_anchor(leaf, &roots, intermediates, now, algorithms)?;
        if let Some(allowed) = path_len {
            // Same search again, refusing the paths longer than the anchor allows: another
            // path through the presented certificates may still be accepted.
            let end_entity =
                webpki::EndEntityCert::try_from(end_entity).map_err(|_| bad_encoding())?;
            let within = |path: &webpki::VerifiedPath<'_>| {
                if path.intermediate_certificates().count() > usize::from(allowed) {
                    Err(webpki::Error::PathLenConstraintViolated)
                } else {
                    Ok(())
                }
            };
            end_entity
                .verify_for_usage(
                    algorithms,
                    &roots.roots,
                    intermediates,
                    now,
                    webpki::KeyUsage::server_auth(),
                    None,
                    Some(&within),
                )
                .map_err(|error| {
                    rustls::Error::InvalidCertificate(CertificateError::Other(OtherError(
                        Arc::new(error),
                    )))
                })?;
        }
        let mut refusal = None;
        for name in &self.reference_names {
            match verify_server_name(leaf, name) {
                Ok(()) => return Ok(()),
                Err(error) => {
                    refusal.get_or_insert(error);
                }
            }
        }
        Err(refusal.unwrap_or(rustls::Error::InvalidCertificate(
            CertificateError::NotValidForName,
        )))
    }
}

/// `pathLenConstraint` of the `basicConstraints` extension of a certificate (RFC 5280
/// §4.2.1.9), read from its DER: `Some(None)` without the extension or without the field (and
/// beyond 255, more than any chain `rustls-webpki` builds), `Some(Some(n))` otherwise, `None`
/// when the structure is malformed (extension repeated, negative or empty integer, trailing
/// bytes). Bounded: the certificate is at most a few KiB, lengths of 1 to 3 bytes only.
pub(super) fn anchor_path_len(certificate: &[u8]) -> Option<Option<u8>> {
    const BASIC_CONSTRAINTS: &[u8] = &[0x55, 0x1d, 0x13];
    let (certificate, rest) = der_element(certificate, 0x30)?;
    let (tbs, _) = der_element(certificate, 0x30)?;
    if !rest.is_empty() {
        return None;
    }
    // TBSCertificate: version, serial, signature, issuer, validity, subject, key, optional
    // unique identifiers, then the extensions in `[3]`.
    let mut fields = tbs;
    let mut extensions = None;
    while !fields.is_empty() {
        let (&tag, _) = fields.split_first()?;
        let (content, rest) = der_element(fields, tag)?;
        if tag == 0xa3 {
            extensions = Some(content);
        }
        fields = rest;
    }
    let Some(extensions) = extensions else {
        return Some(None);
    };
    let (mut list, rest) = der_element(extensions, 0x30)?;
    if !rest.is_empty() {
        return None;
    }
    let mut found = None;
    while !list.is_empty() {
        let (extension, rest) = der_element(list, 0x30)?;
        list = rest;
        let (oid, mut extension) = der_element(extension, 0x06)?;
        if oid != BASIC_CONSTRAINTS {
            continue;
        }
        if found.is_some() {
            return None;
        }
        if extension.first() == Some(&0x01) {
            extension = der_element(extension, 0x01)?.1;
        }
        let (value, rest) = der_element(extension, 0x04)?;
        if !rest.is_empty() {
            return None;
        }
        found = Some(basic_constraints_path_len(value)?);
    }
    Some(found.flatten())
}

/// `BasicConstraints ::= SEQUENCE { cA BOOLEAN DEFAULT FALSE, pathLenConstraint INTEGER
/// (0..MAX) OPTIONAL }`.
pub(super) fn basic_constraints_path_len(value: &[u8]) -> Option<Option<u8>> {
    let (mut fields, rest) = der_element(value, 0x30)?;
    if !rest.is_empty() {
        return None;
    }
    if fields.first() == Some(&0x01) {
        fields = der_element(fields, 0x01)?.1;
    }
    if fields.is_empty() {
        return Some(None);
    }
    let (integer, rest) = der_element(fields, 0x02)?;
    if !rest.is_empty() {
        return None;
    }
    match integer {
        [] => None,
        [first, ..] if first & 0x80 != 0 => None,
        [value] => Some(Some(*value)),
        [0, value] => Some(Some(*value)),
        _ => Some(None),
    }
}

/// First DER element of `input` if its tag is `tag`: (contents, rest). Definite lengths of at
/// most 3 bytes (16 MiB), never beyond the input.
fn der_element(input: &[u8], tag: u8) -> Option<(&[u8], &[u8])> {
    let (&found, input) = input.split_first()?;
    if found != tag {
        return None;
    }
    let (&first, input) = input.split_first()?;
    let (length, input) = match first {
        0..=0x7f => (usize::from(first), input),
        0x81..=0x83 => {
            let count = usize::from(first & 0x7f);
            let (bytes, input) = input.split_at_checked(count)?;
            let length = bytes
                .iter()
                .fold(0usize, |length, byte| (length << 8) | usize::from(*byte));
            (length, input)
        }
        _ => return None,
    };
    input.split_at_checked(length)
}

/// Lowercase DNS name without its final dot; never an IP address nor a wildcard.
fn reference_name(name: &str) -> Result<ServerName<'static>, CryptoError> {
    let name = name.strip_suffix('.').unwrap_or(name).to_ascii_lowercase();
    if name.is_empty() || name.contains('*') {
        return Err(CryptoError::InvalidServerName);
    }
    match ServerName::try_from(name) {
        Ok(server_name @ ServerName::DnsName(_)) => Ok(server_name),
        _ => Err(CryptoError::InvalidServerName),
    }
}
