// SPDX-License-Identifier: AGPL-3.0-only

//! Une ligne sans équivalent JSContact, en forme jCard (RFC 7095 §3.3) : `vCardProps`.

use crate::{
    text::{is_token, Head, Param},
    vcard::{Dialect, Entry, PartialDate, Property, Shape, Value, ValueType, Vcard, VcardVersion},
    Limits,
};
use serde_json::{json, Map, Value as Json};

const UNKNOWN: &str = "unknown";

/// Propriété dont la norme ne dit pas la forme : sa valeur est gardée sans la décoder.
fn is_opaque(name: &Property) -> bool {
    let text = name.as_str();
    name.is_extension()
        || text
            .get(..2)
            .is_some_and(|start| start.eq_ignore_ascii_case("X-"))
}

fn is_date(kind: ValueType) -> bool {
    matches!(
        kind,
        ValueType::Date | ValueType::DateAndOrTime | ValueType::DateTime | ValueType::Timestamp
    )
}

/// Paramètres sans équivalent, `VALUE` et `PROP-ID` mis à part ; ceux de même nom sont réunis. Un
/// nom contraire à la norme n'est pas rendu.
pub(super) fn params<'p>(params: impl Iterator<Item = &'p Param>) -> Map<String, Json> {
    let mut out: Map<String, Json> = Map::new();
    for param in params.filter(|param| is_token(param.name())) {
        let values = param
            .values()
            .iter()
            .map(|value| Json::from(value.as_str()));
        add(&mut out, param.name(), values);
    }
    out
}

/// Ajoute des valeurs à un paramètre : un texte seul, ou une liste.
pub(super) fn add(
    params: &mut Map<String, Json>,
    name: &str,
    values: impl IntoIterator<Item = Json>,
) {
    for value in values {
        match params.get_mut(&name.to_ascii_lowercase()) {
            Some(Json::Array(items)) => items.push(value),
            Some(first) => *first = json!([first.take(), value]),
            None => {
                params.insert(name.to_ascii_lowercase(), value);
            }
        }
    }
}

/// Ligne en jCard ; `None` si, contraire à la norme, elle ne pourrait pas être réécrite.
pub(super) fn read(card: &Vcard, entry: &Entry) -> Option<Json> {
    let line = line(card, entry)?;
    write(&line)?.to_line(VcardVersion::V4).ok()?;
    Some(line)
}

fn line(card: &Vcard, entry: &Entry) -> Option<Json> {
    let name = entry.name();
    is_token(name.as_str()).then_some(())?;
    let declared = entry.param("VALUE").map(str::trim);
    let raw = || {
        let content = card.source().unfolded(entry.line()?)?;
        let head = Head::split(&content, &Limits::import()).ok()??;
        Some(head.value().to_string())
    };
    let kind = match declared {
        Some(kind) if ValueType::parse(kind).is_none() && !is_token(kind) => return None,
        Some(kind) => kind.to_ascii_lowercase(),
        None if is_opaque(name) => UNKNOWN.to_string(),
        None => name.default_type(Dialect::V4).as_str().to_ascii_lowercase(),
    };
    let mut line = vec![Json::from(name.as_str().to_ascii_lowercase())];
    let known = entry.params().iter();
    let mut params = params(known.filter(|param| !param.is("VALUE")));
    if let Some(group) = entry.group() {
        params.insert("group".into(), group.into());
    }
    line.push(params.into());
    line.push(Json::from(kind.as_str()));
    let kind = ValueType::parse(&kind);
    match entry.value() {
        _ if kind.is_none() => line.push(raw()?.into()),
        Value::List(items) => line.extend(items.iter().map(|item| Json::from(item.as_str()))),
        Value::Fields(fields) => line.push(structured(fields)),
        Value::Text(text) | Value::Uri(text) => line.push(text.as_str().into()),
        Value::Binary(binary) => line.push(binary.to_data_uri().into()),
        Value::Raw(text) => line.push(date_text(text, kind).into()),
    }
    Some(line.into())
}

fn structured(fields: &[Vec<String>]) -> Json {
    let field = |items: &Vec<String>| match items.as_slice() {
        [item] => Json::from(item.as_str()),
        items => json!(items),
    };
    match fields {
        [only] if only.len() == 1 => field(only),
        fields => fields.iter().map(field).collect(),
    }
}

/// Une date se dit avec des tirets en jCard ; toute autre valeur reste telle quelle.
fn date_text(text: &str, kind: Option<ValueType>) -> String {
    let date = kind
        .filter(|kind| is_date(*kind))
        .and(PartialDate::parse(text));
    let extended = date
        .filter(|date| date.basic() == text)
        .and_then(|date| date.extended());
    extended.unwrap_or_else(|| text.to_string())
}

/// Ligne à écrire ; `None` si la forme n'est pas celle de la RFC 7095, ou si la ligne ne peut pas
/// être ajoutée à une carte.
pub(super) fn write(line: &Json) -> Option<Entry> {
    let [name, params, kind, values @ ..] = line.as_array()?.as_slice() else {
        return None;
    };
    let name = Property::parse(&name.as_str()?.to_ascii_uppercase());
    let reserved = ["BEGIN", "END", "VERSION", "JSPROP"].contains(&name.as_str());
    if !is_token(name.as_str()) || reserved {
        return None;
    }
    let kind = kind.as_str()?;
    let declared = ValueType::parse(kind);
    let first = || values.first().filter(|_| values.len() == 1)?.as_str();
    let value = match declared {
        None => Value::Raw(first()?.to_string()),
        Some(kind) if is_date(kind) => {
            let text = first()?;
            let date = PartialDate::parse(text).filter(|d| d.extended().as_deref() == Some(text));
            Value::Raw(date.map_or_else(|| text.to_string(), |date| date.basic()))
        }
        Some(ValueType::Uri) => Value::Uri(first()?.to_string()),
        Some(ValueType::Text | ValueType::LanguageTag | ValueType::PhoneNumber) => {
            match name.shape(Dialect::V4) {
                Shape::Single => Value::Text(first()?.to_string()),
                Shape::List => Value::List(texts(values)?),
                Shape::Fields | Shape::FieldsOfLists => Value::Fields(match values {
                    [Json::Array(fields)] => fields
                        .iter()
                        .map(|field| match field {
                            Json::Array(items) => texts(items),
                            item => texts(std::slice::from_ref(item)),
                        })
                        .collect::<Option<_>>()?,
                    values => vec![texts(values)?],
                }),
            }
        }
        Some(_) => Value::Raw(first()?.to_string()),
    };
    let default = name.default_type(Dialect::V4);
    let is_default = declared == Some(default) && !is_opaque(&name);
    let mut entry = Entry::new(name, value);
    for (name, values) in params.as_object()? {
        if name == "group" {
            entry = entry.with_group(values.as_str()?);
        } else {
            entry = entry.with_param(param(name, values)?);
        }
    }
    if !(is_default || kind.eq_ignore_ascii_case(UNKNOWN)) {
        entry = entry.with_param(Param::new("VALUE", kind.to_ascii_lowercase()));
    }
    Some(entry)
}

fn texts(items: &[Json]) -> Option<Vec<String>> {
    items
        .iter()
        .map(|item| item.as_str().map(str::to_string))
        .collect()
}

/// Paramètre dit par un texte ou une liste de textes.
pub(super) fn param(name: &str, values: &Json) -> Option<Param> {
    let values = match values {
        Json::Array(items) if !items.is_empty() => texts(items)?,
        value => vec![value.as_str()?.to_string()],
    };
    Some(Param::with_values(name.to_ascii_uppercase(), values))
}
