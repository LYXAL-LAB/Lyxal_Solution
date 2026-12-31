// SPDX-License-Identifier: AGPL-3.0-only

//! Changements à faire dans une carte pour qu'elle dise un objet voulu : une décision par ligne,
//! puis des éditions du texte.

use super::{
    derive::{display_name, without_computed_name},
    element::{address_value, write_utc},
    jcard,
    normal::same,
    read::{is_derived, is_language, ElementId, Lines, Reading, Role, NAME, SCALARS},
    render::{render, Context, Rendered, Translations},
    spec::{Spec, GENDERS, SPECS},
    validate::element_shape,
};
use crate::{
    json::{self, escape_token, parse_pointer, ConvertError, Object, ReadOptions},
    text::{is_token, ContentLine, Edit, Param},
    vcard::{downgrade, Entry, Property, Surroundings, Value, Vcard, VcardVersion},
};
use serde_json::Value as Json;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

/// Sort d'une ligne lue.
enum Action {
    Keep,
    /// Seul son `PROP-ID` est ajouté.
    Identify(String),
    Replace(Entry),
    Remove,
}

/// Sort de toutes les lignes, et lignes à ajouter ; chacune avec la propriété JSON dont elle
/// vient, pour nommer un refus.
pub(super) struct Plan {
    actions: Vec<Action>,
    appended: Vec<(Entry, String)>,
}

pub(super) struct Planner<'p> {
    card: &'p Vcard,
    reading: &'p Reading,
    options: &'p ReadOptions<'p>,
    /// Objet voulu, `JSPROP` gardés mis à part.
    wanted: &'p Object,
    /// Première naissance et premier décès du texte voulu : un lieu se rattache à eux.
    first_dates: HashSet<String>,
}

/// `ALTID` déjà pris, et le plus petit nombre qui pourrait être libre.
struct Altids {
    taken: HashSet<String>,
    next: usize,
}

impl Altids {
    fn free(&mut self) -> String {
        while self.taken.contains(&self.next.to_string()) {
            self.next += 1;
        }
        self.next.to_string()
    }
}

type Elements<'o> = BTreeMap<ElementId, &'o Object>;

/// Éléments de toutes les collections, et le nom.
fn elements(card: &Object) -> Elements<'_> {
    let mut found = Elements::new();
    if let Some(name) = card.get(NAME).and_then(Json::as_object) {
        found.insert((NAME, String::new()), name);
    }
    let collections: BTreeSet<&'static str> = SPECS.iter().map(|spec| spec.collection).collect();
    for collection in collections {
        let path: Vec<&str> = collection.split('/').collect();
        let items = json::find(card, &path).and_then(Json::as_object);
        for (key, element) in items.into_iter().flatten() {
            if let Some(element) = element.as_object() {
                found.insert((collection, key.clone()), element);
            }
        }
    }
    found
}

/// Traductions, rangées par élément.
fn translations(card: &Object, options: &ReadOptions) -> BTreeMap<ElementId, Translations> {
    let mut found: BTreeMap<ElementId, Translations> = BTreeMap::new();
    let languages = card.get("localizations").and_then(Json::as_object);
    for (language, patch) in languages.into_iter().flatten() {
        for (pointer, value) in patch.as_object().into_iter().flatten() {
            let Some(path) = parse_pointer(pointer, options.limits) else {
                continue;
            };
            let path: Vec<&str> = path.iter().map(String::as_str).collect();
            let (id, rest) = match path.as_slice() {
                [NAME, rest @ ..] => ((NAME, String::new()), rest),
                ["speakToAs", "pronouns", key, rest @ ..] => {
                    ((super::spec::PRONOUNS, (*key).to_string()), rest)
                }
                [collection, key, rest @ ..] => match Spec::of_collection(collection).next() {
                    Some(spec) => ((spec.collection, (*key).to_string()), rest),
                    None => continue,
                },
                _ => continue,
            };
            if rest.is_empty() {
                continue;
            }
            let rest: Vec<String> = rest.iter().map(|token| escape_token(token)).collect();
            let patches = found
                .entry(id)
                .or_default()
                .entry(language.clone())
                .or_default();
            patches.insert(rest.join("/"), value.clone());
        }
    }
    found
}

/// Langues dont les traductions ne sont pas les mêmes.
fn differing(old: &Translations, new: &Translations) -> Vec<String> {
    let all = old
        .keys()
        .chain(new.keys().filter(|key| !old.contains_key(*key)));
    all.filter(|language| old.get(*language) != new.get(*language))
        .cloned()
        .collect()
}

fn text_at<'o>(object: &'o Object, path: &[&str]) -> Option<&'o str> {
    json::find(object, path)?
        .as_str()
        .filter(|text| !text.is_empty())
}

fn said_group(element: &Object) -> Option<&str> {
    text_at(element, &["vCardParams", "group"])
}

fn main_place(lines: &Lines) -> Option<usize> {
    let roles = [Role::Main, Role::Geo, Role::TimeZone];
    roles.iter().find_map(|role| lines.roles.get(role)).copied()
}

fn is_grouped(role: &Role) -> bool {
    matches!(role, Role::Main | Role::Label | Role::Geo | Role::TimeZone)
}

/// État d'un élément pendant le choix des groupes.
struct Wanted<'o> {
    id: ElementId,
    object: &'o Object,
    rendered: Rendered,
    /// Groupe de ses lignes avant et après.
    old_group: Option<String>,
    group: Option<String>,
    changed: bool,
    /// Langues dont les traductions changent.
    languages: Vec<String>,
}

impl<'p> Planner<'p> {
    pub fn new(
        card: &'p Vcard,
        reading: &'p Reading,
        options: &'p ReadOptions<'p>,
        wanted: &'p Object,
    ) -> Self {
        let mut firsts: HashMap<&Json, (usize, &String)> = HashMap::new();
        let dates = wanted.get("anniversaries").and_then(Json::as_object);
        for (key, date) in dates.into_iter().flatten() {
            let lines = reading.elements.get(&("anniversaries", key.clone()));
            let own = (lines.and_then(main_place).unwrap_or(usize::MAX), key);
            let first = firsts.entry(date.get("kind").unwrap_or(&Json::Null));
            let first = first.or_insert(own);
            *first = own.min(*first);
        }
        Self {
            card,
            reading,
            options,
            wanted,
            first_dates: firsts.into_values().map(|(_, key)| key.clone()).collect(),
        }
    }

    pub fn plan(&self) -> Result<Plan, ConvertError> {
        let mut plan = Plan {
            actions: self.reading.entries.iter().map(|_| Action::Keep).collect(),
            appended: Vec::new(),
        };
        self.scalars(&mut plan);
        self.elements(&mut plan)?;
        self.sets(&mut plan);
        self.others(&mut plan)?;
        Ok(plan)
    }

    fn entry(&self, place: usize) -> Option<&Entry> {
        self.reading.entries.get(place)
    }

    /// Ligne lue, sans ce qui n'a pas le droit d'être réécrit.
    fn rewritable(&self, place: usize) -> Option<Entry> {
        let mut entry = self.entry(place)?.clone();
        entry.remove_invalid_group();
        entry.remove_invalid_params(self.version());
        Some(entry)
    }

    fn version(&self) -> VcardVersion {
        self.card.version().unwrap_or(VcardVersion::V4)
    }

    fn scalars(&self, plan: &mut Plan) {
        for (name, property) in SCALARS {
            let path = match name {
                "grammaticalGender" => vec!["speakToAs", name],
                _ => vec![name],
            };
            let old = text_at(&self.reading.lines_object, &path);
            let new = text_at(self.wanted, &path);
            let written = name != "uid" || self.reading.uid_is_written;
            if old == new && written {
                continue;
            }
            let value = new.and_then(|text| match name {
                "uid" => Some(address_value(text)),
                "created" | "updated" => write_utc(text).map(Value::Raw),
                "grammaticalGender" if !GENDERS.contains(&text) => None,
                _ => Some(Value::Text(text.to_string())),
            });
            let place = self.reading.scalars.get(name).copied();
            match (place, value) {
                (Some(place), Some(value)) => {
                    if let Some(mut entry) = self.rewritable(place) {
                        entry.set_value(value);
                        plan.set(place, Action::Replace(entry));
                    }
                }
                (Some(place), None) => plan.set(place, Action::Remove),
                (None, Some(value)) => plan.append(Entry::new(property, value), name),
                (None, None) => {}
            }
        }
    }

    fn elements(&self, plan: &mut Plan) -> Result<(), ConvertError> {
        let old_object = &self.reading.lines_object;
        let (old, new) = (elements(old_object), elements(self.wanted));
        let old_patches = translations(old_object, self.options);
        let new_patches = translations(self.wanted, self.options);
        let none = Translations::new();
        let mut altids = self.altids();
        let mut wanted = Vec::with_capacity(new.len());
        for (id, object) in &new {
            let patches = new_patches.get(id).unwrap_or(&none);
            let lines = self.reading.elements.get(id);
            let before = old.get(id);
            let same_patches = old_patches.get(id).unwrap_or(&none) == patches;
            let changed = !(same_patches
                && before.is_some_and(|before| {
                    *before == *object
                        || same(
                            element_shape(id.0),
                            &Json::from((*before).clone()),
                            &Json::from((*object).clone()),
                        )
                }));
            let old_group = lines
                .and_then(main_place)
                .and_then(|place| self.entry(place)?.group())
                .map(str::to_string);
            let rendered = if changed || id.0 == "addresses" {
                self.rendered(id, object, patches, lines, &mut altids)?
            } else {
                Rendered::new()
            };
            wanted.push(Wanted {
                id: id.clone(),
                object,
                rendered,
                group: old_group.clone(),
                old_group,
                changed,
                languages: differing(old_patches.get(id).unwrap_or(&none), patches),
            });
        }
        self.groups(&mut wanted, &old, &new);
        // De deux lignes liées par un `ALTID`, celle qui a un groupe serait prise pour l'original de
        // l'autre si elle venait la première.
        wanted.sort_by_key(|element| element.group.is_some());
        let mut touched: HashSet<&'static str> = HashSet::new();
        for element in &wanted {
            if !element.changed && element.group == element.old_group {
                continue;
            }
            touched.insert(element.id.0);
            let patches = new_patches.get(&element.id).unwrap_or(&none);
            let lines = self.reading.elements.get(&element.id);
            let before = old.get(&element.id);
            let old_rendered = before.and_then(|before| {
                let patches = old_patches.get(&element.id).unwrap_or(&none);
                self.rendered(&element.id, before, patches, lines, &mut altids)
                    .ok()
            });
            let rendered = if element.changed || element.id.0 == "addresses" {
                element.rendered.clone()
            } else {
                self.rendered(&element.id, element.object, patches, lines, &mut altids)?
            };
            self.place(plan, element, lines, old_rendered, rendered);
        }
        for (id, lines) in &self.reading.elements {
            if !new.contains_key(id) && id.0 != NAME {
                touched.insert(id.0);
                for place in lines.roles.values().chain(&lines.twins) {
                    plan.set(*place, Action::Remove);
                }
            }
        }
        let name = (NAME, String::new());
        let empty = Object::new();
        if !new.contains_key(&name) {
            let lines = self.reading.elements.get(&name);
            let patches = old_patches.get(&name).unwrap_or(&none);
            let nothing = Wanted {
                id: name.clone(),
                object: &empty,
                rendered: Rendered::new(),
                old_group: None,
                group: None,
                changed: true,
                languages: patches.keys().cloned().collect(),
            };
            let before = old.get(&name).copied().unwrap_or(&empty);
            let old = self
                .rendered(&name, before, patches, lines, &mut altids)
                .ok();
            self.place(plan, &nothing, lines, old, Rendered::new());
        }
        self.display_name(plan, &name);
        // Un rang ne vaut que parmi des voisins inchangés.
        for ((collection, key), lines) in &self.reading.elements {
            if lines.ranked && touched.contains(collection) {
                if let Some(place) = main_place(lines) {
                    plan.identify(place, key);
                }
            }
        }
        Ok(())
    }

    fn altids(&self) -> Altids {
        let altids = self
            .reading
            .entries
            .iter()
            .filter_map(|entry| entry.param("ALTID"));
        Altids {
            taken: altids.map(str::to_string).collect(),
            next: 1,
        }
    }

    fn rendered(
        &self,
        id: &ElementId,
        object: &Object,
        patches: &Translations,
        lines: Option<&Lines>,
        altids: &mut Altids,
    ) -> Result<Rendered, ConvertError> {
        let known = lines
            .and_then(|lines| self.entry(*lines.roles.get(&Role::Main)?)?.param("ALTID"))
            .map(str::to_string);
        let is_fresh = known.is_none();
        let altid = known.unwrap_or_else(|| altids.free());
        let context = Context {
            blobs: self.options.blobs,
            version: self.version(),
            has_place: self.first_dates.contains(&id.1),
            limits: self.options.limits,
            lines,
            altid: &altid,
        };
        let rendered = render(id, object, patches, &context)?;
        let mut written = rendered.values();
        if is_fresh && written.any(|entry| entry.param("ALTID") == Some(altid.as_str())) {
            altids.taken.insert(altid);
        }
        Ok(rendered)
    }

    /// Choisit le groupe de chaque élément : celui qu'il dit, celui de son organisation, celui
    /// qu'il a, ou un neuf s'il en a besoin.
    fn groups(&self, wanted: &mut [Wanted], old: &Elements, new: &Elements) {
        let mut names = Groups::of(self.reading, new, self.wanted);
        let organization_of = |object: &Object| {
            let id = text_at(object, &["organizationId"])?;
            new.contains_key(&("organizations", id.to_string()))
                .then(|| id.to_string())
        };
        let linked: HashSet<String> = wanted
            .iter()
            .filter(|element| element.id.0 == "titles")
            .filter_map(|element| organization_of(element.object))
            .collect();
        let mut organizations: HashMap<String, String> = HashMap::new();
        for element in wanted.iter_mut().filter(|element| element.id.0 != NAME) {
            let lines = self.reading.elements.get(&element.id);
            let was_said = lines.is_some_and(|lines| lines.group_is_said);
            let own = element
                .old_group
                .clone()
                .filter(|_| !was_said || said_group(element.object).is_some() || !element.changed);
            // Un nom contraire à la norme ne s'écrit pas ; la ligne inchangée garde le sien.
            let own = own.filter(|group| is_token(group) || !element.changed);
            let is_organization = element.id.0 == "organizations";
            let was_linked = || {
                let before = old.get(&element.id).copied();
                before.is_some_and(|before| before.contains_key("organizationId"))
            };
            let needed = element.rendered.contains_key(&Role::Label)
                || (is_organization && linked.contains(&element.id.1));
            element.group = match said_group(element.object) {
                Some(said) => Some(said.to_string()),
                None if element.id.0 == "titles" && was_linked() => None,
                None => own.or_else(|| needed.then(|| names.next())),
            };
            if let (true, Some(group)) = (is_organization, &element.group) {
                organizations.insert(element.id.1.clone(), group.clone());
            }
        }
        for element in wanted.iter_mut().filter(|element| element.id.0 == "titles") {
            let organization = organization_of(element.object);
            if let Some(group) = organization.and_then(|id| organizations.get(&id)) {
                let same = |own: &String| own.eq_ignore_ascii_case(group);
                if !element
                    .group
                    .as_ref()
                    .or(element.old_group.as_ref())
                    .is_some_and(same)
                {
                    element.group = Some(group.clone());
                } else if element.group.is_none() {
                    element.group.clone_from(&element.old_group);
                }
            }
        }
        let is_address = |element: &Wanted| element.id.0 == "addresses";
        let mut addresses = wanted.iter().filter(|element| is_address(element));
        let removed = old
            .keys()
            .any(|id| id.0 == "addresses" && !new.contains_key(id));
        if removed || addresses.any(|address| address.changed) {
            Self::separate_places(wanted, &mut names);
        }
    }

    /// `GEO` et `TZ` sans groupe vont à la seule adresse sans groupe : ceux d'une autre en
    /// reçoivent un.
    fn separate_places(wanted: &mut [Wanted], names: &mut Groups) {
        let has = |element: &Wanted, role: &Role| element.rendered.contains_key(role);
        let has_place =
            |element: &Wanted| has(element, &Role::Geo) || has(element, &Role::TimeZone);
        let ungrouped = |element: &Wanted| element.id.0 == "addresses" && element.group.is_none();
        let count = |wanted: &[Wanted], main: bool| {
            let found = wanted.iter().filter(|element| ungrouped(element));
            found
                .filter(|element| has(element, &Role::Main) == main && (main || has_place(element)))
                .count()
        };
        let (mains, alone) = (count(wanted, true), count(wanted, false));
        for element in wanted.iter_mut() {
            if !ungrouped(element) || !has_place(element) {
                continue;
            }
            let ambiguous = if has(element, &Role::Main) {
                mains > 1 || alone > 0
            } else {
                mains == 1 || alone > 1
            };
            if ambiguous {
                element.group = Some(names.next());
            }
        }
    }

    /// Compare les lignes d'un élément, rôle par rôle.
    fn place(
        &self,
        plan: &mut Plan,
        element: &Wanted,
        lines: Option<&Lines>,
        old: Option<Rendered>,
        mut new: Rendered,
    ) {
        let (collection, key) = &element.id;
        let is_name = *collection == NAME;
        let property = collection.split('/').next().unwrap_or_default();
        let group = |role: &Role, rendered: &mut Rendered, group: Option<&String>| {
            if let (true, Some(group)) = (is_grouped(role), group) {
                if let Some(entry) = rendered.remove(role) {
                    rendered.insert(role.clone(), entry.with_group(group.clone()));
                }
            }
        };
        let mut old = old;
        let main_group = if is_name {
            element.old_group.as_ref().filter(|group| is_token(group))
        } else {
            element.group.as_ref()
        };
        for role in [Role::Main, Role::Label, Role::Geo, Role::TimeZone] {
            group(&role, &mut new, main_group);
            if let Some(old) = &mut old {
                group(&role, old, element.old_group.as_ref());
            }
        }
        let empty = Lines::default();
        let lines = lines.unwrap_or(&empty);
        let roles: BTreeSet<&Role> = lines
            .roles
            .keys()
            .chain(new.keys())
            .filter(|role| **role != Role::DisplayName)
            .collect();
        // Une traduction lue peut n'avoir aucune ligne à écrire : c'est elle qu'il faut comparer. Sans
        // elle, la ligne traduite perd son `ALTID`.
        let lost = |role: &Role| {
            let language = role.language();
            lines.roles.contains_key(role)
                && !new.contains_key(role)
                && language.is_some_and(|language| element.languages.contains(language))
        };
        let loses_translation = roles.iter().any(|role| lost(role));
        let mut changed = false;
        let mut appended = None;
        for role in roles {
            let place = lines.roles.get(role).copied();
            let entry = new.get(role);
            let same = old.as_ref().is_some_and(|old| old.get(role) == entry)
                && !lost(role)
                && !(*role == Role::Main && loses_translation);
            match (place, entry) {
                (Some(_), _) if same => continue,
                (None, None) => continue,
                (Some(place), Some(entry)) => plan.set(place, Action::Replace(entry.clone())),
                (None, Some(entry)) => {
                    if *role == Role::Main {
                        appended = Some(plan.appended.len());
                    }
                    plan.append(entry.clone(), property);
                }
                (Some(place), None) => {
                    let blank = self.entry(place).filter(|_| is_name && *role == Role::Main);
                    plan.set(
                        place,
                        match blank {
                            Some(_) => self.blank_name(place),
                            None => Action::Remove,
                        },
                    );
                }
            }
            changed = true;
        }
        if changed {
            for place in &lines.twins {
                plan.set(*place, Action::Remove);
            }
        }
        if !is_name && *collection != "relatedTo" {
            let kept = main_place(lines).filter(|place| !plan.is_removed(*place));
            match kept {
                Some(place) => plan.identify(place, key),
                None => plan.identify_appended(appended, key),
            }
        }
    }

    /// Un `N` sans composant : la 3.0 l'exige, et le `N` suivant d'une carte qui en a plusieurs ne
    /// doit pas prendre sa place.
    fn blank_name(&self, place: usize) -> Action {
        let others = self
            .reading
            .others
            .iter()
            .filter_map(|place| self.entry(*place));
        let repeated = others.filter(|other| *other.name() == Property::N).count() > 0;
        if self.card.version() == Some(VcardVersion::V4) && !repeated {
            return Action::Remove;
        }
        let Some(mut entry) = self.rewritable(place) else {
            return Action::Remove;
        };
        entry.set_value(Value::Fields(vec![vec![String::new()]; 5]));
        for param in ["JSCOMPS", "SORT-AS"] {
            entry.remove_param(param);
        }
        Action::Replace(entry)
    }

    /// `FN` : le nom écrit par une personne, sinon un nom calculé et marqué comme tel.
    fn display_name(&self, plan: &mut Plan, id: &ElementId) {
        let lines = self.reading.elements.get(id);
        let place = lines
            .and_then(|lines| lines.roles.get(&Role::DisplayName))
            .copied();
        let line = place.and_then(|place| self.entry(place));
        let full = |object| text_at(object, &[NAME, "full"]);
        let (old, new) = (full(&self.reading.lines_object), full(self.wanted));
        let without_full = |object: &Object| {
            let mut object = object.clone();
            json::set(&mut object, &[NAME, "full"], &Json::Null);
            display_name(&object)
        };
        let derived = without_full(self.wanted);
        let kept = match (line, new) {
            (Some(line), Some(new)) => {
                let unsaid = is_derived(Some(line)) && without_computed_name(self.wanted).is_some();
                old == Some(new) && !unsaid
            }
            (Some(_), None) => old.is_none() && without_full(&self.reading.lines_object) == derived,
            (None, None) => {
                let same_name = self.reading.lines_object.get(NAME) == self.wanted.get(NAME);
                let is_new = self.reading.entries.len() <= 1;
                same_name && !is_new
            }
            (None, Some(_)) => false,
        };
        if kept {
            return;
        }
        let mut entry = place
            .and_then(|place| self.rewritable(place))
            .unwrap_or_else(|| Entry::new(Property::Fn, Value::Text(String::new())));
        entry.remove_param("DERIVED");
        entry.set_value(Value::Text(new.map_or(derived, str::to_string)));
        if new.is_none() {
            entry = entry.with_param(Param::new("DERIVED", "TRUE"));
        }
        let was_empty = old.is_none() && entry.param("LANGUAGE").is_none();
        if let Some(language) = self.language_of_display_name().filter(|_| was_empty) {
            entry = entry.with_param(Param::new("LANGUAGE", language));
        }
        match place {
            Some(place) => plan.set(place, Action::Replace(entry)),
            None => plan.append(entry, NAME),
        }
    }

    /// Langue du nom affiché, que l'objet ne dit pas : celle d'un autre `FN` gardé dans
    /// `vCardProps`, qui sans elle deviendrait une traduction.
    fn language_of_display_name(&self) -> Option<&str> {
        let lines = self.wanted.get("vCardProps")?.as_array()?;
        let names = lines.iter().filter(|line| {
            let name = line.get(0).and_then(Json::as_str);
            let is_filled = line.get(3).is_some_and(|text| text != "");
            is_filled && name.is_some_and(|name| name.eq_ignore_ascii_case("fn"))
        });
        // Un autre `FN` sans langue passerait devant un nom qui en a une.
        let languages: Option<Vec<&str>> = names
            .map(|line| {
                let language = line.pointer("/1/language")?;
                // De plusieurs langues, la lecture ne retient que la première.
                language.get(0).unwrap_or(language).as_str()
            })
            .collect();
        let languages = languages?;
        languages.iter().copied().find(|language| {
            let same = languages
                .iter()
                .filter(|other| other.eq_ignore_ascii_case(language));
            let translated = json::find(self.wanted, &["localizations", language, "name/full"]);
            is_language(language) && same.count() == 1 && translated.is_none()
        })
    }

    /// `keywords` et `members`.
    fn sets(&self, plan: &mut Plan) {
        for name in ["keywords", "members"] {
            let keys = |object: &Object| -> BTreeSet<String> {
                let keys = object.get(name).and_then(Json::as_object);
                let keys = keys.into_iter().flat_map(Object::keys);
                keys.filter(|key| !key.trim().is_empty()).cloned().collect()
            };
            let (old, mut left) = (keys(&self.reading.lines_object), keys(self.wanted));
            if old == left {
                continue;
            }
            let mut last = None;
            for place in self.reading.sets.get(name).into_iter().flatten() {
                let Some(entry) = self.entry(*place) else {
                    continue;
                };
                let items = match entry.value() {
                    Value::List(items) => items.clone(),
                    value => value.as_str().map(str::to_string).into_iter().collect(),
                };
                // Un mot répété sur une autre ligne y reste : elle le dit encore.
                let wanted = |item: &&String| old.contains(*item) && self.has_key(name, item);
                let kept: Vec<String> = items.iter().filter(wanted).cloned().collect();
                for item in &kept {
                    left.remove(item);
                }
                if kept.is_empty() {
                    plan.set(*place, Action::Remove);
                    continue;
                }
                if kept.len() < items.len() {
                    if let Some(mut entry) = self.rewritable(*place) {
                        entry.set_value(Value::List(kept.clone()));
                        plan.set(*place, Action::Replace(entry));
                    }
                }
                last = Some((*place, kept));
            }
            if left.is_empty() {
                continue;
            }
            if name == "members" {
                for key in left {
                    plan.append(Entry::new(Property::Member, address_value(&key)), name);
                }
                continue;
            }
            match last.and_then(|(place, kept)| Some((place, self.rewritable(place)?, kept))) {
                Some((place, mut entry, mut items)) => {
                    items.extend(left);
                    entry.set_value(Value::List(items));
                    plan.set(place, Action::Replace(entry));
                }
                None => {
                    let items = Value::List(left.into_iter().collect());
                    plan.append(Entry::new(Property::Categories, items), name);
                }
            }
        }
    }

    fn has_key(&self, name: &str, key: &str) -> bool {
        let set = self.wanted.get(name).and_then(Json::as_object);
        set.is_some_and(|set| set.contains_key(key))
    }

    /// `vCardProps` : lignes retirées ou ajoutées, sans compter l'ordre.
    fn others(&self, plan: &mut Plan) -> Result<(), ConvertError> {
        let list = |object: &Object| -> Vec<Json> {
            let lines = object.get("vCardProps").and_then(Json::as_array);
            lines.cloned().unwrap_or_default()
        };
        let (old, new) = (list(&self.reading.lines_object), list(self.wanted));
        if old == new {
            return Ok(());
        }
        let mut counts: HashMap<String, usize> = HashMap::new();
        for line in &new {
            *counts.entry(line.to_string()).or_default() += 1;
        }
        for (line, place) in old.iter().zip(&self.reading.others) {
            match counts
                .get_mut(&line.to_string())
                .filter(|count| **count > 0)
            {
                Some(count) => *count -= 1,
                None => plan.set(*place, Action::Remove),
            }
        }
        // Un `N` gardé tel quel ne doit pas devenir le nom : un `N` vide tient cette place.
        let mut is_named =
            json::find(self.wanted, &[NAME, "components"]).is_some()
                || self.reading.elements.iter().any(|((name, _), lines)| {
                    *name == NAME && lines.roles.contains_key(&Role::Main)
                });
        for line in new {
            let missing = counts
                .get_mut(&line.to_string())
                .filter(|count| **count > 0);
            if let Some(count) = missing {
                *count -= 1;
                let entry = jcard::write(&line);
                let entry = entry.ok_or_else(|| ConvertError::unwritable("vCardProps"))?;
                if *entry.name() == Property::N && !is_named {
                    let blank = Value::Fields(vec![vec![String::new()]; 5]);
                    plan.append(Entry::new(Property::N, blank), "vCardProps");
                    is_named = true;
                }
                plan.append(entry, "vCardProps");
            }
        }
        Ok(())
    }
}

/// Noms de groupe libres.
struct Groups {
    taken: HashSet<String>,
    next: usize,
}

impl Groups {
    fn of(reading: &Reading, new: &Elements, wanted: &Object) -> Self {
        let groups = reading.entries.iter().filter_map(Entry::group);
        let said = new.values().filter_map(|element| said_group(element));
        let lines = wanted.get("vCardProps").and_then(Json::as_array);
        let lines = lines.into_iter().flatten();
        let others = lines.filter_map(|line| line.pointer("/1/group")?.as_str());
        Self {
            taken: groups
                .chain(said)
                .chain(others)
                .map(str::to_ascii_lowercase)
                .collect(),
            next: 1,
        }
    }

    fn next(&mut self) -> String {
        loop {
            let group = format!("item{}", self.next);
            self.next += 1;
            if self.taken.insert(group.clone()) {
                return group;
            }
        }
    }
}

impl Plan {
    fn set(&mut self, place: usize, action: Action) {
        if let Some(own) = self.actions.get_mut(place) {
            *own = action;
        }
    }

    fn append(&mut self, entry: Entry, property: &str) {
        self.appended.push((entry, property.to_string()));
    }

    fn is_removed(&self, place: usize) -> bool {
        matches!(self.actions.get(place), Some(Action::Remove))
    }

    /// Donne son `PROP-ID` à une ligne, réécrite ou non.
    pub fn identify(&mut self, place: usize, key: &str) {
        if let Some(action) = self.actions.get_mut(place) {
            let entry = match action {
                Action::Keep | Action::Identify(_) => {
                    *action = Action::Identify(key.to_string());
                    return;
                }
                Action::Replace(entry) => entry.clone(),
                Action::Remove => return,
            };
            *action = Action::Replace(entry.with_param(Param::new("PROP-ID", key)));
        }
    }

    /// Donne son `PROP-ID` à la ligne principale qui vient d'être ajoutée.
    fn identify_appended(&mut self, place: Option<usize>, key: &str) {
        if let Some((entry, _)) = place.and_then(|place| self.appended.get_mut(place)) {
            *entry = entry.clone().with_param(Param::new("PROP-ID", key));
        }
    }

    pub fn remove(&mut self, places: impl IntoIterator<Item = usize>) {
        for place in places {
            self.set(place, Action::Remove);
        }
    }

    /// Ajoute les `JSPROP` de ces propriétés.
    pub fn extend(&mut self, additions: &[(String, Json)]) {
        for (path, value) in additions {
            let entry = Entry::new(Property::parse("JSPROP"), Value::Text(value.to_string()));
            let entry = entry.with_param(Param::new("JSPTR", path.as_str()));
            let property = path.split('/').next().unwrap_or_default();
            self.append(entry, property);
        }
    }

    pub fn is_empty(&self) -> bool {
        self.appended.is_empty()
            && self
                .actions
                .iter()
                .all(|action| matches!(action, Action::Keep))
    }

    /// Éditions du texte de la carte.
    pub fn edits(&self, card: &Vcard, reading: &Reading) -> Result<Vec<Edit>, ConvertError> {
        let mut edits = Vec::new();
        // Propriétés de la carte à réécrire, et ce qui les remplace.
        let mut rewritten: BTreeMap<usize, Vec<(Entry, String)>> = BTreeMap::new();
        let mut places: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
        for (place, origin) in reading.origins.iter().enumerate() {
            places.entry(*origin).or_default().push(place);
        }
        for (origin, places) in &places {
            let actions = places
                .iter()
                .filter_map(|place| Some((*place, self.actions.get(*place)?)));
            let actions: Vec<(usize, &Action)> = actions.collect();
            if actions
                .iter()
                .all(|(_, action)| matches!(action, Action::Keep))
            {
                continue;
            }
            // Replier une ligne encodée en couperait les codes : elle est réécrite sans encodage.
            let entry = card.entries().get(*origin);
            let is_plain = |entry: &&Entry| {
                let encoding = entry.param("ENCODING");
                encoding.is_none_or(|name| !name.eq_ignore_ascii_case("QUOTED-PRINTABLE"))
            };
            let plain = entry.filter(is_plain);
            let line = plain.and_then(Entry::line);
            if let ([(_, Action::Identify(key))], Some(line)) = (actions.as_slice(), line) {
                edits.push(Edit::set_param(line, Param::new("PROP-ID", key.as_str())));
                continue;
            }
            let mut lines = Vec::new();
            for (place, action) in actions {
                let own = || {
                    let mut entry = reading.entries.get(place)?.clone();
                    entry.remove_invalid_group();
                    entry.remove_invalid_params(card.version().unwrap_or(VcardVersion::V4));
                    Some(entry)
                };
                let entry = match action {
                    Action::Keep => own(),
                    Action::Identify(key) => {
                        own().map(|entry| entry.with_param(Param::new("PROP-ID", key.as_str())))
                    }
                    Action::Replace(entry) => Some(entry.clone()),
                    Action::Remove => None,
                };
                lines.extend(entry.map(|entry| (entry, property_of(reading, place))));
            }
            rewritten.insert(*origin, lines);
        }
        let counts: Vec<usize> = rewritten.values().map(Vec::len).collect();
        let all: Vec<&(Entry, String)> =
            rewritten.values().flatten().chain(&self.appended).collect();
        let mut written = written(card, &all, &rewritten)?.into_iter();
        let absorbed = reading.absorbed.iter().enumerate();
        let absorbed: Vec<(usize, usize)> = absorbed
            .filter_map(|(index, owner)| Some((index, (*owner)?)))
            .filter(|(_, owner)| rewritten.contains_key(owner))
            .collect();
        let line_of = |origin: usize| card.entries().get(origin).and_then(Entry::line);
        let removed: HashSet<usize> = rewritten
            .iter()
            .filter(|(_, lines)| lines.is_empty())
            .map(|(origin, _)| *origin)
            .chain(absorbed.iter().map(|(index, _)| *index))
            .collect();
        for (origin, count) in rewritten.keys().zip(counts) {
            let Some(line) = line_of(*origin) else {
                continue;
            };
            let mut lines = written.by_ref().take(count).flatten();
            match lines.next() {
                Some(first) => edits.push(Edit::replace(line, first)),
                None => edits.push(Edit::remove(line)),
            }
            edits.extend(lines.map(|content| Edit::insert_after(line, content)));
        }
        let absorbed = absorbed.iter().filter_map(|(index, _)| line_of(*index));
        edits.extend(absorbed.map(Edit::remove));
        let last = (0..card.entries().len()).filter(|origin| !removed.contains(origin));
        let last = last.filter_map(line_of).max().unwrap_or(card.begin());
        edits.extend(
            written
                .flatten()
                .map(|content| Edit::insert_after(last, content)),
        );
        Ok(edits)
    }
}

/// Propriété JSON d'une ligne, pour nommer un refus.
fn property_of(reading: &Reading, place: usize) -> String {
    let name = reading.entries.get(place).map(Entry::name);
    let spec = name.and_then(Spec::of).map(Spec::top);
    spec.unwrap_or(match name {
        Some(Property::Fn | Property::N) => NAME,
        Some(Property::Geo | Property::Tz) => "addresses",
        Some(Property::Categories) => "keywords",
        Some(Property::Member) => "members",
        _ => "vCardProps",
    })
    .to_string()
}

/// Lignes de chaque propriété, dans la version de la carte.
fn written(
    card: &Vcard,
    entries: &[&(Entry, String)],
    rewritten: &BTreeMap<usize, Vec<(Entry, String)>>,
) -> Result<Vec<Vec<ContentLine>>, ConvertError> {
    if card.version() == Some(VcardVersion::V4) {
        let line = |(entry, property): &&(Entry, String)| {
            let line = entry.to_line(VcardVersion::V4);
            line.map(|line| vec![line])
                .map_err(|_| ConvertError::unwritable(property))
        };
        return entries.iter().map(line).collect();
    }
    let kept = card.entries().iter().enumerate();
    let kept = kept.filter(|(origin, _)| !rewritten.contains_key(origin));
    let anniversary = kept.map(|(_, entry)| entry.name()).any(|name| {
        matches!(
            name,
            Property::Anniversary | Property::XAnniversary | Property::XAbDate
        )
    });
    let groups = card.entries().iter().filter_map(Entry::group);
    let groups = groups.chain(entries.iter().filter_map(|(entry, _)| entry.group()));
    let groups = groups.map(str::to_ascii_lowercase).collect();
    let surroundings = Surroundings {
        groups: &groups,
        anniversary,
    };
    let list: Vec<Entry> = entries.iter().map(|(entry, _)| entry.clone()).collect();
    downgrade(&list, &surroundings).map_err(|error| {
        let refused = entries
            .iter()
            .find(|(entry, _)| downgrade(std::slice::from_ref(entry), &surroundings).is_err());
        match refused {
            Some((_, property)) => ConvertError::unwritable(property),
            None => error.into(),
        }
    })
}
