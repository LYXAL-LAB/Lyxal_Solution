// SPDX-License-Identifier: AGPL-3.0-only

//! Texte d'un message pour les critères de recherche d'IMAP qui lisent le contenu (RFC 9051
//! §6.4.4 : `BODY`, `TEXT`, `HEADER` d'un champ absent de l'enveloppe rangée en base).
//!
//! Écrit pour Lyxal OS (lot 8, décision I17), sans code repris. Comparaison **sans casse** par
//! mise en minuscules Unicode des deux côtés (comme `string::lowercase` de la recherche
//! SurrealQL sur l'enveloppe) ; le texte cherché est donné déjà en minuscules
//! ([`normalize_needle`]). Un texte cherché vide est contenu partout (`HEADER champ ""` : présence
//! du champ, RFC 9051 §6.4.4).
//!
//! * En-têtes : valeur brute du champ (lignes repliées réunies) et valeur décodée (mots encodés
//!   de la RFC 2047, jeux de caractères par `mail-parser`).
//! * Corps : texte décodé (encodage de transfert et jeu de caractères) de chaque partie `text/*`,
//!   messages joints compris ; le HTML est ramené au texte (balises, styles et scripts retirés,
//!   entités décodées) par `mail-parser`, comme pour l'index plein texte (sous-lot 9c) ; les
//!   autres parties (pièces jointes binaires) ne sont pas lues ici : leur texte est servi par
//!   l'index (champ `a` de [`crate::text`]).
//!
//! Aucun texte du message ni texte cherché n'est gardé ni journalisé : l'appelant lit, compare,
//! puis libère.

use mail_parser::{html_to_text, HeaderForm, MessageParser, PartKind};

/// Profondeur des messages joints lus (racine comprise).
const MAX_DEPTH: usize = 8;
/// Parties lues au plus d'un message.
const MAX_PARTS: usize = 2_000;

/// Texte cherché mis en forme de comparaison (minuscules Unicode).
pub fn normalize_needle(needle: &str) -> String {
    needle.to_lowercase()
}

/// Message lu pour la recherche.
pub struct SearchableMessage<'a> {
    message: mail_parser::Message<'a>,
}

impl std::fmt::Debug for SearchableMessage<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // Aucun contenu du message dans une trace
        f.debug_struct("SearchableMessage").finish_non_exhaustive()
    }
}

fn unfold(raw: &[u8]) -> String {
    let text = String::from_utf8_lossy(raw);
    let mut unfolded = String::with_capacity(text.len());
    for line in text.split('\n') {
        unfolded.push_str(line.trim_end_matches('\r'));
    }
    unfolded.trim().to_lowercase()
}

impl<'a> SearchableMessage<'a> {
    /// Lit un message brut ; `None` s'il n'a aucun en-tête lisible.
    pub fn parse(raw: &'a [u8]) -> Option<Self> {
        let message = MessageParser::new()
            .unknown_headers(HeaderForm::Text)
            .max_depth(MAX_DEPTH)
            .max_parts(MAX_PARTS)
            .parse(raw)?;
        Some(Self { message })
    }

    /// Vrai si un champ `field` de l'en-tête du message (sans casse) contient `needle` (déjà en
    /// minuscules), dans sa valeur brute ou décodée.
    pub fn header_contains(&self, field: &str, needle: &str) -> bool {
        self.message
            .root()
            .headers()
            .iter()
            .filter(|header| header.raw_name().eq_ignore_ascii_case(field))
            .any(|header| needle.is_empty() || header_value_contains(&header, needle))
    }

    /// Vrai si le texte décodé d'une partie `text/*` du message contient `needle`.
    pub fn body_contains(&self, needle: &str) -> bool {
        if needle.is_empty() {
            return true;
        }
        self.message.parts().any(|part| {
            let text = match part.kind() {
                PartKind::Text => part.text(),
                PartKind::Html => part.text().map(|html| html_to_text(&html).into()),
                _ => None,
            };
            text.is_some_and(|text| text.to_lowercase().contains(needle))
        })
    }

    /// Vrai si un champ de l'en-tête ou le corps contient `needle` (`TEXT`).
    pub fn text_contains(&self, needle: &str) -> bool {
        if needle.is_empty() {
            return true;
        }
        self.message
            .root()
            .headers()
            .iter()
            .any(|header| header_value_contains(&header, needle))
            || self.body_contains(needle)
    }
}

fn header_value_contains(header: &mail_parser::Header<'_>, needle: &str) -> bool {
    if unfold(header.raw_value()).contains(needle) {
        return true;
    }
    header
        .parse_as(HeaderForm::Text)
        .value()
        .as_text()
        .is_some_and(|text| text.to_lowercase().contains(needle))
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod tests {
    use super::*;

    const MESSAGE: &[u8] = b"From: =?UTF-8?Q?Ren=C3=A9e?= <renee@example.test>\r\n\
Subject: Facture de novembre\r\n\
X-Ticket: ABC-123\r\n\
\x20suite repliee\r\n\
MIME-Version: 1.0\r\n\
Content-Type: multipart/mixed; boundary=b\r\n\
\r\n\
--b\r\n\
Content-Type: text/plain; charset=utf-8\r\n\
Content-Transfer-Encoding: quoted-printable\r\n\
\r\n\
Le montant est de 12 =E2=82=AC, merci de r=C3=A9gler.\r\n\
--b\r\n\
Content-Type: application/octet-stream\r\n\
Content-Transfer-Encoding: base64\r\n\
\r\n\
c2VjcmV0LWJpbmFpcmU=\r\n\
--b\r\n\
Content-Type: text/html; charset=utf-8\r\n\
\r\n\
<p class=\"note\">Rendez-vous <b>lundi</b> &agrave; midi</p>\r\n\
--b--\r\n";

    fn message() -> SearchableMessage<'static> {
        SearchableMessage::parse(MESSAGE).expect("message")
    }

    #[test]
    fn headers_match_raw_and_decoded_values_without_case() {
        let message = message();
        assert!(message.header_contains("x-ticket", &normalize_needle("abc-123")));
        assert!(message.header_contains("X-TICKET", "suite repliee"));
        assert!(message.header_contains("x-ticket", ""));
        assert!(!message.header_contains("x-absent", ""));
        assert!(message.header_contains("from", &normalize_needle("RENÉE")));
        assert!(!message.header_contains("subject", "abc"));
    }

    #[test]
    fn bodies_are_decoded_and_binary_parts_skipped() {
        let message = message();
        assert!(message.body_contains(&normalize_needle("RÉGLER")));
        assert!(message.body_contains("12 €"));
        assert!(!message.body_contains("secret-binaire"));
        assert!(!message.body_contains("facture"));
        assert!(message.text_contains("facture"));
        assert!(message.text_contains("régler"));
        assert!(!message.text_contains("absent"));
        // HTML ramené au texte : ni balise ni attribut, entités décodées
        assert!(message.body_contains("rendez-vous lundi à midi"));
        assert!(!message.body_contains("class"));
        assert!(!message.body_contains("<b>"));
    }
}
