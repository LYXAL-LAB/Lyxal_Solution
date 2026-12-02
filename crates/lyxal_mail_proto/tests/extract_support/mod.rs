// SPDX-License-Identifier: AGPL-3.0-only

//! Corpus d'essai de la lecture des pièces jointes (sous-lot 9c), écrit pour Lyxal OS : petits
//! documents de chaque format construits en mémoire (ZIP rangé ou compressé, PDF à table de
//! renvois exacte, RTF), et documents hostiles (bombes de décompression, imbrications profondes,
//! boucles, entrées en trop). Le corpus de Stalwart cité par ses mentions (`CREDITS.md`, §3)
//! n'est pas dans son dépôt au commit figé : aucun fichier n'en est repris.

#![allow(dead_code, clippy::expect_used, clippy::unwrap_used)]

use miniz_oxide::deflate::compress_to_vec;

/// CRC-32 (IEEE) d'un membre d'archive : somme de contrôle du format ZIP, pas une primitive
/// cryptographique.
pub fn crc32(data: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &byte in data {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
        }
    }
    !crc
}

/// Membre d'une archive : nom, contenu, compressé ou rangé.
pub struct Member<'a> {
    pub name: &'a str,
    pub data: Vec<u8>,
    pub deflate: bool,
}

pub fn stored<'a>(name: &'a str, data: impl Into<Vec<u8>>) -> Member<'a> {
    Member {
        name,
        data: data.into(),
        deflate: false,
    }
}

pub fn deflated<'a>(name: &'a str, data: impl Into<Vec<u8>>) -> Member<'a> {
    Member {
        name,
        data: data.into(),
        deflate: true,
    }
}

/// Archive ZIP (en-têtes locaux, répertoire central, fin de répertoire).
pub fn zip(members: &[Member<'_>]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut central = Vec::new();
    for member in members {
        let packed = if member.deflate {
            compress_to_vec(&member.data, 1)
        } else {
            member.data.clone()
        };
        let method: u16 = if member.deflate { 8 } else { 0 };
        let crc = crc32(&member.data);
        let offset = u32::try_from(out.len()).expect("archive de moins de 4 Gio");
        let name = member.name.as_bytes();
        let header = |signature: &[u8], central: bool| {
            let mut record = Vec::new();
            record.extend_from_slice(signature);
            if central {
                record.extend_from_slice(&20u16.to_le_bytes());
            }
            record.extend_from_slice(&20u16.to_le_bytes());
            record.extend_from_slice(&0u16.to_le_bytes());
            record.extend_from_slice(&method.to_le_bytes());
            record.extend_from_slice(&0u32.to_le_bytes());
            record.extend_from_slice(&crc.to_le_bytes());
            record.extend_from_slice(&u32::try_from(packed.len()).expect("taille").to_le_bytes());
            record.extend_from_slice(
                &u32::try_from(member.data.len())
                    .expect("taille")
                    .to_le_bytes(),
            );
            record.extend_from_slice(&u16::try_from(name.len()).expect("nom").to_le_bytes());
            record.extend_from_slice(&0u16.to_le_bytes());
            if central {
                record.extend_from_slice(&0u16.to_le_bytes());
                record.extend_from_slice(&0u16.to_le_bytes());
                record.extend_from_slice(&0u16.to_le_bytes());
                record.extend_from_slice(&0u32.to_le_bytes());
                record.extend_from_slice(&offset.to_le_bytes());
            }
            record.extend_from_slice(name);
            record
        };
        out.extend_from_slice(&header(b"PK\x03\x04", false));
        out.extend_from_slice(&packed);
        central.extend_from_slice(&header(b"PK\x01\x02", true));
    }
    let count = u16::try_from(members.len()).unwrap_or(u16::MAX);
    let start = u32::try_from(out.len()).expect("taille");
    let size = u32::try_from(central.len()).expect("taille");
    out.extend_from_slice(&central);
    out.extend_from_slice(b"PK\x05\x06");
    out.extend_from_slice(&[0, 0, 0, 0]);
    out.extend_from_slice(&count.to_le_bytes());
    out.extend_from_slice(&count.to_le_bytes());
    out.extend_from_slice(&size.to_le_bytes());
    out.extend_from_slice(&start.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out
}

const W: &str = "http://schemas.openxmlformats.org/wordprocessingml/2006/main";
const REL: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
const PKG_REL: &str = "http://schemas.openxmlformats.org/package/2006/relationships";

fn rels(targets: &[(&str, &str, &str)]) -> String {
    let mut xml =
        format!(r#"<?xml version="1.0" encoding="UTF-8"?><Relationships xmlns="{PKG_REL}">"#);
    for (id, kind, target) in targets {
        xml.push_str(&format!(
            r#"<Relationship Id="{id}" Type="{REL}/{kind}" Target="{target}"/>"#
        ));
    }
    xml.push_str("</Relationships>");
    xml
}

/// Paragraphes d'un document Word.
pub fn word_body(paragraphs: &[&str]) -> String {
    let mut xml =
        format!(r#"<?xml version="1.0" encoding="UTF-8"?><w:document xmlns:w="{W}"><w:body>"#);
    for paragraph in paragraphs {
        xml.push_str(&format!("<w:p><w:r><w:t>{paragraph}</w:t></w:r></w:p>"));
    }
    xml.push_str("</w:body></w:document>");
    xml
}

/// Document Word (`.docx`).
pub fn docx(paragraphs: &[&str]) -> Vec<u8> {
    docx_xml(word_body(paragraphs))
}

/// Document Word dont `word/document.xml` est donné.
pub fn docx_xml(document: impl Into<Vec<u8>>) -> Vec<u8> {
    zip(&[
        deflated(
            "[Content_Types].xml",
            r#"<?xml version="1.0"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/></Types>"#,
        ),
        deflated(
            "_rels/.rels",
            rels(&[("rId1", "officeDocument", "word/document.xml")]),
        ),
        deflated("word/document.xml", document),
    ])
}

/// Classeur (`.xlsx`) : une feuille, une chaîne partagée et un nombre.
pub fn xlsx(text: &str, number: &str) -> Vec<u8> {
    let s = "http://schemas.openxmlformats.org/spreadsheetml/2006/main";
    zip(&[
        deflated(
            "_rels/.rels",
            rels(&[("rId1", "officeDocument", "xl/workbook.xml")]),
        ),
        deflated(
            "xl/workbook.xml",
            format!(
                r#"<?xml version="1.0"?><workbook xmlns="{s}" xmlns:r="{REL}"><sheets><sheet name="Ventes" sheetId="1" r:id="rId1"/></sheets></workbook>"#
            ),
        ),
        deflated(
            "xl/_rels/workbook.xml.rels",
            rels(&[
                ("rId1", "worksheet", "worksheets/sheet1.xml"),
                ("rId2", "sharedStrings", "sharedStrings.xml"),
            ]),
        ),
        deflated(
            "xl/sharedStrings.xml",
            format!(
                r#"<?xml version="1.0"?><sst xmlns="{s}" count="1" uniqueCount="1"><si><t>{text}</t></si></sst>"#
            ),
        ),
        deflated(
            "xl/worksheets/sheet1.xml",
            format!(
                r#"<?xml version="1.0"?><worksheet xmlns="{s}"><sheetData><row r="1"><c r="A1" t="s"><v>0</v></c><c r="B1"><v>{number}</v></c></row></sheetData></worksheet>"#
            ),
        ),
    ])
}

/// Présentation (`.pptx`) : une diapositive.
pub fn pptx(text: &str) -> Vec<u8> {
    let p = "http://schemas.openxmlformats.org/presentationml/2006/main";
    let a = "http://schemas.openxmlformats.org/drawingml/2006/main";
    zip(&[
        deflated(
            "_rels/.rels",
            rels(&[("rId1", "officeDocument", "ppt/presentation.xml")]),
        ),
        deflated(
            "ppt/presentation.xml",
            format!(
                r#"<?xml version="1.0"?><p:presentation xmlns:p="{p}" xmlns:r="{REL}"><p:sldIdLst><p:sldId id="256" r:id="rId2"/></p:sldIdLst></p:presentation>"#
            ),
        ),
        deflated(
            "ppt/_rels/presentation.xml.rels",
            rels(&[("rId2", "slide", "slides/slide1.xml")]),
        ),
        deflated(
            "ppt/slides/slide1.xml",
            format!(
                r#"<?xml version="1.0"?><p:sld xmlns:p="{p}" xmlns:a="{a}"><p:cSld><p:spTree><p:sp><p:txBody><a:p><a:r><a:t>{text}</a:t></a:r></a:p></p:txBody></p:sp></p:spTree></p:cSld></p:sld>"#
            ),
        ),
    ])
}

/// Document OpenDocument (`mimetype` rangé en tête, `content.xml`).
pub fn opendocument(mimetype: &str, body: &str) -> Vec<u8> {
    zip(&[
        stored("mimetype", mimetype),
        deflated(
            "content.xml",
            format!(
                r#"<?xml version="1.0" encoding="UTF-8"?><office:document-content xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" xmlns:table="urn:oasis:names:tc:opendocument:xmlns:table:1.0" xmlns:draw="urn:oasis:names:tc:opendocument:xmlns:drawing:1.0"><office:body>{body}</office:body></office:document-content>"#
            ),
        ),
    ])
}

pub fn odt(text: &str) -> Vec<u8> {
    opendocument(
        "application/vnd.oasis.opendocument.text",
        &format!("<office:text><text:p>{text}</text:p></office:text>"),
    )
}

pub fn ods(text: &str) -> Vec<u8> {
    opendocument(
        "application/vnd.oasis.opendocument.spreadsheet",
        &format!(
            r#"<office:spreadsheet><table:table table:name="F"><table:table-row><table:table-cell><text:p>{text}</text:p></table:table-cell></table:table-row></table:table></office:spreadsheet>"#
        ),
    )
}

pub fn odp(text: &str) -> Vec<u8> {
    opendocument(
        "application/vnd.oasis.opendocument.presentation",
        &format!(
            r#"<office:presentation><draw:page><draw:frame><draw:text-box><text:p>{text}</text:p></draw:text-box></draw:frame></draw:page></office:presentation>"#
        ),
    )
}

/// Livre EPUB : un chapitre XHTML.
pub fn epub(text: &str) -> Vec<u8> {
    zip(&[
        stored("mimetype", "application/epub+zip"),
        deflated(
            "META-INF/container.xml",
            r#"<?xml version="1.0"?><container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container"><rootfiles><rootfile full-path="OEBPS/content.opf" media-type="application/oebps-package+xml"/></rootfiles></container>"#,
        ),
        deflated(
            "OEBPS/content.opf",
            r#"<?xml version="1.0"?><package xmlns="http://www.idpf.org/2007/opf" version="3.0"><manifest><item id="c1" href="chapitre.xhtml" media-type="application/xhtml+xml"/></manifest><spine><itemref idref="c1"/></spine></package>"#,
        ),
        deflated(
            "OEBPS/chapitre.xhtml",
            format!(
                r#"<?xml version="1.0"?><html xmlns="http://www.w3.org/1999/xhtml"><head><title>T</title><style>p {{ color: red }}</style></head><body><p>{text}</p><script>cache()</script></body></html>"#
            ),
        ),
    ])
}

pub fn rtf(text: &str) -> Vec<u8> {
    format!(r"{{\rtf1\ansi\deff0{{\fonttbl{{\f0 Arial;}}}}\f0 {text} {{\b gras}} \'e9t\'e9\par}}")
        .into_bytes()
}

/// PDF d'une page de texte (police standard Helvetica), table de renvois exacte ; contenu
/// compressé (`/FlateDecode`) si `deflate` ; `encrypt` ajoute un dictionnaire `/Encrypt`.
pub fn pdf(lines: &[&str], deflate: bool, encrypt: bool) -> Vec<u8> {
    let mut content = String::from("BT /F1 12 Tf 72 720 Td 14 TL\n");
    for line in lines {
        content.push_str(&format!("({line}) Tj T*\n"));
    }
    content.push_str("ET\n");
    let stream: Vec<u8> = if deflate {
        miniz_oxide::deflate::compress_to_vec_zlib(content.as_bytes(), 6)
    } else {
        content.into_bytes()
    };
    let mut objects: Vec<Vec<u8>> = vec![
        b"<< /Type /Catalog /Pages 2 0 R >>".to_vec(),
        b"<< /Type /Pages /Kids [3 0 R] /Count 1 >>".to_vec(),
        b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Contents 4 0 R /Resources << /Font << /F1 5 0 R >> >> >>".to_vec(),
    ];
    let mut content_object = format!(
        "<< /Length {}{} >>\nstream\n",
        stream.len(),
        if deflate { " /Filter /FlateDecode" } else { "" }
    )
    .into_bytes();
    content_object.extend_from_slice(&stream);
    content_object.extend_from_slice(b"\nendstream");
    objects.push(content_object);
    objects.push(
        b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>"
            .to_vec(),
    );
    if encrypt {
        objects.push(
            b"<< /Filter /Standard /V 1 /R 2 /O <00112233445566778899aabbccddeeff00112233445566778899aabbccddeeff> /U <00112233445566778899aabbccddeeff00112233445566778899aabbccddeeff> /P -4 >>"
                .to_vec(),
        );
    }
    pdf_objects(&objects, encrypt.then_some(6))
}

/// PDF fait des objets donnés (numérotés à partir de 1, catalogue en 1).
pub fn pdf_objects(objects: &[Vec<u8>], encrypt: Option<usize>) -> Vec<u8> {
    let mut out = b"%PDF-1.4\n%\xe2\xe3\xcf\xd3\n".to_vec();
    let mut offsets = Vec::new();
    for (index, object) in objects.iter().enumerate() {
        offsets.push(out.len());
        out.extend_from_slice(format!("{} 0 obj\n", index + 1).as_bytes());
        out.extend_from_slice(object);
        out.extend_from_slice(b"\nendobj\n");
    }
    let xref = out.len();
    out.extend_from_slice(
        format!("xref\n0 {}\n0000000000 65535 f \n", objects.len() + 1).as_bytes(),
    );
    for offset in offsets {
        out.extend_from_slice(format!("{offset:010} 00000 n \n").as_bytes());
    }
    let encrypt = encrypt
        .map(|number| format!(" /Encrypt {number} 0 R /ID [<00112233445566778899aabbccddeeff> <00112233445566778899aabbccddeeff>]"))
        .unwrap_or_default();
    out.extend_from_slice(
        format!(
            "trailer\n<< /Size {} /Root 1 0 R{encrypt} >>\nstartxref\n{xref}\n%%EOF\n",
            objects.len() + 1
        )
        .as_bytes(),
    );
    out
}
