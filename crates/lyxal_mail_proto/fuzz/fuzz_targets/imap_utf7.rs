// SPDX-License-Identifier: AGPL-3.0-only

//! Noms de dossiers en UTF-7 modifié (lot 8) : aucun arrêt ; un nom décodé se réencode à
//! l'identique (forme canonique) s'il contenait `&`, et tout texte UTF-8 survit à un aller et
//! retour.

#![no_main]

use libfuzzer_sys::fuzz_target;
use lyxal_mail_proto::imap::utf7;

fuzz_target!(|raw: &[u8]| {
    if let Ok(decoded) = utf7::decode(raw) {
        if raw.contains(&b'&') {
            assert_eq!(utf7::encode(&decoded).as_bytes(), raw);
        }
    }
    if let Ok(text) = std::str::from_utf8(raw) {
        let encoded = utf7::encode(text);
        assert!(encoded.is_ascii());
        assert_eq!(utf7::decode(encoded.as_bytes()).ok().as_deref(), Some(text));
    }
});
