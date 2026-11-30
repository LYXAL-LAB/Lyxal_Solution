/*
 * SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <hello@stalw.art>
 *
 * SPDX-License-Identifier: AGPL-3.0-only
 */
// Modifié pour Lyxal OS (lot 8) : porté de Stalwart `imap-proto` (`src/receiver.rs`,
// `Token::unwrap_mailbox_name_strict`, et `src/protocol/mod.rs`, `quoted_mailbox_name`, commit
// 3adead9) ; décodage toujours strict (forme non canonique refusée, plan §4.2), alors que
// Stalwart est tolérant hors de `CREATE`.

//! Noms de dossiers en UTF-7 modifié (RFC 3501 §5.1.3) ↔ UTF-8, par `encodify::utf7::IMAP`
//! (décision I21). Une session `IMAP4rev2` ou `UTF8=ACCEPT` échange les noms en UTF-8 ; une
//! session rev1 en UTF-7 modifié.

use encodify::utf7::IMAP;

use super::error::{syntax, ImapParseError};

/// Nom reçu en UTF-8 (chaîne valide exigée), pour une session `IMAP4rev2` ou `UTF8=ACCEPT`.
pub fn decode_utf8(name: &[u8]) -> Result<String, ImapParseError> {
    std::str::from_utf8(name)
        .map(str::to_owned)
        .map_err(|_| syntax("Invalid UTF-8 in mailbox name."))
}

/// Nom reçu d'une session rev1 : un nom sans `&` est gardé tel quel (UTF-8 valide exigé :
/// des logiciels envoient de l'UTF-8 brut, toléré comme Stalwart) ; sinon UTF-7 modifié
/// strict (forme non canonique, base64 invalide ou `&` non fermé refusés).
pub fn decode(name: &[u8]) -> Result<String, ImapParseError> {
    if !name.contains(&b'&') {
        return decode_utf8(name);
    }
    IMAP.decode(name)
        .map_err(|_| syntax("Invalid modified UTF-7 in mailbox name."))
}

/// Nom écrit en UTF-7 modifié (forme canonique).
pub fn encode(name: &str) -> String {
    IMAP.encode(name)
}
