// SPDX-License-Identifier: AGPL-3.0-only

//! Lecture des pièces jointes (`lyxal_mail_proto::extract`, sous-lot 9c) : texte de chaque
//! format du corpus construit en mémoire (`extract_support`), PDF chiffré refusé, documents
//! hostiles arrêtés par les bornes (décompression, entrées, imbrication, boucles, échéance),
//! documents tronqués ou altérés lus sans arrêt.

#![allow(clippy::expect_used, clippy::unwrap_used)]

mod extract_support;

use std::time::{Duration, Instant};

use extract_support as corpus;
use lyxal_mail_proto::extract::{Error, Extractor, Format, Hints, Limits};
use proptest::prelude::*;

fn read(data: &[u8]) -> Result<(Format, String), Error> {
    read_with(data, Limits::default())
}

fn read_with(data: &[u8], limits: Limits) -> Result<(Format, String), Error> {
    let mut out = String::new();
    Extractor::new(limits)
        .extract(data, Hints::new(), &mut out)
        .map(|extraction| (extraction.format, out))
        .map_err(|failure| failure.error)
}

#[test]
fn each_format_gives_its_text() {
    let cases: Vec<(Vec<u8>, Format, &str)> = vec![
        (
            corpus::docx(&["Facture numéro 4521", "pour Dupont"]),
            Format::Docx,
            "Facture numéro 4521",
        ),
        (
            corpus::xlsx("Trimestre", "1234.5"),
            Format::Xlsx,
            "Trimestre",
        ),
        (
            corpus::pptx("Présentation budgétaire"),
            Format::Pptx,
            "Présentation budgétaire",
        ),
        (
            corpus::odt("Bonjour réunion"),
            Format::Odt,
            "Bonjour réunion",
        ),
        (corpus::ods("Inventaire"), Format::Ods, "Inventaire"),
        (corpus::odp("Diapositive"), Format::Odp, "Diapositive"),
        (
            corpus::epub("Chapitre premier"),
            Format::Epub,
            "Chapitre premier",
        ),
        (
            corpus::rtf("Contrat de location"),
            Format::Rtf,
            "Contrat de location",
        ),
        (
            corpus::pdf(&["Rapport annuel confidentiel"], false, false),
            Format::Pdf,
            "Rapport annuel confidentiel",
        ),
        (
            corpus::pdf(&["Rapport compresse"], true, false),
            Format::Pdf,
            "Rapport compresse",
        ),
    ];
    for (data, format, expected) in cases {
        let (found, text) = read(&data).unwrap_or_else(|error| panic!("{format:?} : {error:?}"));
        assert_eq!(found, format);
        assert!(text.contains(expected), "{format:?} : {text:?}");
    }
    // Tableur : nombre rendu ; EPUB : ni style ni script ; RTF : caractères codés
    assert!(read(&corpus::xlsx("x", "1234.5"))
        .unwrap()
        .1
        .contains("1234.5"));
    let (_, book) = read(&corpus::epub("Chapitre")).unwrap();
    assert!(!book.contains("color") && !book.contains("cache"));
    let (_, rtf) = read(&corpus::rtf("Contrat")).unwrap();
    assert!(rtf.contains("gras") && rtf.contains("été"), "{rtf:?}");
}

fn limits_small() -> Limits {
    Limits {
        max_part_bytes: 1 << 20,
        max_total_bytes: 2 << 20,
        ..Limits::default()
    }
}

#[test]
fn an_encrypted_pdf_is_refused_and_a_large_document_is_not_read() {
    let encrypted = corpus::pdf(&["Secret"], false, true);
    assert_eq!(read(&encrypted).unwrap_err(), Error::Encrypted);
    let limits = Limits {
        max_input_bytes: 100,
        ..Limits::default()
    };
    let big = corpus::docx(&["mot"; 200]);
    assert!(big.len() > 100);
    assert_eq!(read_with(&big, limits).unwrap_err(), Error::TooLarge);
    assert_eq!(read(b"pas un document").unwrap_err(), Error::Unsupported);
    assert_eq!(read(b"").unwrap_err(), Error::Unsupported);
    // Échec : rien n'est ajouté au texte déjà présent
    let mut out = String::from("avant");
    assert!(Extractor::default()
        .extract(&encrypted, Hints::new(), &mut out)
        .is_err());
    assert_eq!(out, "avant");
}

#[test]
fn text_is_cut_at_the_output_bound() {
    let limits = Limits {
        max_output_bytes: 100,
        ..Limits::default()
    };
    let paragraphs = vec!["mot répété dans le document"; 100];
    let mut out = String::new();
    let extraction = Extractor::new(limits)
        .extract(&corpus::docx(&paragraphs), Hints::new(), &mut out)
        .expect("document lu");
    assert!(extraction.truncated);
    assert!(out.len() <= 100);
}

/// Octets décompressés admis au-delà du budget (dernier tampon de sortie).
const SLACK: u64 = 64 << 10;

#[test]
fn decompression_bombs_stop_at_the_budget() {
    // 32 Mio de XML répétitif compressés (rapport d'environ 1 000)
    let paragraph = "<w:p><w:r><w:t>bombe</w:t></w:r></w:p>";
    let mut body = String::from(
        r#"<?xml version="1.0"?><w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:body>"#,
    );
    while body.len() < 32 << 20 {
        body.push_str(paragraph);
    }
    body.push_str("</w:body></w:document>");
    let bomb = corpus::docx_xml(body);
    assert!(bomb.len() < 1 << 20, "{}", bomb.len());
    let started = Instant::now();
    let mut out = String::new();
    let extraction = Extractor::new(limits_small())
        .extract(&bomb, Hints::new(), &mut out)
        .expect("lu jusqu'au budget");
    assert!(extraction.truncated);
    assert!(extraction.bytes_decompressed <= (2 << 20) + SLACK);
    assert!(started.elapsed() < Duration::from_secs(10));
    // Flux PDF : 64 Mio de zéros compressés
    let zeros = miniz_oxide::deflate::compress_to_vec_zlib(&vec![0u8; 64 << 20], 1);
    let mut stream = format!(
        "<< /Length {} /Filter /FlateDecode >>\nstream\n",
        zeros.len()
    )
    .into_bytes();
    stream.extend_from_slice(&zeros);
    stream.extend_from_slice(b"\nendstream");
    let pdf = corpus::pdf_objects(
        &[
            b"<< /Type /Catalog /Pages 2 0 R >>".to_vec(),
            b"<< /Type /Pages /Kids [3 0 R] /Count 1 >>".to_vec(),
            b"<< /Type /Page /Parent 2 0 R /Contents 4 0 R >>".to_vec(),
            stream,
        ],
        None,
    );
    let mut out = String::new();
    match Extractor::new(limits_small()).extract(&pdf, Hints::new(), &mut out) {
        Ok(extraction) => assert!(extraction.bytes_decompressed <= (2 << 20) + SLACK),
        Err(failure) => assert!(failure.bytes_decompressed <= (2 << 20) + SLACK),
    }
}

#[test]
fn archives_with_too_many_entries_are_bounded() {
    let mut members = vec![
        corpus::deflated(
            "_rels/.rels",
            r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="r" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/></Relationships>"#,
        ),
        corpus::deflated("word/document.xml", corpus::word_body(&["premier"])),
    ];
    let names: Vec<String> = (0..12_000)
        .map(|index| format!("vide/{index}.xml"))
        .collect();
    members.extend(names.iter().map(|name| corpus::stored(name, "")));
    let archive = corpus::zip(&members);
    let limits = Limits {
        max_entries: 100,
        ..Limits::default()
    };
    let mut out = String::new();
    let extraction = Extractor::new(limits)
        .extract(&archive, Hints::new(), &mut out)
        .expect("archive lue");
    assert!(extraction.truncated);
    assert!(out.contains("premier"));
    assert!(read(&archive).is_ok());
}

#[test]
fn deep_nesting_and_loops_do_not_exhaust_the_stack() {
    let depth = 200_000;
    let mut xml = String::from(
        r#"<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:body>"#,
    );
    xml.push_str(&"<w:p>".repeat(depth));
    xml.push_str("<w:r><w:t>fond</w:t></w:r>");
    xml.push_str(&"</w:p>".repeat(depth));
    xml.push_str("</w:body></w:document>");
    let _ = read(&corpus::docx_xml(xml));
    let rtf = format!(
        r"{{\rtf1 {}profond{}}}",
        "{".repeat(depth),
        "}".repeat(depth)
    );
    let _ = read(rtf.as_bytes());
    // Arbre de pages qui se contient lui-même, renvois en boucle
    let looping = corpus::pdf_objects(
        &[
            b"<< /Type /Catalog /Pages 2 0 R >>".to_vec(),
            b"<< /Type /Pages /Kids [2 0 R 3 0 R] /Count 2 >>".to_vec(),
            b"<< /Type /Page /Parent 2 0 R /Contents 3 0 R >>".to_vec(),
        ],
        None,
    );
    let _ = read(&looping);
    let self_ref = corpus::pdf_objects(
        &[
            b"<< /Type /Catalog /Pages 2 0 R >>".to_vec(),
            b"2 0 R".to_vec(),
        ],
        None,
    );
    let _ = read(&self_ref);
}

#[test]
fn the_deadline_stops_a_long_document() {
    let paragraphs: Vec<String> = (0..20_000)
        .map(|index| format!("paragraphe {index}"))
        .collect();
    let paragraphs: Vec<&str> = paragraphs.iter().map(String::as_str).collect();
    let data = corpus::docx(&paragraphs);
    let mut full = String::new();
    let extraction = Extractor::default()
        .extract(&data, Hints::new(), &mut full)
        .expect("document lu");
    assert!(!extraction.timed_out && !extraction.truncated);
    let mut out = String::new();
    let extraction = Extractor::default()
        .extract_until(&data, Hints::new(), &mut out, Some(Instant::now()))
        .expect("texte rendu jusqu'à l'échéance");
    assert!(extraction.timed_out && extraction.truncated);
    assert!(out.len() < full.len());
}

#[test]
fn hints_say_what_is_not_worth_opening() {
    assert!(!Hints::new().with_media_type("image/png").may_be_supported());
    assert!(!Hints::new()
        .with_media_type("application/octet-stream")
        .with_file_name("photo.jpg")
        .may_be_supported());
    assert!(Hints::new()
        .with_media_type("application/octet-stream")
        .with_file_name("rapport.PDF")
        .may_be_supported());
    assert_eq!(
        Hints::new()
            .with_media_type(
                "application/vnd.openxmlformats-officedocument.wordprocessingml.document; name=x"
            )
            .format(),
        Some(Format::Docx)
    );
    assert_eq!(
        Hints::new().with_file_name("a.ods").format(),
        Some(Format::Ods)
    );
}

fn samples() -> Vec<Vec<u8>> {
    vec![
        corpus::docx(&["Facture", "Dupont"]),
        corpus::xlsx("Trimestre", "12.5"),
        corpus::pptx("Budget"),
        corpus::odt("Bonjour"),
        corpus::epub("Chapitre"),
        corpus::rtf("Contrat"),
        corpus::pdf(&["Rapport", "annuel"], true, false),
        corpus::pdf(&["Rapport"], false, false),
    ]
}

#[test]
fn truncated_documents_are_read_without_stopping() {
    for sample in samples() {
        let step = (sample.len() / 97).max(1);
        for end in (0..sample.len()).step_by(step) {
            let _ = read(&sample[..end]);
        }
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]

    #[test]
    fn altered_documents_are_read_without_stopping(
        which in 0usize..8,
        changes in proptest::collection::vec((any::<prop::sample::Index>(), any::<u8>()), 1..16),
    ) {
        let mut data = samples().swap_remove(which);
        for (index, byte) in changes {
            let at = index.index(data.len());
            data[at] = byte;
        }
        let _ = read_with(&data, limits_small());
    }

    #[test]
    fn arbitrary_bytes_are_read_without_stopping(data in proptest::collection::vec(any::<u8>(), 0..4096)) {
        let mut prefixed = b"%PDF-1.7\n".to_vec();
        prefixed.extend_from_slice(&data);
        let _ = read_with(&data, limits_small());
        let _ = read_with(&prefixed, limits_small());
    }
}

/// Mesure (plan du lot 9, §9.4 : PDF de 5 Mio en 1 s au plus), à lancer en profil optimisé :
/// `cargo test -p lyxal_mail_proto --release --test extract -- --ignored --nocapture`.
#[test]
#[ignore]
fn measure_a_five_mebibyte_pdf_and_docx() {
    let lines: Vec<String> = (0..60_000)
        .map(|index| format!("Ligne {index} du rapport annuel avec quelques mots de plus"))
        .collect();
    let lines: Vec<&str> = lines.iter().map(String::as_str).collect();
    // 1 200 pages de 50 lignes : catalogue, arbre, police, puis page et contenu de chacune
    let pages = lines.chunks(50).count();
    let mut objects = vec![
        b"<< /Type /Catalog /Pages 2 0 R >>".to_vec(),
        format!(
            "<< /Type /Pages /Kids [{}] /Count {pages} >>",
            (0..pages)
                .map(|page| format!("{} 0 R", 4 + 2 * page))
                .collect::<Vec<_>>()
                .join(" ")
        )
        .into_bytes(),
        b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>"
            .to_vec(),
    ];
    for (page, chunk) in lines.chunks(50).enumerate() {
        let mut content = String::from("BT /F1 10 Tf 40 780 Td 14 TL\n");
        for line in chunk {
            content.push_str(&format!("({line}) Tj T*\n"));
        }
        content.push_str("ET");
        objects.push(
            format!(
                "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Contents {} 0 R /Resources << /Font << /F1 3 0 R >> >> >>",
                5 + 2 * page
            )
            .into_bytes(),
        );
        let mut stream = format!("<< /Length {} >>\nstream\n", content.len()).into_bytes();
        stream.extend_from_slice(content.as_bytes());
        stream.extend_from_slice(b"\nendstream");
        objects.push(stream);
    }
    let pdf = corpus::pdf_objects(&objects, None);
    for (name, data) in [("pdf", pdf), ("docx", corpus::docx(&lines))] {
        let mut times = Vec::new();
        let mut written = 0;
        for _ in 0..5 {
            let started = Instant::now();
            let mut out = String::new();
            let extraction = Extractor::default()
                .extract(&data, Hints::new(), &mut out)
                .expect("document lu");
            times.push(started.elapsed());
            written = extraction.bytes_written;
        }
        times.sort();
        println!(
            "{name} : {} octets, {written} octets de texte, médiane {:?}, pire {:?}",
            data.len(),
            times[2],
            times[4]
        );
    }
}
