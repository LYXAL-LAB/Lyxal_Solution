//! `Dane` mode at fixed dates: real in-memory handshakes against the server of
//! `tls_server_config` (or a server built here to misbehave). Expected digests computed by
//! OpenSSL (`tests/fixtures/README.md`); cases transposed from Mox `dane_test.go` (MIT,
//! behaviour only): EE by SPKI SHA-256 / SHA-512 / Full, TA by certificate SHA-256 and Full
//! (anchor not sent), TA absent from the chain, TA with a wrong name, TA expired, malformed
//! records, mixed usable and unusable records. Written for Lyxal: path length of a DANE-TA
//! anchor given by its certificate (RFC 7672 §3.1.2, chains `dane_pathlen*.pem`, `dane_nobc.pem`).
use super::*;
use rustls::server::ServerConnection;
use rustls::{CertificateError, Error, HandshakeKind};

macro_rules! fixture {
    ($name:literal) => {
        include_bytes!(concat!("../../tests/fixtures/tls_test_only/", $name)).as_slice()
    };
}

/// 2027-01-01T00:00:00Z: inside the validity of every test certificate.
const VALID: u64 = 1_798_761_600;
/// 2040-01-01T00:00:00Z: after the end of their validity (2036).
const EXPIRED: u64 = 2_208_988_800;

/// `selfsigned` (mail.example.test, self-signed): SHA-256 of the certificate, SHA-256 and
/// SHA-512 of its SPKI.
const SELF_CERT_SHA256: &str = "b837faca5a1a232109a6125bba76ce9a3e0e63c8f35185cc14c806d8c9b57f5d";
const SELF_SPKI_SHA256: &str = "e96c4519f52b118fe31cdb1841b8d296ab10e1046ce0541db23c4d9b7691a3bd";
const SELF_SPKI_SHA512: &str = "0c8302721f109a7701cc936c876d6d5af0a8e2c274886228f2e357c3938711b2\
                                a4deae962a553eb46e026dcae440c0ef9cd33964c7f08c776ae3f4a108b996b1";
/// Test authority `ca.pem` (sent in the `p256` chain): SHA-256 of the certificate.
const CA_CERT_SHA256: &str = "f3355726b8cc95422b20acb82cb3517258aec63b0b645fdfd3a092b2f2e871cd";
/// `dane_root.pem` (never sent): SHA-256 of the certificate.
const DANE_ROOT_CERT_SHA256: &str =
    "e7fc3249f99d24b02b838709697c2624eae07028252921f3da3d2cd0d4182e82";
/// Intermediate of the `dane` chain (sent): SHA-512 of its SPKI.
const DANE_INT_SPKI_SHA512: &str = "b82bbe4fb9bb2315381a351ca662b1c8b0a46cbab05c8cbe7b75099c366c4acc\
                                    2917f26b04a3c7da62a484cadb970ed9edc2564d9e16afa434b7cf1a40280d07";

#[derive(Debug)]
struct FixedTime(u64);
impl TimeProvider for FixedTime {
    fn current_time(&self) -> Option<UnixTime> {
        Some(UnixTime::since_unix_epoch(std::time::Duration::from_secs(
            self.0,
        )))
    }
}

fn record(usage: u8, selector: u8, matching: u8, data: &[u8]) -> TlsaRecord {
    TlsaRecord::from_parts(usage, selector, matching, data)
        .unwrap()
        .unwrap()
}

fn hex_record(usage: u8, selector: u8, matching: u8, data: &str) -> TlsaRecord {
    record(usage, selector, matching, &hex::decode(data).unwrap())
}

fn first_der(pem: &[u8]) -> Vec<u8> {
    CertificateDer::pem_slice_iter(pem)
        .next()
        .unwrap()
        .unwrap()
        .to_vec()
}

fn dane(records: Vec<TlsaRecord>, names: &[&str]) -> TlsServerVerification {
    TlsServerVerification::Dane(Arc::new(
        DaneTlsa::new(records, names.iter().map(|n| (*n).to_owned()).collect()).unwrap(),
    ))
}

fn client(verification: TlsServerVerification, at: u64) -> Arc<ClientConfig> {
    let options = TlsClientOptions {
        verification,
        ..TlsClientOptions::default()
    };
    build_client_config(&options, RootCertStore::empty, Arc::new(FixedTime(at))).unwrap()
}

fn server(chain: &[u8], key: &[u8]) -> Arc<ServerConfig> {
    let key = TlsCertifiedKey::from_pem(chain, SecretBytes::new(key.to_vec()).unwrap()).unwrap();
    tls_server_config(
        TlsCertificateStore::new(Some(key)),
        &TlsServerOptions::default(),
    )
    .unwrap()
}

fn self_signed_server() -> Arc<ServerConfig> {
    server(
        fixture!("selfsigned.chain.pem"),
        fixture!("selfsigned.key.pem"),
    )
}
fn p256_server() -> Arc<ServerConfig> {
    server(fixture!("p256.chain.pem"), fixture!("p256.key.pem"))
}
fn dane_server() -> Arc<ServerConfig> {
    server(fixture!("dane.chain.pem"), fixture!("dane.key.pem"))
}

fn handshake(
    client: Arc<ClientConfig>,
    server: &Arc<ServerConfig>,
    name: &str,
) -> Result<ClientConnection, Error> {
    let mut client = ClientConnection::new(client, ServerName::try_from(name.to_owned()).unwrap())?;
    let mut server = ServerConnection::new(Arc::clone(server))?;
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

fn accepted(
    verification: TlsServerVerification,
    at: u64,
    server: &Arc<ServerConfig>,
    name: &str,
) -> TlsaMatch {
    let connection = handshake(client(verification.clone(), at), server, name).unwrap();
    let info = tls_peer_info(&connection, &verification).unwrap();
    assert!(info.verified);
    info.dane.unwrap()
}

fn refused(
    verification: TlsServerVerification,
    at: u64,
    server: &Arc<ServerConfig>,
    name: &str,
) -> CertificateError {
    match handshake(client(verification, at), server, name).unwrap_err() {
        Error::InvalidCertificate(error) => error,
        other => panic!("unexpected error {other:?}"),
    }
}

fn expected(usage: TlsaUsage, selector: TlsaSelector, matching: TlsaMatching) -> TlsaMatch {
    TlsaMatch {
        usage,
        selector,
        matching,
    }
}

#[test]
fn dane_ee_ignores_name_dates_and_issuer() {
    let ee = dane(
        vec![hex_record(3, 1, 1, SELF_SPKI_SHA256)],
        &["other.example.test"],
    );
    // Self-signed, expired, other name than the reference name and the SNI: accepted.
    for (at, name) in [(VALID, "mail.example.test"), (EXPIRED, "nowhere.test")] {
        assert_eq!(
            accepted(ee.clone(), at, &self_signed_server(), name),
            expected(
                TlsaUsage::DaneEe,
                TlsaSelector::SubjectPublicKeyInfo,
                TlsaMatching::Sha256
            )
        );
    }
}

#[test]
fn dane_ee_selectors_and_matching_types() {
    let leaf = first_der(fixture!("selfsigned.chain.pem"));
    let spki = ParsedCertificate::try_from(&CertificateDer::from(leaf.as_slice()))
        .unwrap()
        .subject_public_key_info()
        .to_vec();
    let cases = [
        (
            hex_record(3, 0, 1, SELF_CERT_SHA256),
            TlsaSelector::FullCertificate,
            TlsaMatching::Sha256,
        ),
        (
            hex_record(3, 1, 2, SELF_SPKI_SHA512),
            TlsaSelector::SubjectPublicKeyInfo,
            TlsaMatching::Sha512,
        ),
        (
            record(3, 0, 0, &leaf),
            TlsaSelector::FullCertificate,
            TlsaMatching::Full,
        ),
        (
            record(3, 1, 0, &spki),
            TlsaSelector::SubjectPublicKeyInfo,
            TlsaMatching::Full,
        ),
    ];
    for (record, selector, matching) in cases {
        let verification = dane(vec![record], &["mail.example.test"]);
        assert_eq!(
            accepted(
                verification,
                EXPIRED,
                &self_signed_server(),
                "mail.example.test"
            ),
            expected(TlsaUsage::DaneEe, selector, matching)
        );
    }
}

#[test]
fn no_matching_record_is_refused() {
    let zero = record(3, 1, 1, &[0; 32]);
    let other_key = hex_record(3, 1, 1, CA_CERT_SHA256);
    // A DANE-TA record naming a certificate that the server does not send.
    let absent_anchor = hex_record(2, 0, 1, DANE_ROOT_CERT_SHA256);
    for records in [vec![zero], vec![other_key, absent_anchor]] {
        assert_eq!(
            refused(
                dane(records, &["mail.example.test"]),
                VALID,
                &self_signed_server(),
                "mail.example.test"
            ),
            CertificateError::ApplicationVerificationFailure
        );
    }
}

#[test]
fn dane_ta_checks_chain_name_and_dates() {
    let ta = || vec![hex_record(2, 0, 1, CA_CERT_SHA256)];
    // Reference names: TLSA base domain then MX name; the leaf carries the second one.
    assert_eq!(
        accepted(
            dane(ta(), &["base.example.test", "MAIL.example.test."]),
            VALID,
            &p256_server(),
            "base.example.test"
        ),
        expected(
            TlsaUsage::DaneTa,
            TlsaSelector::FullCertificate,
            TlsaMatching::Sha256
        )
    );
    // The SNI of the connection is not a reference name.
    let wrong_name = refused(
        dane(ta(), &["other.example.test"]),
        VALID,
        &p256_server(),
        "mail.example.test",
    );
    assert!(
        matches!(wrong_name, CertificateError::NotValidForNameContext { .. }),
        "{wrong_name:?}"
    );
    let expired = refused(
        dane(ta(), &["mail.example.test"]),
        EXPIRED,
        &p256_server(),
        "mail.example.test",
    );
    assert!(
        matches!(expired, CertificateError::ExpiredContext { .. }),
        "{expired:?}"
    );
}

#[test]
fn dane_ta_intermediate_and_anchor_not_sent() {
    let names = ["mx.dane.test"];
    // Intermediate sent by the server, matched by its key.
    assert_eq!(
        accepted(
            dane(vec![hex_record(2, 1, 2, DANE_INT_SPKI_SHA512)], &names),
            VALID,
            &dane_server(),
            "mx.dane.test"
        ),
        expected(
            TlsaUsage::DaneTa,
            TlsaSelector::SubjectPublicKeyInfo,
            TlsaMatching::Sha512
        )
    );
    // Root not sent: usable only when the record holds the whole certificate.
    let root = first_der(fixture!("dane_root.pem"));
    assert_eq!(
        accepted(
            dane(vec![record(2, 0, 0, &root)], &names),
            VALID,
            &dane_server(),
            "mx.dane.test"
        ),
        expected(
            TlsaUsage::DaneTa,
            TlsaSelector::FullCertificate,
            TlsaMatching::Full
        )
    );
    assert_eq!(
        refused(
            dane(vec![hex_record(2, 0, 1, DANE_ROOT_CERT_SHA256)], &names),
            VALID,
            &dane_server(),
            "mx.dane.test"
        ),
        CertificateError::ApplicationVerificationFailure
    );
    // Another authority as full anchor: the chain does not lead to it.
    let other = first_der(fixture!("ca.pem"));
    let unknown = refused(
        dane(vec![record(2, 0, 0, &other)], &names),
        VALID,
        &dane_server(),
        "mx.dane.test",
    );
    assert_eq!(unknown, CertificateError::UnknownIssuer);
}

#[test]
fn first_authenticating_record_wins_ee_before_ta() {
    let records = vec![
        hex_record(2, 0, 1, CA_CERT_SHA256),
        record(3, 1, 1, &[0; 32]),
        hex_record(3, 0, 1, SELF_CERT_SHA256),
    ];
    // Self-signed server: the TA record finds nothing, the second EE record matches.
    assert_eq!(
        accepted(
            dane(records.clone(), &["mail.example.test"]),
            VALID,
            &self_signed_server(),
            "mail.example.test"
        ),
        expected(
            TlsaUsage::DaneEe,
            TlsaSelector::FullCertificate,
            TlsaMatching::Sha256
        )
    );
    // P-256 chain: no EE record matches, the TA record does.
    assert_eq!(
        accepted(
            dane(records, &["mail.example.test"]),
            VALID,
            &p256_server(),
            "mail.example.test"
        )
        .usage,
        TlsaUsage::DaneTa
    );
}

#[test]
fn dane_configuration_never_resumes_a_session() {
    let config = client(
        dane(
            vec![hex_record(3, 1, 1, SELF_SPKI_SHA256)],
            &["mail.example.test"],
        ),
        VALID,
    );
    let server = self_signed_server();
    for _ in 0..2 {
        let connection = handshake(Arc::clone(&config), &server, "mail.example.test").unwrap();
        assert_eq!(connection.handshake_kind(), Some(HandshakeKind::Full));
    }
    // Control: the same server resumes the session of an opportunistic configuration.
    let opportunistic = client(TlsServerVerification::Opportunistic, VALID);
    let kinds: Vec<_> = (0..2)
        .map(|_| {
            handshake(Arc::clone(&opportunistic), &server, "mail.example.test")
                .unwrap()
                .handshake_kind()
        })
        .collect();
    assert_eq!(
        kinds,
        [Some(HandshakeKind::Full), Some(HandshakeKind::Resumed)]
    );
}

/// Serves the self-signed chain but signs the handshake with another key.
#[derive(Debug)]
struct ForgedSignature;
impl ResolvesServerCert for ForgedSignature {
    fn resolve(&self, _client_hello: ClientHello<'_>) -> Option<Arc<CertifiedKey>> {
        let other = PrivateKeyDer::from_pem_slice(fixture!("p256.key.pem")).ok()?;
        let signer = aws_lc_rs::sign::any_supported_type(&other).ok()?;
        let chain = CertificateDer::pem_slice_iter(fixture!("selfsigned.chain.pem"))
            .collect::<Result<Vec<_>, _>>()
            .ok()?;
        Some(Arc::new(CertifiedKey::new(chain, signer)))
    }
}

#[test]
fn forged_handshake_signature_is_refused_in_tls12_and_tls13() {
    let verification = dane(
        vec![hex_record(3, 1, 1, SELF_SPKI_SHA256)],
        &["mail.example.test"],
    );
    for version in [&rustls::version::TLS12, &rustls::version::TLS13] {
        let forged = Arc::new(
            ServerConfig::builder_with_provider(Arc::new(aws_lc_rs::default_provider()))
                .with_protocol_versions(&[version])
                .unwrap()
                .with_no_client_auth()
                .with_cert_resolver(Arc::new(ForgedSignature)),
        );
        let error = handshake(
            client(verification.clone(), VALID),
            &forged,
            "mail.example.test",
        )
        .unwrap_err();
        assert!(
            matches!(
                error,
                Error::InvalidCertificate(CertificateError::BadSignature)
                    | Error::PeerMisbehaved(_)
            ),
            "{error:?}"
        );
    }
}

/// `dane_<root>.pem`: anchor, intermediate 1 (issued by the anchor), intermediate 2 (issued by
/// intermediate 1), then the leaf issued by the anchor, by intermediate 1, by intermediate 2.
fn pathlen_set(pem: &[u8]) -> Vec<CertificateDer<'static>> {
    CertificateDer::pem_slice_iter(pem)
        .collect::<Result<Vec<_>, _>>()
        .unwrap()
}

/// Direct check at `VALID` of the leaf `depth` intermediates below the anchor named by
/// `record`; the anchor is sent after the intermediates when `anchor_sent`.
fn check_depth(
    set: &[CertificateDer<'static>],
    record: TlsaRecord,
    depth: usize,
    anchor_sent: bool,
) -> Result<TlsaMatch, Error> {
    let mut presented: Vec<_> = set[1..=depth].iter().rev().cloned().collect();
    if anchor_sent {
        presented.push(set[0].clone());
    }
    let tlsa = DaneTlsa::new(vec![record], vec!["mx.dane.test".to_owned()]).unwrap();
    tlsa.verify(
        &set[3 + depth],
        &presented,
        UnixTime::since_unix_epoch(std::time::Duration::from_secs(VALID)),
        aws_lc_rs::default_provider()
            .signature_verification_algorithms
            .all,
    )
}

fn is_path_len_refusal(result: &Result<TlsaMatch, Error>) -> bool {
    matches!(
        result,
        Err(Error::InvalidCertificate(CertificateError::Other(other)))
            if other.to_string().contains("PathLenConstraintViolated")
    )
}

#[test]
fn dane_ta_certificate_applies_the_anchor_path_length() {
    for (pem, allowed) in [
        (fixture!("dane_pathlen0.pem"), 0),
        (fixture!("dane_pathlen1.pem"), 1),
    ] {
        let set = pathlen_set(pem);
        // Anchor not sent (Full) or sent and named by its digest (SHA-256).
        let records = [
            (record(2, 0, 0, &set[0]), false),
            (record(2, 0, 1, &crate::hash::sha256(&set[0])), true),
        ];
        for (record, sent) in records {
            for depth in 0..=2 {
                let result = check_depth(&set, record.clone(), depth, sent);
                if depth <= allowed {
                    assert!(
                        result.is_ok(),
                        "pathlen {allowed}, depth {depth}: {result:?}"
                    );
                } else {
                    assert!(
                        is_path_len_refusal(&result),
                        "pathlen {allowed}, depth {depth}: {result:?}"
                    );
                }
            }
        }
    }
}

#[test]
fn anchor_path_len_reads_basic_constraints_and_refuses_malformed_der() {
    use super::dane::anchor_path_len;
    let pathlen0 = pathlen_set(fixture!("dane_pathlen0.pem"));
    let pathlen1 = pathlen_set(fixture!("dane_pathlen1.pem"));
    let dane_chain = pathlen_set(fixture!("dane.chain.pem"));
    let cases: [(&[u8], Option<u8>); 6] = [
        (&pathlen0[0], Some(0)),
        (&pathlen1[0], Some(1)),
        // CA:TRUE without pathlen, no basicConstraints, CA:FALSE leaf.
        (&pathlen1[1], None),
        (&pathlen_set(fixture!("dane_nobc.pem"))[0], None),
        (&pathlen0[3], None),
        // The intermediate of the `dane` chain carries pathlen:0.
        (&dane_chain[1], Some(0)),
    ];
    for (der, expected) in cases {
        assert_eq!(anchor_path_len(der), Some(expected));
    }
    // Truncated, trailing byte, not a sequence.
    let der = pathlen0[0].to_vec();
    assert_eq!(anchor_path_len(&der[..der.len() - 1]), None);
    let mut trailing = der.clone();
    trailing.push(0);
    assert_eq!(anchor_path_len(&trailing), None);
    assert_eq!(anchor_path_len(&[]), None);
    assert_eq!(anchor_path_len(&[0x04, 0x00]), None);
    // `BasicConstraints` contents: negative, empty or large integer, trailing field.
    use super::dane::basic_constraints_path_len as bc;
    assert_eq!(bc(&[0x30, 0x03, 0x01, 0x01, 0xff]), Some(None));
    assert_eq!(
        bc(&[0x30, 0x06, 0x01, 0x01, 0xff, 0x02, 0x01, 0x03]),
        Some(Some(3))
    );
    assert_eq!(bc(&[0x30, 0x04, 0x02, 0x02, 0x00, 0xc8]), Some(Some(200)));
    assert_eq!(bc(&[0x30, 0x04, 0x02, 0x02, 0x01, 0x00]), Some(None));
    assert_eq!(bc(&[0x30, 0x03, 0x02, 0x01, 0x80]), None);
    assert_eq!(bc(&[0x30, 0x02, 0x02, 0x00]), None);
    assert_eq!(bc(&[0x30, 0x05, 0x02, 0x01, 0x00, 0x05, 0x00]), None);
}

#[test]
fn dane_ta_anchor_without_basic_constraints_or_by_key_has_no_path_length() {
    // Anchor certificate without basicConstraints: no constraint to apply (choice of `dane.rs`).
    let set = pathlen_set(fixture!("dane_nobc.pem"));
    for depth in 0..=2 {
        let result = check_depth(&set, record(2, 0, 0, &set[0]), depth, false);
        assert!(result.is_ok(), "depth {depth}: {result:?}");
    }
    // pathlen:0 anchor named by its key only (SPKI): the record authenticates the key, not the
    // constraints of the presented certificate (RFC 7672 §3.1.2).
    let set = pathlen_set(fixture!("dane_pathlen0.pem"));
    let spki = ParsedCertificate::try_from(&set[0])
        .unwrap()
        .subject_public_key_info()
        .to_vec();
    let by_key = record(2, 1, 1, &crate::hash::sha256(&spki));
    assert!(check_depth(&set, by_key, 2, true).is_ok());
}
