// SPDX-License-Identifier: AGPL-3.0-only

//! Correspondances de la RFC 9555 : une ligne par propriété vCard qui donne un élément d'une
//! collection.

use crate::vcard::Property;

/// Forme de la valeur d'une ligne.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Form {
    Text,
    Uri,
    /// Texte ou adresse.
    Phone,
    /// Adresse, ou fichier inclus.
    File,
    Address,
    Organization,
    Service,
    Anniversary,
    /// La valeur est la clé de l'élément.
    Relation,
}

/// Propriétés communes que porte le type de l'élément.
#[derive(Clone, Copy, Default)]
pub(super) struct Common {
    pub contexts: bool,
    pub pref: bool,
    pub label: bool,
    pub media_type: bool,
    pub list_as: bool,
}

pub(super) struct Spec {
    pub property: Property,
    pub collection: &'static str,
    pub type_name: &'static str,
    pub kind: Option<&'static str>,
    /// Propriété JSON de la valeur ; vide pour une forme composée.
    pub field: &'static str,
    pub form: Form,
    pub common: Common,
}

/// Collection rangée dans `speakToAs`.
pub(super) const PRONOUNS: &str = "speakToAs/pronouns";

const NONE: Common = Common {
    contexts: false,
    pref: false,
    label: false,
    media_type: false,
    list_as: false,
};
const CONTEXTS: Common = Common {
    contexts: true,
    ..NONE
};
const PREFERRED: Common = Common {
    contexts: true,
    pref: true,
    ..NONE
};
const LABELLED: Common = Common {
    label: true,
    ..PREFERRED
};
const RESOURCE: Common = Common {
    media_type: true,
    ..LABELLED
};
const DIRECTORY: Common = Common {
    list_as: true,
    ..RESOURCE
};
const PERSONAL: Common = Common {
    label: true,
    list_as: true,
    ..NONE
};

macro_rules! specs {
    ($($property:ident => $collection:expr, $type_name:literal, $kind:expr, $field:literal, $form:ident, $common:ident;)*) => {
        pub(super) static SPECS: &[Spec] = &[$(Spec {
            property: Property::$property,
            collection: $collection,
            type_name: $type_name,
            kind: $kind,
            field: $field,
            form: Form::$form,
            common: $common,
        },)*];
    };
}

specs! {
    Email => "emails", "EmailAddress", None, "address", Text, LABELLED;
    Tel => "phones", "Phone", None, "number", Phone, LABELLED;
    Adr => "addresses", "Address", None, "", Address, PREFERRED;
    Org => "organizations", "Organization", None, "", Organization, CONTEXTS;
    Title => "titles", "Title", Some("title"), "name", Text, NONE;
    Role => "titles", "Title", Some("role"), "name", Text, NONE;
    Nickname => "nicknames", "Nickname", None, "name", Text, PREFERRED;
    Note => "notes", "Note", None, "note", Text, NONE;
    Url => "links", "Link", None, "uri", Uri, RESOURCE;
    ContactUri => "links", "Link", Some("contact"), "uri", Uri, RESOURCE;
    Photo => "media", "Media", Some("photo"), "uri", File, RESOURCE;
    Logo => "media", "Media", Some("logo"), "uri", File, RESOURCE;
    Sound => "media", "Media", Some("sound"), "uri", File, RESOURCE;
    Key => "cryptoKeys", "CryptoKey", None, "uri", File, RESOURCE;
    Socialprofile => "onlineServices", "OnlineService", None, "", Service, LABELLED;
    Impp => "onlineServices", "OnlineService", None, "", Service, LABELLED;
    Lang => "preferredLanguages", "LanguagePref", None, "language", Text, PREFERRED;
    Caluri => "calendars", "Calendar", Some("calendar"), "uri", Uri, RESOURCE;
    Fburl => "calendars", "Calendar", Some("freeBusy"), "uri", Uri, RESOURCE;
    Caladruri => "schedulingAddresses", "SchedulingAddress", None, "uri", Uri, LABELLED;
    Source => "directories", "Directory", Some("entry"), "uri", Uri, DIRECTORY;
    OrgDirectory => "directories", "Directory", Some("directory"), "uri", Uri, DIRECTORY;
    Bday => "anniversaries", "Anniversary", Some("birth"), "", Anniversary, NONE;
    Deathdate => "anniversaries", "Anniversary", Some("death"), "", Anniversary, NONE;
    Anniversary => "anniversaries", "Anniversary", Some("wedding"), "", Anniversary, NONE;
    Expertise => "personalInfo", "PersonalInfo", Some("expertise"), "value", Text, PERSONAL;
    Hobby => "personalInfo", "PersonalInfo", Some("hobby"), "value", Text, PERSONAL;
    Interest => "personalInfo", "PersonalInfo", Some("interest"), "value", Text, PERSONAL;
    Pronouns => PRONOUNS, "Pronouns", None, "pronouns", Text, PREFERRED;
    Related => "relatedTo", "Relation", None, "", Relation, NONE;
}

impl Spec {
    pub fn of(property: &Property) -> Option<&'static Self> {
        SPECS.iter().find(|spec| spec.property == *property)
    }

    /// Propriétés d'une collection.
    pub fn of_collection(collection: &str) -> impl Iterator<Item = &'static Self> + '_ {
        SPECS
            .iter()
            .filter(move |spec| spec.collection == collection)
    }

    /// La clé d'un élément sans `PROP-ID` ne dépend que du nom : la norme n'admet la propriété
    /// qu'une fois, sa valeur peut donc changer sans que l'élément change.
    pub fn is_single(&self) -> bool {
        self.form == Form::Anniversary
    }

    /// Propriété de premier niveau de la collection.
    pub fn top(&self) -> &'static str {
        self.collection
            .split_once('/')
            .map_or(self.collection, |(top, _)| top)
    }

    /// Chemin d'un élément.
    pub fn path(&self, key: &str) -> Vec<String> {
        path_of(self.collection, key)
    }
}

pub(super) fn path_of(collection: &str, key: &str) -> Vec<String> {
    collection
        .split('/')
        .chain([key])
        .map(str::to_string)
        .collect()
}

/// Valeur de `TYPE` d'un téléphone et capacité correspondante.
pub(super) const FEATURES: [(&str, &str); 8] = [
    ("cell", "mobile"),
    ("fax", "fax"),
    ("main-number", "main-number"),
    ("pager", "pager"),
    ("text", "text"),
    ("textphone", "textphone"),
    ("video", "video"),
    ("voice", "voice"),
];

/// Valeur de `TYPE` et contexte ; les deux derniers ne valent que pour une adresse postale.
pub(super) const CONTEXT_TYPES: [(&str, &str); 4] = [
    ("home", "private"),
    ("work", "work"),
    ("billing", "billing"),
    ("delivery", "delivery"),
];

pub(super) fn contexts_of(form: Form) -> &'static [(&'static str, &'static str)] {
    match form {
        Form::Address => &CONTEXT_TYPES,
        _ => CONTEXT_TYPES.get(..2).unwrap_or_default(),
    }
}

pub(super) const RELATIONS: [&str; 20] = [
    "acquaintance",
    "agent",
    "child",
    "co-resident",
    "co-worker",
    "colleague",
    "contact",
    "crush",
    "date",
    "emergency",
    "friend",
    "kin",
    "me",
    "met",
    "muse",
    "neighbor",
    "parent",
    "sibling",
    "spouse",
    "sweetheart",
];

/// Niveaux de `EXPERTISE` ; ceux de `HOBBY` et d'`INTEREST` s'écrivent comme en JSON.
pub(super) const EXPERTISE_LEVELS: [(&str, &str); 3] = [
    ("beginner", "low"),
    ("average", "medium"),
    ("expert", "high"),
];
pub(super) const LEVELS: [(&str, &str); 3] =
    [("low", "low"), ("medium", "medium"), ("high", "high")];

pub(super) const KINDS: [&str; 6] = [
    "individual",
    "group",
    "org",
    "location",
    "device",
    "application",
];

pub(super) const GENDERS: [&str; 6] = [
    "animate",
    "common",
    "feminine",
    "inanimate",
    "masculine",
    "neuter",
];

/// Mot d'une table lu sans casse.
pub(super) fn known(words: &[&'static str], text: &str) -> Option<&'static str> {
    let text = text.trim();
    words
        .iter()
        .copied()
        .find(|word| word.eq_ignore_ascii_case(text))
}

/// Équivalent JSON d'une valeur de vCard, lue sans casse.
pub(super) fn to_json(table: &[(&str, &'static str)], text: &str) -> Option<&'static str> {
    let found = table
        .iter()
        .find(|(name, _)| name.eq_ignore_ascii_case(text));
    found.map(|(_, value)| *value)
}

/// Équivalent vCard d'une valeur JSON.
pub(super) fn to_vcard(table: &[(&'static str, &str)], text: &str) -> Option<&'static str> {
    table
        .iter()
        .find(|(_, value)| *value == text)
        .map(|(name, _)| *name)
}
