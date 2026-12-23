use super::*;
use lyxal_crypto::{Ed25519SigningKey, RsaModulusBits, RsaSigningKey};
use serde_json::json;

const NOW: i64 = 1_796_119_200;

fn secret(text: &str) -> SecretString {
    SecretString::new(text.to_string()).expect("secret")
}

fn tag(secret: &str, data: &[u8]) -> [u8; 32] {
    let key =
        ExternalHmacKey::import(SecretBytes::new(secret.as_bytes().to_vec()).expect("octets"))
            .expect("clé");
    sign_external_hmac_sha256(&key, data).expect("signature")
}

fn sign(secret: &str, data: &[u8]) -> String {
    hex_encode(&tag(secret, data))
}

fn headers(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
    pairs
        .iter()
        .map(|(k, v)| ((*k).to_string(), (*v).to_string()))
        .collect()
}

fn message<'a>(headers: &'a [(String, String)], body: &'a [u8]) -> Message<'a> {
    Message {
        headers,
        body,
        items: &[],
        method: "POST",
        url: None,
        form: &[],
    }
}

fn check(trigger: &Value, message: &Message<'_>, key: &str, now: i64) -> Result<(), Refusal> {
    verify(&Verification::of(trigger), message, &secret(key), now)
}

fn slack() -> Value {
    json!({ "verification": "hmac", "signature": { "header": "x-slack-signature", "prefix": "v0=", "timestamp_header": "x-slack-request-timestamp", "content": "v0:timestamp:body" } })
}

#[test]
fn slack_signature_is_checked_with_its_timestamp() {
    let body = br#"{"type":"event_callback"}"#;
    let data = [format!("v0:{NOW}:").as_bytes(), body].concat();
    let good_body = format!("v0={}", sign("s3cr3t", &data));
    let ok = headers(&[
        ("x-slack-request-timestamp", &NOW.to_string()),
        ("x-slack-signature", &good_body),
    ]);
    assert_eq!(check(&slack(), &message(&ok, body), "s3cr3t", NOW), Ok(()));
    assert_eq!(
        check(&slack(), &message(&ok, body), "autre", NOW),
        Err(Refusal::Signature)
    );
    assert_eq!(
        check(&slack(), &message(&ok, b"{}"), "s3cr3t", NOW),
        Err(Refusal::Signature)
    );
    assert_eq!(
        check(&slack(), &message(&ok, body), "s3cr3t", NOW + 301),
        Err(Refusal::Timestamp)
    );
    let missing = headers(&[("x-slack-signature", &good_body)]);
    assert_eq!(
        check(&slack(), &message(&missing, body), "s3cr3t", NOW),
        Err(Refusal::Timestamp)
    );
}

#[test]
fn stripe_lists_accept_any_signature_and_check_the_timestamp() {
    let body = br#"{"id":"evt_1"}"#;
    let trigger = json!({ "verification": "hmac", "signature": { "header": "stripe-signature", "list": { "timestamp": "t", "signature": "v1" }, "content": "timestamp.body" } });
    let data = [format!("{NOW}.").as_bytes(), body].concat();
    let good = sign("whsec_essai", &data);
    let value = format!("t={NOW},v1={},v1={good},v0=ignore", "0".repeat(64));
    let ok = headers(&[("stripe-signature", &value)]);
    assert_eq!(
        check(&trigger, &message(&ok, body), "whsec_essai", NOW),
        Ok(())
    );
    let old = headers(&[("stripe-signature", &format!("t={},v1={good}", NOW - 600))]);
    assert_eq!(
        check(&trigger, &message(&old, body), "whsec_essai", NOW),
        Err(Refusal::Timestamp)
    );
    let no_stamp = headers(&[("stripe-signature", &format!("v1={good}"))]);
    assert_eq!(
        check(&trigger, &message(&no_stamp, body), "whsec_essai", NOW),
        Err(Refusal::Timestamp)
    );
    let short = headers(&[("stripe-signature", &format!("t={NOW},v1=abc"))]);
    assert_eq!(
        check(&trigger, &message(&short, body), "whsec_essai", NOW),
        Err(Refusal::Signature)
    );
}

#[test]
fn generic_hmac_uses_the_declared_header_prefix_and_content() {
    let body = br#"{"a":1}"#;
    let trigger = json!({ "verification": "hmac", "signature": { "header": "x-lyxal-signature", "prefix": "sha256=", "timestamp_header": "x-lyxal-timestamp", "content": "timestamp.body" } });
    let data = [format!("{NOW}.").as_bytes(), body].concat();
    let good = format!("sha256={}", sign("k", &data));
    let ok = headers(&[
        ("x-lyxal-signature", &good),
        ("x-lyxal-timestamp", &NOW.to_string()),
    ]);
    assert_eq!(check(&trigger, &message(&ok, body), "k", NOW), Ok(()));
    let unprefixed = headers(&[
        ("x-lyxal-signature", &good[7..]),
        ("x-lyxal-timestamp", &NOW.to_string()),
    ]);
    assert_eq!(
        check(&trigger, &message(&unprefixed, body), "k", NOW),
        Err(Refusal::Signature)
    );
    // Corps seul (GitHub, Meta, Notion) : en-tête d'horodatage absent de la déclaration
    let plain = json!({ "verification": "hmac", "signature": { "header": "x-hub-signature-256", "prefix": "sha256=" } });
    let github = headers(&[(
        "x-hub-signature-256",
        &format!("sha256={}", sign("k", body)),
    )]);
    assert_eq!(check(&plain, &message(&github, body), "k", NOW), Ok(()));
    // Majuscules acceptées en hexadécimal
    let upper = headers(&[(
        "x-hub-signature-256",
        &format!("sha256={}", sign("k", body).to_uppercase()),
    )]);
    assert_eq!(check(&plain, &message(&upper, body), "k", NOW), Ok(()));
}

#[test]
fn base64_signatures_and_urls_are_signed_as_declared() {
    let body = br#"{"id":1}"#;
    // Shopify : Base64 du HMAC du corps
    let shopify = json!({ "verification": "hmac", "signature": { "header": "x-shopify-hmac-sha256", "encoding": "base64" } });
    let ok = headers(&[("x-shopify-hmac-sha256", &STANDARD.encode(tag("app", body)))]);
    assert_eq!(check(&shopify, &message(&ok, body), "app", NOW), Ok(()));
    let hex = headers(&[("x-shopify-hmac-sha256", &sign("app", body))]);
    assert_eq!(
        check(&shopify, &message(&hex, body), "app", NOW),
        Err(Refusal::Signature)
    );
    // HubSpot v3 : méthode, adresse, corps, horodatage en millisecondes
    let hubspot = json!({ "verification": "hmac", "signature": { "header": "x-hubspot-signature-v3", "encoding": "base64", "timestamp_header": "x-hubspot-request-timestamp", "timestamp_unit": "milliseconds", "content": "method+url+body+timestamp" } });
    let url = "https://console.lyxal.test/api/v1/connect/webhooks/cle?x=1";
    let millis = (NOW * 1000).to_string();
    let data = [b"POST".as_slice(), url.as_bytes(), body, millis.as_bytes()].concat();
    let signed = headers(&[
        ("x-hubspot-signature-v3", &STANDARD.encode(tag("hs", &data))),
        ("x-hubspot-request-timestamp", &millis),
    ]);
    let with_url = Message {
        url: Some(url),
        ..message(&signed, body)
    };
    assert_eq!(check(&hubspot, &with_url, "hs", NOW), Ok(()));
    // Adresse inconnue de la vérification : refusée
    assert_eq!(
        check(&hubspot, &message(&signed, body), "hs", NOW),
        Err(Refusal::Signature)
    );
    // Horodatage de plus de 5 minutes (en millisecondes) : refusé
    assert_eq!(
        check(&hubspot, &with_url, "hs", NOW + 400),
        Err(Refusal::Timestamp)
    );
    // Tolérance déclarée
    let wide = json!({ "verification": "hmac", "signature": { "header": "x-hubspot-signature-v3", "encoding": "base64", "timestamp_header": "x-hubspot-request-timestamp", "timestamp_unit": "milliseconds", "tolerance_seconds": 600, "content": "method+url+body+timestamp" } });
    assert_eq!(check(&wide, &with_url, "hs", NOW + 400), Ok(()));
}

#[test]
fn twilio_signs_the_url_and_sorted_form_parameters_with_sha1() {
    let trigger = json!({ "verification": "hmac", "signature": { "header": "x-twilio-signature", "algorithm": "sha1", "encoding": "base64", "content": "url+sorted_params" } });
    let url = "https://console.lyxal.test/api/v1/connect/webhooks/cle";
    let form = vec![
        ("To".to_string(), "+33600000000".to_string()),
        ("Body".to_string(), "Bonjour".to_string()),
    ];
    // Valeur de référence calculée hors de Lyxal (HMAC-SHA1 de l'adresse puis « Body »,
    // « Bonjour », « To », « +33600000000 » sous la clé « tw ») : lyxal_crypto ne signe pas en
    // SHA-1 (vérification seulement)
    let expected = "716Tt3oCDbMd/HB237BSZnl8aIs=";
    let signed = headers(&[("x-twilio-signature", expected)]);
    let incoming = Message {
        url: Some(url),
        form: &form,
        ..message(&signed, b"To=%2B33600000000&Body=Bonjour")
    };
    assert_eq!(check(&trigger, &incoming, "tw", NOW), Ok(()));
    // Paramètre modifié : refusé
    let changed = vec![
        ("To".to_string(), "+33600000001".to_string()),
        ("Body".to_string(), "Bonjour".to_string()),
    ];
    let tampered = Message {
        form: &changed,
        ..incoming
    };
    assert_eq!(
        check(&trigger, &tampered, "tw", NOW),
        Err(Refusal::Signature)
    );
    let wrong = headers(&[("x-twilio-signature", "AAAAAAAAAAAAAAAAAAAAAAAAAAA=")]);
    let refused = Message {
        url: Some(url),
        form: &form,
        ..message(&wrong, b"")
    };
    assert_eq!(
        check(&trigger, &refused, "tw", NOW),
        Err(Refusal::Signature)
    );
}

fn svix() -> Value {
    json!({ "verification": "hmac", "secret": "supplied", "signature": {
        "header": "svix-signature", "id_header": "svix-id", "timestamp_header": "svix-timestamp",
        "content": "id.timestamp.body", "encoding": "base64",
        "secret_encoding": "base64", "secret_prefix": "whsec_",
        "list": { "form": "versioned", "signature": "v1" }
    } })
}

#[test]
fn svix_signs_the_id_the_timestamp_and_the_body_with_the_decoded_secret() {
    // Exemple public de la documentation de Svix (« Verifying webhooks manually »)
    const STAMP: i64 = 1_614_265_330;
    let key = "whsec_MfKQ9r8GKYqrTwjUPD8ILPZIo2LaLaSw";
    let body = br#"{"test": 2432232314}"#;
    let good = "v1,g0hM9SsE+OTPJTGt/tmIKtSyZlE3uFJELVlNIOLJ1OE=";
    let sent = |signature: &str| {
        headers(&[
            ("svix-id", "msg_p5jXN8AQM9LWM0D4loKWxJek"),
            ("svix-timestamp", &STAMP.to_string()),
            ("svix-signature", signature),
        ])
    };
    let ok = sent(good);
    assert_eq!(check(&svix(), &message(&ok, body), key, STAMP), Ok(()));
    // Préfixe du secret facultatif dans la saisie
    assert_eq!(
        check(&svix(), &message(&ok, body), &key["whsec_".len()..], STAMP),
        Ok(())
    );
    // Une des signatures de la liste suffit (rotation chez l'expéditeur) ; autre version ignorée
    let rotated = sent(&format!("v1,AAAA v2,BBBB {good}"));
    assert_eq!(check(&svix(), &message(&rotated, body), key, STAMP), Ok(()));
    for wrong in [
        "v1,AAAA",
        "v2,g0hM9SsE+OTPJTGt/tmIKtSyZlE3uFJELVlNIOLJ1OE=",
        "g0hM9SsE+OTPJTGt/tmIKtSyZlE3uFJELVlNIOLJ1OE=",
        "",
    ] {
        let refused = sent(wrong);
        assert_eq!(
            check(&svix(), &message(&refused, body), key, STAMP),
            Err(Refusal::Signature),
            "{wrong}"
        );
    }
    // Corps, identifiant ou secret changés : signature fausse ; secret qui ne se décode pas
    assert_eq!(
        check(&svix(), &message(&ok, b"{}"), key, STAMP),
        Err(Refusal::Signature)
    );
    let other_id = headers(&[
        ("svix-id", "msg_autre"),
        ("svix-timestamp", &STAMP.to_string()),
        ("svix-signature", good),
    ]);
    assert_eq!(
        check(&svix(), &message(&other_id, body), key, STAMP),
        Err(Refusal::Signature)
    );
    let no_id = headers(&[
        ("svix-timestamp", &STAMP.to_string()),
        ("svix-signature", good),
    ]);
    assert_eq!(
        check(&svix(), &message(&no_id, body), key, STAMP),
        Err(Refusal::Signature)
    );
    for bad in [
        "whsec_MfKQ9r8GKYqrTwjUPD8ILPZIo2LaLaSx",
        "whsec_pas du base64 !",
    ] {
        assert_eq!(
            check(&svix(), &message(&ok, body), bad, STAMP),
            Err(Refusal::Signature)
        );
    }
    // Horodatage : exigé, dans la tolérance
    assert_eq!(
        check(
            &svix(),
            &message(&ok, body),
            key,
            STAMP + TOLERANCE_SECONDS + 1
        ),
        Err(Refusal::Timestamp)
    );
    let no_stamp = headers(&[
        ("svix-id", "msg_p5jXN8AQM9LWM0D4loKWxJek"),
        ("svix-signature", good),
    ]);
    assert_eq!(
        check(&svix(), &message(&no_stamp, body), key, STAMP),
        Err(Refusal::Timestamp)
    );
    // Forme de liste ou encodage du secret inconnus du binaire : jamais acceptés
    for (path, value) in [
        ("/signature/list/form", "spaced"),
        ("/signature/secret_encoding", "hex"),
    ] {
        let mut unknown = svix();
        *unknown.pointer_mut(path).expect("champ") = json!(value);
        assert_eq!(
            check(&unknown, &message(&ok, body), key, STAMP),
            Err(Refusal::Signature)
        );
    }
}

#[test]
fn ed25519_and_rsa_signatures_are_verified_with_the_supplied_public_key() {
    let body = br#"{"type":1}"#;
    let key = Ed25519SigningKey::generate().expect("clé");
    let public = hex_encode(key.public_key().as_bytes());
    let data = [NOW.to_string().as_bytes(), body].concat();
    let signature = hex_encode(&key.sign(&data).expect("signature"));
    let discord = json!({ "verification": "ed25519", "signature": { "header": "x-signature-ed25519", "timestamp_header": "x-signature-timestamp", "content": "timestamp+body" } });
    let ok = headers(&[
        ("x-signature-ed25519", &signature),
        ("x-signature-timestamp", &NOW.to_string()),
    ]);
    assert_eq!(check(&discord, &message(&ok, body), &public, NOW), Ok(()));
    assert_eq!(
        check(&discord, &message(&ok, b"{}"), &public, NOW),
        Err(Refusal::Signature)
    );
    assert!(public_key_readable("ed25519", &secret(&public)));
    assert!(!public_key_readable("ed25519", &secret("pas une clé")));
    assert_eq!(
        check(&discord, &message(&ok, body), "pas une clé", NOW),
        Err(Refusal::Signature)
    );

    let rsa = RsaSigningKey::generate(RsaModulusBits::Rsa2048).expect("clé RSA");
    let pem = format!(
        "-----BEGIN PUBLIC KEY-----\n{}\n-----END PUBLIC KEY-----\n",
        STANDARD.encode(rsa.public_key().to_spki_der())
    );
    let wise =
        json!({ "verification": "rsa_sha256", "signature": { "header": "x-signature-sha256" } });
    let signed = headers(&[(
        "x-signature-sha256",
        &STANDARD.encode(rsa.sign_rs256(body).expect("signature")),
    )]);
    assert!(public_key_readable("rsa_sha256", &secret(&pem)));
    assert!(!public_key_readable("rsa_sha256", &secret(&public)));
    assert_eq!(check(&wise, &message(&signed, body), &pem, NOW), Ok(()));
    assert_eq!(
        check(&wise, &message(&signed, b"autre"), &pem, NOW),
        Err(Refusal::Signature)
    );
}

#[test]
fn shared_tokens_are_compared_in_headers_or_in_each_item() {
    let header_trigger = json!({ "verification": "shared_token", "signature": { "header": "x-goog-channel-token" } });
    let ok = headers(&[("x-goog-channel-token", "jeton-canal")]);
    assert_eq!(
        check(&header_trigger, &message(&ok, b""), "jeton-canal", NOW),
        Ok(())
    );
    let bad = headers(&[("x-goog-channel-token", "jeton-canaL")]);
    assert_eq!(
        check(&header_trigger, &message(&bad, b""), "jeton-canal", NOW),
        Err(Refusal::Signature)
    );
    assert_eq!(
        check(&header_trigger, &message(&[], b""), "jeton-canal", NOW),
        Err(Refusal::Signature)
    );
    // Préfixe déclaré (Brevo : Authorization: Bearer <jeton>)
    let bearer = json!({ "verification": "shared_token", "signature": { "header": "authorization", "prefix": "Bearer " } });
    let auth = headers(&[("authorization", "Bearer jeton")]);
    assert_eq!(check(&bearer, &message(&auth, b""), "jeton", NOW), Ok(()));
    let bare = headers(&[("authorization", "jeton")]);
    assert_eq!(
        check(&bearer, &message(&bare, b""), "jeton", NOW),
        Err(Refusal::Signature)
    );
    let item_trigger =
        json!({ "verification": "shared_token", "signature": { "pointer": "/clientState" } });
    assert!(Verification::of(&item_trigger).reads_items());
    let items = [
        json!({ "clientState": "etat" }),
        json!({ "clientState": "etat" }),
    ];
    let with_items = Message {
        items: &items,
        ..message(&[], b"")
    };
    assert_eq!(check(&item_trigger, &with_items, "etat", NOW), Ok(()));
    let mixed = [
        json!({ "clientState": "etat" }),
        json!({ "clientState": "autre" }),
    ];
    let with_mixed = Message {
        items: &mixed,
        ..message(&[], b"")
    };
    assert_eq!(
        check(&item_trigger, &with_mixed, "etat", NOW),
        Err(Refusal::Signature)
    );
    assert_eq!(
        check(&item_trigger, &message(&[], b""), "etat", NOW),
        Err(Refusal::Signature)
    );
}

#[test]
fn unknown_schemes_and_values_are_never_accepted() {
    let body = b"{}";
    let good = headers(&[("x-sig", &sign("x", body))]);
    for trigger in [
        // Anciennes valeurs (remplacées par le schéma hmac) et absence de vérification
        json!({ "verification": "hmac_sha256_hex", "signature": { "header": "x-sig" } }),
        json!({ "verification": "slack_v0" }),
        json!({ "verification": "none" }),
        json!({ "verification": "hmac", "signature": { "header": "x-sig", "algorithm": "sha512" } }),
        json!({ "verification": "hmac", "signature": { "header": "x-sig", "encoding": "base32" } }),
        json!({ "verification": "hmac", "signature": { "header": "x-sig", "content": "inconnu" } }),
    ] {
        assert_eq!(
            check(&trigger, &message(&good, body), "x", NOW),
            Err(Refusal::Signature),
            "{trigger}"
        );
    }
    let accepted = json!({ "verification": "hmac", "signature": { "header": "x-sig" } });
    assert_eq!(check(&accepted, &message(&good, body), "x", NOW), Ok(()));
    assert_eq!(
        Refusal::Timestamp.code(),
        "CONNECT_WEBHOOK_TIMESTAMP_INVALID"
    );
}

#[test]
fn hex_helpers_round_trip() {
    assert_eq!(hex_decode("0aFf"), Some(vec![0x0a, 0xff]));
    assert_eq!(hex_decode("abc"), None);
    assert_eq!(hex_decode("zz"), None);
    assert_eq!(hex_encode(&[0x0a, 0xff]), "0aff");
}
