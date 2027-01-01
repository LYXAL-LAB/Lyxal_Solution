// SPDX-License-Identifier: AGPL-3.0-only

//! Carte vCard, vue en 4.0, lue en JSContact. Chaque élément garde les lignes d'où il vient.

use super::{
    components::{self, Components, Layout},
    derive::without_computed_name,
    element::{self, Built},
    jcard,
    spec::{path_of, Form, Spec, GENDERS, KINDS},
    validate::{element_shape, validate},
};
use crate::{
    json::{
        self, check_rendered, derived_id, derived_uid, escape_token, is_id, ConvertError,
        JsonLimit, Object, ReadOptions,
    },
    text::{is_token, Param},
    vcard::{basic_offset, Dialect, Entry, PartialDate, Property, Value, Vcard, VcardVersion},
    Diagnostic, DiagnosticKind,
};
use serde_json::{json, Value as Json};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

/// Rôle d'une ligne dans son élément, dans l'ordre d'écriture.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Role {
    /// `FN`.
    DisplayName,
    Main,
    /// `X-ABLABEL` du même groupe.
    Label,
    /// Lieu d'une naissance ou d'un décès.
    Place,
    Geo,
    TimeZone,
    Phonetic,
    /// `FN` d'une autre langue.
    DisplayNameIn(String),
    /// Même propriété dans une autre langue.
    MainIn(String),
    PhoneticIn(String),
}

impl Role {
    /// Langue d'une traduction.
    pub fn language(&self) -> Option<&String> {
        match self {
            Self::DisplayNameIn(language) | Self::MainIn(language) | Self::PhoneticIn(language) => {
                Some(language)
            }
            _ => None,
        }
    }
}

/// Lignes d'un élément : leur rang dans [`Reading::entries`].
#[derive(Default)]
pub(super) struct Lines {
    pub roles: BTreeMap<Role, usize>,
    /// Clé partagée avant son rang : l'élément doit porter son `PROP-ID` si un voisin change.
    pub ranked: bool,
    /// Lignes qui disent le même lien : toutes suivent l'élément.
    pub twins: Vec<usize>,
    /// Le groupe des lignes est dit dans `vCardParams`.
    pub group_is_said: bool,
}

/// Collection et clé ; clé vide pour `name`.
pub(super) type ElementId = (&'static str, String);

/// Carte lue.
pub(super) struct Reading {
    /// Propriétés 4.0 ; un `NICKNAME` de plusieurs noms en donne plusieurs.
    pub entries: Vec<Entry>,
    /// Place de chacune dans la carte.
    pub origins: Vec<usize>,
    /// Pour chaque propriété de la carte passée dans une autre, la place de celle-ci.
    pub absorbed: Vec<Option<usize>>,
    /// Ce que disent les lignes, `JSPROP` mis à part.
    pub lines_object: Object,
    /// Objet complet.
    pub object: Object,
    pub elements: BTreeMap<ElementId, Lines>,
    /// Propriétés simples de la carte et de `speakToAs`.
    pub scalars: BTreeMap<&'static str, usize>,
    /// Lignes de `keywords` et de `members`.
    pub sets: BTreeMap<&'static str, Vec<usize>>,
    /// Lignes de `vCardProps`, dans son ordre.
    pub others: Vec<usize>,
    /// `JSPROP` appliqués : ligne, chemin, valeur.
    pub extensions: Vec<(usize, Vec<String>, Json)>,
    /// `JSPROP` dont l'ensemble n'est pas applicable.
    pub broken_extensions: Vec<usize>,
    pub uid_is_written: bool,
}

pub(super) const NAME: &str = "name";

/// Propriétés simples et leur ligne.
pub(super) const SCALARS: [(&str, Property); 7] = [
    ("uid", Property::Uid),
    ("kind", Property::Kind),
    ("created", Property::Created),
    ("updated", Property::Rev),
    ("prodId", Property::Prodid),
    ("language", Property::Language),
    ("grammaticalGender", Property::Gramgender),
];

/// Élément en cours de lecture.
struct Draft {
    spec: &'static Spec,
    built: Built,
    lines: Lines,
    /// Texte dont une clé est tirée.
    identity: String,
    group: Option<String>,
    /// Traductions : langue, chemin dans l'élément, valeur.
    patches: Vec<(String, String, Json)>,
}

pub(super) fn read(
    card: &Vcard,
    options: &ReadOptions,
    diagnostics: &mut Vec<Diagnostic>,
) -> Result<Reading, ConvertError> {
    let upgraded = card.upgrade()?;
    let mut reader = Reader {
        card: &upgraded.card,
        options,
        entries: Vec::new(),
        origins: Vec::new(),
        object: Object::new(),
        drafts: Vec::new(),
        elements: BTreeMap::new(),
        scalars: BTreeMap::new(),
        sets: BTreeMap::new(),
        others: BTreeSet::new(),
        localizations: Vec::new(),
        labels: Vec::new(),
        separating: HashSet::new(),
    };
    reader.split_lists(&upgraded.origins)?;
    let mut extensions = Vec::new();
    let mut named = Vec::new();
    let mut families: BTreeMap<(&'static str, String), Vec<usize>> = BTreeMap::new();
    let mut singles = Vec::new();
    let mut places = Vec::new();
    let mut geography = Vec::new();
    for place in 0..reader.entries.len() {
        let Some(entry) = reader.entries.get(place) else {
            break;
        };
        match entry.name() {
            Property::Version => {}
            name if name.as_str().eq_ignore_ascii_case("JSPROP") => extensions.push(place),
            Property::Fn | Property::N => named.push(place),
            Property::Categories | Property::Member => reader.set_entry(place),
            Property::XAbLabel => reader.labels.push(place),
            Property::Birthplace | Property::Deathplace => places.push(place),
            Property::Geo | Property::Tz => geography.push(place),
            name if SCALARS.iter().any(|(_, scalar)| scalar == name) => reader.scalar(place),
            name => match (Spec::of(name), entry.param("ALTID")) {
                (None, _) => {
                    reader.others.insert(place);
                }
                (Some(spec), Some(altid))
                    if !matches!(spec.form, Form::Relation | Form::Anniversary) =>
                {
                    let family = (static_name(spec), altid.to_string());
                    families.entry(family).or_default().push(place);
                }
                (Some(spec), _) => singles.push((place, spec)),
            },
        }
    }
    for members in families.into_values() {
        singles.extend(reader.family(members));
    }
    singles.sort_unstable_by_key(|(place, _)| *place);
    for (place, spec) in singles {
        reader.element(place, spec);
    }
    reader.name(&named);
    reader.places(places);
    reader.geography(geography);
    reader.keys();
    reader.groups();
    reader.finish(card, extensions, upgraded.absorbed, diagnostics)
}

fn static_name(spec: &'static Spec) -> &'static str {
    spec.property.as_str()
}

struct Reader<'c> {
    card: &'c Vcard,
    options: &'c ReadOptions<'c>,
    entries: Vec<Entry>,
    origins: Vec<usize>,
    object: Object,
    drafts: Vec<Draft>,
    elements: BTreeMap<ElementId, Lines>,
    scalars: BTreeMap<&'static str, usize>,
    sets: BTreeMap<&'static str, Vec<usize>>,
    others: BTreeSet<usize>,
    /// Langue, chemin complet, valeur.
    localizations: Vec<(String, String, Json)>,
    labels: Vec<usize>,
    /// Groupes, en minuscules, qui empêchent une ligne d'être la traduction d'une autre.
    separating: HashSet<String>,
}

impl Reader<'_> {
    /// Un élément par nom d'un `NICKNAME`. Les paramètres recopiés sont comptés.
    fn split_lists(&mut self, origins: &[Option<usize>]) -> Result<(), ConvertError> {
        let mut copied = 0usize;
        for (entry, origin) in self.card.entries().iter().zip(origins) {
            let Some(origin) = *origin else { continue };
            let mut entry = entry.clone();
            // Un paramètre contraire à la norme n'est pas dit.
            entry.remove_invalid_params(VcardVersion::V4);
            let names = match entry.value() {
                Value::List(names) if *entry.name() == Property::Nickname => names.as_slice(),
                _ => &[],
            };
            let filled = names.iter().filter(|name| !name.is_empty());
            let filled: Vec<&String> = filled.collect();
            if filled.is_empty() {
                self.entries.push(entry);
                self.origins.push(origin);
                continue;
            }
            let params = entry.params().iter().flat_map(Param::values);
            let size: usize = 64 + params.map(String::len).sum::<usize>();
            copied += size * (filled.len() - 1);
            if copied > self.options.limits.max_rendered_bytes {
                return Err(ConvertError::TooLarge {
                    limit: JsonLimit::Bytes,
                });
            }
            let mut single = entry.clone();
            if filled.len() > 1 {
                // Un identifiant ne vaut que pour un élément.
                single.remove_param("PROP-ID");
            }
            for name in filled {
                single.set_value(Value::List(vec![name.clone()]));
                self.entries.push(single.clone());
                self.origins.push(origin);
            }
        }
        Ok(())
    }

    fn entry(&self, place: usize) -> Option<&Entry> {
        self.entries.get(place)
    }

    fn param(&self, place: usize, name: &str) -> Option<&str> {
        self.entry(place)?.param(name)
    }

    /// Langue d'une ligne, si elle peut être une clé de `localizations`.
    fn language(&self, place: usize) -> Option<String> {
        let tag = self.param(place, "LANGUAGE")?;
        is_language(tag).then(|| tag.to_string())
    }

    fn scalar(&mut self, place: usize) {
        let Some(entry) = self.entry(place) else {
            return;
        };
        let scalar = SCALARS.iter().find(|(_, name)| name == entry.name());
        let Some((name, value)) = scalar.and_then(|(name, _)| Some((*name, read_scalar(entry)?)))
        else {
            self.others.insert(place);
            return;
        };
        if self.scalars.contains_key(name) {
            self.others.insert(place);
            return;
        }
        self.scalars.insert(name, place);
        if name == "grammaticalGender" {
            let speak = json!({ name: value });
            self.object.insert("speakToAs".into(), speak);
        } else {
            self.object.insert(name.into(), value.into());
        }
    }

    /// `CATEGORIES` et `MEMBER` : leurs valeurs sont des clés.
    fn set_entry(&mut self, place: usize) {
        let Some(entry) = self.entry(place) else {
            return;
        };
        let (name, keys) = match entry.value() {
            Value::List(items) if *entry.name() == Property::Categories => {
                let items = items.iter().filter(|item| !item.trim().is_empty());
                ("keywords", items.cloned().collect())
            }
            Value::Text(uid) | Value::Uri(uid)
                if *entry.name() == Property::Member && !uid.trim().is_empty() =>
            {
                ("members", vec![uid.clone()])
            }
            _ => ("", Vec::new()),
        };
        if keys.is_empty() {
            self.others.insert(place);
            return;
        }
        let set = self.object.entry(name).or_insert_with(|| json!({}));
        if let Some(set) = set.as_object_mut() {
            set.extend(keys.into_iter().map(|key| (key, true.into())));
        }
        self.sets.entry(name).or_default().push(place);
    }

    /// Lignes de même nom et de même `ALTID` : une principale, ses traductions et sa
    /// prononciation. Rend celles qui n'en sont pas.
    fn family(&mut self, members: Vec<usize>) -> Vec<(usize, &'static Spec)> {
        let spec = members
            .first()
            .and_then(|place| Spec::of(self.entry(*place)?.name()));
        let Some(spec) = spec else {
            return Vec::new();
        };
        let ordinary = |places: Vec<usize>| places.into_iter().map(|place| (place, spec)).collect();
        if members.len() < 2 || spec.property == Property::Nickname {
            return ordinary(members);
        }
        let Some(main) = self.main_of(&members, |_| true) else {
            return ordinary(members);
        };
        let Some(mut draft) = self.draft(main, spec) else {
            return ordinary(members);
        };
        let main_language = self.param(main, "LANGUAGE").map(str::to_string);
        let mut rest = Vec::new();
        let others: Vec<usize> = members.into_iter().filter(|place| *place != main).collect();
        let repeated = self.repeated(&others);
        for place in others {
            let related = if repeated.contains(&place) {
                None
            } else if self.param(place, "PHONETIC").is_some() {
                self.phonetic(place, main_language.as_deref(), &mut draft)
            } else {
                self.translation(place, main_language.as_deref(), &mut draft)
            };
            if related.is_none() {
                rest.push((place, spec));
            }
        }
        if rest.is_empty() {
            draft.built.forget_param("altid");
        }
        self.drafts.push(draft);
        rest
    }

    /// Lignes qui disent toutes deux la même langue : aucune n'est une traduction, car retirer
    /// l'une donnerait sa place à l'autre.
    fn repeated(&self, places: &[usize]) -> HashSet<usize> {
        let mut found: HashMap<(Option<String>, bool), Vec<usize>> = HashMap::new();
        for place in places {
            let language = self.param(*place, "LANGUAGE").map(str::to_ascii_lowercase);
            let spoken = language.is_none() && self.param(*place, "PHONETIC").is_some();
            found.entry((language, spoken)).or_default().push(*place);
        }
        let repeated = found.into_values().filter(|places| places.len() > 1);
        repeated.flatten().collect()
    }

    /// Ligne principale : sans langue, sinon dans celle de la carte, sinon la première.
    fn main_of(&self, members: &[usize], usable: impl Fn(usize) -> bool) -> Option<usize> {
        let written = |place: &&usize| self.param(**place, "PHONETIC").is_none();
        let candidates = || {
            members
                .iter()
                .filter(written)
                .filter(|place| usable(**place))
        };
        let language = self.object.get("language").and_then(Json::as_str);
        let plain = candidates().find(|place| self.param(**place, "LANGUAGE").is_none());
        plain
            .or_else(|| {
                candidates().find(|place| {
                    let own = self.param(**place, "LANGUAGE").zip(language);
                    own.is_some_and(|(one, other)| one.eq_ignore_ascii_case(other))
                })
            })
            .or_else(|| candidates().next())
            .copied()
    }

    /// Ajoute la même propriété dans une autre langue ; `None` si le JSON ne saurait pas tout en
    /// dire.
    fn translation(
        &mut self,
        place: usize,
        main_language: Option<&str>,
        draft: &mut Draft,
    ) -> Option<()> {
        let language = self.language(place)?;
        let role = Role::MainIn(language.clone());
        let known = main_language.is_some_and(|main| main.eq_ignore_ascii_case(&language));
        let taken = [&role, &Role::PhoneticIn(language.clone())]
            .iter()
            .any(|role| draft.lines.roles.contains_key(role));
        if known || taken {
            return None;
        }
        let entry = self.entry(place)?;
        // Un groupe au nom contraire à la norme n'est pas dit.
        let group = entry.group().filter(|group| is_token(group));
        if let Some(group) = group.filter(|group| Some(*group) != draft.group.as_deref()) {
            let group = group.to_ascii_lowercase();
            self.separating.insert(group);
            return None;
        }
        let mut built = element::read(draft.spec, entry, self.options.blobs)?;
        built.forget_param("altid");
        built.forget_param("language");
        let mut main = draft.built.object.clone();
        element::forget(&mut main, "altid");
        element::forget(&mut main, "language");
        // Les paramètres ne se traduisent pas ; la même règle dans les deux sens, car la ligne
        // principale peut changer quand l'ordre change.
        if built.object.remove("vCardParams") != main.remove("vCardParams") {
            return None;
        }
        let patches =
            element::differences(element_shape(draft.spec.collection), &main, &built.object);
        // Une traduction qui ne change rien ne se dirait pas.
        if patches.is_empty() {
            return None;
        }
        let patches = patches
            .into_iter()
            .map(|(name, value)| (language.clone(), name, value));
        draft.patches.extend(patches);
        draft.lines.roles.insert(role, place);
        Some(())
    }

    /// Ajoute la prononciation d'une adresse.
    fn phonetic(
        &mut self,
        place: usize,
        main_language: Option<&str>,
        draft: &mut Draft,
    ) -> Option<()> {
        let components = draft.built.components.as_ref()?;
        let spoken = self.spoken(place, main_language, components, &draft.lines)?;
        let (role, language) = spoken.role;
        store_phonetics(
            spoken.values,
            language,
            &mut draft.built.object,
            &mut draft.patches,
        );
        draft.lines.roles.insert(role, place);
        Some(())
    }

    /// Prononciation que dit une ligne, si le JSON sait la dire toute.
    fn spoken(
        &self,
        place: usize,
        main_language: Option<&str>,
        components: &Components,
        lines: &Lines,
    ) -> Option<Spoken> {
        let entry = self.entry(place)?;
        let language = match entry.param("LANGUAGE") {
            None => None,
            Some(own) if main_language == Some(own) => None,
            Some(_) => Some(self.language(place)?),
        };
        // Les chemins d'une prononciation entrent dans les composants : pas ceux d'une traduction.
        let translated = language.clone().map(Role::MainIn);
        let role = language.clone().map_or(Role::Phonetic, Role::PhoneticIn);
        let taken = |role: &Role| lines.roles.contains_key(role);
        if taken(&role) || translated.as_ref().is_some_and(taken) {
            return None;
        }
        Some(Spoken {
            role: (role, language),
            values: element::read_phonetic(entry, components)?,
        })
    }

    /// `FN` et `N`.
    fn name(&mut self, places: &[usize]) {
        let is = |place: &usize, name: Property| {
            self.entry(*place)
                .is_some_and(|entry| *entry.name() == name)
        };
        let (full, structured): (Vec<usize>, Vec<usize>) =
            places.iter().partition(|place| is(place, Property::Fn));
        let mut lines = Lines::default();
        let mut name = Object::new();
        let mut patches = Vec::new();
        self.structured_name(structured, &mut lines, &mut name, &mut patches);
        self.full_name(full, &mut lines, &mut name, &mut patches);
        if !name.is_empty() {
            self.object.insert(NAME.into(), name.into());
        }
        let patches = patches.into_iter();
        self.localizations
            .extend(patches.map(|(lang, path, value)| (lang, format!("name/{path}"), value)));
        if !lines.roles.is_empty() {
            self.elements.insert((NAME, String::new()), lines);
        }
    }

    fn structured_name(
        &mut self,
        places: Vec<usize>,
        lines: &mut Lines,
        name: &mut Object,
        patches: &mut Vec<(String, String, Json)>,
    ) {
        let mut readable = BTreeMap::new();
        for place in &places {
            let read = self.entry(*place).and_then(element::read_name);
            readable.extend(read.map(|read| (*place, read)));
        }
        // Vide ou non : un `N` vidé garde sa place devant un autre.
        let main = self.main_of(&places, |place| readable.contains_key(&place));
        let Some((main, mut built)) = main.and_then(|main| Some((main, readable.remove(&main)?)))
        else {
            self.others.extend(places);
            return;
        };
        lines.roles.insert(Role::Main, main);
        let altid = self.param(main, "ALTID").map(str::to_string);
        let language = self.param(main, "LANGUAGE").map(str::to_string);
        let mut alone = true;
        let is_family =
            |place: usize| altid.is_some() && self.param(place, "ALTID") == altid.as_deref();
        let family: Vec<usize> = places
            .iter()
            .copied()
            .filter(|place| *place != main && is_family(*place))
            .collect();
        let repeated = self.repeated(&family);
        for place in places.into_iter().filter(|place| *place != main) {
            let same_family = family.contains(&place);
            let related = (same_family && !repeated.contains(&place)).then(|| {
                // Un `N` vide n'a rien à traduire.
                let components = built.components.as_ref().filter(|all| !all.is_empty())?;
                if self.param(place, "PHONETIC").is_some() {
                    let spoken = self.spoken(place, language.as_deref(), components, lines)?;
                    let (role, language) = spoken.role;
                    store_phonetics(spoken.values, language, &mut built.object, patches);
                    return Some(role);
                }
                let tag = self.language(place)?;
                let role = Role::MainIn(tag.clone());
                let mut other = readable.remove(&place)?;
                other.forget_param("altid");
                other.forget_param("language");
                let taken = lines.roles.contains_key(&role)
                    || lines.roles.contains_key(&Role::PhoneticIn(tag.clone()))
                    || language
                        .as_deref()
                        .is_some_and(|main| main.eq_ignore_ascii_case(&tag))
                    || other.object.contains_key("vCardParams")
                    || self.entry(place)?.group().is_some_and(is_token)
                    || other.components.as_ref()?.is_empty();
                if taken {
                    return None;
                }
                let found = element::differences(element_shape(NAME), &built.object, &other.object);
                if found.is_empty() {
                    return None;
                }
                patches.extend(
                    found
                        .into_iter()
                        .map(|(name, value)| (tag.clone(), name, value)),
                );
                Some(role)
            });
            match related.flatten() {
                Some(role) => {
                    lines.roles.insert(role, place);
                }
                None => {
                    alone &= !same_family;
                    self.others.insert(place);
                }
            }
        }
        let has_others = lines.roles.len() > 1;
        if (alone && has_others) || built.components.as_ref().is_none_or(Components::is_empty) {
            built.forget_param("altid");
        }
        if built
            .components
            .is_some_and(|components| components.is_empty())
        {
            // Un `N` vide ne dit rien ; ses paramètres non plus.
            return;
        }
        name.extend(built.object);
    }

    /// `FN` sans langue et au moins de paramètres (RFC 9555 §2.5.2), puis ses traductions.
    fn full_name(
        &mut self,
        places: Vec<usize>,
        lines: &mut Lines,
        name: &mut Object,
        patches: &mut Vec<(String, String, Json)>,
    ) {
        let text = |place: usize| match self.entry(place)?.value() {
            Value::Text(text) => Some(text.clone()),
            _ => None,
        };
        // Un `FN` calculé, même vide, garde sa place devant les autres.
        let filled = |place: &usize| {
            let derived = is_derived(self.entry(*place));
            text(*place).is_some_and(|text| !text.is_empty() || derived)
        };
        let plain = places
            .iter()
            .filter(|place| filled(place) && self.param(**place, "LANGUAGE").is_none())
            .min_by_key(|place| {
                // Un `FN` calculé reste le principal, quel que soit son `DERIVED`.
                let params = self.entry(**place).map(Entry::params).unwrap_or_default();
                params.iter().filter(|param| !param.is("DERIVED")).count()
            });
        let main = plain
            .copied()
            .or_else(|| self.main_of(&places, |place| filled(&place)))
            .or_else(|| places.iter().copied().find(|place| text(*place).is_some()));
        let Some(main) = main else {
            self.others.extend(places);
            return;
        };
        lines.roles.insert(Role::DisplayName, main);
        let full = text(main).filter(|full| !full.is_empty());
        let main_language = self.param(main, "LANGUAGE").map(str::to_string);
        let mut others = Vec::new();
        let rest: Vec<usize> = places.into_iter().filter(|place| *place != main).collect();
        let repeated = self.repeated(&rest);
        for place in rest {
            let language = self.language(place).filter(|_| !repeated.contains(&place));
            let language = language.filter(|language| {
                let main = main_language.as_deref();
                main.is_none_or(|main| !main.eq_ignore_ascii_case(language))
            });
            let role = language.clone().map(Role::DisplayNameIn);
            let new = role.filter(|role| !lines.roles.contains_key(role));
            let found = new
                .zip(language)
                .zip(text(place).filter(|text| !text.is_empty()));
            match found.filter(|_| full.is_some()) {
                Some(((role, language), text)) => {
                    lines.roles.insert(role, place);
                    patches.push((language, "full".to_string(), text.into()));
                }
                None => others.push(place),
            }
        }
        if let Some(full) = full {
            name.insert("full".into(), full.into());
        }
        self.others.extend(others);
    }

    /// Élément d'une ligne ; `None` si elle n'a pas d'équivalent.
    fn draft(&self, place: usize, spec: &'static Spec) -> Option<Draft> {
        let entry = self.entry(place)?;
        let built = element::read(spec, entry, self.options.blobs)?;
        let mut lines = Lines::default();
        lines.roles.insert(Role::Main, place);
        Some(Draft {
            spec,
            built,
            lines,
            identity: identity(spec, entry),
            group: entry.group().map(str::to_string),
            patches: Vec::new(),
        })
    }

    fn element(&mut self, place: usize, spec: &'static Spec) {
        match self.draft(place, spec) {
            Some(draft) => self.drafts.push(draft),
            None => {
                self.others.insert(place);
            }
        }
    }

    /// Lieu de naissance et de décès, rattachés à leur date.
    fn places(&mut self, places: Vec<usize>) {
        for place in places {
            let found = self.entry(place).and_then(|entry| {
                let kind = match entry.name() {
                    Property::Birthplace => "birth",
                    _ => "death",
                };
                Some((kind, element::read_place(entry)?))
            });
            let draft = found.and_then(|(kind, address)| {
                // Un lieu ne va qu'à la première date de sa sorte.
                let mut drafts = self.drafts.iter_mut();
                let draft = drafts.find(|draft| {
                    draft.spec.form == Form::Anniversary && draft.spec.kind == Some(kind)
                })?;
                (!draft.lines.roles.contains_key(&Role::Place)).then_some((draft, address))
            });
            match draft {
                Some((draft, address)) => {
                    draft.built.object.insert("place".into(), address.into());
                    draft.lines.roles.insert(Role::Place, place);
                }
                None => {
                    self.others.insert(place);
                }
            }
        }
    }

    /// `GEO` et `TZ` : dans l'adresse de leur groupe, ou dans la seule adresse sans groupe ; sinon
    /// une adresse à eux (RFC 9555 §2.8.3).
    fn geography(&mut self, places: Vec<usize>) {
        let Some(spec) = Spec::of(&Property::Adr) else {
            return;
        };
        let group_of = |entry: &Entry| entry.group().map(str::to_ascii_lowercase);
        let mut addresses: HashMap<Option<String>, Option<usize>> = HashMap::new();
        for (index, draft) in self.drafts.iter().enumerate() {
            if draft.spec.form == Form::Address {
                let group = draft.group.as_deref().map(str::to_ascii_lowercase);
                addresses
                    .entry(group)
                    .and_modify(|found| *found = None)
                    .or_insert(Some(index));
            }
        }
        for place in places {
            let Some(entry) = self.entry(place) else {
                continue;
            };
            let (role, name) = match entry.name() {
                Property::Geo => (Role::Geo, "coordinates"),
                _ => (Role::TimeZone, "timeZone"),
            };
            let Some(value) = read_geography(entry) else {
                self.others.insert(place);
                continue;
            };
            let group = group_of(entry);
            let free = |index: &usize| {
                let draft = self.drafts.get(*index);
                draft.is_some_and(|draft| !draft.built.object.contains_key(name))
            };
            let known = addresses.get(&group).copied().flatten().filter(free);
            let index = known.unwrap_or(self.drafts.len());
            if known.is_none() {
                let mut object = Object::new();
                object.insert("@type".into(), spec.type_name.into());
                let draft = Draft {
                    spec,
                    built: Built {
                        object,
                        prop_id: entry.param("PROP-ID").map(str::to_string),
                        components: None,
                    },
                    lines: Lines::default(),
                    identity: identity(spec, entry),
                    group: entry.group().map(str::to_string),
                    patches: Vec::new(),
                };
                self.drafts.push(draft);
                let owner = addresses.entry(group).or_insert(None);
                *owner = owner.or(Some(index));
            }
            let Some(draft) = self.drafts.get_mut(index) else {
                continue;
            };
            draft.built.object.insert(name.into(), value.into());
            draft.lines.roles.insert(role, place);
        }
    }

    /// Donne sa clé à chaque élément : `PROP-ID`, sinon une clé tirée de la ligne.
    fn keys(&mut self) {
        let mut taken: HashSet<ElementId> = HashSet::new();
        let mut keys: Vec<Option<String>> = Vec::with_capacity(self.drafts.len());
        let mut counts: HashMap<ElementId, usize> = HashMap::new();
        for draft in &self.drafts {
            let id = if draft.spec.form == Form::Relation {
                Some(draft.identity.clone())
            } else {
                draft.built.prop_id.clone().filter(|id| is_id(id))
            };
            let id = id.filter(|id| taken.insert((draft.spec.collection, id.clone())));
            if id.is_none() {
                let id = (draft.spec.collection, draft.identity.clone());
                *counts.entry(id).or_default() += 1;
            }
            keys.push(id);
        }
        let mut drafts = std::mem::take(&mut self.drafts);
        let mut dropped = Vec::new();
        // Rang du dernier élément de chaque clé calculée.
        let mut ranks: HashMap<ElementId, usize> = HashMap::new();
        for (index, draft) in drafts.iter_mut().enumerate() {
            let Some(key) = keys.get_mut(index) else {
                continue;
            };
            if key.is_some() {
                continue;
            }
            if draft.spec.form == Form::Relation {
                dropped.push(index);
                continue;
            }
            let collection = draft.spec.collection;
            let base = derived_id(draft.spec.collection, &draft.identity);
            let rank = ranks.entry((collection, base.clone())).or_insert(1);
            let mut own = match *rank {
                1 => base.clone(),
                rank => format!("{base}-{rank}"),
            };
            while !taken.insert((collection, own.clone())) {
                *rank += 1;
                own = format!("{base}-{rank}");
            }
            let rank = *rank;
            let count = counts.get(&(collection, draft.identity.clone()));
            draft.lines.ranked = rank > 1 || count.is_some_and(|count| *count > 1);
            *key = Some(own);
        }
        self.merge_relations(&mut drafts, &dropped);
        for (draft, key) in drafts.into_iter().zip(keys) {
            let Some(key) = key else { continue };
            self.store(draft, key);
        }
    }

    /// Un même lien dit deux fois : ses sortes sont réunies.
    fn merge_relations(&mut self, drafts: &mut [Draft], repeated: &[usize]) {
        let mut firsts: HashMap<String, usize> = HashMap::new();
        for (index, draft) in drafts.iter().enumerate() {
            if draft.spec.form == Form::Relation {
                firsts.entry(draft.identity.clone()).or_insert(index);
            }
        }
        for index in repeated {
            let Some(draft) = drafts.get(*index) else {
                continue;
            };
            let places: Vec<usize> = draft.lines.roles.values().copied().collect();
            let relation = draft.built.object.get("relation").cloned();
            let params = draft.built.object.get("vCardParams").cloned();
            let first = firsts
                .get(&draft.identity)
                .and_then(|first| drafts.get_mut(*first));
            let first =
                first.filter(|first| first.built.object.get("vCardParams") == params.as_ref());
            let Some(first) = first else {
                self.others.extend(places);
                continue;
            };
            first.lines.twins.extend(places);
            if let Some(Json::Object(kinds)) = relation {
                let known = first
                    .built
                    .object
                    .entry("relation")
                    .or_insert_with(|| json!({}));
                if let Some(known) = known.as_object_mut() {
                    known.extend(kinds);
                }
            }
        }
    }

    fn store(&mut self, draft: Draft, key: String) {
        let path = draft.spec.path(&key);
        let prefix: Vec<String> = path.iter().map(|token| escape_token(token)).collect();
        let prefix = prefix.join("/");
        for (language, name, value) in draft.patches {
            self.localizations
                .push((language, format!("{prefix}/{name}"), value));
        }
        let mut target = &mut self.object;
        for token in draft.spec.collection.split('/') {
            let next = target.entry(token).or_insert_with(|| json!({}));
            let Some(next) = next.as_object_mut() else {
                return;
            };
            target = next;
        }
        target.insert(key.clone(), draft.built.object.into());
        self.elements
            .insert((draft.spec.collection, key), draft.lines);
    }

    /// Groupes : libellés, organisation d'un titre, et noms de groupe utiles à dire.
    fn groups(&mut self) {
        let mut groups: HashMap<String, Vec<ElementId>> = HashMap::new();
        for (id, lines) in self.elements.iter().filter(|((name, _), _)| *name != NAME) {
            let roles = [Role::Main, Role::Geo, Role::TimeZone];
            let main = roles.iter().find_map(|role| lines.roles.get(role));
            if let Some(group) = main.and_then(|place| self.entry(*place)?.group()) {
                groups
                    .entry(group.to_ascii_lowercase())
                    .or_default()
                    .push(id.clone());
            }
        }
        for place in std::mem::take(&mut self.labels) {
            if self.label(place, &groups).is_none() {
                self.others.insert(place);
            }
        }
        let mut shared = std::mem::take(&mut self.separating);
        for place in &self.others {
            let group = self.entry(*place).and_then(Entry::group);
            shared.extend(group.map(str::to_ascii_lowercase));
        }
        for (group, members) in groups {
            let organizations = members.iter().filter(|(name, _)| *name == "organizations");
            let organizations: Vec<String> = organizations.map(|(_, key)| key.clone()).collect();
            let [organization] = organizations.as_slice() else {
                self.say_group(&members, members.len() > 1 || shared.contains(&group));
                continue;
            };
            let mut only_titles = true;
            for (collection, key) in &members {
                if *collection == "titles" {
                    let path = path_of(collection, key);
                    self.put(&path, "organizationId", organization.as_str().into());
                } else {
                    only_titles &= *collection == "organizations";
                }
            }
            self.say_group(&members, !only_titles || shared.contains(&group));
        }
    }

    /// Met un libellé dans le seul élément de son groupe qui puisse en porter un.
    fn label(&mut self, place: usize, groups: &HashMap<String, Vec<ElementId>>) -> Option<()> {
        let entry = self.entry(place)?;
        let label = match entry.value() {
            Value::Text(text) if !text.is_empty() => apple_label(text).to_string(),
            _ => return None,
        };
        let [(collection, key)] = groups.get(&entry.group()?.to_ascii_lowercase())?.as_slice()
        else {
            return None;
        };
        let accepts = Spec::of_collection(collection).any(|spec| spec.common.label);
        // Un libellé à paramètres dit plus que son texte.
        if !accepts || !entry.params().is_empty() {
            return None;
        }
        let lines = self.elements.get_mut(&(*collection, key.clone()))?;
        if lines.roles.contains_key(&Role::Label) {
            return None;
        }
        lines.roles.insert(Role::Label, place);
        self.put(&path_of(collection, key), "label", label.into());
        Some(())
    }

    fn say_group(&mut self, members: &[ElementId], useful: bool) {
        for (collection, key) in members.iter().filter(|_| useful) {
            let Some(lines) = self.elements.get_mut(&(*collection, key.clone())) else {
                continue;
            };
            let place = lines.roles.values().next().copied();
            let main = lines.roles.get(&Role::Main).copied().or(place);
            let group = main.and_then(|place| self.entries.get(place)?.group());
            let Some(group) = group.filter(|group| is_token(group)) else {
                continue;
            };
            lines.group_is_said = true;
            let group = Json::from(group);
            let path = path_of(collection, key);
            let mut params = path.clone();
            params.push("vCardParams".into());
            if json::find(&self.object, &params).is_none() {
                self.put(&path, "vCardParams", json!({}));
            }
            self.put(&params, "group", group);
        }
    }

    fn put(&mut self, path: &[String], name: &str, value: Json) {
        let mut path = path.to_vec();
        path.push(name.to_string());
        json::set(&mut self.object, &path, &value);
    }

    fn finish(
        mut self,
        original: &Vcard,
        extensions: Vec<usize>,
        absorbed: Vec<Option<usize>>,
        diagnostics: &mut Vec<Diagnostic>,
    ) -> Result<Reading, ConvertError> {
        let mut localizations: BTreeMap<String, Object> = BTreeMap::new();
        for (language, path, value) in std::mem::take(&mut self.localizations) {
            localizations
                .entry(language)
                .or_default()
                .insert(path, value);
        }
        if !localizations.is_empty() {
            self.object
                .insert("localizations".into(), json!(localizations));
        }
        let mut others = Vec::with_capacity(self.others.len());
        let mut lines = Vec::with_capacity(self.others.len());
        for place in &self.others {
            let Some(entry) = self.entries.get(*place) else {
                continue;
            };
            if let Some(line) = jcard::read(self.card, entry) {
                others.push(*place);
                lines.push(line);
            } else {
                let origin = self
                    .origins
                    .get(*place)
                    .and_then(|at| original.entries().get(*at));
                diagnostics.extend(origin.and_then(Entry::line).map(|line| Diagnostic {
                    kind: DiagnosticKind::UnconvertedProperty,
                    line: original.source().number(line),
                }));
            }
        }
        if !lines.is_empty() {
            self.object.insert("vCardProps".into(), lines.into());
        }
        let lines = self.elements.get(&(NAME, String::new()));
        let main = lines.and_then(|lines| lines.roles.get(&Role::DisplayName));
        if main.is_some_and(|place| is_derived(self.entries.get(*place))) {
            self.object = without_computed_name(&self.object).unwrap_or(self.object);
        }
        let uid_is_written = self.object.contains_key("uid");
        if !uid_is_written {
            let uid = self.options.fallback_uid.map(str::to_string);
            let uid = uid.unwrap_or_else(|| derived_uid(original.source().as_str()));
            self.object.insert("uid".into(), uid.into());
        }
        self.object.insert("@type".into(), "Card".into());
        self.object.insert("version".into(), "1.0".into());
        let mut reading = Reading {
            entries: self.entries,
            origins: self.origins,
            absorbed,
            object: self.object.clone(),
            lines_object: self.object,
            elements: self.elements,
            scalars: self.scalars,
            sets: self.sets,
            others,
            extensions: Vec::new(),
            broken_extensions: Vec::new(),
            uid_is_written,
        };
        check_rendered(&reading.object, self.options.limits)?;
        reading.extend(extensions, original, self.options, diagnostics);
        check_rendered(&reading.object, self.options.limits)?;
        Ok(reading)
    }
}

impl Reading {
    /// Applique les `JSPROP`, tous ou aucun.
    fn extend(
        &mut self,
        places: Vec<usize>,
        original: &Vcard,
        options: &ReadOptions,
        diagnostics: &mut Vec<Diagnostic>,
    ) {
        if places.is_empty() {
            return;
        }
        let read = |place: &usize| {
            let entry = self.entries.get(*place)?;
            let pointer = entry.param("JSPTR")?;
            let pointer = pointer.strip_prefix('/').unwrap_or(pointer);
            let path = json::parse_pointer(pointer, options.limits)?;
            let value: Json = serde_json::from_str(entry.value().as_str()?).ok()?;
            let reserved = path
                .first()
                .is_some_and(|name| ["uid", "@type", "version"].contains(&name.as_str()));
            // La norme interdit d'entrer dans un tableau.
            let inside_array = (1..path.len()).any(|length| {
                let parent = path
                    .get(..length)
                    .and_then(|p| json::find(&self.lines_object, p));
                parent.is_some_and(Json::is_array)
            });
            (!reserved && !inside_array).then(|| (*place, pointer.to_string(), path, value))
        };
        let found: Option<Vec<_>> = (places.len() <= options.limits.max_extensions)
            .then(|| places.iter().map(read).collect())
            .flatten();
        let mut object = self.lines_object.clone();
        let is_valid = |object: &Object| {
            let same = object.get("localizations") == self.lines_object.get("localizations");
            validate(object, &self.lines_object, same, options.limits).is_ok()
        };
        let applied = found.filter(|found| {
            let patch: Object = found
                .iter()
                .map(|(_, path, _, value)| (path.clone(), value.clone()))
                .collect();
            patch.len() == found.len()
                && json::apply_patch(&mut object, &patch, options.limits).is_ok()
                && is_valid(&object)
        });
        if let Some(found) = applied {
            self.object = object;
            let found = found.into_iter();
            self.extensions = found
                .map(|(place, _, path, value)| (place, path, value))
                .collect();
            return;
        }
        let first = places.first().and_then(|place| self.origins.get(*place));
        let line = first.and_then(|origin| original.entries().get(*origin)?.line());
        diagnostics.extend(line.map(|line| Diagnostic {
            kind: DiagnosticKind::InvalidExtensions,
            line: original.source().number(line),
        }));
        self.broken_extensions = places;
    }
}

/// Étiquette de langue bien formée.
pub(super) fn is_language(tag: &str) -> bool {
    let mut bytes = tag.bytes();
    !tag.is_empty() && bytes.all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
}

/// Prononciation d'une ligne : son rôle, puis chaque chemin et sa valeur éventuelle.
struct Spoken {
    role: (Role, Option<String>),
    values: Vec<(String, Option<Json>)>,
}

/// Range une prononciation dans l'élément, ou dans sa traduction.
fn store_phonetics(
    values: Vec<(String, Option<Json>)>,
    language: Option<String>,
    object: &mut Object,
    patches: &mut Vec<(String, String, Json)>,
) {
    for (path, value) in values {
        let tokens: Vec<&str> = path.split('/').collect();
        match (&language, value) {
            (None, Some(value)) => json::set(object, &tokens, &value),
            (None, None) => {}
            (Some(language), Some(value)) => patches.push((language.clone(), path, value)),
            (Some(language), None) => {
                if json::find(object, &tokens).is_some() {
                    patches.push((language.clone(), path, Json::Null));
                }
            }
        }
    }
}

/// `DERIVED=TRUE` (RFC 9554 §4.4).
pub(super) fn is_derived(entry: Option<&Entry>) -> bool {
    let derived = entry.and_then(|entry| entry.param("DERIVED"));
    derived.is_some_and(|derived| derived.eq_ignore_ascii_case("TRUE"))
}

/// Texte dont la clé d'un élément est tirée : le nom de la ligne, et sa valeur si elle ne la change
/// pas.
fn identity(spec: &Spec, entry: &Entry) -> String {
    if spec.form == Form::Relation {
        return entry.value().as_str().unwrap_or_default().to_string();
    }
    let name = entry.name().as_str();
    if spec.is_single() {
        return name.to_string();
    }
    let value = entry.value().write(Dialect::V4);
    format!("{name}:{value}")
}

/// Libellé d'Apple sans son habillage : `_$!<Mobile>!$_`.
fn apple_label(text: &str) -> &str {
    let inner = text
        .strip_prefix("_$!<")
        .and_then(|text| text.strip_suffix(">!$_"));
    inner.filter(|inner| !inner.is_empty()).unwrap_or(text)
}

/// Instant en UTC ; `None` pour une date incomplète.
pub(super) fn read_utc(text: &str) -> Option<String> {
    PartialDate::parse(text)?.utc()
}

fn read_scalar(entry: &Entry) -> Option<String> {
    let text = entry.value().as_str()?;
    // Des espaces autour d'un identifiant n'en font pas partie : partout ailleurs, il est lu ainsi.
    let text = match entry.name() {
        Property::Uid => text.trim(),
        _ => text,
    };
    if text.is_empty() {
        return None;
    }
    let is_text = matches!(entry.value(), Value::Text(_));
    match entry.name() {
        Property::Rev | Property::Created => read_utc(text),
        Property::Kind if is_text => {
            Some(super::spec::known(&KINDS, text).map_or_else(|| text.to_string(), str::to_string))
        }
        Property::Gramgender if is_text => super::spec::known(&GENDERS, text).map(str::to_string),
        Property::Uid if !matches!(entry.value(), Value::Raw(_)) => Some(text.to_string()),
        Property::Prodid | Property::Language if is_text => Some(text.to_string()),
        _ => None,
    }
}

/// Coordonnées en adresse `geo:`, ou nom de fuseau.
fn read_geography(entry: &Entry) -> Option<String> {
    let known = ["VALUE", "PROP-ID"];
    if !entry
        .params()
        .iter()
        .all(|param| known.iter().any(|name| param.is(name)))
    {
        return None;
    }
    match (entry.name(), entry.value()) {
        (Property::Geo, Value::Uri(uri)) => is_geo(uri).then(|| uri.clone()),
        (Property::Tz, Value::Text(zone)) => is_zone_name(zone).then(|| zone.clone()),
        (Property::Tz, Value::Raw(offset)) => zone_of_offset(offset),
        _ => None,
    }
}

pub(super) fn is_geo(uri: &str) -> bool {
    uri.get(..4)
        .is_some_and(|scheme| scheme.eq_ignore_ascii_case("geo:"))
        && uri.len() > 4
}

/// Texte de la forme d'un nom IANA ; son existence n'est pas contrôlée.
pub(super) fn is_zone_name(text: &str) -> bool {
    text.starts_with(|c: char| c.is_ascii_alphabetic())
        && text
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'/' | b'_' | b'-' | b'+'))
}

/// Fuseau `Etc/…` d'un décalage d'heures entières (RFC 9555 §2.8.2).
pub(super) fn zone_of_offset(text: &str) -> Option<String> {
    let offset = basic_offset(text)?;
    if offset == "Z" {
        return Some("Etc/UTC".into());
    }
    let (hours, minutes) = offset.split_at_checked(3)?;
    let hours: i32 = hours.parse().ok()?;
    if !matches!(minutes, "" | "00") || !(-12..=14).contains(&hours) {
        return None;
    }
    Some(match hours {
        0 => "Etc/UTC".into(),
        hours => format!("Etc/GMT{:+}", -hours),
    })
}

/// Prénom et nom lus d'un `N`.
pub(super) fn name_layout(fields: &[Vec<String>], order: Option<&str>) -> Option<Components> {
    components::read(Layout::Name, fields, order)
}
