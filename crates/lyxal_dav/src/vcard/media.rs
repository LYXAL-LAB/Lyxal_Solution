// SPDX-License-Identifier: AGPL-3.0-only
//
// Alias portés de Stalwart 1.1.1 (commit 3adead9), crates/calcard/src/vcard/media_type.rs ; liste
// des sous-types réduite aux formats courants.
// SPDX-FileCopyrightText: 2020 Stalwart Labs LLC <hello@stalw.art>
// Licence d'origine : AGPL-3.0-only OR LicenseRef-SEL (option AGPL retenue).

//! Type d'un fichier de la carte : `TYPE=JPEG` en 2.1 et en 3.0, `image/jpeg` en 4.0.

use super::names::Property;

/// Type que nomme une valeur de `TYPE` : `JPEG`, ou `image/jpeg` en entier. `None` pour un mot qui
/// n'est pas un format connu (`HOME`, `PREF`…).
pub(super) fn from_token(name: &Property, token: &str) -> Option<String> {
    let token = token.trim().to_ascii_lowercase();
    if name.is_media() && token.contains('/') {
        return Some(token);
    }
    let known = match (name, token.as_str()) {
        (Property::Photo | Property::Logo, "jpg") => "image/jpeg",
        (Property::Photo | Property::Logo, "tif") => "image/tiff",
        (
            Property::Photo | Property::Logo,
            "jpeg" | "png" | "gif" | "bmp" | "webp" | "heic" | "heif" | "avif" | "tiff" | "cgm"
            | "wmf" | "emf" | "svg+xml",
        ) => return Some(format!("image/{token}")),
        (Property::Sound, "aif" | "aiff") => "audio/aiff",
        (Property::Sound, "mp3") => "audio/mpeg",
        (Property::Sound, "pcm") => "audio/l16",
        (Property::Sound, "wav" | "wave") => "audio/wav",
        (
            Property::Sound,
            "basic" | "mpeg" | "mp4" | "ogg" | "opus" | "aac" | "flac" | "3gpp" | "l16",
        ) => return Some(format!("audio/{token}")),
        (Property::Key, "pgp" | "gpg") => "application/pgp-keys",
        (Property::Key, "x509") => "application/x-x509-user-cert",
        _ => return None,
    };
    Some(known.to_string())
}

/// Valeur de `TYPE` pour ce type : la forme courte si elle se relit à l'identique, sinon le type
/// entier.
pub(super) fn to_token(name: &Property, media_type: &str) -> String {
    let short = match media_type {
        "application/pgp-keys" => "PGP",
        "application/x-x509-user-cert" => "X509",
        _ => media_type
            .split_once('/')
            .map_or("", |(_, subtype)| subtype),
    };
    if from_token(name, short).as_deref() == Some(media_type) {
        short.to_ascii_uppercase()
    } else {
        media_type.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn short_names_and_types_agree() {
        for (name, token, media_type) in [
            (Property::Photo, "JPEG", "image/jpeg"),
            (Property::Logo, "GIF", "image/gif"),
            (Property::Photo, "image/x-truc", "image/x-truc"),
            (Property::Sound, "BASIC", "audio/basic"),
            (Property::Sound, "WAV", "audio/wav"),
            (Property::Key, "X509", "application/x-x509-user-cert"),
        ] {
            assert_eq!(from_token(&name, token).as_deref(), Some(media_type));
            assert_eq!(to_token(&name, media_type), token);
        }
        assert_eq!(from_token(&Property::Photo, "jpg").unwrap(), "image/jpeg");
        for (name, token) in [
            (Property::Photo, "HOME"),
            (Property::Photo, "PGP"),
            (Property::Tel, "a/b"),
        ] {
            assert_eq!(from_token(&name, token), None);
        }
    }
}
