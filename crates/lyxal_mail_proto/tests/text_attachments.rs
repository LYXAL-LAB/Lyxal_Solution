// SPDX-License-Identifier: AGPL-3.0-only

//! Termes des pièces jointes d'un message (`lyxal_mail_proto::text`, sous-lot 9c) : documents
//! lus dans `a`, noms de fichiers, parties texte et HTML, messages joints ; comptes lues, non
//! lues, illisibles et PDF chiffrés ; budgets de texte, de pièces, de décompression et de temps ;
//! critère `BODY` qui trouve un mot d'une pièce jointe.

#![allow(clippy::expect_used, clippy::unwrap_used)]

mod extract_support;

use std::time::Duration;

use base64::Engine;
use extract_support as corpus;
use lyxal_mail_proto::text::{
    AttachmentCounts, Criterion, CriterionKind, Field, Language, MessageTerms, Term, TextLimits,
};

/// Message `multipart/mixed` : un corps texte puis chaque pièce `(type, nom, contenu)` en base64.
fn message(body: &str, parts: &[(&str, &str, &[u8])]) -> Vec<u8> {
    let mut raw = String::from(
        "From: jean@example.test\r\nTo: paul@example.test\r\nSubject: Documents\r\nMIME-Version: 1.0\r\nContent-Type: multipart/mixed; boundary=limite\r\n\r\n--limite\r\nContent-Type: text/plain; charset=utf-8\r\n\r\n",
    );
    raw.push_str(body);
    raw.push_str("\r\n");
    for (content_type, name, data) in parts {
        let encoded = base64::engine::general_purpose::STANDARD.encode(data);
        raw.push_str(&format!(
            "--limite\r\nContent-Type: {content_type}\r\nContent-Disposition: attachment; filename=\"{name}\"\r\nContent-Transfer-Encoding: base64\r\n\r\n"
        ));
        for line in encoded.as_bytes().chunks(76) {
            raw.push_str(std::str::from_utf8(line).unwrap());
            raw.push_str("\r\n");
        }
    }
    raw.push_str("--limite--\r\n");
    raw.into_bytes()
}

fn has(terms: &MessageTerms, field: Field, text: &str) -> bool {
    let wanted = Term::new(field, text);
    terms.terms().any(|term| term == &wanted)
}

fn limits() -> TextLimits {
    TextLimits {
        default_language: Some(Language::French),
        ..TextLimits::default()
    }
}

const DOCX: &str = "application/vnd.openxmlformats-officedocument.wordprocessingml.document";

#[test]
fn attachment_text_goes_to_its_own_field_and_counts_are_kept() {
    let docx = corpus::docx(&["Échéancier des travaux de toiture"]);
    let pdf = corpus::pdf(&["Devis signe par le couvreur"], true, false);
    let encrypted = corpus::pdf(&["Bulletin de paie"], false, true);
    let raw = message(
        "Bonjour, voici les pièces demandées.",
        &[
            (DOCX, "planning.docx", &docx),
            ("application/pdf", "devis.pdf", &pdf),
            ("application/pdf", "paie.pdf", &encrypted),
            (
                "image/png",
                "photo-chantier.png",
                b"\x89PNG\r\n\x1a\nnon lu",
            ),
            ("text/csv", "liste.csv", b"ardoise;zinc"),
            ("text/html", "note.html", b"<p>Rappel <b>urgent</b></p>"),
        ],
    );
    let terms = MessageTerms::from_raw(&raw, &limits()).expect("message");
    assert_eq!(
        terms.attachments(),
        AttachmentCounts {
            read: 4,
            unread: 1,
            unreadable: 1,
            encrypted: 1,
        }
    );
    for word in [
        "echeancier",
        "toiture",
        "devis",
        "couvreur",
        "ardoise",
        "urgent",
    ] {
        assert!(has(&terms, Field::Attachment, word), "{word}");
        assert!(!has(&terms, Field::Body, word), "{word}");
        assert!(has(&terms, Field::Any, word), "{word}");
    }
    // Racines dans `a`, noms de fichiers, aucun texte du PDF chiffré ni de l'image
    assert!(has(&terms, Field::Attachment, "~toitur"));
    for name in ["planning", "paie", "photo", "chantier", "png"] {
        assert!(has(&terms, Field::Attachment, name), "{name}");
    }
    assert!(!has(&terms, Field::Attachment, "bulletin"));
    assert!(has(&terms, Field::Attachment, "rappel"));
    // `BODY` trouve un mot d'une pièce jointe, `TEXT` aussi
    let languages = [Language::French];
    let body = Criterion::new(CriterionKind::Body, "toiture couvreur", &languages).unwrap();
    assert!(terms.matches(&body));
    let text = Criterion::new(CriterionKind::Text, "ardoise", &languages).unwrap();
    assert!(terms.matches(&text));
}

#[test]
fn a_forwarded_message_is_read_with_its_own_attachments() {
    let inner_doc = corpus::odt("Procès-verbal assemblée");
    let inner = message(
        "Texte du message transféré",
        &[(
            "application/vnd.oasis.opendocument.text",
            "pv.odt",
            &inner_doc,
        )],
    );
    let mut raw = String::from(
        "From: a@example.test\r\nSubject: Tr\r\nMIME-Version: 1.0\r\nContent-Type: multipart/mixed; boundary=ext\r\n\r\n--ext\r\nContent-Type: text/plain\r\n\r\nVoir ci-joint\r\n--ext\r\nContent-Type: message/rfc822\r\nContent-Disposition: attachment\r\n\r\n",
    )
    .into_bytes();
    raw.extend_from_slice(&inner);
    raw.extend_from_slice(b"\r\n--ext--\r\n");
    let terms = MessageTerms::from_raw(&raw, &limits()).expect("message");
    for word in ["documents", "transfere", "proces", "assemblee"] {
        assert!(has(&terms, Field::Attachment, word), "{word}");
    }
    assert_eq!(terms.attachments().read, 2);
}

#[test]
fn budgets_bound_the_attachments_of_a_message() {
    let docx = corpus::docx(&["Clause particulière"]);
    let parts: Vec<(&str, &str, &[u8])> =
        (0..5).map(|_| (DOCX, "c.docx", docx.as_slice())).collect();
    let raw = message("Corps", &parts);
    // Pièces au plus
    let mut few = limits();
    few.attachments.max_attachments = 2;
    let terms = MessageTerms::from_raw(&raw, &few).expect("message");
    assert_eq!(terms.attachments().read, 2);
    assert_eq!(terms.attachments().unread, 3);
    // Aucune pièce lue : noms seulement
    let mut none = limits();
    none.attachments.max_attachments = 0;
    let terms = MessageTerms::from_raw(&raw, &none).expect("message");
    assert_eq!(terms.attachments().unread, 5);
    assert!(!has(&terms, Field::Attachment, "clause"));
    assert!(has(&terms, Field::Attachment, "docx"));
    // Échéance déjà passée : le corps reste indexé, les documents non lus, message tronqué
    let mut late = limits();
    late.attachments.time = Duration::ZERO;
    let terms = MessageTerms::from_raw(&raw, &late).expect("message");
    assert!(has(&terms, Field::Body, "corps"));
    assert_eq!(terms.attachments().unread, 5);
    assert!(terms.truncated());
    // Texte du message épuisé par le corps : documents non lus
    let long_body = "mot ".repeat(400);
    let raw = message(&long_body, &parts);
    let mut small = limits();
    small.max_text_bytes = 1_000;
    let terms = MessageTerms::from_raw(&raw, &small).expect("message");
    assert!(terms.truncated());
    assert!(!has(&terms, Field::Attachment, "clause"));
    // Décompression du message épuisée
    let mut tight = limits();
    tight.attachments.extract.max_total_bytes = 0;
    let terms = MessageTerms::from_raw(&raw, &tight).expect("message");
    assert_eq!(terms.attachments().read, 0);
}

#[test]
fn hostile_attachments_never_stop_the_message() {
    let mut bomb_body = String::new();
    while bomb_body.len() < 16 << 20 {
        bomb_body.push_str("<w:p><w:r><w:t>bombe</w:t></w:r></w:p>");
    }
    let bomb = corpus::docx_xml(format!(
        r#"<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:body>{bomb_body}</w:body></w:document>"#
    ));
    let garbage: Vec<u8> = (0..20_000u32)
        .map(|index| (index * 7919 % 251) as u8)
        .collect();
    let mut fake_pdf = b"%PDF-1.7\n".to_vec();
    fake_pdf.extend_from_slice(&garbage);
    let raw = message(
        "Corps lisible",
        &[
            (DOCX, "bombe.docx", &bomb),
            ("application/pdf", "faux.pdf", &fake_pdf),
            ("application/zip", "archive.zip", &garbage),
            ("application/octet-stream", "inconnu", &garbage),
        ],
    );
    let terms = MessageTerms::from_raw(&raw, &limits()).expect("message");
    assert!(has(&terms, Field::Body, "lisible"));
    assert!(terms.truncated());
    let counts = terms.attachments();
    assert_eq!(counts.read + counts.unread + counts.unreadable, 4);
}

#[test]
fn an_rtf_declared_as_plain_text_is_read_as_rtf() {
    let rtf = br"{\rtf1\ansi {\f0 R\u233\'e9union de chantier}}";
    let raw = message(
        "Corps",
        &[("text/plain", "compte-rendu.rtf", rtf.as_slice())],
    );
    let terms = MessageTerms::from_raw(&raw, &limits()).expect("message");
    assert!(has(&terms, Field::Attachment, "chantier"));
    assert!(
        !has(&terms, Field::Attachment, "rtf1"),
        "source RTF non indexée"
    );
    assert_eq!(terms.attachments().read, 1);
}

#[test]
fn text_and_html_attachments_respect_the_shared_budgets() {
    let html = b"<p>Planning <b>urgent</b></p>".as_slice();
    let parts = [
        ("text/html", "a.html", html),
        ("text/plain", "b.txt", b"Note interne".as_slice()),
    ];
    // Échéance déjà passée : ni HTML ni texte lus, comptés non lus, message tronqué
    let raw = message("Corps", &parts);
    let mut late = limits();
    late.attachments.time = Duration::ZERO;
    let terms = MessageTerms::from_raw(&raw, &late).expect("message");
    assert!(has(&terms, Field::Body, "corps"));
    assert!(!has(&terms, Field::Attachment, "planning"));
    assert!(!has(&terms, Field::Attachment, "interne"));
    assert_eq!(terms.attachments().unread, 2);
    assert!(terms.truncated());
    // Entrée plus grande que la borne d'un document : illisible, non convertie
    let mut small = limits();
    small.attachments.extract.max_input_bytes = 8;
    let terms = MessageTerms::from_raw(&raw, &small).expect("message");
    assert!(!has(&terms, Field::Attachment, "planning"));
    assert_eq!(terms.attachments().unreadable, 2);
}
