// SPDX-License-Identifier: AGPL-3.0-only

//! Liens : `ATTACH`, `IMAGE`, `LINK`, `URL`, et `CONFERENCE`.

use super::{
    draft::{filled, set, values, Draft},
    kept::path,
};
use crate::{
    ical::{Entry, Property, Value},
    json::{derived_id, read_content, Blobs, Object},
    vcard::Binary,
};

const LINKS: &str = "links";
const VIRTUAL: &str = "virtualLocations";

/// Ajoute le lien d'une ligne ; faux si elle n'en dit pas.
pub(super) fn link(draft: &mut Draft, entry: &Entry, blobs: &dyn Blobs) -> bool {
    let name = entry.name();
    let file = matches!(name, Property::Attach | Property::Image);
    let binary = match entry.values().first() {
        Some(Value::Uri(uri)) if !uri.trim().is_empty() => {
            Binary::from_data_uri(uri).filter(|one| one.byte_len() > 0)
        }
        Some(Value::Base64(text)) if file => {
            Binary::new(entry.param("FMTTYPE"), text).filter(|one| one.byte_len() > 0)
        }
        _ => None,
    };
    let blob = binary.as_ref().and_then(|one| read_content(blobs, one));
    let (field, content) = match (blob, entry.values().first(), &binary) {
        (Some((id, _)), ..) => ("blobId", id),
        (None, Some(Value::Uri(uri)), _) if !uri.trim().is_empty() => ("href", uri.clone()),
        (None, _, Some(binary)) => ("href", binary.to_data_uri()),
        _ => return false,
    };
    let derived = match entry.values().first() {
        Some(Value::Uri(text) | Value::Base64(text)) => derived_id(name.as_str(), text),
        _ => return false,
    };
    let mut link = Object::new();
    link.insert("@type".into(), "Link".into());
    link.insert(field.into(), content.into());
    // Paramètres dits par le lien ; les autres sont gardés.
    let mut said = vec!["ENCODING"];
    let mut take = |param: &'static str, field: &str| {
        if let Some(text) = entry.param(param).filter(|text| !text.trim().is_empty()) {
            link.insert(field.into(), text.into());
            said.push(param);
        }
    };
    take("FMTTYPE", "contentType");
    match name {
        Property::Link => {
            take("LINKREL", "rel");
            take("LABEL", "title");
        }
        Property::Attach | Property::Image => take("FILENAME", "title"),
        _ => {}
    }
    let size = entry
        .param("SIZE")
        .and_then(|size| size.trim().parse::<u64>().ok());
    if let Some(size) = size.filter(|_| file) {
        link.insert("size".into(), size.into());
        said.push("SIZE");
    }
    let display = set(values(entry, "DISPLAY").map(str::to_ascii_lowercase));
    if let Some(display) = display.filter(|_| *name == Property::Image) {
        link.insert("display".into(), display);
        said.push("DISPLAY");
    }
    if let Some(media) = binary.as_ref().and_then(Binary::media_type) {
        link.entry("contentType").or_insert_with(|| media.into());
    }
    let rel = match name {
        Property::Attach => Some("enclosure"),
        Property::Image => Some("icon"),
        Property::Url => Some("describedby"),
        _ => None,
    };
    if let Some(rel) = rel {
        link.insert("rel".into(), rel.into());
    }
    let key = draft.key(LINKS, entry.param("JSID"), derived);
    let place = path(&[LINKS, &key, field]);
    if link.contains_key("rel") {
        draft.kept.params(place, entry, &said);
    } else {
        // Sans `LINKREL`, rien d'autre ne dit que ce n'est pas une pièce jointe.
        draft.kept.source(place, entry, None, &said);
    }
    draft.insert(LINKS, &key, link);
    true
}

/// `CONFERENCE` : lieu virtuel.
pub(super) fn conference(draft: &mut Draft, entry: &Entry) -> bool {
    let Some(uri) = filled(entry) else {
        return false;
    };
    let mut place = Object::new();
    place.insert("@type".into(), "VirtualLocation".into());
    if let Some(label) = entry.param("LABEL") {
        place.insert("name".into(), label.into());
    }
    if let Some(features) = set(values(entry, "FEATURE").map(str::to_ascii_lowercase)) {
        place.insert("features".into(), features);
    }
    let key = draft.key(VIRTUAL, entry.param("JSID"), derived_id("CONFERENCE", &uri));
    place.insert("uri".into(), uri.into());
    draft
        .kept
        .params(path(&[VIRTUAL, &key, "uri"]), entry, &["LABEL", "FEATURE"]);
    draft.insert(VIRTUAL, &key, place);
    true
}
