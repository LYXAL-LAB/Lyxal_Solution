// SPDX-License-Identifier: AGPL-3.0-only

//! Une ligne vCard 4.0 et l'élément JSContact qu'elle dit, dans les deux sens. Un paramètre n'est
//! consommé que s'il se réécrit ; les autres vont dans `vCardParams`. Une propriété JSON que la
//! ligne ne sait pas dire n'y est pas écrite : l'appelant la voit manquer.

use super::{
    components::{self, Components, Layout},
    jcard, normal,
    read::{is_geo, is_zone_name, name_layout, read_utc},
    spec::{
        contexts_of, known, to_json, to_vcard, Form, Spec, EXPERTISE_LEVELS, FEATURES, LEVELS,
        RELATIONS,
    },
};
use crate::{
    json::{self, Blobs, ConvertError, Object, Rejected, Shape},
    text::Param,
    vcard::{is_uri, Binary, Entry, PartialDate, Property, Value, ValueType},
};
use serde_json::{json, Value as Json};

/// Élément lu.
pub(super) struct Built {
    pub object: Object,
    pub prop_id: Option<String>,
    /// Nom et adresse : leurs composants.
    pub components: Option<Components>,
}

impl Built {
    pub fn forget_param(&mut self, name: &str) {
        forget(&mut self.object, name);
    }
}

/// Retire un paramètre de `vCardParams`.
pub(super) fn forget(object: &mut Object, name: &str) {
    if let Some(Json::Object(params)) = object.get_mut("vCardParams") {
        params.remove(name);
        if params.is_empty() {
            object.remove("vCardParams");
        }
    }
}

/// Paramètres d'une ligne qui restent à comprendre.
struct Params(Vec<Param>);

impl Params {
    fn of(entry: &Entry) -> Self {
        let kept = |param: &&Param| !(param.is("VALUE") || param.is("PROP-ID"));
        Self(entry.params().iter().filter(kept).cloned().collect())
    }

    /// Prend un paramètre d'une seule valeur, si elle est comprise.
    fn take<T>(&mut self, name: &str, read: impl Fn(&str) -> Option<T>) -> Option<T> {
        let place = self.0.iter().position(|param| param.is(name))?;
        let value = match self.0.get(place)?.values() {
            [value] => read(value)?,
            _ => return None,
        };
        // Un paramètre répété ne se dit qu'une fois.
        self.0.retain(|param| !param.is(name));
        Some(value)
    }

    fn take_text(&mut self, name: &str) -> Option<String> {
        self.take(name, |text| (!text.is_empty()).then(|| text.to_string()))
    }

    /// Prend les valeurs de `TYPE` que la table connaît.
    fn take_types(&mut self, read: impl Fn(&str) -> Option<&'static str>) -> Json {
        let mut found = Object::new();
        for param in self.0.iter_mut().filter(|param| param.is("TYPE")) {
            let mut left = Vec::new();
            for kind in param.values() {
                match read(kind.trim()) {
                    Some(kind) => {
                        found.insert(kind.to_string(), true.into());
                    }
                    None => left.push(kind.clone()),
                }
            }
            *param = Param::with_values("TYPE", left);
        }
        self.0
            .retain(|param| !(param.is("TYPE") && param.values().is_empty()));
        found.into()
    }

    /// Textes de `SORT-AS`, séparés par des virgules même entre guillemets (RFC 6350 §5.9).
    fn take_sort_as(&mut self, max: usize) -> Vec<String> {
        // Répété, il vaut une seule liste, telle qu'il sera réécrit.
        let sorted = self.0.iter().filter(|param| param.is("SORT-AS"));
        let values: Vec<&str> = sorted
            .flat_map(|param| param.values().iter().map(String::as_str))
            .collect();
        let values = values.join(",");
        let parts: Vec<String> = values.split(',').map(str::to_string).collect();
        if parts.len() > max || parts.last().is_none_or(String::is_empty) {
            return Vec::new();
        }
        self.0.retain(|param| !param.is("SORT-AS"));
        parts
    }

    fn store_rest(self, object: &mut Object) {
        let rest = json::jcal_params(self.0.iter());
        if !rest.is_empty() {
            object.insert("vCardParams".into(), rest.into());
        }
    }
}

fn put(object: &mut Object, name: &str, value: Option<impl Into<Json>>) {
    if let Some(value) = value.map(Into::into) {
        let empty = value.as_object().is_some_and(Object::is_empty);
        if !empty {
            object.insert(name.to_string(), value);
        }
    }
}

fn preference(text: &str) -> Option<u64> {
    text.parse().ok().filter(|pref| (1..=100).contains(pref))
}

/// Lit l'élément d'une ligne ; `None` si sa valeur n'a pas d'équivalent.
pub(super) fn read(spec: &Spec, entry: &Entry, blobs: &dyn Blobs) -> Option<Built> {
    let mut object = Object::new();
    object.insert("@type".into(), spec.type_name.into());
    let mut params = Params::of(entry);
    let mut components = None;
    let common = spec.common;
    if let Some(kind) = spec.kind {
        object.insert("kind".into(), kind.into());
    }
    match spec.form {
        Form::Text => {
            object.insert(spec.field.into(), text(entry)?.into());
        }
        Form::Uri => {
            object.insert(spec.field.into(), uri(entry)?.into());
        }
        Form::Phone => {
            let number = text(entry).or_else(|| uri(entry))?;
            object.insert(spec.field.into(), number.into());
            let features = params.take_types(|kind| to_json(&FEATURES, kind));
            put(&mut object, "features", Some(features));
        }
        Form::File => match entry.value() {
            Value::Binary(binary) if binary.byte_len() > 0 => {
                match json::read_content(blobs, binary) {
                    Some(id) => {
                        object.insert("blobId".into(), id.into());
                        put(&mut object, "mediaType", binary.media_type());
                    }
                    None => {
                        object.insert("uri".into(), binary.to_data_uri().into());
                    }
                }
            }
            _ => {
                object.insert("uri".into(), uri(entry)?.into());
            }
        },
        Form::Address => {
            let Value::Fields(fields) = entry.value() else {
                return None;
            };
            let order = params.take_text("JSCOMPS");
            let read = components::read(Layout::Address, fields, order.as_deref())?;
            read.store(&mut object);
            put(&mut object, "full", params.take_text("LABEL"));
            put(&mut object, "countryCode", params.take_text("CC"));
            let geo = params.take("GEO", |text| is_geo(text).then(|| text.to_string()));
            put(&mut object, "coordinates", geo);
            let zone = params.take("TZ", |text| is_zone_name(text).then(|| text.to_string()));
            put(&mut object, "timeZone", zone);
            // `@type` seul : la ligne est vide, et rien ne dit qu'un client y tient.
            if object.len() == 1 && entry.param("PROP-ID").is_none() {
                return None;
            }
            components = Some(read);
        }
        Form::Organization => read_organization(entry, &mut params, &mut object)?,
        Form::Service => {
            put(&mut object, "service", params.take_text("SERVICE-TYPE"));
            match text(entry) {
                Some(user) => object.insert("user".into(), user.into()),
                None => {
                    put(&mut object, "user", params.take_text("USERNAME"));
                    object.insert("uri".into(), uri(entry)?.into())
                }
            };
            if spec.property == Property::Impp {
                object.insert("vCardName".into(), "impp".into());
            }
        }
        Form::Anniversary => {
            let declared = entry.param("VALUE").map(str::trim).map(ValueType::parse);
            let Value::Raw(date) = entry.value() else {
                return None;
            };
            // Un `VALUE` inconnu peut donner un autre sens à ce texte.
            if declared == Some(None) {
                return None;
            }
            let mut date = read_date(date)?;
            let scale = params
                .take_text("CALSCALE")
                .map(|scale| scale.to_ascii_lowercase());
            let scale = scale.filter(|scale| scale != "gregorian");
            if let Some(fields) = date.as_object_mut() {
                if scale.is_some() && fields.contains_key("utc") {
                    return None;
                }
                put(fields, "calendarScale", scale);
            }
            object.insert("date".into(), date);
        }
        Form::Relation => {
            text(entry).or_else(|| uri(entry))?;
            let relation = params.take_types(|kind| known(&RELATIONS, kind));
            put(&mut object, "relation", Some(relation));
        }
    }
    if common.contexts {
        let contexts = params.take_types(|kind| to_json(contexts_of(spec.form), kind));
        put(&mut object, "contexts", Some(contexts));
    }
    if common.pref {
        put(&mut object, "pref", params.take("PREF", preference));
    }
    if common.media_type && !object.contains_key("mediaType") {
        put(&mut object, "mediaType", params.take_text("MEDIATYPE"));
    }
    if common.list_as {
        let index = |text: &str| text.parse::<u32>().ok().filter(|index| *index > 0);
        put(&mut object, "listAs", params.take("INDEX", index));
    }
    match spec.type_name {
        "PersonalInfo" => {
            let table = levels(spec);
            put(
                &mut object,
                "level",
                params.take("LEVEL", |text| to_json(table, text)),
            );
        }
        "Note" => {
            put(&mut object, "created", params.take("CREATED", read_utc));
            let mut author = Object::new();
            put(&mut author, "name", params.take_text("AUTHOR-NAME"));
            put(&mut author, "uri", params.take_text("AUTHOR"));
            if !author.is_empty() {
                author.insert("@type".into(), "Author".into());
                object.insert("author".into(), author.into());
            }
        }
        _ => {}
    }
    params.store_rest(&mut object);
    Some(Built {
        object,
        prop_id: entry.param("PROP-ID").map(str::to_string),
        components,
    })
}

fn levels(spec: &Spec) -> &'static [(&'static str, &'static str)] {
    match spec.property {
        Property::Expertise => &EXPERTISE_LEVELS,
        _ => &LEVELS,
    }
}

fn text(entry: &Entry) -> Option<String> {
    match entry.value() {
        Value::Text(text) if !text.is_empty() => Some(text.clone()),
        Value::List(items) => match items.as_slice() {
            [text] if !text.is_empty() => Some(text.clone()),
            _ => None,
        },
        _ => None,
    }
}

fn uri(entry: &Entry) -> Option<String> {
    match entry.value() {
        Value::Uri(uri) if !uri.trim().is_empty() => Some(uri.clone()),
        _ => None,
    }
}

fn read_organization(entry: &Entry, params: &mut Params, object: &mut Object) -> Option<()> {
    let Value::Fields(fields) = entry.value() else {
        return None;
    };
    let names: Vec<String> = fields.iter().map(|items| items.join(",")).collect();
    let count = names.iter().rposition(|name| !name.is_empty())? + 1;
    let sorted = params.take_sort_as(count);
    let sort_as = |place: usize| sorted.get(place).filter(|text| !text.is_empty()).cloned();
    let mut units = Vec::new();
    for (place, name) in names.into_iter().take(count).enumerate() {
        if place == 0 {
            put(object, "name", (!name.is_empty()).then_some(name));
            put(object, "sortAs", sort_as(place));
        } else {
            let mut unit = Object::new();
            unit.insert("@type".into(), "OrgUnit".into());
            unit.insert("name".into(), name.into());
            put(&mut unit, "sortAs", sort_as(place));
            units.push(Json::from(unit));
        }
    }
    if !units.is_empty() {
        object.insert("units".into(), units.into());
    }
    Some(())
}

/// Date d'un anniversaire : jour, mois ou année connus, ou instant. Une date que la norme JSON ne
/// sait pas dire (mois seul, heure sans décalage) n'est pas devinée.
fn read_date(text: &str) -> Option<Json> {
    let date = PartialDate::parse(text)?;
    if date.has_time() {
        return Some(json!({ "@type": "Timestamp", "utc": date.utc()? }));
    }
    if !is_partial_date(
        date.year.is_some(),
        date.month.is_some(),
        date.day.is_some(),
    ) {
        return None;
    }
    let mut object = Object::new();
    object.insert("@type".into(), "PartialDate".into());
    put(&mut object, "year", date.year);
    put(&mut object, "month", date.month);
    put(&mut object, "day", date.day);
    Some(object.into())
}

/// Parties qu'une `PartialDate` peut avoir ensemble (RFC 9553 §2.8.1).
fn is_partial_date(year: bool, month: bool, day: bool) -> bool {
    match (year, month, day) {
        (true, month, day) => month || !day,
        (false, month, day) => month && day,
    }
}

/// Nom composé.
pub(super) fn read_name(entry: &Entry) -> Option<Built> {
    let Value::Fields(fields) = entry.value() else {
        return None;
    };
    let mut params = Params::of(entry);
    let order = params.take_text("JSCOMPS");
    let components = name_layout(fields, order.as_deref())?;
    let mut object = Object::new();
    components.store(&mut object);
    let kinds = Layout::Name.kinds();
    let sorted = params.take_sort_as(kinds.len());
    let sorted = kinds
        .iter()
        .zip(sorted)
        .filter(|(_, text)| !text.is_empty());
    let sorted: Object = sorted
        .map(|(kind, text)| ((*kind).to_string(), text.into()))
        .collect();
    put(&mut object, "sortAs", Some(sorted));
    params.store_rest(&mut object);
    Some(Built {
        object,
        prop_id: None,
        components: Some(components),
    })
}

/// Lieu d'une naissance ou d'un décès.
pub(super) fn read_place(entry: &Entry) -> Option<Object> {
    if entry.params().iter().any(|param| !param.is("VALUE")) {
        return None;
    }
    let mut place = Object::new();
    place.insert("@type".into(), "Address".into());
    match entry.value() {
        Value::Text(text) if !text.is_empty() => put(&mut place, "full", Some(text.as_str())),
        Value::Uri(uri) if is_geo(uri) => put(&mut place, "coordinates", Some(uri.as_str())),
        _ => return None,
    }
    Some(place)
}

/// Prononciation que dit une ligne `PHONETIC` : chemins dans l'élément et valeurs éventuelles.
/// `None` si le JSON ne saurait pas tout en dire.
pub(super) fn read_phonetic(
    entry: &Entry,
    components: &Components,
) -> Option<Vec<(String, Option<Json>)>> {
    let Value::Fields(fields) = entry.value() else {
        return None;
    };
    let known = ["ALTID", "PHONETIC", "SCRIPT", "LANGUAGE"];
    let said = entry
        .params()
        .iter()
        .all(|param| known.iter().any(|name| param.is(name)));
    if !said || entry.group().is_some() {
        return None;
    }
    let system = entry
        .param("PHONETIC")
        .filter(|system| !system.is_empty())?;
    let script = entry.param("SCRIPT").filter(|script| !script.is_empty());
    let system = (!system.eq_ignore_ascii_case("script")).then_some(system);
    system.or(script)?;
    let mut values = vec![
        ("phoneticSystem".to_string(), system.map(Json::from)),
        ("phoneticScript".to_string(), script.map(Json::from)),
    ];
    for (rank, value) in components.phonetics(fields)?.into_iter().enumerate() {
        values.push((format!("components/{rank}/phonetic"), value.map(Json::from)));
    }
    Some(values)
}

/// Propriétés d'une traduction qui diffèrent de l'élément principal.
pub(super) fn differences(shape: Shape, main: &Object, other: &Object) -> Vec<(String, Json)> {
    let differs = |(name, value): &(&String, &Json)| {
        let shape = shape.child(name, value);
        *name != "@type"
            && main
                .get(*name)
                .is_none_or(|own| !normal::same(shape, own, value))
    };
    let found = other.iter().filter(differs);
    found
        .map(|(name, value)| (name.clone(), value.clone()))
        .collect()
}

/// Adresse, ou texte quand elle n'en a pas la forme ou ne s'écrirait pas telle quelle.
pub(super) fn address_value(text: &str) -> Value {
    if is_uri(text) && is_plain(text) {
        Value::Uri(text.to_string())
    } else {
        Value::Text(text.to_string())
    }
}

/// Une adresse s'écrit sans échappement : ni barre oblique inverse, ni caractère de contrôle.
fn is_plain(uri: &str) -> bool {
    !uri.chars().any(|c| c == '\\' || c.is_control())
}

fn str_of<'o>(object: &'o Object, name: &str) -> Option<&'o str> {
    object.get(name)?.as_str().filter(|text| !text.is_empty())
}

/// Clés d'un ensemble que la vCard sait nommer.
fn set_types(object: &Object, name: &str, table: &[(&'static str, &str)], types: &mut Vec<String>) {
    let keys = object.get(name).and_then(Json::as_object);
    let names = keys.into_iter().flat_map(Object::keys);
    types.extend(
        names
            .filter_map(|key| to_vcard(table, key))
            .map(str::to_string),
    );
}

/// Propriété vCard d'un élément ; `None` s'il n'en a pas.
pub(super) fn spec_of(collection: &str, element: &Object) -> Option<&'static Spec> {
    let mut specs = Spec::of_collection(collection);
    let kind = str_of(element, "kind");
    match collection {
        "onlineServices" => {
            let impp = str_of(element, "vCardName") == Some("impp");
            specs.find(|spec| (spec.property == Property::Impp) == impp)
        }
        "titles" => specs.find(|spec| spec.kind == kind.or(Some("title"))),
        _ => specs.find(|spec| spec.kind == kind),
    }
}

/// Ligne d'un élément, sans `PROP-ID` ni groupe ; `None` si aucune ne le dit.
pub(super) fn write(
    spec: &Spec,
    key: &str,
    element: &Object,
    blobs: &dyn Blobs,
) -> Result<Option<Entry>, ConvertError> {
    let mut params: Vec<Param> = Vec::new();
    let mut types: Vec<String> = Vec::new();
    let common = spec.common;
    let value = match spec.form {
        Form::Text => str_of(element, spec.field).map(|text| match spec.property {
            Property::Nickname => Value::List(vec![text.to_string()]),
            _ => Value::Text(text.to_string()),
        }),
        Form::Uri => written_uri(element, "uri"),
        Form::Phone => {
            set_types(element, "features", &FEATURES, &mut types);
            str_of(element, spec.field).map(address_value)
        }
        Form::File => match str_of(element, "blobId") {
            Some(id) => {
                let media_type = str_of(element, "mediaType");
                let content = json::write_content(blobs, id, media_type);
                let unknown = || ConvertError::UnknownBlob(Rejected::new(spec.top()));
                Some(Value::Binary(content.ok_or_else(unknown)?))
            }
            None => written_uri(element, "uri").map(|value| match value {
                Value::Uri(uri) => {
                    Binary::from_data_uri(&uri).map_or(Value::Uri(uri), Value::Binary)
                }
                value => value,
            }),
        },
        Form::Address => Some(write_address(spec, element, &mut params)?),
        Form::Organization => write_organization(element, &mut params),
        Form::Service => {
            put_param(&mut params, "SERVICE-TYPE", str_of(element, "service"));
            let user = str_of(element, "user");
            match written_uri(element, "uri") {
                Some(uri) => {
                    put_param(&mut params, "USERNAME", user);
                    Some(uri)
                }
                None => user.map(|user| Value::Text(user.to_string())),
            }
        }
        Form::Anniversary => write_date(element, &mut params),
        Form::Relation => {
            let relations = element.get("relation").and_then(Json::as_object);
            let relations = relations.into_iter().flat_map(Object::keys);
            types.extend(
                relations
                    .filter_map(|kind| known(&RELATIONS, kind))
                    .map(str::to_string),
            );
            (!key.trim().is_empty()).then(|| address_value(key))
        }
    };
    let Some(value) = value else {
        return Ok(None);
    };
    if common.contexts {
        set_types(element, "contexts", contexts_of(spec.form), &mut types);
    }
    let number = |name: &str| {
        element
            .get(name)
            .and_then(Json::as_u64)
            .map(|n| n.to_string())
    };
    if common.pref {
        put_param(&mut params, "PREF", number("pref").as_deref());
    }
    if common.media_type && !matches!(value, Value::Binary(_)) {
        put_param(&mut params, "MEDIATYPE", str_of(element, "mediaType"));
    }
    if common.list_as {
        put_param(&mut params, "INDEX", number("listAs").as_deref());
    }
    match spec.type_name {
        "PersonalInfo" => {
            let level = str_of(element, "level");
            put_param(
                &mut params,
                "LEVEL",
                level.and_then(|level| to_vcard(levels(spec), level)),
            );
        }
        "Note" => {
            let created = str_of(element, "created").and_then(write_utc);
            put_param(&mut params, "CREATED", created.as_deref());
            if let Some(author) = element.get("author").and_then(Json::as_object) {
                put_param(&mut params, "AUTHOR", str_of(author, "uri"));
                put_param(&mut params, "AUTHOR-NAME", str_of(author, "name"));
            }
        }
        _ => {}
    }
    finish(spec, element, value, params, types).map(Some)
}

fn finish(
    spec: &Spec,
    element: &Object,
    value: Value,
    mut params: Vec<Param>,
    mut types: Vec<String>,
) -> Result<Entry, ConvertError> {
    for param in extra_params(element, spec.top())? {
        if param.is("TYPE") {
            types.extend(param.values().iter().cloned());
        } else {
            params.push(param);
        }
    }
    if !types.is_empty() {
        params.insert(0, Param::with_values("TYPE", types));
    }
    Ok(with_params(
        Entry::new(spec.property.clone(), value),
        params,
    ))
}

fn with_params(mut entry: Entry, params: Vec<Param>) -> Entry {
    for param in params {
        entry = entry.with_param(param);
    }
    entry
}

fn put_param(params: &mut Vec<Param>, name: &str, value: Option<&str>) {
    params.extend(value.map(|value| Param::new(name, value)));
}

/// Paramètres de `vCardParams`, groupe mis à part.
fn extra_params(element: &Object, property: &str) -> Result<Vec<Param>, ConvertError> {
    let extra = element.get("vCardParams").and_then(Json::as_object);
    let extra = extra
        .into_iter()
        .flatten()
        .filter(|(name, _)| *name != "group");
    extra
        .map(|(name, values)| {
            let reserved = ["value", "prop-id", "encoding"].iter();
            let reserved = reserved
                .clone()
                .any(|other| other.eq_ignore_ascii_case(name));
            let param = jcard::param(name, values).filter(|_| !reserved);
            param.ok_or_else(|| ConvertError::unwritable(property))
        })
        .collect()
}

fn written_uri(element: &Object, name: &str) -> Option<Value> {
    let uri = str_of(element, name).filter(|uri| is_plain(uri))?;
    Some(Value::Uri(uri.to_string()))
}

fn write_address(
    spec: &Spec,
    element: &Object,
    params: &mut Vec<Param>,
) -> Result<Value, ConvertError> {
    put_param(params, "LABEL", str_of(element, "full"));
    put_param(params, "CC", str_of(element, "countryCode"));
    let geo = str_of(element, "coordinates").filter(|geo| is_geo(geo) && is_plain(geo));
    put_param(params, "GEO", geo);
    let zone = str_of(element, "timeZone").filter(|zone| is_zone_name(zone));
    put_param(params, "TZ", zone);
    let written = components::write(Layout::Address, element, spec.top())?;
    let fields = written.map_or_else(
        || vec![vec![String::new()]; 7],
        |written| {
            put_param(params, "JSCOMPS", written.order.as_deref());
            written.fields
        },
    );
    Ok(Value::Fields(fields))
}

fn write_organization(element: &Object, params: &mut Vec<Param>) -> Option<Value> {
    let units = element.get("units").and_then(Json::as_array);
    let units = units.into_iter().flatten().filter_map(Json::as_object);
    let mut fields = Vec::new();
    let mut sorted = Vec::new();
    for part in [element].into_iter().chain(units) {
        fields.push(vec![str_of(part, "name").unwrap_or_default().to_string()]);
        sorted.push(str_of(part, "sortAs").unwrap_or_default());
    }
    let filled = fields.iter().flatten().any(|name| !name.is_empty());
    params.extend(write_sort_as(&sorted));
    filled.then_some(Value::Fields(fields))
}

fn write_sort_as(sorted: &[&str]) -> Option<Param> {
    // Une virgule sépare toujours deux textes.
    let written = sorted.iter().map(|text| match text.contains(',') {
        true => "",
        false => *text,
    });
    let sorted: Vec<&str> = written.collect();
    let last = sorted.iter().rposition(|text| !text.is_empty())?;
    Some(Param::new("SORT-AS", sorted.get(..=last)?.join(",")))
}

/// Instant en forme courte ; `None` si la seconde n'est pas entière : la vCard n'a pas de
/// fraction.
pub(super) fn write_utc(utc: &str) -> Option<String> {
    let text = utc.strip_suffix('Z')?;
    let (whole, fraction) = text.split_once('.').unwrap_or((text, ""));
    let whole = format!("{whole}Z");
    let exact = fraction.bytes().all(|byte| byte == b'0') && read_utc(&whole)? == whole;
    exact.then(|| PartialDate::parse(&whole).map(|date| date.basic()))?
}

/// Texte de la forme d'un `UTCDateTime` (RFC 9553 §1.4.5), fraction de seconde permise.
pub(super) fn is_utc(text: &str) -> bool {
    let whole = text
        .strip_suffix('Z')
        .map(|text| text.split_once('.').unwrap_or((text, "0")));
    whole.is_some_and(|(whole, fraction)| {
        let whole = format!("{whole}Z");
        !fraction.is_empty()
            && fraction.bytes().all(|byte| byte.is_ascii_digit())
            && read_utc(&whole).as_deref() == Some(whole.as_str())
    })
}

fn write_date(element: &Object, params: &mut Vec<Param>) -> Option<Value> {
    let date = element.get("date")?.as_object()?;
    if let Some(utc) = str_of(date, "utc") {
        return write_utc(utc).map(Value::Raw);
    }
    let part = |name: &str| match date.get(name) {
        None => Some(None),
        Some(part) => part
            .as_u64()
            .and_then(|part| i16::try_from(part).ok())
            .map(Some),
    };
    let short = |name: &str| match part(name)? {
        None => Some(None),
        Some(part) => i8::try_from(part).ok().map(Some),
    };
    let (year, month, day) = (part("year")?, short("month")?, short("day")?);
    if !is_partial_date(year.is_some(), month.is_some(), day.is_some()) {
        return None;
    }
    let text = PartialDate::from_parts(year, month, day).basic();
    // Un jour qui n'existe pas ne se relirait pas.
    PartialDate::parse(&text)?;
    let scale = str_of(date, "calendarScale").filter(|scale| *scale != "gregorian");
    put_param(params, "CALSCALE", scale);
    Some(Value::Raw(text))
}

/// Ligne `N` d'un nom ; `None` s'il n'a pas de composants.
pub(super) fn write_name(name: &Object) -> Result<Option<Entry>, ConvertError> {
    let Some(written) = components::write(Layout::Name, name, "name")? else {
        return Ok(None);
    };
    let mut params = Vec::new();
    put_param(&mut params, "JSCOMPS", written.order.as_deref());
    if let Some(sorted) = name.get("sortAs").and_then(Json::as_object) {
        let kinds = Layout::Name.kinds().iter();
        let sorted: Vec<&str> = kinds
            .map(|kind| str_of(sorted, kind).unwrap_or_default())
            .collect();
        params.extend(write_sort_as(&sorted));
    }
    params.extend(extra_params(name, "name")?);
    let entry = Entry::new(Property::N, Value::Fields(written.fields));
    Ok(Some(with_params(entry, params)))
}

/// Ligne `PHONETIC` d'un nom ou d'une adresse ; `None` sans prononciation.
pub(super) fn write_phonetic(
    layout: Layout,
    object: &Object,
    language: Option<&str>,
) -> Result<Option<Entry>, ConvertError> {
    let (property, name) = match layout {
        Layout::Name => (Property::N, "name"),
        Layout::Address => (Property::Adr, "addresses"),
    };
    let written = components::write(layout, object, name)?;
    let system = str_of(object, "phoneticSystem");
    let script = str_of(object, "phoneticScript");
    let written = written.filter(|written| !written.phonetics.is_empty());
    let Some(written) = written.filter(|_| system.or(script).is_some()) else {
        return Ok(None);
    };
    let mut params = Vec::new();
    put_param(&mut params, "PHONETIC", Some(system.unwrap_or("script")));
    put_param(&mut params, "SCRIPT", script);
    put_param(&mut params, "LANGUAGE", language);
    let entry = Entry::new(property, Value::Fields(written.phonetics));
    Ok(Some(with_params(entry, params)))
}

/// `BIRTHPLACE` ou `DEATHPLACE` d'un anniversaire.
pub(super) fn write_place(spec: &Spec, element: &Object) -> Option<Entry> {
    let property = match spec.kind {
        Some("birth") => Property::Birthplace,
        Some("death") => Property::Deathplace,
        _ => return None,
    };
    let place = element.get("place")?.as_object()?;
    let geo = || written_uri(place, "coordinates");
    let full = str_of(place, "full").map(|full| Value::Text(full.to_string()));
    Some(Entry::new(property, full.or_else(geo)?))
}

/// `GEO` et `TZ`, quand ils ont leur propre ligne.
pub(super) fn write_geography(element: &Object, name: &str) -> Option<Entry> {
    if name == "coordinates" {
        return Some(Entry::new(Property::Geo, written_uri(element, name)?));
    }
    let zone = str_of(element, name).filter(|zone| is_zone_name(zone))?;
    let entry = Entry::new(Property::Tz, Value::Text(zone.to_string()));
    Some(entry.with_param(Param::new(
        "VALUE",
        ValueType::Text.as_str().to_ascii_lowercase(),
    )))
}
