// SPDX-License-Identifier: AGPL-3.0-only

//! Images d'une fiche nommées par leur empreinte, et retour de ce que le client n'a pas vu.

use super::*;
use lyxal_dav::{
    jscontact::{image_type, CardPhotos, PhotoError, PhotoId, MAX_PHOTO_BYTES},
    json::Blobs,
};

const PNG: &[u8] = b"\x89PNG\r\n\x1a\nA";
const PNG_TEXT: &str = "iVBORw0KGgpB";
const GIF: &[u8] = b"GIF89aB";
const GIF_TEXT: &str = "R0lGODlhQg==";

fn read<'a>(card: &Vcard, photos: &'a CardPhotos) -> CardView<'a> {
    let options = ReadOptions {
        blobs: photos,
        ..ReadOptions::default()
    };
    CardView::read(card, &options).unwrap().value
}

fn written(card: &Vcard, edits: Vec<lyxal_dav::text::Edit>) -> String {
    let card = card.apply(edits, &Limits::default()).unwrap().value;
    card.source()
        .as_str()
        .replace("\r\n ", "")
        .replace("\r\n", "\n")
}

/// Avec un magasin de photos aussi, rendre l'objet reçu ne change rien.
pub fn check_photos(card: &Vcard, is_whole: bool) {
    let photos = CardPhotos::new("f1", Some(card));
    let view = read(card, &photos);
    let text = card.source().as_str();
    let same = view.public_edits(&view.public_object());
    assert!(same.is_ok_and(|edits| edits.is_empty()), "{text}");
    if is_whole {
        let options = WriteOptions {
            blobs: &photos,
            ..WriteOptions::default()
        };
        let again = self::card(&write_card(view.object(), &options).unwrap());
        let own = CardPhotos::new("f1", Some(&again));
        let same = read(&again, &own).edits(view.object());
        assert!(same.is_ok_and(|edits| edits.is_empty()), "{text}");
    }
}

#[test]
fn a_photo_is_named_by_its_card_and_bytes() {
    for (version, line) in [
        ("2.1", format!("PHOTO;PNG;ENCODING=BASE64:{PNG_TEXT}\r\n")),
        // Lues comme des images en 4.0 seulement
        ("2.1", format!("PHOTO;ENCODING=BASE64=PNG:{PNG_TEXT}\r\n")),
        ("3.0", format!("PHOTO;ENCODING=BASE63;PNG:{PNG_TEXT}")),
        // Type absent, puis faux
        ("3.0", format!("PHOTO;ENCODING=b:{PNG_TEXT}")),
        ("4.0", format!("PHOTO:data:image/jpeg;base64,{PNG_TEXT}")),
        ("3.0", format!("PHOTO;ENCODING=b;TYPE=PNG:{PNG_TEXT}")),
        ("4.0", format!("PHOTO:data:image/png;base64,{PNG_TEXT}")),
    ] {
        let text =
            format!("BEGIN:VCARD\r\nVERSION:{version}\r\nN:x;;;;\r\nFN:x\r\nUID:u\r\n{line}\r\nEND:VCARD\r\n");
        let card = card(&text);
        let photos = CardPhotos::new("f1", Some(&card));
        let view = read(&card, &photos);
        let media = view.object()["media"].as_object().unwrap();
        let photo = media.values().next().unwrap();
        assert!(photo.get("uri").is_none(), "{version}");
        assert_eq!(photo["mediaType"], "image/png", "{version}");
        let id = photo["blobId"].as_str().unwrap();
        assert_eq!(PhotoId::parse(id).unwrap().card(), "f1");
        assert_eq!(PhotoId::parse(id).unwrap().to_string(), id);
        let blob = photos.content(id).unwrap();
        assert_eq!(blob.content, PNG);
        assert_eq!(blob.media_type.as_deref(), Some("image/png"));

        // Les mêmes octets dans une autre fiche ont un autre nom.
        let other = CardPhotos::new("f2", Some(&card));
        assert!(other.content(id).is_none());
        // L'image remplacée, son nom ne désigne plus rien.
        let changed = self::card(&text.replace(PNG_TEXT, "iVBORw0KGgpC"));
        assert!(CardPhotos::new("f1", Some(&changed)).content(id).is_none());
    }
}

#[test]
fn a_client_gives_replaces_and_removes_a_photo() {
    let card = v4(&format!(
        "UID:u\nFN:x\nPHOTO;PROP-ID=p;X-A=1:data:image/png;base64,{PNG_TEXT}\nSOUND;PROP-ID=s:data:audio/x;base64,AAAA"
    ));
    let mut photos = CardPhotos::new("f1", Some(&card));
    photos.offer("Tgif", GIF.to_vec()).unwrap();
    let view = read(&card, &photos);
    // Ce qui n'est pas une image connue garde son adresse.
    let sound = &view.object()["media"]["s"];
    assert_eq!(sound["uri"], "data:audio/x;base64,AAAA");
    let gif = format!("PHOTO;X-A=1;PROP-ID=p:data:image/gif;base64,{GIF_TEXT}\n");
    // Par identifiant, ou écrite en entier.
    for photo in [
        json!({ "kind": "photo", "blobId": "Tgif" }),
        json!({ "kind": "photo", "blobId": "Tgif", "mediaType": "image/gif" }),
        json!({ "kind": "photo", "uri": format!("data:image/gif;base64,{GIF_TEXT}") }),
        // Le type annoncé n'est pas cru
        json!({ "kind": "photo", "blobId": "Tgif", "mediaType": "image/png" }),
    ] {
        let mut wanted = view.public_object();
        wanted["media"]["p"] = photo.clone();
        let text = written(&card, view.public_edits(&wanted).unwrap());
        assert!(text.contains(&gif), "{photo} {text}");
        assert!(text.contains("SOUND;PROP-ID=s:data:audio/x;base64,AAAA\n"));
    }
    // La même image écrite en entier ne change rien.
    let mut wanted = view.public_object();
    let uri = format!("data:image/png;base64,{PNG_TEXT}");
    wanted["media"]["p"] = json!({ "kind": "photo", "uri": uri, "mediaType": "image/png" });
    let text = written(&card, view.public_edits(&wanted).unwrap());
    assert!(text.contains(&format!("base64,{PNG_TEXT}\n")), "{text}");

    wanted["media"]["p"] = json!({ "kind": "photo", "blobId": "Tabsent" });
    assert!(matches!(
        view.public_edits(&wanted),
        Err(ConvertError::UnknownBlob(_))
    ));
    wanted["media"].as_object_mut().unwrap().remove("p");
    let text = written(&card, view.public_edits(&wanted).unwrap());
    assert!(!text.contains("PHOTO"), "{text}");

    // Fiche neuve.
    let mut photos = CardPhotos::new("f2", None);
    photos.offer("Tgif", GIF.to_vec()).unwrap();
    let options = WriteOptions {
        blobs: &photos,
        ..WriteOptions::default()
    };
    let new = json!({ "@type": "Card", "version": "1.0", "uid": "u", "name": { "full": "x" },
        "media": { "p": { "@type": "Media", "kind": "photo", "blobId": "Tgif" } } });
    let text = write_card(&object(new), &options).unwrap();
    assert!(text.contains(&format!("data:image/gif;base64,{GIF_TEXT}")));
}

#[test]
fn only_known_images_are_taken() {
    let header = |brands: &[u8]| {
        let mut bytes = vec![0, 0, 0, 8 + u8::try_from(brands.len()).unwrap()];
        bytes.extend(b"ftyp");
        bytes.extend(brands);
        bytes.extend([0; 40]);
        bytes
    };
    for (content, kind) in [
        (PNG.to_vec(), "image/png"),
        (GIF.to_vec(), "image/gif"),
        (b"GIF87a".to_vec(), "image/gif"),
        (b"\xff\xd8\xff\xe0".to_vec(), "image/jpeg"),
        (b"RIFF\0\0\0\0WEBPVP8 ".to_vec(), "image/webp"),
        (header(b"avif\0\0\0\0"), "image/avif"),
        (header(b"heic\0\0\0\0"), "image/heic"),
        (header(b"mif1\0\0\0\0miafavif"), "image/avif"),
        (header(b"mif1\0\0\0\0mif1heic"), "image/heic"),
    ] {
        assert_eq!(image_type(&content), Some(kind));
        CardPhotos::new("f", None).offer("T", content).unwrap();
    }
    for content in [
        b"".to_vec(),
        b"\xff\xd8".to_vec(),
        b"RIFF\0\0\0\0WAVE".to_vec(),
        b"<svg xmlns='http://www.w3.org/2000/svg'/>".to_vec(),
        header(b"mp42\0\0\0\0isom"),
        // La version n'est pas une marque ; une marque hors de l'en-tête ne compte pas.
        header(b"mif1heic"),
        [header(b"mif1\0\0\0\0"), b"heic".to_vec()].concat(),
        b"\xff\xff\xff\xffftypheic".to_vec(),
    ] {
        assert_eq!(image_type(&content), None, "{content:?}");
        let refused = CardPhotos::new("f", None).offer("T", content);
        assert_eq!(refused, Err(PhotoError::NotImage));
    }
    let mut big = PNG.to_vec();
    big.resize(MAX_PHOTO_BYTES, 0);
    let mut photos = CardPhotos::new("f", None);
    photos.offer("T", big.clone()).unwrap();
    big.push(0);
    assert_eq!(photos.offer("T", big), Err(PhotoError::TooLarge));
}

#[test]
fn a_photo_name_has_one_form() {
    let hash = "0123456789abcdef".repeat(4);
    assert_eq!(
        PhotoId::parse(&format!("{hash}-a-b")).unwrap().card(),
        "a-b"
    );
    for text in [
        String::new(),
        hash.clone(),
        format!("{hash}-"),
        format!("{hash}_a"),
        format!("{hash}-a/b"),
        format!("{}-a", hash.to_uppercase()),
        format!("{}-a", &hash[1..]),
        format!("{}é-a", &hash[1..]),
        format!("{hash}-{}", "a".repeat(300)),
    ] {
        assert!(PhotoId::parse(&text).is_none(), "{text}");
    }
}

#[test]
fn debug_shows_no_photo() {
    let mut photos = CardPhotos::new("fiche", None);
    photos.offer("Tgif", GIF.to_vec()).unwrap();
    assert_eq!(format!("{photos:?}"), "CardPhotos { images: 1, .. }");
}

/// Changer un téléphone garde ce que le client n'a pas vu des autres lignes, et de celle-là.
#[test]
fn what_a_client_does_not_see_is_kept() {
    let lines = "UID:u\nFN:x\nTEL;PROP-ID=a;X-A=1:01\nTEL;PROP-ID=b;X-B=2:02\nX-SECRET:s";
    let card = v4(lines);
    let view = view(&card);
    let public = view.public_object();
    let shown = serde_json::to_string(&public).unwrap();
    assert!(!shown.contains("vCard"), "{shown}");

    let mut wanted = public.clone();
    wanted["phones"]["a"]["number"] = json!("03");
    let text = written(&card, view.public_edits(&wanted).unwrap());
    let kept = "TEL;X-A=1;PROP-ID=a:03\nTEL;PROP-ID=b;X-B=2:02\nX-SECRET:s\n";
    assert!(text.contains(kept), "{text}");
    // La collection renvoyée avec un seul téléphone : l'autre part.
    wanted["phones"].as_object_mut().unwrap().remove("b");
    let text = written(&card, view.public_edits(&wanted).unwrap());
    assert!(
        text.contains("TEL;X-A=1;PROP-ID=a:03\nX-SECRET:s"),
        "{text}"
    );
}
