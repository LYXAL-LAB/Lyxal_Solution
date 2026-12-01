use lyxal_crypto::*;
#[test]
fn hmac_has_a_distinct_key_and_strict_tag_encoding() {
    let key = HmacKey::import(SecretBytes::new(vec![0x0b; 32]).unwrap()).unwrap();
    let tag = sign_hmac_sha256(&key, b"data").unwrap();
    assert!(verify_hmac_sha256(&key, b"data", &tag).unwrap());
    assert!(!verify_hmac_sha256(&key, b"other", &tag).unwrap());
    assert!(matches!(
        verify_hmac_sha256(&key, b"data", &tag[..31]),
        Err(CryptoError::InvalidTagEncoding)
    ));
    let encoded = sign_hmac_sha256_hex(&key, b"data").unwrap();
    assert!(verify_hmac_sha256_hex(&key, b"data", &encoded).unwrap());
    assert!(verify_hmac_sha256_hex(&key, b"data", &format!(" {encoded}")).is_err());
    assert!(verify_hmac_sha256_hex(&key, b"data", &"a".repeat(100_000)).is_err());
}
#[test]
fn hkdf_rfc5869_and_output_bounds() {
    let ikm = SecretBytes::new(vec![0x0b; 22]).unwrap();
    let salt: Vec<u8> = (0..13).collect();
    let info: Vec<u8> = (0xf0..=0xf9).collect();
    let out = hkdf_sha256(&ikm, Some(&salt), &info, 42).unwrap();
    assert_eq!(
        hex::encode(out.expose_secret()),
        "3cb25f25faacd57a90434f64d0362f2a2d2d0a90cf1a5a4c5db02d56ecc4c5bf34007208d5b887185865"
    );
    assert_eq!(
        hkdf_sha256(&ikm, Some(&salt), &info, 32)
            .unwrap()
            .expose_secret(),
        &out.expose_secret()[..32]
    );
    assert!(hkdf_sha256(&ikm, None, &info, 8160).is_ok());
    assert!(hkdf_sha256(&ikm, None, &info, 8161).is_err());
    assert!(hkdf_sha256(&ikm, None, &[], 32).is_err());
    assert!(hkdf_sha256(&ikm, None, &info, 0).is_err());
}

#[test]
fn domain_info_boundary_is_enforced() {
    let ikm = SecretBytes::new(vec![1; 32]).unwrap();
    assert!(hkdf_sha256(&ikm, None, &vec![1; 1024], 32).is_ok());
    assert!(hkdf_sha256(&ikm, None, &vec![1; 1025], 32).is_err());
}

fn files_engine(id: &str) -> CryptoEngine<StaticKeyResolver> {
    let mut builder = KeyRingBuilder::new();
    builder
        .insert(
            KeyId::parse(id).unwrap(),
            EncryptionKey::generate().unwrap(),
            KeyUse::Active,
        )
        .unwrap();
    CryptoEngine::new(StaticKeyResolver::new(std::sync::Arc::new(
        builder.build().unwrap(),
    )))
}

#[test]
fn hmac_keys_are_sealed_by_enc_v2() {
    let engine = files_engine("org-files-2026");
    let ctx =
        SecretContext::with_tenant("Acme", "mail", "account", "acc_01", "search_key").unwrap();
    let key = HmacKey::generate().unwrap();
    let tag = sign_hmac_sha256(&key, b"b\0facture").unwrap();
    let sealed = key.seal(&engine, &ctx).unwrap();
    let stored = sealed.encode();
    assert!(stored.starts_with("enc:v2:org-files-2026:"));
    // Rouverte : même clé, mêmes étiquettes
    let reopened =
        HmacKey::open(&engine, &EncryptedEnvelope::parse(&stored).unwrap(), &ctx).unwrap();
    assert_eq!(sign_hmac_sha256(&reopened, b"b\0facture").unwrap(), tag);
    // Deux scellements de la même clé diffèrent (nonce neuf)
    assert_ne!(key.seal(&engine, &ctx).unwrap().encode(), stored);
    // Autre contexte : refus authentifié
    let other =
        SecretContext::with_tenant("Acme", "mail", "account", "acc_02", "search_key").unwrap();
    assert_eq!(
        HmacKey::open(&engine, &sealed, &other).unwrap_err(),
        CryptoError::AuthenticationFailed
    );
    // Valeur authentique d'une autre longueur : pas une clé HMAC
    let not_a_key = engine
        .seal(&SecretBytes::new(vec![7; 31]).unwrap(), &ctx)
        .unwrap();
    assert_eq!(
        HmacKey::open(&engine, &not_a_key, &ctx).unwrap_err(),
        CryptoError::InvalidKeyLength
    );
    // Clé inconnue d'un autre trousseau : jamais ouverte
    assert!(HmacKey::open(&files_engine("other-2026"), &sealed, &ctx).is_err());
    assert_eq!(format!("{reopened:?}"), "HmacKey([REDACTED])");
}
