//! DANE (RFC 6698, 7671, 7672) through the public API: TLSA records (usable fields, malformed
//! data, bounds), record sets and reference names, `Debug`, and real handshakes at the current
//! time by `tokio-rustls` against the server of `tls_server_config` (DANE-EE and DANE-TA
//! accepted, no match refused, `tls_peer_info`). Date and resumption cases at fixed times:
//! unit tests of `src/tls/dane_tests.rs`.
use lyxal_crypto::rustls::pki_types::pem::PemObject;
use lyxal_crypto::rustls::pki_types::{CertificateDer, ServerName};
use lyxal_crypto::rustls::server::ParsedCertificate;
use lyxal_crypto::{
    sha256, tls_client_config, tls_peer_info, tls_server_config, CryptoError, DaneTlsa,
    SecretBytes, TlsCertificateStore, TlsCertifiedKey, TlsClientOptions, TlsServerOptions,
    TlsServerVerification, TlsaMatch, TlsaMatching, TlsaRecord, TlsaSelector, TlsaUsage,
    DANE_MAX_REFERENCE_NAMES, DANE_MAX_TLSA_RECORDS, TLSA_MAX_FULL_BYTES,
};
use std::sync::Arc;

macro_rules! fixture {
    ($name:literal) => {
        include_bytes!(concat!("../fixtures/tls_test_only/", $name)).as_slice()
    };
}

fn certificates(pem: &[u8]) -> Vec<Vec<u8>> {
    CertificateDer::pem_slice_iter(pem)
        .map(|certificate| certificate.unwrap().to_vec())
        .collect()
}

fn spki(certificate: &[u8]) -> Vec<u8> {
    ParsedCertificate::try_from(&CertificateDer::from(certificate))
        .unwrap()
        .subject_public_key_info()
        .to_vec()
}

fn record(usage: u8, selector: u8, matching: u8, data: &[u8]) -> TlsaRecord {
    TlsaRecord::from_parts(usage, selector, matching, data)
        .unwrap()
        .unwrap()
}

fn names(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| (*name).to_owned()).collect()
}

#[test]
fn unusable_fields_are_ignored_not_errors() {
    let digest = [7u8; 32];
    // PKIX-TA, PKIX-EE (RFC 7672 §3.1.3), unknown and private usages.
    for usage in [0, 1, 4, 255] {
        assert_eq!(TlsaRecord::from_parts(usage, 1, 1, &digest), Ok(None));
    }
    for selector in [2, 255] {
        assert_eq!(TlsaRecord::from_parts(3, selector, 1, &digest), Ok(None));
    }
    for matching in [3, 255] {
        assert_eq!(TlsaRecord::from_parts(3, 1, matching, &digest), Ok(None));
    }
    // An unusable record is ignored even when its data are malformed.
    assert_eq!(TlsaRecord::from_parts(1, 1, 1, &[1, 2, 3]), Ok(None));
}

#[test]
fn usable_records_keep_their_fields() {
    let leaf = &certificates(fixture!("selfsigned.chain.pem"))[0];
    let cases = [
        (2, 0, 1, sha256(leaf).to_vec(), TlsaUsage::DaneTa),
        (3, 1, 2, vec![9; 64], TlsaUsage::DaneEe),
        (3, 0, 0, leaf.clone(), TlsaUsage::DaneEe),
        (2, 1, 0, spki(leaf), TlsaUsage::DaneTa),
    ];
    for (usage, selector, matching, data, expected) in cases {
        let record = record(usage, selector, matching, &data);
        assert_eq!(record.usage(), expected);
        assert_eq!(record.usage().code(), usage);
        assert_eq!(record.selector().code(), selector);
        assert_eq!(record.matching().code(), matching);
        assert_eq!(record.data(), data.as_slice());
    }
}

#[test]
fn malformed_data_are_errors() {
    let leaf = &certificates(fixture!("selfsigned.chain.pem"))[0];
    let key = spki(leaf);
    let invalid = [
        (3, 1, 1, vec![0; 16]),                     // SHA-256 too short (Mox case)
        (3, 1, 1, vec![0; 33]),                     // SHA-256 too long
        (3, 1, 2, vec![0; 32]),                     // SHA-512 of 32 bytes
        (3, 0, 0, Vec::new()),                      // empty Full
        (2, 0, 0, leaf[1..].to_vec()),              // unreadable certificate (Mox case)
        (3, 0, 0, key.clone()),                     // a key where a certificate is expected
        (3, 1, 0, key[..key.len() - 1].to_vec()),   // truncated SPKI
        (3, 1, 0, [key.as_slice(), &[0]].concat()), // trailing byte
        (3, 1, 0, vec![0x04, 0x01, 0x00]),          // not a sequence
    ];
    for (usage, selector, matching, data) in invalid {
        assert_eq!(
            TlsaRecord::from_parts(usage, selector, matching, &data),
            Err(CryptoError::InvalidTlsaRecord),
            "{usage} {selector} {matching} {}",
            data.len()
        );
    }
    let mut large = vec![0x30, 0x82, 0x20, 0x00];
    large.resize(TLSA_MAX_FULL_BYTES + 4, 0);
    assert_eq!(
        TlsaRecord::from_parts(3, 1, 0, &large),
        Err(CryptoError::InputTooLarge)
    );
}

#[test]
fn record_sets_and_reference_names_are_bounded() {
    let one = || record(3, 1, 1, &[1; 32]);
    assert!(DaneTlsa::new(vec![one()], names(&["mx.example.test"])).is_ok());
    assert!(DaneTlsa::new(
        vec![one(); DANE_MAX_TLSA_RECORDS],
        names(&["a.test", "b.test", "c.test", "MX.Example.Test."])
    )
    .is_ok());
    let cases = [
        (
            Vec::new(),
            names(&["mx.test"]),
            CryptoError::InvalidTlsaRecord,
        ),
        (
            vec![one(); DANE_MAX_TLSA_RECORDS + 1],
            names(&["mx.test"]),
            CryptoError::InputTooLarge,
        ),
        (vec![one()], Vec::new(), CryptoError::InvalidServerName),
        (
            vec![one()],
            vec!["mx.test".to_owned(); DANE_MAX_REFERENCE_NAMES + 1],
            CryptoError::InputTooLarge,
        ),
        (
            vec![one()],
            names(&["192.0.2.25"]),
            CryptoError::InvalidServerName,
        ),
        (
            vec![one()],
            names(&["*.example.test"]),
            CryptoError::InvalidServerName,
        ),
        (vec![one()], names(&["."]), CryptoError::InvalidServerName),
        (
            vec![one()],
            names(&["bad name.test"]),
            CryptoError::InvalidServerName,
        ),
    ];
    for (records, reference_names, error) in cases {
        assert_eq!(DaneTlsa::new(records, reference_names), Err(error));
    }
}

#[test]
fn debug_shows_public_data() {
    let digest = record(3, 1, 1, &[0xab; 32]);
    let text = format!("{digest:?}");
    assert!(
        text.contains("DaneEe") && text.contains(&"ab".repeat(32)),
        "{text}"
    );
    let leaf = &certificates(fixture!("selfsigned.chain.pem"))[0];
    let full = format!("{:?}", record(3, 0, 0, leaf));
    assert!(
        full.contains(&format!("data_len: {}", leaf.len())),
        "{full}"
    );
    let set = DaneTlsa::new(vec![digest], names(&["mx.example.test"])).unwrap();
    assert!(format!("{set:?}").contains("mx.example.test"));
}

#[test]
fn verification_modes_compare_by_value() {
    let set =
        || Arc::new(DaneTlsa::new(vec![record(3, 1, 1, &[1; 32])], names(&["mx.test"])).unwrap());
    assert_eq!(
        TlsServerVerification::Dane(set()),
        TlsServerVerification::Dane(set())
    );
    assert_ne!(
        TlsServerVerification::Dane(set()),
        TlsServerVerification::WebPki
    );
}

/// Handshake over a duplex pipe, as a host does (`TlsConnector` / `TlsAcceptor`), at the
/// current time.
fn connect(
    chain: &[u8],
    key: &[u8],
    verification: TlsServerVerification,
    sni: &str,
) -> Result<Option<TlsaMatch>, std::io::Error> {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .build()
        .unwrap();
    let key = TlsCertifiedKey::from_pem(chain, SecretBytes::new(key.to_vec()).unwrap()).unwrap();
    let server = tls_server_config(
        TlsCertificateStore::new(Some(key)),
        &TlsServerOptions::default(),
    )
    .unwrap();
    let client = tls_client_config(&TlsClientOptions {
        verification: verification.clone(),
        ..TlsClientOptions::default()
    })
    .unwrap();
    runtime.block_on(async move {
        let acceptor = tokio_rustls::TlsAcceptor::from(server);
        let connector = tokio_rustls::TlsConnector::from(client);
        let (client_io, server_io) = tokio::io::duplex(64 * 1024);
        let name = ServerName::try_from(sni.to_owned()).unwrap();
        let (server_side, client_side) = tokio::join!(
            acceptor.accept(server_io),
            connector.connect(name, client_io)
        );
        let stream = client_side?;
        drop(server_side);
        let info = tls_peer_info(stream.get_ref().1, &verification).unwrap();
        assert_eq!(info.verified, info.dane.is_some());
        Ok(info.dane)
    })
}

#[test]
fn real_handshakes_dane_ee_and_dane_ta() {
    let self_signed = &certificates(fixture!("selfsigned.chain.pem"))[0];
    let ee = TlsServerVerification::Dane(Arc::new(
        DaneTlsa::new(
            vec![record(3, 1, 1, &sha256(&spki(self_signed)))],
            names(&["other.example.test"]),
        )
        .unwrap(),
    ));
    assert_eq!(
        connect(
            fixture!("selfsigned.chain.pem"),
            fixture!("selfsigned.key.pem"),
            ee.clone(),
            "unrelated.example.test",
        )
        .unwrap(),
        Some(TlsaMatch {
            usage: TlsaUsage::DaneEe,
            selector: TlsaSelector::SubjectPublicKeyInfo,
            matching: TlsaMatching::Sha256,
        })
    );
    // The same records against another server: refused, no fallback.
    assert!(connect(
        fixture!("p256.chain.pem"),
        fixture!("p256.key.pem"),
        ee,
        "mail.example.test",
    )
    .is_err());
    // DANE-TA: root of the `dane` chain, never sent, given as a full certificate.
    let root = &certificates(fixture!("dane_root.pem"))[0];
    let ta = TlsServerVerification::Dane(Arc::new(
        DaneTlsa::new(
            vec![record(2, 0, 0, root)],
            names(&["dane.test", "mx.dane.test"]),
        )
        .unwrap(),
    ));
    assert_eq!(
        connect(
            fixture!("dane.chain.pem"),
            fixture!("dane.key.pem"),
            ta.clone(),
            "dane.test",
        )
        .unwrap()
        .map(|found| found.usage),
        Some(TlsaUsage::DaneTa)
    );
    // Wrong reference name for DANE-TA: refused.
    let wrong = TlsServerVerification::Dane(Arc::new(
        DaneTlsa::new(vec![record(2, 0, 0, root)], names(&["mx.other.test"])).unwrap(),
    ));
    assert!(connect(
        fixture!("dane.chain.pem"),
        fixture!("dane.key.pem"),
        wrong,
        "mx.dane.test",
    )
    .is_err());
}
