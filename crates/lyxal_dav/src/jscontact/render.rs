// SPDX-License-Identifier: AGPL-3.0-only

//! Lignes d'un élément, rôle par rôle : la sienne, son libellé, son lieu, ses traductions, ses
//! prononciations. L'élément lu et l'élément voulu passent par ici ; seules les lignes qui
//! diffèrent sont réécrites.

use super::{
    components::Layout,
    element::{self, spec_of},
    normal::same,
    read::{ElementId, Lines, Role, NAME},
    spec::{Form, Spec},
    validate::element_shape,
};
use crate::{
    json::{self, apply_patch, Blobs, ConvertError, JsonLimits, Object, Shape},
    text::Param,
    vcard::{Entry, Property, Value, VcardVersion},
};
use serde_json::Value as Json;
use std::collections::BTreeMap;

/// Patchs d'un élément, par langue ; chemins dans l'élément.
pub(super) type Translations = BTreeMap<String, Object>;

pub(super) type Rendered = BTreeMap<Role, Entry>;

/// Ce que les lignes existantes imposent aux nouvelles.
pub(super) struct Context<'c> {
    pub blobs: &'c dyn Blobs,
    pub version: VcardVersion,
    pub limits: &'c JsonLimits,
    /// La ligne d'une naissance ou d'un décès peut avoir celle de son lieu.
    pub has_place: bool,
    pub lines: Option<&'c Lines>,
    /// `ALTID` à donner si l'élément a des traductions.
    pub altid: &'c str,
}

impl Context<'_> {
    fn has(&self, role: &Role) -> bool {
        self.lines
            .is_some_and(|lines| lines.roles.contains_key(role))
    }

    /// Retire les paramètres que le texte ne sait pas porter, sauf ceux que l'objet dit lui-même
    /// en paramètres : leur propriété ira en `JSPROP`.
    fn writable(&self, element: &Object, entry: Entry) -> Entry {
        let said = element.get("vCardParams").and_then(Json::as_object);
        let is_said = |param: &Param| {
            let mut names = said.into_iter().flat_map(Object::keys);
            names.any(|name| param.is(name))
        };
        let params = entry.params().iter();
        let names: Vec<String> = params
            .filter(|param| !self.version.can_write(param) && !is_said(param))
            .map(|param| param.name().to_string())
            .collect();
        let mut entry = entry;
        for name in names {
            entry.remove_param(&name);
        }
        entry
    }
}

/// Lignes d'un élément, sans groupe ni `PROP-ID`. Vide si aucune ligne ne sait le dire.
pub(super) fn render(
    id: &ElementId,
    element: &Object,
    translations: &Translations,
    context: &Context,
) -> Result<Rendered, ConvertError> {
    let rendered = lines(id, element, translations, context)?.into_iter();
    Ok(rendered
        .map(|(role, entry)| (role, context.writable(element, entry)))
        .collect())
}

fn lines(
    id: &ElementId,
    element: &Object,
    translations: &Translations,
    context: &Context,
) -> Result<Rendered, ConvertError> {
    let mut rendered = Rendered::new();
    if id.0 == NAME {
        if let Some(entry) = element::write_name(element)? {
            rendered.insert(Role::Main, entry);
        }
        translate(
            Layout::Name,
            None,
            element,
            translations,
            context,
            &mut rendered,
        )?;
        return Ok(rendered);
    }
    let Some(spec) = spec_of(id.0, element) else {
        return Ok(rendered);
    };
    let mut own = element.clone();
    if spec.form == Form::Address {
        for (role, name) in [(Role::Geo, "coordinates"), (Role::TimeZone, "timeZone")] {
            let entry = element::write_geography(element, name).filter(|_| context.has(&role));
            if let Some(entry) = entry {
                own.remove(name);
                rendered.insert(role, entry);
            }
        }
        let empty = own.keys().all(|name| name == "@type");
        if empty && !rendered.is_empty() && !context.has(&Role::Main) {
            return Ok(rendered);
        }
    }
    let Some(main) = element::write(spec, &id.1, &own, context.blobs)? else {
        return Ok(Rendered::new());
    };
    rendered.insert(Role::Main, main);
    let label = element.get("label").and_then(Json::as_str);
    if let Some(label) = label.filter(|label| spec.common.label && !label.is_empty()) {
        let label = Entry::new(Property::XAbLabel, Value::Text(label.to_string()));
        rendered.insert(Role::Label, label);
    }
    if let Some(place) = element::write_place(spec, element).filter(|_| context.has_place) {
        rendered.insert(Role::Place, place);
    }
    let translatable = !matches!(spec.form, Form::Relation | Form::Anniversary)
        && spec.property != Property::Nickname;
    if translatable {
        translate(
            Layout::Address,
            Some(spec),
            &own,
            translations,
            context,
            &mut rendered,
        )?;
    }
    Ok(rendered)
}

/// Ajoute les prononciations et les traductions que des lignes savent dire exactement. Une
/// traduction absente d'ici est gardée en `JSPROP`.
fn translate(
    layout: Layout,
    spec: Option<&'static Spec>,
    element: &Object,
    translations: &Translations,
    context: &Context,
    rendered: &mut Rendered,
) -> Result<(), ConvertError> {
    let (main_language, altid) = {
        let param = |name: &str| {
            let params = element.get("vCardParams").and_then(Json::as_object)?;
            params.get(name)?.as_str()
        };
        (param("language"), param("altid").unwrap_or(context.altid))
    };
    let mut related = Vec::new();
    let main = rendered.get(&Role::Main).cloned();
    if let Some(main) = &main {
        let with_components = spec.is_none_or(|spec| spec.form == Form::Address);
        if with_components {
            let phonetic = element::write_phonetic(layout, element, None)?;
            related.extend(phonetic.map(|entry| (Role::Phonetic, entry)));
        }
        for (language, patch) in translations {
            if main_language.is_some_and(|main| main.eq_ignore_ascii_case(language)) {
                continue;
            }
            let (spoken, other) = split(patch, spec.is_none());
            if !other.is_empty() {
                let entry = translated(spec, element, main, &other, context);
                if let Some(entry) = entry {
                    let entry = entry.with_param(Param::new("LANGUAGE", language.as_str()));
                    related.push((Role::MainIn(language.clone()), entry));
                    continue;
                }
            }
            if with_components && !spoken.is_empty() && other.is_empty() {
                let entry = pronounced(layout, element, main, language, &spoken, context);
                let role = Role::PhoneticIn(language.clone());
                related.extend(entry.map(|entry| (role, entry)));
            }
        }
    }
    if !related.is_empty() {
        let altid = || Param::new("ALTID", altid);
        rendered.extend(
            related
                .into_iter()
                .map(|(role, entry)| (role, entry.with_param(altid()))),
        );
        if let Some(main) = rendered.remove(&Role::Main) {
            rendered.insert(Role::Main, main.with_param(altid()));
        }
    }
    if spec.is_none() {
        for (language, patch) in translations {
            let full = patch.get("full").and_then(Json::as_str);
            if let Some(full) = full.filter(|full| !full.is_empty()) {
                let entry = Entry::new(Property::Fn, Value::Text(full.to_string()));
                let entry = entry.with_param(Param::new("LANGUAGE", language.as_str()));
                rendered.insert(Role::DisplayNameIn(language.clone()), entry);
            }
        }
    }
    Ok(())
}

/// Sépare d'un patch les prononciations ; `full` d'un nom, qui a sa ligne, n'est pas rendu.
fn split(patch: &Object, is_name: bool) -> (Object, Object) {
    let is_spoken = |path: &str| {
        path.starts_with("phonetic")
            || (path.starts_with("components/") && path.ends_with("/phonetic"))
    };
    let patch = patch
        .iter()
        .filter(|(path, _)| !(is_name && *path == "full"));
    let patch = patch.map(|(path, value)| (path.clone(), value.clone()));
    patch.partition(|(path, _)| is_spoken(path))
}

/// Ligne d'une traduction, si elle se relit en ce seul patch.
fn translated(
    spec: Option<&'static Spec>,
    element: &Object,
    main: &Entry,
    patch: &Object,
    context: &Context,
) -> Option<Entry> {
    let mut element = element.clone();
    for name in ["altid", "language"] {
        element::forget(&mut element, name);
    }
    if spec.is_none() {
        element.remove("vCardParams");
    }
    apply_patch(&mut element, patch, context.limits).ok()?;
    let read = |entry: &Entry| match spec {
        Some(spec) => element::read(spec, entry, context.blobs),
        None => element::read_name(entry),
    };
    let entry = match spec {
        Some(spec) => element::write(spec, "", &element, context.blobs),
        None => element::write_name(&element),
    };
    let entry = entry.ok()??;
    let (mut main, mut other) = (read(main)?.object, read(&entry)?.object);
    // Comme à la lecture, les paramètres ne se traduisent pas.
    for name in ["altid", "language"] {
        element::forget(&mut main, name);
        element::forget(&mut other, name);
    }
    let (kept, params) = (main.remove("vCardParams"), other.remove("vCardParams"));
    let plain = params == kept || (spec.is_none() && params.is_none());
    let shape = element_shape(spec.map_or(NAME, |spec| spec.collection));
    let found: Object = element::differences(shape, &main, &other)
        .into_iter()
        .collect();
    let patch_shape = match shape {
        Shape::Object(kind) => Shape::Patch(kind),
        shape => shape,
    };
    (plain && same(patch_shape, &found.into(), &patch.clone().into())).then_some(entry)
}

/// Ligne d'une prononciation dans une autre langue, si elle se relit en ce seul patch.
fn pronounced(
    layout: Layout,
    element: &Object,
    main: &Entry,
    language: &str,
    patch: &Object,
    context: &Context,
) -> Option<Entry> {
    let mut spoken = element.clone();
    // Seules les prononciations du patch comptent.
    for name in ["phoneticSystem", "phoneticScript"] {
        spoken.remove(name);
    }
    if let Some(Json::Array(items)) = spoken.get_mut("components") {
        for item in items.iter_mut().filter_map(Json::as_object_mut) {
            item.remove("phonetic");
        }
    }
    apply_patch(&mut spoken, patch, context.limits).ok()?;
    let entry = element::write_phonetic(layout, &spoken, Some(language)).ok()??;
    let built = match layout {
        Layout::Name => element::read_name(main),
        Layout::Address => element::read(Spec::of(&Property::Adr)?, main, context.blobs),
    };
    let mut found = Object::new();
    for (path, value) in element::read_phonetic(&entry, built?.components.as_ref()?)? {
        let tokens: Vec<&str> = path.split('/').collect();
        match value {
            Some(value) => {
                found.insert(path, value);
            }
            None if json::find(element, &tokens).is_some() => {
                found.insert(path, Json::Null);
            }
            None => {}
        }
    }
    (found == *patch).then_some(entry)
}
